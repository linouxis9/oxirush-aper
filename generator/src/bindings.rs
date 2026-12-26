//! Writes the types of a protocol and their codecs.
//!
//! rasn-compiler parses the ASN.1 modules, resolves them and writes bindings for rasn.
//! This backend reads these bindings. A struct is a SEQUENCE, an enum is an ENUMERATED
//! or a CHOICE, and a tuple struct is a type with a name. The `rasn` attributes have the
//! ASN.1 names and the constraints.
//!
//! The benchmarks use the bindings for rasn too, so both codecs have the same types.
//!
//! The backend refuses what NGAP and S1AP do not have: a member with a default value, an
//! extension addition of a SEQUENCE, a list whose size has an extension marker, and a
//! constraint that is not a range.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::{Context, Result, bail, ensure};
use syn::{Attribute, Fields, Item, Type};

use crate::registry::Assigned;

/// A constraint of a size or of a value: its bounds, where it has them, and whether it
/// has an extension marker.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Range {
    lower: Option<i128>,
    upper: Option<i128>,
    extensible: bool,
}

/// What the `rasn` attributes of an item say.
#[derive(Clone, Debug, Default)]
struct Attributes {
    /// The name that ASN.1 gives, where it is not the name of the binding.
    identifier: Option<String>,
    size: Option<Range>,
    value: Option<Range>,
    addition: bool,
    choice: bool,
    enumerated: bool,
    delegate: bool,
    docs: Vec<String>,
    non_exhaustive: bool,
}

/// A type of ASN.1, as the bindings hold its values.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Boolean,
    Null,
    /// A whole number of a native type, with its constraint.
    Integer {
        native: &'static str,
        range: Range,
    },
    /// An OCTET STRING of one size: an array.
    OctetArray(usize),
    /// Another OCTET STRING, with its size constraint.
    Octets(Range),
    /// A BIT STRING of 64 bits at most, without an extension marker.
    Bits(Range),
    /// Another BIT STRING.
    BitString(Range),
    /// A character string: the name of its type in the reader, and its size.
    Text {
        of: &'static str,
        range: Range,
    },
    ObjectIdentifier,
    /// An open type.
    Open,
    List {
        of: Box<Kind>,
        range: Range,
    },
    /// A type of the bindings, by its name.
    Named(String),
}

impl Kind {
    /// Whether it is the type `name` of the bindings.
    fn is_named(&self, name: &str) -> bool {
        matches!(self, Self::Named(own) if own == name)
    }
}

struct Member {
    name: String,
    /// The name that ASN.1 gives the member or the alternative.
    asn: String,
    // Whether the value owns its octets. The extensions of a SEQUENCE and of a CHOICE
    // do, so that a type that borrows nothing else has no lifetime.
    owned: bool,
    kind: Kind,
    optional: bool,
    addition: bool,
    /// The value of a value of an ENUMERATED.
    number: i128,
    docs: Vec<String>,
}

enum Shape {
    Sequence(Vec<Member>),
    Choice(Vec<Member>),
    Enumerated(Vec<Member>),
    /// A type with a name: what it is.
    Alias(Kind),
}

struct Definition {
    name: String,
    /// The name that ASN.1 gives the type.
    asn: String,
    extensible: bool,
    shape: Shape,
    docs: Vec<String>,
    /// The alternatives that a `From` gives, by the type that it converts.
    from: Vec<String>,
}

enum Entry {
    Definition(Box<Definition>),
    /// An item that is written as it is: a constant, and the alias of a type.
    Constant {
        docs: Vec<String>,
        text: String,
    },
    TypeAlias {
        docs: Vec<String>,
        name: String,
        target: String,
    },
}

struct Module {
    name: String,
    entries: Vec<Entry>,
}

/// The bindings on oxirush-aper, and which of their types borrow from the octets that
/// they are decoded from: those have a lifetime.
pub struct Written {
    pub text: String,
    /// Rust type names indexed by exact ASN.1 name.
    pub types: BTreeMap<String, String>,
    /// The table of the types, which the walker of `oxirush_aper::inspect::schema` reads
    /// and writes trees with: `SCHEMA`, in the order of the names that ASN.1 gives them.
    pub schema: String,
    /// The names that ASN.1 gives the members and the alternatives of the types and the
    /// values of each ENUMERATED: names that a tree and a path write.
    pub names: BTreeSet<String>,
    pub borrowing: BTreeSet<String>,
    /// The types that hold a key: the types of [`Keys::types`], and those that hold one.
    pub keys: BTreeSet<String>,
}

/// What the bindings are told of the keys of a protocol: `Debug` prints no octet of one.
#[derive(Clone, Copy, Default)]
pub struct Keys<'a> {
    /// The types that are a key, each a string with a name: `Debug` shows their length.
    pub types: &'a [&'a str],
    /// The SEQUENCE types whose open type holds the value of another type, which may
    /// hold a key: each with the expression, of `self`, that says whether it does.
    /// `Debug` then shows the length of the octets of the open type.
    pub holders: &'a [(&'a str, &'a str)],
}

/// The bindings on oxirush-aper of the description that rasn-compiler gave.
///
/// `plmns` names the types that are a PLMN identity, in the three octets of the
/// application protocols. Such a type prints as its MCC and its MNC, `208-93`, and
/// converts to and from the `Plmn` of oxirush-utils, which the crate of the bindings
/// then depends on. Every other type that is a fixed number of octets prints them in
/// hexadecimal.
///
/// `extensions` has the extension set of each type, by the name that ASN.1 gives the type.
pub(crate) fn bindings(
    description: &str,
    keys: Keys<'_>,
    plmns: &[&str],
    extensions: BTreeMap<String, Vec<Assigned>>,
) -> Result<Written> {
    let file = syn::parse_file(description).context("parse the resolved bindings")?;
    let mut modules = Vec::new();
    for item in &file.items {
        let Item::Mod(module) = item else {
            bail!("the resolved bindings have an item that is no module");
        };
        let (_, items) = module
            .content
            .as_ref()
            .context("a module without content")?;
        modules.push(Module {
            name: module.ident.to_string(),
            entries: entries(items).with_context(|| format!("in {}", module.ident))?,
        });
    }
    let mut bindings = Bindings::new(&modules, keys, plmns)?;
    bindings.extensions = extensions;
    let text = bindings.write(&modules)?;
    let schema = bindings.schema(&modules)?;
    let definitions = modules.iter().flat_map(|module| &module.entries);
    let mut types = BTreeMap::new();
    for entry in definitions.clone() {
        if let Entry::Definition(definition) = entry {
            let previous = types.insert(definition.asn.clone(), definition.name.clone());
            ensure!(
                previous.is_none(),
                "duplicate ASN.1 type {}",
                definition.asn
            );
        }
    }
    let members = definitions.flat_map(|entry| match entry {
        Entry::Definition(definition) => match &definition.shape {
            Shape::Sequence(members) | Shape::Choice(members) | Shape::Enumerated(members) => {
                &members[..]
            }
            Shape::Alias(_) => &[],
        },
        _ => &[],
    });
    let names = members.map(|member| member.asn.clone()).collect();
    Ok(Written {
        text,
        types,
        schema,
        names,
        borrowing: bindings.borrowing,
        keys: bindings.keys,
    })
}

// ── Reading the description ─────────────────────────────────────────────────

fn entries(items: &[Item]) -> Result<Vec<Entry>> {
    let named_number = regex::Regex::new(r"Integer::from\((-?\d+)i128\)")?;
    let converted = regex::Regex::new(r"Self :: (\w+) \(value\)")?;
    let mut entries: Vec<Entry> = Vec::new();
    for item in items {
        match item {
            Item::ExternCrate(_) | Item::Use(_) => {}
            Item::Const(constant) => {
                let docs = attributes(&constant.attrs)?.docs;
                let (name, ty) = (&constant.ident, tokens(&constant.ty));
                let value = tokens(&constant.expr);
                let text = format!("pub const {name}: {ty} = {value};");
                entries.push(Entry::Constant { docs, text });
            }
            // A value of an INTEGER that has a name: a constant of a native type.
            Item::Static(value) => {
                let docs = attributes(&value.attrs)?.docs;
                // The tokens of a negative number are its sign and its digits.
                let written = tokens(&value.expr).replace(' ', "");
                let number = named_number
                    .captures(&written)
                    .and_then(|captures| captures[1].parse::<i128>().ok())
                    .with_context(|| format!("{} is no number: {written}", value.ident))?;
                let native = if number < 0 { "i64" } else { "u64" };
                let text = format!("pub const {}: {native} = {number};", value.ident);
                entries.push(Entry::Constant { docs, text });
            }
            Item::Type(alias) => {
                let docs = attributes(&alias.attrs)?.docs;
                entries.push(Entry::TypeAlias {
                    docs,
                    name: alias.ident.to_string(),
                    target: tokens(&alias.ty).replace(' ', ""),
                });
            }
            Item::Struct(item) => {
                let attributes = attributes(&item.attrs)?;
                let name = item.ident.to_string();
                let shape = match &item.fields {
                    Fields::Named(fields) => {
                        ensure!(!attributes.delegate, "{name} delegates to named members");
                        let members: Result<Vec<_>> = fields.named.iter().map(member).collect();
                        let members = members.with_context(|| format!("in {name}"))?;
                        let mut names = BTreeSet::new();
                        for member in &members {
                            ensure!(
                                names.insert(&member.name),
                                "two members of {name} have the name {}",
                                member.name
                            );
                        }
                        Shape::Sequence(members)
                    }
                    Fields::Unnamed(fields) => {
                        ensure!(
                            attributes.delegate && fields.unnamed.len() == 1,
                            "{name} is no type with a name"
                        );
                        let inner = &fields.unnamed[0];
                        let own = self::attributes(&inner.attrs)?;
                        ensure!(own.size.is_none() && own.value.is_none(), "{name}");
                        Shape::Alias(
                            kind(&inner.ty, &attributes).with_context(|| format!("in {name}"))?,
                        )
                    }
                    Fields::Unit => bail!("{name} has no member"),
                };
                entries.push(Entry::Definition(Box::new(Definition {
                    asn: attributes
                        .identifier
                        .clone()
                        .unwrap_or_else(|| name.clone()),
                    name,
                    extensible: attributes.non_exhaustive,
                    shape,
                    docs: attributes.docs,
                    from: Vec::new(),
                })));
            }
            Item::Enum(item) => {
                let attributes = attributes(&item.attrs)?;
                let name = item.ident.to_string();
                let mut members = Vec::new();
                for variant in &item.variants {
                    let own = self::attributes(&variant.attrs)?;
                    let asn = own.identifier.clone();
                    let asn = asn.unwrap_or_else(|| variant.ident.to_string());
                    let mut member = Member {
                        name: variant.ident.to_string(),
                        owned: false,
                        asn,
                        kind: Kind::Null,
                        optional: false,
                        addition: own.addition,
                        number: 0,
                        docs: own.docs.clone(),
                    };
                    if attributes.enumerated {
                        let (_, number) = variant
                            .discriminant
                            .as_ref()
                            .with_context(|| format!("{name} has a value without a number"))?;
                        member.number = tokens(number).replace(' ', "").parse()?;
                    } else {
                        let Fields::Unnamed(fields) = &variant.fields else {
                            bail!("{name} has an alternative without a type");
                        };
                        ensure!(fields.unnamed.len() == 1, "{name}");
                        member.kind = kind(&fields.unnamed[0].ty, &own)
                            .with_context(|| format!("in {name}"))?;
                        member.owned = member.kind.is_named(EXTENSION_OF_A_CHOICE);
                    }
                    members.push(member);
                }
                ensure!(
                    attributes.enumerated != attributes.choice,
                    "{name} is neither an ENUMERATED nor a CHOICE"
                );
                let shape = match attributes.enumerated {
                    true => Shape::Enumerated(members),
                    false => Shape::Choice(members),
                };
                entries.push(Entry::Definition(Box::new(Definition {
                    asn: attributes
                        .identifier
                        .clone()
                        .unwrap_or_else(|| name.clone()),
                    name,
                    extensible: attributes.non_exhaustive,
                    shape,
                    docs: attributes.docs,
                    from: Vec::new(),
                })));
            }
            // What rasn-compiler writes beside a type: its `new`, which a struct literal
            // says, and the conversions into a CHOICE from the types that one
            // alternative alone has.
            Item::Impl(item) => {
                let of = tokens(&item.self_ty).replace(' ', "");
                let definition = entries.iter_mut().rev().find_map(|entry| match entry {
                    Entry::Definition(definition) if definition.name == of => Some(definition),
                    _ => None,
                });
                let definition = definition.with_context(|| format!("an impl of {of}"))?;
                match &item.trait_ {
                    None => {}
                    Some((_, path, _)) => {
                        let written = tokens(path);
                        ensure!(
                            written.starts_with("From <"),
                            "an impl of {written} for {of}"
                        );
                        let body = tokens(item);
                        let alternative = converted
                            .captures(&body)
                            .map(|captures| captures[1].to_string())
                            .with_context(|| format!("the From of {of}"))?;
                        definition.from.push(alternative);
                    }
                }
            }
            other => bail!("an item that the backend does not read: {}", tokens(other)),
        }
    }
    Ok(entries)
}

/// What each module of a protocol has, by the end of its name.
const MODULES: [(&str, &str); 6] = [
    (
        "_common_data_types",
        "The criticality, the presence and the types of the identifiers.",
    ),
    (
        "_constants",
        "The numbers of the procedures and of the IEs, and the sizes of the lists.",
    ),
    ("_containers", "The lists of IEs and of extensions."),
    ("_ies", "The types of the IEs."),
    ("_pdu_contents", "The messages."),
    ("_pdu_descriptions", "The PDU."),
];

/// The type of the member of a SEQUENCE that holds its extensions. The ASN.1 of 3GPP has
/// more than one name for the member.
const EXTENSIONS_OF_A_SEQUENCE: &str = "ProtocolExtensionContainer";
/// The type of the alternative of a CHOICE that holds an extension, as an IE.
const EXTENSION_OF_A_CHOICE: &str = "ProtocolIEField";

fn tokens(node: &impl quote::ToTokens) -> String {
    node.to_token_stream().to_string()
}

fn member(field: &syn::Field) -> Result<Member> {
    let attributes = attributes(&field.attrs)?;
    let name = field.ident.as_ref().context("a member without a name")?;
    let name = name.to_string();
    let written = tokens(&field.ty).replace(' ', "");
    let (optional, ty) = match written
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
    {
        Some(inner) => (true, syn::parse_str::<Type>(inner)?),
        None => (false, field.ty.clone()),
    };
    ensure!(!attributes.addition, "{name} is an extension addition");
    // An identifier that is the name that rasn-compiler gives the field is not written.
    let asn = attributes
        .identifier
        .clone()
        .unwrap_or_else(|| name.clone());
    let kind = kind(&ty, &attributes).with_context(|| format!("in {name}"))?;
    let owned = kind.is_named(EXTENSIONS_OF_A_SEQUENCE);
    ensure!(
        !owned || asn.starts_with("iE-Extension"),
        "{asn}: a tree knows an extension container by the name iE-Extension"
    );
    Ok(Member {
        owned,
        kind,
        // The field has the words of the identifier, and not the name of rasn-compiler.
        name: crate::names::field_name(&asn),
        asn,
        optional,
        addition: false,
        number: 0,
        docs: attributes.docs,
    })
}

fn attributes(attributes: &[Attribute]) -> Result<Attributes> {
    let mut read = Attributes::default();
    for attribute in attributes {
        if attribute.path().is_ident("doc") {
            if let syn::Meta::NameValue(doc) = &attribute.meta
                && sentence(&doc.value)
            {
                read.docs.push(tokens(&doc.value));
            }
        } else if attribute.path().is_ident("non_exhaustive") {
            read.non_exhaustive = true;
        } else if attribute.path().is_ident("rasn") {
            attribute.parse_nested_meta(|meta| {
                let name = meta.path.get_ident().map(ToString::to_string);
                match name.as_deref() {
                    Some("identifier") => {
                        let value: syn::LitStr = meta.value()?.parse()?;
                        read.identifier = Some(value.value());
                    }
                    Some(of @ ("size" | "value")) => {
                        let content;
                        syn::parenthesized!(content in meta.input);
                        let written: syn::LitStr = content.parse()?;
                        let mut range = range(&written.value())
                            .map_err(|error| meta.error(format!("{error}")))?;
                        if content.parse::<Option<syn::Token![,]>>()?.is_some() {
                            let marker: syn::Ident = content.parse()?;
                            if marker != "extensible" {
                                return Err(meta.error("a constraint with another marker"));
                            }
                            range.extensible = true;
                        }
                        match of {
                            "size" => read.size = Some(range),
                            _ => read.value = Some(range),
                        }
                    }
                    Some("extension_addition") => read.addition = true,
                    Some("choice") => read.choice = true,
                    Some("enumerated") => read.enumerated = true,
                    Some("delegate") => read.delegate = true,
                    Some("automatic_tags") => {}
                    _ => return Err(meta.error("an attribute that the backend does not read")),
                }
                Ok(())
            })?;
        } else if !attribute.path().is_ident("derive") && !attribute.path().is_ident("allow") {
            bail!(
                "an attribute that the backend does not read: {}",
                tokens(attribute)
            );
        }
    }
    Ok(read)
}

/// The range that rasn-compiler writes: `3`, `1..=150`, `0..`.
fn range(written: &str) -> Result<Range> {
    let bound = |bound: &str| -> Result<Option<i128>> {
        match bound {
            "" => Ok(None),
            bound => Ok(Some(
                bound
                    .parse()
                    .with_context(|| format!("the bound {bound}"))?,
            )),
        }
    };
    let (lower, upper) = match written.split_once("..") {
        Some((lower, upper)) => (bound(lower)?, bound(upper.trim_start_matches('='))?),
        None => (bound(written)?, bound(written)?),
    };
    Ok(Range {
        lower,
        upper,
        extensible: false,
    })
}

/// What a type of the description is, with the constraints of where it is written.
fn kind(ty: &Type, attributes: &Attributes) -> Result<Kind> {
    let written = tokens(ty).replace(' ', "");
    let fixed = |prefix: &str| -> Option<usize> {
        let size = written.strip_prefix(prefix)?.strip_suffix("usize>")?;
        size.parse().ok()
    };
    let size = attributes.size.unwrap_or_default();
    let sized = |range: Range| -> Result<Range> {
        ensure!(
            range.lower.is_none_or(|lower| lower >= 0),
            "a negative size"
        );
        Ok(range)
    };
    let no_size = || -> Result<()> {
        ensure!(attributes.size.is_none(), "a size constraint on {written}");
        Ok(())
    };
    let no_value = || -> Result<()> {
        ensure!(
            attributes.value.is_none(),
            "a value constraint on {written}"
        );
        Ok(())
    };
    if let Some(inner) = written
        .strip_prefix("SequenceOf<")
        .and_then(|inner| inner.strip_suffix('>'))
    {
        no_value()?;
        ensure!(
            !size.extensible,
            "a list whose size has an extension marker"
        );
        let of = kind(&syn::parse_str::<Type>(inner)?, &Attributes::default())?;
        return Ok(Kind::List {
            of: Box::new(of),
            range: sized(size)?,
        });
    }
    if let Some(octets) = fixed("FixedOctetString<") {
        no_value()?;
        ensure!(
            attributes.size.is_none_or(|size| size == one(octets)),
            "an OCTET STRING of {octets} octets with another size"
        );
        return Ok(Kind::OctetArray(octets));
    }
    if let Some(bits) = fixed("FixedBitString<") {
        no_value()?;
        let size = attributes.size.unwrap_or(one(bits));
        ensure!(
            (size.lower, size.upper) == (Some(bits as i128), Some(bits as i128)),
            "a BIT STRING of {bits} bits with another size"
        );
        return Ok(bit_string(size));
    }
    Ok(match written.as_str() {
        "bool" => Kind::Boolean,
        "()" => Kind::Null,
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" | "Integer" => {
            no_size()?;
            integer(attributes.value.unwrap_or_default())?
        }
        "OctetString" => {
            // rasn-compiler writes `value("0..")` for an OCTET STRING that is constrained
            // to contain a type, which constrains nothing in PER.
            let contains = Range {
                lower: Some(0),
                upper: None,
                extensible: false,
            };
            ensure!(
                attributes.value.is_none_or(|value| value == contains),
                "a value constraint on {written}"
            );
            match (size.lower, size.upper) {
                (Some(lower), Some(upper))
                    if lower == upper && upper < 65536 && !size.extensible =>
                {
                    Kind::OctetArray(upper as usize)
                }
                _ => Kind::Octets(sized(size)?),
            }
        }
        "BitString" => {
            no_value()?;
            bit_string(sized(size)?)
        }
        "PrintableString" | "VisibleString" | "Utf8String" => {
            no_value()?;
            let of = match written.as_str() {
                "PrintableString" => "printable_string",
                "VisibleString" => "visible_string",
                _ => "utf8_string",
            };
            Kind::Text {
                of,
                range: sized(size)?,
            }
        }
        "ObjectIdentifier" => Kind::ObjectIdentifier,
        "Any" => Kind::Open,
        name => {
            ensure!(
                name.chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || letter == '_'),
                "a type that the backend does not read: {name}"
            );
            no_size()?;
            no_value()?;
            Kind::Named(name.to_string())
        }
    })
}

fn one(size: usize) -> Range {
    Range {
        lower: Some(size as i128),
        upper: Some(size as i128),
        extensible: false,
    }
}

/// A BIT STRING of a size constraint: a number with a length when it has 64 bits at
/// most and no extension marker.
fn bit_string(size: Range) -> Kind {
    match size.upper {
        Some(upper) if upper <= 64 && !size.extensible => Kind::Bits(size),
        _ => Kind::BitString(size),
    }
}

/// An INTEGER of a value constraint: the smallest native type that holds its range,
/// and 64 bits where an extension marker lets a later version go past it.
fn integer(range: Range) -> Result<Kind> {
    let signed = range.lower.is_none_or(|lower| lower < 0);
    let native = match (range.lower, range.upper, range.extensible) {
        (Some(lower), Some(upper), false) => {
            ensure!(lower <= upper, "a constraint whose bounds are not in order");
            let fits = |least: i128, most: i128| least <= lower && upper <= most;
            match signed {
                false if fits(0, u8::MAX.into()) => "u8",
                false if fits(0, u16::MAX.into()) => "u16",
                false if fits(0, u32::MAX.into()) => "u32",
                false if fits(0, u64::MAX.into()) => "u64",
                true if fits(i8::MIN.into(), i8::MAX.into()) => "i8",
                true if fits(i16::MIN.into(), i16::MAX.into()) => "i16",
                true if fits(i32::MIN.into(), i32::MAX.into()) => "i32",
                true if fits(i64::MIN.into(), i64::MAX.into()) => "i64",
                _ => bail!("an INTEGER of more than 64 bits: {lower}..{upper}"),
            }
        }
        (Some(lower), Some(upper), true) => {
            let most: i128 = if signed {
                i64::MAX.into()
            } else {
                u64::MAX.into()
            };
            ensure!(
                lower >= i128::from(i64::MIN) && upper <= most,
                "an INTEGER of more than 64 bits: {lower}..{upper}"
            );
            if signed { "i64" } else { "u64" }
        }
        (_, None, _) => {
            ensure!(
                !range.extensible,
                "an extension marker without an upper bound"
            );
            if signed { "i64" } else { "u64" }
        }
        (None, Some(_), _) => bail!("an INTEGER with an upper bound and no lower one"),
    };
    Ok(Kind::Integer { native, range })
}

// ── Writing the bindings ────────────────────────────────────────────────────

struct Bindings {
    // The types that borrow: octets, long bit strings, character strings and open types,
    // and the types that contain one. A member that owns its octets does not count.
    borrowing: BTreeSet<String>,
    /// The types whose values are copied: numbers, arrays and short bit strings with a
    /// name, and the values of an ENUMERATED.
    copied: BTreeSet<String>,
    /// The SEQUENCE types whose members are all plain fields: their codec is read and
    /// written where it is used.
    plain: BTreeSet<String>,
    /// The types that are a key, and those that hold one.
    keys: BTreeSet<String>,
    /// The types that are a key themselves.
    key_types: BTreeSet<String>,
    /// The types whose open type may hold a key, each with the expression that says
    /// whether it does.
    key_holders: BTreeMap<String, String>,
    /// The types that are a PLMN identity, each with the types that it is a name for,
    /// down to the one that is three octets: none when it is three octets itself.
    plmns: BTreeMap<String, Vec<String>>,
    /// The SEQUENCE types that hold an open type, each with the member that it is: the
    /// field of a container of IEs.
    open_fields: BTreeMap<String, String>,
    /// The names for a list of these types.
    containers: BTreeSet<String>,
    /// The extension set of each type, by the name that ASN.1 gives the type.
    extensions: BTreeMap<String, Vec<Assigned>>,
}

impl Bindings {
    fn new(modules: &[Module], keys: Keys<'_>, plmns: &[&str]) -> Result<Self> {
        let definitions = || {
            modules
                .iter()
                .flat_map(|module| &module.entries)
                .filter_map(|entry| match entry {
                    Entry::Definition(definition) => Some(definition.as_ref()),
                    _ => None,
                })
        };
        let mut names = BTreeSet::new();
        for definition in definitions() {
            ensure!(
                names.insert(definition.name.as_str()),
                "{} is defined twice",
                definition.name
            );
        }
        for name in keys
            .types
            .iter()
            .chain(keys.holders.iter().map(|(name, _)| name))
        {
            ensure!(names.contains(name), "{name}, of the keys, is no type");
        }
        let key_types: BTreeSet<String> = keys.types.iter().map(|name| name.to_string()).collect();
        let holders = keys.holders.iter();
        let mut bindings = Self {
            borrowing: BTreeSet::new(),
            copied: BTreeSet::new(),
            plain: BTreeSet::new(),
            keys: key_types.clone(),
            key_types,
            key_holders: holders
                .map(|(name, holds)| (name.to_string(), holds.to_string()))
                .collect(),
            plmns: BTreeMap::new(),
            open_fields: BTreeMap::new(),
            containers: BTreeSet::new(),
            extensions: BTreeMap::new(),
        };
        // A PLMN identity is three octets, or a name for a type that is.
        for plmn in plmns {
            let (mut name, mut through) = (plmn.to_string(), Vec::new());
            loop {
                let definition = definitions().find(|definition| definition.name == name);
                match definition.map(|definition| &definition.shape) {
                    Some(Shape::Alias(Kind::OctetArray(3))) => break,
                    Some(Shape::Alias(Kind::Named(inner))) => {
                        through.push(inner.clone());
                        name = inner.clone();
                    }
                    _ => bail!("{plmn}, a PLMN identity, is not three octets"),
                }
            }
            bindings.plmns.insert(plmn.to_string(), through);
        }
        // The types that hold a type which holds a key hold one too: until none is added.
        loop {
            let before = bindings.keys.len();
            for definition in definitions() {
                let holds = match &definition.shape {
                    Shape::Sequence(members) | Shape::Choice(members) => members
                        .iter()
                        .any(|member| bindings.holds_key(&member.kind)),
                    Shape::Enumerated(_) => false,
                    Shape::Alias(kind) => bindings.holds_key(kind),
                };
                if holds {
                    bindings.keys.insert(definition.name.clone());
                }
            }
            if bindings.keys.len() == before {
                break;
            }
        }
        // The types that hold a type that borrows borrow too: until none is added.
        loop {
            let before = bindings.borrowing.len();
            for definition in definitions() {
                let borrows = match &definition.shape {
                    Shape::Sequence(members) | Shape::Choice(members) => members
                        .iter()
                        .any(|member| !member.owned && bindings.borrows(&member.kind)),
                    Shape::Enumerated(_) => false,
                    Shape::Alias(kind) => bindings.borrows(kind),
                };
                if borrows {
                    bindings.borrowing.insert(definition.name.clone());
                }
            }
            if bindings.borrowing.len() == before {
                break;
            }
        }
        // A name for a type that is copied is copied too, as the PLMN identity that
        // is a TBCD string: until none is added. A SEQUENCE and a CHOICE are not, as a
        // later release may give either a member that is not.
        loop {
            let before = bindings.copied.len();
            for definition in definitions() {
                let copied = match &definition.shape {
                    Shape::Enumerated(_) => true,
                    Shape::Alias(Kind::Named(name)) => bindings.copied.contains(name),
                    Shape::Alias(kind) => matches!(
                        kind,
                        Kind::Boolean | Kind::Integer { .. } | Kind::OctetArray(_) | Kind::Bits(_)
                    ),
                    _ => false,
                };
                if copied {
                    bindings.copied.insert(definition.name.clone());
                }
            }
            if bindings.copied.len() == before {
                break;
            }
        }
        for definition in definitions() {
            if let Shape::Sequence(members) = &definition.shape
                && members.iter().all(|member| bindings.is_field(&member.kind))
            {
                bindings.plain.insert(definition.name.clone());
                let mut open = members.iter().filter(|m| matches!(m.kind, Kind::Open));
                if let Some(member) = open.next() {
                    let (name, member) = (definition.name.clone(), member.name.clone());
                    bindings.open_fields.insert(name, member);
                }
            }
        }
        for definition in definitions() {
            if let Shape::Alias(Kind::List { of, .. }) = &definition.shape
                && let Kind::Named(field) = of.as_ref()
                && bindings.open_fields.contains_key(field)
            {
                bindings.containers.insert(definition.name.clone());
            }
        }
        Ok(bindings)
    }

    /// The octets that the encoding of `value`, of a kind, takes, but for a few of its
    /// lengths: for a string that may be longer than what `room` gives by default, and for
    /// a container of IEs.
    fn room(&self, kind: &Kind, value: &str) -> Option<String> {
        match kind {
            Kind::Octets(range) if range.upper.is_none_or(|upper| upper > 56) => {
                Some(format!("{value}.len() + 8"))
            }
            Kind::Open => Some(format!("{value}.len() + 8")),
            Kind::List { of, .. } => match of.as_ref() {
                Kind::Named(field) => self.open_fields.get(field).map(|member| {
                    format!("{value}.iter().map(|item| item.{member}.len() + 8).sum::<usize>() + 8")
                }),
                _ => None,
            },
            Kind::Named(name) if self.containers.contains(name) => Some(format!("{value}.room()")),
            _ => None,
        }
    }

    /// The function `room` of a type, when its values have another one than the default.
    fn room_of(&self, out: &mut String, kind: &Kind, value: &str) -> Result<()> {
        if let Some(room) = self.room(kind, value) {
            writeln!(out, "#[inline]\nfn room(&self) -> usize {{ {room} }}")?;
        }
        Ok(())
    }

    /// Whether a value of a kind is one field: a number, a string, an open type, or a
    /// name for one of these.
    fn is_field(&self, kind: &Kind) -> bool {
        match kind {
            Kind::List { .. } => false,
            Kind::Named(name) => self.copied.contains(name),
            _ => true,
        }
    }

    /// Whether a value of a kind is one field, or a SEQUENCE of them.
    fn is_plain(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Named(name) if self.plain.contains(name) => true,
            kind => self.is_field(kind),
        }
    }

    /// Whether a value of a kind holds a key, as a value of the bindings: the octets of
    /// an open type are not looked into.
    fn holds_key(&self, kind: &Kind) -> bool {
        match kind {
            Kind::List { of, .. } => self.holds_key(of),
            Kind::Named(name) => self.keys.contains(name),
            _ => false,
        }
    }

    fn borrows(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Octets(_) | Kind::BitString(_) | Kind::Text { .. } | Kind::Open => true,
            Kind::List { of, .. } => self.borrows(of),
            Kind::Named(name) => self.borrowing.contains(name),
            _ => false,
        }
    }

    /// The type of the values of a kind, with the lifetime `life` where it borrows.
    fn ty(&self, kind: &Kind, life: &str) -> String {
        match kind {
            Kind::Boolean => "bool".into(),
            Kind::Null => "()".into(),
            Kind::Integer { native, .. } => (*native).into(),
            Kind::OctetArray(size) => format!("[u8; {size}]"),
            Kind::Octets(_) | Kind::Open => format!("Octets<{life}>"),
            Kind::Bits(_) => "Bits".into(),
            Kind::BitString(_) => format!("BitString<{life}>"),
            Kind::Text { .. } => format!("Cow<{life}, str>"),
            Kind::ObjectIdentifier => "ObjectIdentifier".into(),
            Kind::List { of, .. } => format!("Vec<{}>", self.ty(of, life)),
            Kind::Named(name) => match self.borrowing.contains(name) {
                true => format!("{name}<{life}>"),
                false => name.clone(),
            },
        }
    }

    fn write(&self, modules: &[Module]) -> Result<String> {
        let mut out = String::new();
        writeln!(
            out,
            "// Auto-generated from ASN.1 by the generator of oxirush-aper; do not edit."
        )?;
        writeln!(out, "#![allow(clippy::large_enum_variant)]\n")?;
        for module in modules {
            let of = MODULES.iter().find(|(name, _)| module.name.ends_with(name));
            if let Some((_, what)) = of {
                writeln!(out, "/// {what}")?;
            }
            writeln!(
                out,
                "#[allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused, \
                 clippy::too_many_arguments, clippy::collapsible_if)]"
            )?;
            writeln!(out, "pub mod {} {{", module.name)?;
            writeln!(out, "use super::*;")?;
            writeln!(out, "use alloc::borrow::Cow;")?;
            writeln!(out, "use alloc::vec::Vec;")?;
            writeln!(
                out,
                "use oxirush_aper::{{AsnType, BitString, Bits, Decode, Encode, Error, \
                 ObjectIdentifier, Octets, Reader, UNBOUNDED, Writer, in_field}};"
            )?;
            for entry in &module.entries {
                match entry {
                    Entry::Constant { docs, text } => {
                        write_docs(&mut out, docs)?;
                        writeln!(out, "{text}")?;
                    }
                    Entry::TypeAlias { docs, name, target } => {
                        write_docs(&mut out, docs)?;
                        match self.borrowing.contains(target) {
                            true => writeln!(out, "pub type {name}<'a> = {target}<'a>;")?,
                            false => writeln!(out, "pub type {name} = {target};")?,
                        }
                    }
                    Entry::Definition(definition) => self
                        .definition(&mut out, definition)
                        .with_context(|| format!("in {}", definition.name))?,
                }
            }
            writeln!(out, "}}")?;
        }
        Ok(out)
    }

    /// The table of the types, one row for each, in the order of the names that ASN.1
    /// gives them: what the walker of `oxirush_aper::inspect::schema` reads and writes the
    /// tree of a value with. A type is named by its row.
    fn schema(&self, modules: &[Module]) -> Result<String> {
        let mut definitions = Vec::new();
        let mut aliases = BTreeMap::new();
        for entry in modules.iter().flat_map(|module| &module.entries) {
            match entry {
                Entry::Definition(definition) => definitions.push(definition.as_ref()),
                Entry::TypeAlias { name, target, .. } => {
                    aliases.insert(name.as_str(), target.as_str());
                }
                Entry::Constant { .. } => {}
            }
        }
        // The OCTET STRING of oxirush-aper, which is the type of an IE whose octets the
        // ASN.1 leaves open, has a row too.
        const OCTETS: (&str, &str, &str) = (
            "OCTET STRING",
            "Octets",
            "K::Alias { field: F::Octets(0, UNBOUNDED, false), form: None, secret: false }",
        );
        let mut names: Vec<&str> = definitions.iter().map(|d| d.asn.as_str()).collect();
        names.push(OCTETS.0);
        names.sort_unstable();
        ensure!(
            names.windows(2).all(|pair| pair[0] != pair[1]),
            "two types of one name"
        );
        ensure!(
            names.len() <= usize::from(u16::MAX),
            "more types than a row holds"
        );
        let rows: BTreeMap<&str, usize> = definitions
            .iter()
            .map(|definition| {
                let row = names
                    .binary_search(&definition.asn.as_str())
                    .unwrap_or_default();
                (definition.name.as_str(), row)
            })
            .collect();
        definitions.sort_by(|a, b| a.asn.cmp(&b.asn));
        let row = |name: &str| -> Result<usize> {
            let mut name = name;
            for _ in 0..16 {
                match aliases.get(name) {
                    Some(target) => name = target,
                    None => break,
                }
            }
            rows.get(name)
                .copied()
                .with_context(|| format!("no type {name}"))
        };
        let mut out = String::new();
        writeln!(
            out,
            "/// The types of the protocol, in the order of the names that ASN.1 gives them, \
             which the walker of the trees reads: a type is named by its row."
        )?;
        writeln!(out, "#[rustfmt::skip]")?;
        writeln!(out, "pub(crate) static SCHEMA: &[T] = &[")?;
        let mut written = Vec::new();
        for definition in &definitions {
            let names = |members: &[Member]| -> String {
                let names: Vec<String> = members
                    .iter()
                    .map(|member| format!("{:?}", member.asn))
                    .collect();
                format!("&[{}]", names.join(", "))
            };
            let extensible = definition.extensible;
            let kind = match &definition.shape {
                Shape::Sequence(members) => {
                    let mut listed = Vec::new();
                    for member in members {
                        listed.push(format!(
                            "M {{ field: {:?}, ty: {}, optional: {} }}",
                            member.name,
                            self.field(&member.kind, &row)?,
                            member.optional
                        ));
                    }
                    format!(
                        "K::Sequence {{ names: {}, members: &[{}], extensible: {extensible} }}",
                        names(members),
                        listed.join(", ")
                    )
                }
                Shape::Choice(members) => {
                    let root = members.iter().filter(|member| !member.addition).count();
                    let mut fields = Vec::new();
                    for member in members {
                        fields.push(self.field(&member.kind, &row)?);
                    }
                    format!(
                        "K::Choice {{ names: {}, alternatives: &[{}], root: {root}, \
                         extensible: {extensible} }}",
                        names(members),
                        fields.join(", ")
                    )
                }
                Shape::Enumerated(members) => {
                    // In the order of the indexes in PER (X.691 §14.1).
                    let mut root: Vec<&Member> =
                        members.iter().filter(|member| !member.addition).collect();
                    root.sort_by_key(|member| member.number);
                    let count = root.len();
                    let additions = members.iter().filter(|member| member.addition);
                    let ordered: Vec<&Member> = root.into_iter().chain(additions).collect();
                    let names: Vec<String> = ordered
                        .iter()
                        .map(|member| format!("{:?}", member.asn))
                        .collect();
                    format!(
                        "K::Enumerated {{ names: &[{}], root: {count}, extensible: {extensible} }}",
                        names.join(", ")
                    )
                }
                Shape::Alias(kind) => {
                    let form = readable_form(&definition.asn, kind)?
                        .map_or("None".to_string(), |form| {
                            format!("Some({})", form.trim_start_matches("json::"))
                        });
                    format!(
                        "K::Alias {{ field: {}, form: {form}, secret: {} }}",
                        self.field(kind, &row)?,
                        self.key_types.contains(&definition.name)
                    )
                }
            };
            written.push((definition.asn.as_str(), definition.name.as_str(), kind));
        }
        written.push((OCTETS.0, OCTETS.1, OCTETS.2.to_string()));
        written.sort_by(|a, b| a.0.cmp(b.0));
        for (at, (name, rust, kind)) in written.iter().enumerate() {
            writeln!(
                out,
                "/* {at} */ T {{ name: {name:?}, rust: {rust:?}, kind: {kind} }},"
            )?;
        }
        writeln!(out, "];")?;
        let names: Vec<String> = written
            .iter()
            .map(|(_, rust, _)| rust.to_string())
            .collect();
        let mut distinct = names.clone();
        distinct.sort();
        distinct.dedup();
        ensure!(
            distinct.len() == names.len(),
            "two types of one name in the bindings"
        );
        crate::hashing::write(
            &mut out,
            "Each type of `SCHEMA` by its name in the bindings, as its row.",
            "TYPE_HASH",
            &names,
        )?;
        Ok(out)
    }

    /// The field of the table of a kind: a type of the bindings by its row.
    fn field(&self, kind: &Kind, row: &dyn Fn(&str) -> Result<usize>) -> Result<String> {
        let bounds = |range: &Range| {
            let lower = range.lower.unwrap_or(0);
            let upper = range
                .upper
                .map_or("UNBOUNDED".to_string(), |upper| upper.to_string());
            format!("{lower}, {upper}")
        };
        Ok(match kind {
            Kind::Boolean => "F::Boolean".into(),
            Kind::Null => "F::Null".into(),
            Kind::Integer { range, .. } => {
                let (Some(lower), Some(upper)) = (range.lower, range.upper) else {
                    bail!("an INTEGER without a lower or an upper bound has no bindings");
                };
                let form = if lower < 0 { "Signed" } else { "Unsigned" };
                format!("F::{form}({lower}, {upper}, {})", range.extensible)
            }
            Kind::OctetArray(size) => format!("F::OctetArray({size})"),
            Kind::Octets(range) => format!("F::Octets({}, {})", bounds(range), range.extensible),
            Kind::Bits(range) => format!("F::Bits({})", bounds(range)),
            Kind::BitString(range) => {
                format!("F::BitString({}, {})", bounds(range), range.extensible)
            }
            Kind::Text { of, range } => {
                let alphabet = match *of {
                    "printable_string" => "Printable",
                    "visible_string" => "Visible",
                    "utf8_string" => "Utf8",
                    other => bail!("a character string of {other}, which the table has not"),
                };
                format!(
                    "F::Text(Text::{alphabet}, {}, {})",
                    bounds(range),
                    range.extensible
                )
            }
            Kind::ObjectIdentifier => "F::ObjectIdentifier".into(),
            Kind::Open => "F::Open".into(),
            Kind::Named(name) => format!("F::Named({})", row(name)?),
            Kind::List { of, range } => {
                format!("F::List(&{}, {})", self.field(of, row)?, bounds(range))
            }
        })
    }

    // Writes `Debug` of a key and of a type that may contain one. It shows the length of
    // the octets.
    fn debug(&self, out: &mut String, definition: &Definition, named: &str) -> Result<()> {
        let name = &definition.name;
        writeln!(out, "impl core::fmt::Debug for {named} {{")?;
        writeln!(
            out,
            "fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {{"
        )?;
        match (&definition.shape, self.key_holders.get(name)) {
            (Shape::Alias(kind), None) => {
                let unit = match kind {
                    Kind::Bits(_) | Kind::BitString(_) => "bits",
                    Kind::OctetArray(_) | Kind::Octets(_) => "octets",
                    _ => bail!("{name} is a key, and no string of bits or of octets"),
                };
                writeln!(
                    out,
                    "write!(formatter, \"{name}({{}} {unit})\", self.0.len())"
                )?;
            }
            (Shape::Sequence(members), Some(holds)) => {
                writeln!(out, "let holds_key = {holds};")?;
                writeln!(out, "let mut shown = formatter.debug_struct(\"{name}\");")?;
                for member in members {
                    let (field, value) = (&member.name, format!("self.{}", member.name));
                    match member.kind {
                        Kind::Open if !member.optional => writeln!(
                            out,
                            "match holds_key {{ \
                             true => shown.field(\"{field}\", &format_args!(\"{{}} octets\", {value}.len())), \
                             false => shown.field(\"{field}\", &{value}), }};"
                        )?,
                        Kind::Open => bail!("{name} has an open type that is optional"),
                        _ => writeln!(out, "shown.field(\"{field}\", &{value});")?,
                    }
                }
                writeln!(out, "shown.finish()")?;
            }
            _ => bail!("{name} is neither a key nor a SEQUENCE with an open type"),
        }
        writeln!(out, "}}\n}}")?;
        Ok(())
    }

    // Writes `Display` and `Debug` of a type that is a fixed number of octets, in
    // hexadecimal. A PLMN identity shows its MCC and MNC, and converts from and to
    // `Plmn` of oxirush-utils.
    fn printed(&self, out: &mut String, name: &str) -> Result<()> {
        let fmt = "fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result";
        // The octets of a PLMN identity, through the types that it is a name for.
        let through = self.plmns.get(name);
        let inner = ".0".repeat(through.map_or(0, Vec::len));
        let hex = format!(
            "self.0{inner}.iter().try_for_each(|octet| write!(formatter, \"{{octet:02x}}\"))"
        );
        match through {
            Some(through) => {
                let plmn = "oxirush_utils::identity::Plmn";
                writeln!(
                    out,
                    "/// The MCC and the MNC, as `208-93`. Octets that are no PLMN identity \
                     print in hexadecimal.\n\
                     impl core::fmt::Display for {name} {{ {fmt} {{ \
                     match {plmn}::from_ap_octets(self.0{inner}) {{ \
                     Ok(plmn) => write!(formatter, \"{{plmn}}\"), Err(_) => {hex}, }} }} }}"
                )?;
                let wrapped = through
                    .iter()
                    .rev()
                    .fold("plmn.to_ap_octets()".to_string(), |octets, ty| {
                        format!("{ty}({octets})")
                    });
                writeln!(
                    out,
                    "/// The PLMN identity of a PLMN, in the order of the application protocols.\n\
                     impl From<{plmn}> for {name} {{ fn from(plmn: {plmn}) -> Self {{ Self({wrapped}) }} }}"
                )?;
                writeln!(
                    out,
                    "/// The PLMN of a PLMN identity: an error for octets that are none.\n\
                     impl TryFrom<{name}> for {plmn} {{ \
                     type Error = oxirush_utils::identity::Error; \
                     fn try_from(identity: {name}) -> Result<Self, Self::Error> {{ \
                     Self::from_ap_octets(identity.0{inner}) }} }}"
                )?;
            }
            None => writeln!(
                out,
                "/// The octets, in hexadecimal.\n\
                 impl core::fmt::Display for {name} {{ {fmt} {{ {hex} }} }}"
            )?,
        }
        writeln!(
            out,
            "impl core::fmt::Debug for {name} {{ {fmt} {{ write!(formatter, \"{name}({{self}})\") }} }}"
        )?;
        Ok(())
    }

    fn definition(&self, out: &mut String, definition: &Definition) -> Result<()> {
        let name = &definition.name;
        // The criticality and the presence of the application protocols are those of
        // oxirush-aper, which its checks and its object sets have: the bindings have no
        // types of their own for them.
        let shared = [
            ("Criticality", ["reject", "ignore", "notify"]),
            ("Presence", ["optional", "conditional", "mandatory"]),
        ];
        if let Some((_, expected)) = shared.iter().find(|(shared, _)| shared == name) {
            let values: Vec<&str> = match &definition.shape {
                Shape::Enumerated(members) => members.iter().map(|m| m.asn.as_str()).collect(),
                _ => Vec::new(),
            };
            ensure!(
                values == expected && !definition.extensible,
                "{name} is not ENUMERATED {{ {} }}",
                expected.join(", ")
            );
            writeln!(out, "pub use oxirush_aper::{name};")?;
            return Ok(());
        }
        let borrows = self.borrowing.contains(name);
        // `Name<'a>` where the type is declared, `Name<'_>` where it is named.
        let (declared, named, life) = match borrows {
            true => (format!("{name}<'a>"), format!("{name}<'_>"), "<'a>"),
            false => (name.clone(), name.clone(), ""),
        };
        // `Debug` shows no octet of a key: that of a key and that of a type whose open
        // type may hold one are written here. So is that of a PLMN identity and of a
        // fixed number of octets, which print as they are read. The others are derived.
        let of_a_key = self.key_types.contains(name) || self.key_holders.contains_key(name);
        let octets = matches!(definition.shape, Shape::Alias(Kind::OctetArray(_)));
        let by_hand = of_a_key || octets || self.plmns.contains_key(name);
        match of_a_key {
            true => self.debug(out, definition, &named)?,
            false if by_hand => self.printed(out, name)?,
            false => {}
        }
        writeln!(out, "/// {}", summary(definition))?;
        write_docs(out, &definition.docs)?;
        let copy = if self.copied.contains(name) {
            ", Copy"
        } else {
            ""
        };
        let debug = if by_hand { "" } else { "Debug, " };
        writeln!(out, "#[derive({debug}Clone, PartialEq, Eq, Hash{copy})]")?;
        // An extensible CHOICE or ENUMERATED takes alternatives and values in a later
        // version, which a `match` of a caller leaves room for. A SEQUENCE that takes a
        // member in a later version breaks the literal of a caller whatever the
        // attribute says: on a struct it would forbid the literal, the one way to build
        // it.
        if definition.extensible && !matches!(definition.shape, Shape::Sequence(_)) {
            writeln!(out, "#[non_exhaustive]")?;
        }
        match &definition.shape {
            Shape::Sequence(members) => {
                writeln!(out, "pub struct {declared} {{")?;
                for member in members {
                    write_docs(out, &member.docs)?;
                    writeln!(
                        out,
                        "pub {}: {},",
                        member.name,
                        self.member_ty(member, "'a")
                    )?;
                }
                writeln!(out, "}}")?;
                if borrows {
                    writeln!(out, "impl{life} {declared} {{")?;
                    self.owned_doc(out, name)?;
                    if self.plain.contains(name) {
                        writeln!(out, "#[inline]")?;
                    }
                    writeln!(
                        out,
                        "pub fn into_owned(self) -> {name}<'static> {{ {name} {{"
                    )?;
                    for member in members {
                        let value = format!("self.{}", member.name);
                        let owned = match (member.owned, member.optional) {
                            (true, _) => value,
                            (false, true) => self.owned_optional(&member.kind, &value),
                            (false, false) => self.owned(&member.kind, &value),
                        };
                        writeln!(out, "{}: {owned},", member.name)?;
                    }
                    writeln!(out, "}} }} }}")?;
                }
                self.asn_type(out, &named, &definition.asn)?;
                self.sequence_codec(out, definition, members, &declared, &named)?;
            }
            Shape::Choice(members) => {
                writeln!(out, "pub enum {declared} {{")?;
                for member in members {
                    write_docs(out, &member.docs)?;
                    writeln!(
                        out,
                        "{}({}),",
                        member.name,
                        self.alternative_ty(member, "'a")
                    )?;
                }
                writeln!(out, "}}")?;
                if borrows {
                    writeln!(out, "impl{life} {declared} {{")?;
                    self.owned_doc(out, name)?;
                    if members.iter().all(|member| self.is_plain(&member.kind)) {
                        writeln!(out, "#[inline]")?;
                    }
                    writeln!(
                        out,
                        "pub fn into_owned(self) -> {name}<'static> {{ match self {{"
                    )?;
                    for member in members {
                        let owned = match member.owned {
                            true => "value".to_string(),
                            false => self.owned(&member.kind, "value"),
                        };
                        writeln!(
                            out,
                            "Self::{0}(value) => {name}::{0}({owned}),",
                            member.name
                        )?;
                    }
                    writeln!(out, "}} }} }}")?;
                }
                // A conversion from the type that one alternative alone has.
                for alternative in &definition.from {
                    let member = members
                        .iter()
                        .find(|member| &member.name == alternative)
                        .with_context(|| format!("no alternative {alternative}"))?;
                    let ty = self.alternative_ty(member, "'a");
                    let alone = members
                        .iter()
                        .filter(|other| self.alternative_ty(other, "'a") == ty);
                    if alone.count() != 1 {
                        continue;
                    }
                    writeln!(
                        out,
                        "impl{life} From<{ty}> for {declared} {{ fn from(value: {ty}) -> Self {{ \
                         Self::{alternative}(value) }} }}"
                    )?;
                }
                self.asn_type(out, &named, &definition.asn)?;
                self.choice_codec(out, definition, members, &declared, &named)?;
            }
            Shape::Enumerated(members) => {
                writeln!(out, "pub enum {name} {{")?;
                for member in members {
                    write_docs(out, &member.docs)?;
                    writeln!(out, "{} = {},", member.name, member.number)?;
                }
                writeln!(out, "}}")?;
                self.asn_type(out, &named, &definition.asn)?;
                self.enumerated_codec(out, definition, members)?;
            }
            Shape::Alias(kind) => {
                let ty = self.ty(kind, "'a");
                writeln!(out, "pub struct {declared}(pub {ty});")?;
                // The one value that the type is a name for, as a field of the macro that
                // extracts IEs takes it.
                writeln!(
                    out,
                    "impl{life} From<{declared}> for {ty} {{ #[inline] fn from(value: {declared}) \
                     -> Self {{ value.0 }} }}"
                )?;
                if borrows {
                    writeln!(out, "impl{life} {declared} {{")?;
                    self.owned_doc(out, name)?;
                    let owned = self.owned(kind, "self.0");
                    if !matches!(kind, Kind::List { .. }) {
                        writeln!(out, "#[inline]")?;
                    }
                    writeln!(
                        out,
                        "pub fn into_owned(self) -> {name}<'static> {{ {name}({owned}) }}"
                    )?;
                    writeln!(out, "}}")?;
                }
                let from = |out: &mut String, of: &str, value: &str| {
                    writeln!(
                        out,
                        "impl{life} From<{of}> for {declared} {{ fn from(value: {of}) -> Self {{ \
                         Self({value}) }} }}"
                    )
                };
                from(out, &ty, "value")?;
                match kind {
                    Kind::Octets(_) | Kind::Open => {
                        from(out, "Vec<u8>", "Octets::from(value)")?;
                        from(out, "&'a [u8]", "Octets::from(value)")?;
                    }
                    // A string of whole octets is written by them.
                    Kind::BitString(range) => {
                        if let (Some(lower), Some(upper)) = (range.lower, range.upper)
                            && lower == upper
                            && !range.extensible
                            && upper % 8 == 0
                        {
                            let octets = upper / 8;
                            from(out, &format!("[u8; {octets}]"), "BitString::from(value)")?;
                        }
                        if crate::inspection::well_known(&definition.asn) == Some("Address") {
                            writeln!(out, "oxirush_aper::__ip_address_conversions!({name});")?;
                        }
                    }
                    Kind::Text { .. } => {
                        from(out, "&'a str", "Cow::Borrowed(value)")?;
                        from(out, "alloc::string::String", "Cow::Owned(value)")?;
                    }
                    // A short string of one size is written by the number that its bits
                    // are: the type has the size.
                    Kind::Bits(range) => {
                        if let (Some(lower), Some(upper)) = (range.lower, range.upper)
                            && lower == upper
                        {
                            writeln!(
                                out,
                                "impl {name} {{\n/// The string of the {upper} bits of `value`, \
                                 the most significant first.\n///\n/// # Errors\n///\n/// An \
                                 error of the kind `Argument` for a value that {upper} bits do \
                                 not hold.\npub fn new(value: u64) -> Result<Self, Error> {{ \
                                 Bits::new(value, {upper}).map(Self) }}\n}}"
                            )?;
                        }
                    }
                    _ => {}
                }
                self.asn_type(out, &named, &definition.asn)?;
                // A name for one field is that field where the name is read and
                // written: a list is a loop, which stays a function.
                let inline = match kind {
                    Kind::List { .. } => "",
                    _ => "#[inline]\n",
                };
                writeln!(out, "impl<'a> Decode<'a> for {declared} {{")?;
                writeln!(
                    out,
                    "{inline}fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {{"
                )?;
                let value = match holds_ies(name, kind) {
                    true => "oxirush_aper::protocol::__read_items::<Self, _>(reader)?".to_string(),
                    false => self.decode(kind, &|result| format!("{result}?"))?,
                };
                writeln!(out, "Ok(Self({value}))")?;
                writeln!(out, "}} }}")?;
                writeln!(out, "impl Encode for {named} {{")?;
                writeln!(
                    out,
                    "{inline}fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {{"
                )?;
                self.encode(out, kind, "self.0", false, "?")?;
                writeln!(out, "Ok(())")?;
                writeln!(out, "}}")?;
                self.room_of(out, kind, "self.0")?;
                writeln!(out, "}}")?;
            }
        }
        Ok(())
    }

    /// The documentation of `into_owned` of the type `name`. A value that is kept is
    /// what a caller looks for by other words, which find it in the documentation.
    fn owned_doc(&self, out: &mut String, name: &str) -> Result<()> {
        writeln!(
            out,
            "/// Copies the octets that the value borrows, so that you can keep it: a \
             `{name}<'static>`."
        )?;
        writeln!(out, "#[doc(alias(\"to_owned\", \"owned\", \"keep\"))]")?;
        Ok(())
    }

    fn asn_type(&self, out: &mut String, named: &str, asn: &str) -> Result<()> {
        writeln!(
            out,
            "impl AsnType for {named} {{ const NAME: &'static str = {asn:?}; }}"
        )?;
        Ok(())
    }

    fn member_ty(&self, member: &Member, life: &str) -> String {
        let ty = self.alternative_ty(member, life);
        match member.optional {
            true => format!("Option<{ty}>"),
            false => ty,
        }
    }

    /// The type of a member, or of an alternative, with the lifetime `life` where it
    /// borrows: `'static` for one that owns its octets.
    fn alternative_ty(&self, member: &Member, life: &str) -> String {
        match member.owned {
            true => self.ty(&member.kind, "'static"),
            false => self.ty(&member.kind, life),
        }
    }

    /// The expression that makes `value`, of a kind, one that borrows nothing.
    fn owned(&self, kind: &Kind, value: &str) -> String {
        if !self.borrows(kind) {
            return value.to_string();
        }
        match kind {
            Kind::Text { .. } => format!("Cow::Owned({value}.into_owned())"),
            Kind::List { of, .. } => {
                let item = self.owned(of, "item");
                format!("{value}.into_iter().map(|item| {item}).collect()")
            }
            _ => format!("{value}.into_owned()"),
        }
    }

    fn owned_optional(&self, kind: &Kind, value: &str) -> String {
        if !self.borrows(kind) {
            return value.to_string();
        }
        format!("{value}.map(|value| {})", self.owned(kind, "value"))
    }

    // ── SEQUENCE ────────────────────────────────────────────────────────────

    fn sequence_codec(
        &self,
        out: &mut String,
        definition: &Definition,
        members: &[Member],
        declared: &str,
        named: &str,
    ) -> Result<()> {
        let optional: Vec<&Member> = members.iter().filter(|member| member.optional).collect();
        // The extension bit, then a bit for each member that may be absent: one
        // number of the reader and of the writer.
        let bits = optional.len() + usize::from(definition.extensible);
        ensure!(bits <= 64, "more than 64 bits before the members");
        // A SEQUENCE of a few fields, none of which is a value with members of its
        // own, is read and written where it is used: the field of a protocol IE
        // container is one, and a message is a list of them. The field is read by the
        // readers of the IEs of the protocol too, and is inlined in each place all the
        // same: else the loop of the container calls it, and decoding a message takes a
        // tenth longer.
        let inline = match (
            definition.name.as_str(),
            self.plain.contains(&definition.name),
        ) {
            ("ProtocolIEField", _) => "#[inline(always)]\n",
            (_, true) => "#[inline]\n",
            (_, false) => "",
        };
        writeln!(out, "impl<'a> Decode<'a> for {declared} {{")?;
        writeln!(
            out,
            "{inline}fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {{"
        )?;
        if bits > 0 {
            writeln!(out, "let present = reader.bits({bits})?;")?;
        }
        let mut position = 0;
        for member in members {
            let name = &member.name;
            let in_field = |result: &str| format!("{result}.map_err(in_field({name:?}))?");
            let value = self.decode(&member.kind, &in_field)?;
            // What owns its octets is copied out of the octets that are read.
            let value = match member.owned {
                true => self.read_extensions(&definition.asn, member, &value)?,
                false => value,
            };
            match member.optional {
                true => {
                    let bit = 1u64 << (optional.len() - 1 - position);
                    position += 1;
                    writeln!(
                        out,
                        "let {name} = if present & {bit} != 0 {{ Some({value}) }} else {{ None }};"
                    )?;
                }
                false => writeln!(out, "let {name} = {value};")?,
            }
        }
        if definition.extensible {
            // The additions of a later version are skipped.
            let bit = 1u64 << optional.len();
            writeln!(
                out,
                "if present & {bit} != 0 {{ reader.skip_additions()?; }}"
            )?;
        }
        let names: Vec<&str> = members.iter().map(|member| member.name.as_str()).collect();
        writeln!(out, "Ok(Self {{ {} }})", names.join(", "))?;
        writeln!(out, "}} }}")?;

        writeln!(out, "impl Encode for {named} {{")?;
        writeln!(
            out,
            "{inline}fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {{"
        )?;
        if bits > 0 {
            let present = optional.iter().enumerate().map(|(position, member)| {
                let bit = format!("u64::from(self.{}.is_some())", member.name);
                match optional.len() - 1 - position {
                    0 => bit,
                    place => format!("{bit} << {place}"),
                }
            });
            let present = match optional.is_empty() {
                true => "0".to_string(),
                false => present.collect::<Vec<_>>().join(" | "),
            };
            writeln!(out, "writer.bits({present}, {bits})?;")?;
        }
        // A value of a member that does not encode is an error that says the member, as
        // the reader says the one where a decoding stopped.
        for member in members {
            let tail = format!(".map_err(in_field({:?}))?", member.name);
            match member.optional {
                true => {
                    writeln!(out, "if let Some(value) = &self.{} {{", member.name)?;
                    self.encode(out, &member.kind, "value", true, &tail)?;
                    writeln!(out, "}}")?;
                }
                false => {
                    let value = format!("self.{}", member.name);
                    self.encode(out, &member.kind, &value, false, &tail)?
                }
            }
        }
        writeln!(out, "Ok(())")?;
        writeln!(out, "}}")?;
        // A message is its container of IEs.
        if let [member] = members
            && !member.optional
        {
            self.room_of(out, &member.kind, &format!("self.{}", member.name))?;
        }
        writeln!(out, "}}")?;
        Ok(())
    }

    /// The expression that reads `member` of the type `asn` as a value that owns its octets.
    /// For a member with the extensions of the type, it first notes them, for a reader that
    /// checks them against the extension set.
    fn read_extensions(&self, asn: &str, member: &Member, value: &str) -> Result<String> {
        let set = self.extensions.get(asn);
        let set = set.with_context(|| format!("{asn}: no extension set for {}", member.asn))?;
        let method = match member.kind.is_named(EXTENSIONS_OF_A_SEQUENCE) {
            true => "extension_container",
            false => "choice_extension",
        };
        let set = set.iter().map(|(id, name, criticality)| {
            let criticality = &(criticality[..1].to_uppercase() + &criticality[1..]);
            format!("({id}, {name:?}, oxirush_aper::Criticality::{criticality})")
        });
        let set = set.collect::<Vec<_>>().join(", ");
        Ok(format!(
            "{{ reader.{method}(Self::NAME, &[{set}]); ({value}).into_owned() }}"
        ))
    }

    // ── CHOICE ──────────────────────────────────────────────────────────────

    fn choice_codec(
        &self,
        out: &mut String,
        definition: &Definition,
        members: &[Member],
        declared: &str,
        named: &str,
    ) -> Result<()> {
        let root = members.iter().filter(|member| !member.addition).count();
        let additions = members.len() - root;
        ensure!(root > 0, "a CHOICE without an alternative in its root");
        ensure!(
            members
                .iter()
                .skip_while(|member| !member.addition)
                .all(|member| member.addition),
            "an alternative of the root after an addition"
        );
        ensure!(
            additions == 0 || definition.extensible,
            "an addition without a marker"
        );
        let extensible = definition.extensible;
        // A CHOICE between plain fields and SEQUENCEs of plain fields is read and
        // written where it is used, as they are: a PDU is one.
        let inline = match members.iter().all(|member| self.is_plain(&member.kind)) {
            true => "#[inline]\n",
            false => "",
        };
        writeln!(out, "impl<'a> Decode<'a> for {declared} {{")?;
        // A CHOICE of one alternative has the index of its extension marker all the
        // same, and is written as the others are.
        if members.len() == 1 {
            writeln!(out, "#[allow(clippy::match_single_binding)]")?;
        }
        writeln!(
            out,
            "{inline}fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {{"
        )?;
        writeln!(
            out,
            "Ok(match reader.index({root}, {additions}, {extensible})? {{"
        )?;
        for (index, member) in members.iter().enumerate() {
            // The last alternative is the one of every other index, which the reader
            // does not give.
            let pattern = match index + 1 == members.len() {
                true => "_".to_string(),
                false => index.to_string(),
            };
            let name = &member.name;
            let value = self.decode(&member.kind, &|result| format!("{result}?"))?;
            let value = match member.owned {
                true => self.read_extensions(&definition.asn, member, &value)?,
                false => value,
            };
            if !member.addition {
                writeln!(out, "{pattern} => Self::{name}({value}),")?;
                continue;
            }
            // An addition is in an open type (X.691 §23.8). One in fragments is read from a
            // copy of its octets, and owns what it borrows from it.
            let owned = match !member.owned && self.borrows(&member.kind) {
                false => format!("Ok(Self::{name}({value}))"),
                true => {
                    let owned = self.owned(&member.kind, "value");
                    format!("{{ let value = {value}; Ok(Self::{name}({owned})) }}")
                }
            };
            writeln!(
                out,
                "{pattern} => reader.addition(|reader| Ok(Self::{name}({value})), |reader| {owned})?,"
            )?;
        }
        writeln!(out, "}})")?;
        writeln!(out, "}} }}")?;

        writeln!(out, "impl Encode for {named} {{")?;
        writeln!(
            out,
            "{inline}fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {{"
        )?;
        writeln!(out, "match self {{")?;
        for (index, member) in members.iter().enumerate() {
            writeln!(out, "Self::{}(value) => {{", member.name)?;
            writeln!(out, "writer.index({index}, {root}, {extensible})?;")?;
            if member.addition {
                writeln!(out, "let start = writer.begin_open_type();")?;
            }
            self.encode(out, &member.kind, "value", true, "?")?;
            if member.addition {
                writeln!(out, "writer.end_open_type(start);")?;
            }
            writeln!(out, "}}")?;
        }
        writeln!(out, "}}")?;
        writeln!(out, "Ok(())")?;
        writeln!(out, "}} }}")?;
        Ok(())
    }

    // ── ENUMERATED ──────────────────────────────────────────────────────────

    fn enumerated_codec(
        &self,
        out: &mut String,
        definition: &Definition,
        members: &[Member],
    ) -> Result<()> {
        let name = &definition.name;
        // The index of a value is its place among the values of the root by their
        // numbers, then among the additions in their order (X.691 §14.1).
        let mut root: Vec<&Member> = members.iter().filter(|member| !member.addition).collect();
        root.sort_by_key(|member| member.number);
        let additions: Vec<&Member> = members.iter().filter(|member| member.addition).collect();
        ensure!(
            !root.is_empty(),
            "an ENUMERATED without a value in its root"
        );
        ensure!(
            additions.is_empty() || definition.extensible,
            "an addition without a marker"
        );
        ensure!(
            additions
                .windows(2)
                .all(|pair| pair[0].number < pair[1].number),
            "additions that are not in the order of their numbers"
        );
        let ordered: Vec<&Member> = root.iter().chain(&additions).copied().collect();
        let (root, additions) = (root.len(), additions.len());
        let extensible = definition.extensible;
        writeln!(out, "impl {name} {{")?;
        writeln!(out, "/// The values in the order of their indexes in PER.")?;
        let values: Vec<String> = ordered
            .iter()
            .map(|member| format!("Self::{}", member.name))
            .collect();
        writeln!(
            out,
            "pub(crate) const VALUES: [Self; {}] = [{}];",
            ordered.len(),
            values.join(", ")
        )?;
        // The number of a value is its index, unless ASN.1 numbers the values
        // otherwise.
        let numbered = ordered
            .iter()
            .enumerate()
            .all(|(index, member)| member.number == index as i128);
        writeln!(out, "/// The index of the value in PER.")?;
        writeln!(out, "#[inline]")?;
        match numbered {
            true => writeln!(out, "fn index(&self) -> u64 {{ *self as u64 }}")?,
            false => {
                writeln!(out, "fn index(&self) -> u64 {{ match self {{")?;
                for (index, member) in ordered.iter().enumerate() {
                    writeln!(out, "Self::{} => {index},", member.name)?;
                }
                writeln!(out, "}} }}")?;
            }
        }
        writeln!(out, "}}")?;
        writeln!(out, "impl<'a> Decode<'a> for {name} {{")?;
        writeln!(out, "#[inline]")?;
        writeln!(
            out,
            "fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {{"
        )?;
        writeln!(
            out,
            "Ok(Self::VALUES[reader.index({root}, {additions}, {extensible})? as usize])"
        )?;
        writeln!(out, "}} }}")?;
        writeln!(out, "impl Encode for {name} {{")?;
        writeln!(out, "#[inline]")?;
        writeln!(
            out,
            "fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {{"
        )?;
        writeln!(out, "writer.index(self.index(), {root}, {extensible})")?;
        writeln!(out, "}} }}")?;
        Ok(())
    }

    // ── The fields ──────────────────────────────────────────────────────────

    /// The expression that reads a value of a kind from `reader`. `unwrap` makes the
    /// value of a `Result`, and returns its error.
    fn decode(&self, kind: &Kind, unwrap: &dyn Fn(&str) -> String) -> Result<String> {
        Ok(match kind {
            Kind::Boolean => unwrap("reader.bit()"),
            Kind::Null => "()".into(),
            Kind::Integer { native, range } => {
                let (Some(lower), Some(upper)) = (range.lower, range.upper) else {
                    bail!("an INTEGER without a lower or an upper bound has no bindings");
                };
                let form = if lower < 0 { "signed" } else { "unsigned" };
                let read = format!("reader.{form}({lower}, {upper}, {})", range.extensible);
                match *native {
                    "u64" | "i64" => unwrap(&read),
                    native => format!("{} as {native}", unwrap(&read)),
                }
            }
            Kind::OctetArray(size) => unwrap(&format!("reader.octet_array::<{size}>()")),
            Kind::Octets(range) => unwrap(&format!(
                "reader.octet_string({}, {})",
                bounds(range),
                range.extensible
            )),
            Kind::Bits(range) => unwrap(&format!("reader.bits_sized({})", bounds(range))),
            Kind::BitString(range) => unwrap(&format!(
                "reader.bit_string({}, {})",
                bounds(range),
                range.extensible
            )),
            Kind::Text { of, range } => unwrap(&format!(
                "reader.{of}({}, {})",
                bounds(range),
                range.extensible
            )),
            Kind::ObjectIdentifier => unwrap("reader.object_identifier()"),
            Kind::Open => unwrap("reader.open_type()"),
            Kind::Named(name) => unwrap(&format!("{name}::decode(reader)")),
            Kind::List { of, range } => {
                let item = self.decode(of, unwrap)?;
                let (lower, upper) = (range.lower.unwrap_or(0), range.upper);
                match upper {
                    // A count below 64K is a constrained whole number (X.691 §20.6).
                    Some(upper) if upper < 65536 => {
                        let count = unwrap(&format!("reader.size({lower}, {upper})"));
                        format!(
                            "{{ let count = {count}; let mut list = reader.list(count); \
                             for _ in 0..count {{ list.push({item}); }} list }}"
                        )
                    }
                    // Otherwise an unconstrained one, in fragments from 16K elements. The
                    // size is checked when the length of a fragment is read, before its
                    // elements are: against both bounds at the last fragment, and against
                    // the upper one at each, so that a list which claims more fragments
                    // than its type has elements is refused without being read.
                    upper => {
                        let length = unwrap("reader.length()");
                        let over =
                            upper.map_or(String::new(), |upper| format!("|| size > {upper}"));
                        let upper =
                            upper.map_or("UNBOUNDED".to_string(), |upper| upper.to_string());
                        let check = unwrap(&format!("Reader::check_size(size, {lower}, {upper})"));
                        // The length after a fragment says whether that fragment was the
                        // largest that the elements allow, which the reader notes.
                        let after = unwrap("reader.length_after(count)");
                        format!(
                            "{{ let mut list = Vec::new(); let (mut count, mut more) = {length}; \
                             loop {{ let size = list.len().saturating_add(count); \
                             if !more {over} {{ {check}; }} \
                             for _ in 0..count {{ list.push({item}); }} if !more {{ break; }} \
                             (count, more) = {after}; }} \
                             list }}"
                        )
                    }
                }
            }
        })
    }

    /// The statements that write `value`, of a kind, to `writer`. `value` is a
    /// reference when `by_reference` says so, and `tail` follows each call that may
    /// fail: `?`, or what returns the error of a member.
    fn encode(
        &self,
        out: &mut String,
        kind: &Kind,
        value: &str,
        by_reference: bool,
        tail: &str,
    ) -> Result<()> {
        // A value that is copied, and a reference to one that is not.
        let copied = match by_reference {
            true => format!("*{value}"),
            false => value.to_string(),
        };
        let referred = match by_reference {
            true => value.to_string(),
            false => format!("&{value}"),
        };
        match kind {
            Kind::Boolean => writeln!(out, "writer.bit({copied});")?,
            Kind::Null => {}
            Kind::Integer { native, range } => {
                let wide = match *native {
                    "u64" | "i64" => copied.clone(),
                    native if native.starts_with('u') => format!("u64::from({copied})"),
                    _ => format!("i64::from({copied})"),
                };
                let (Some(lower), Some(upper)) = (range.lower, range.upper) else {
                    bail!("an INTEGER without a lower or an upper bound has no bindings");
                };
                let form = if lower < 0 { "signed" } else { "unsigned" };
                let extensible = range.extensible;
                writeln!(
                    out,
                    "writer.{form}({wide}, {lower}, {upper}, {extensible}){tail};"
                )?
            }
            Kind::OctetArray(_) => writeln!(out, "writer.octet_array({referred});")?,
            Kind::Octets(range) => writeln!(
                out,
                "writer.octet_string({referred}, {}, {}){tail};",
                bounds(range),
                range.extensible
            )?,
            Kind::Bits(range) => {
                writeln!(out, "writer.bits_sized({copied}, {}){tail};", bounds(range))?
            }
            Kind::BitString(range) => writeln!(
                out,
                "writer.bit_string({referred}, {}, {}){tail};",
                bounds(range),
                range.extensible
            )?,
            Kind::Text { of, range } => writeln!(
                out,
                "writer.{of}({referred}, {}, {}){tail};",
                bounds(range),
                range.extensible
            )?,
            Kind::ObjectIdentifier => writeln!(out, "writer.object_identifier({referred});")?,
            Kind::Open => writeln!(out, "writer.open_type({referred});")?,
            Kind::Named(_) => writeln!(out, "{value}.encode(writer){tail};")?,
            Kind::List { of, range } => {
                let (lower, upper) = (range.lower.unwrap_or(0), range.upper);
                match upper {
                    Some(upper) if upper < 65536 => {
                        writeln!(out, "writer.size({value}.len(), {lower}, {upper}){tail};")?;
                        writeln!(out, "for item in {value}.iter() {{")?;
                        self.encode(out, of, "item", true, tail)?;
                        writeln!(out, "}}")?;
                    }
                    upper => {
                        let upper =
                            upper.map_or("UNBOUNDED".to_string(), |upper| upper.to_string());
                        writeln!(
                            out,
                            "Writer::check_size({value}.len(), {lower}, {upper}){tail};"
                        )?;
                        writeln!(out, "let mut left = &{value}[..];")?;
                        writeln!(
                            out,
                            "loop {{ let (count, more) = writer.length(left.len());"
                        )?;
                        writeln!(out, "for item in &left[..count] {{")?;
                        self.encode(out, of, "item", true, tail)?;
                        writeln!(out, "}}")?;
                        writeln!(out, "left = &left[count..]; if !more {{ break; }} }}")?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// Whether the type `name`, of a kind, is a list of single containers: a list of IEs that
/// is not the container of a message. The registry has the IE of its items.
fn holds_ies(name: &str, kind: &Kind) -> bool {
    let of_ies = matches!(kind, Kind::List { of, .. }
        if matches!(&**of, Kind::Named(of) if of == "ProtocolIEField"));
    of_ies && name != "ProtocolIEContainer"
}

/// What a type is in ASN.1, as the first line of its documentation says it:
/// `NAME ::= TYPE`, with the constraint of a number or a size, and whether a later
/// version adds alternatives, values or members to it.
fn summary(definition: &Definition) -> String {
    let what = match &definition.shape {
        Shape::Sequence(_) => "SEQUENCE".to_string(),
        Shape::Choice(_) => "CHOICE".to_string(),
        Shape::Enumerated(_) => "ENUMERATED".to_string(),
        Shape::Alias(kind) => asn1(kind),
    };
    let marker = match definition.extensible && !matches!(definition.shape, Shape::Alias(_)) {
        true => ", with an extension marker",
        false => "",
    };
    format!("`{} ::= {what}`{marker}.", definition.asn)
}

/// A kind of value in the notation of ASN.1, with its constraint.
fn asn1(kind: &Kind) -> String {
    match kind {
        Kind::Boolean => "BOOLEAN".into(),
        Kind::Null => "NULL".into(),
        Kind::Integer { range, .. } => format!("INTEGER{}", constraint(range, false)),
        Kind::OctetArray(size) => format!("OCTET STRING (SIZE ({size}))"),
        Kind::Octets(range) => format!("OCTET STRING{}", constraint(range, true)),
        Kind::Bits(range) | Kind::BitString(range) => {
            format!("BIT STRING{}", constraint(range, true))
        }
        Kind::Text { of, range } => {
            let of = match *of {
                "printable_string" => "PrintableString",
                "visible_string" => "VisibleString",
                "ia5_string" => "IA5String",
                _ => "UTF8String",
            };
            format!("{of}{}", constraint(range, true))
        }
        Kind::ObjectIdentifier => "OBJECT IDENTIFIER".into(),
        Kind::Open => "an open type".into(),
        Kind::List { of, range } => format!("SEQUENCE{} OF {}", constraint(range, true), asn1(of)),
        Kind::Named(name) => name.clone(),
    }
}

/// A constraint in the notation of ASN.1: ` (0..255, ...)`, or ` (SIZE (1..16))` for a
/// size. Nothing for a range without a bound.
fn constraint(range: &Range, size: bool) -> String {
    let bound = |bound: Option<i128>, none: &str| bound.map_or(none.to_string(), |b| b.to_string());
    let values = match (range.lower, range.upper) {
        (None, None) => return String::new(),
        (Some(lower), Some(upper)) if lower == upper => lower.to_string(),
        (lower, upper) => format!("{}..{}", bound(lower, "MIN"), bound(upper, "MAX")),
    };
    let marker = if range.extensible { ", ..." } else { "" };
    match size {
        true => format!(" (SIZE ({values}{marker}))"),
        false => format!(" ({values}{marker})"),
    }
}

/// The bounds of a size constraint, as the arguments of a reader and of a writer.
fn bounds(range: &Range) -> String {
    let lower = range.lower.unwrap_or(0);
    match range.upper {
        Some(upper) => format!("{lower}, {upper}"),
        None => format!("{lower}, UNBOUNDED"),
    }
}

// Whether a comment of the ASN.1 describes the type.
//
// rasn-compiler also takes the title of a section, or the letter of a list, for the
// documentation of the next type.
fn sentence(doc: &syn::Expr) -> bool {
    let syn::Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(text),
        ..
    }) = doc
    else {
        return true;
    };
    let text = text.value();
    let text = text.trim();
    text.ends_with('.') && text.chars().any(|letter| letter.is_ascii_lowercase())
}

fn write_docs(out: &mut String, docs: &[String]) -> Result<()> {
    for doc in docs {
        writeln!(out, "#[doc = {doc}]")?;
    }
    Ok(())
}

/// The readable form of the values of a type that ASN.1 names `asn`, of a kind, when it
/// is one of the well-known types: an expression of the form in generated code.
fn readable_form(asn: &str, kind: &Kind) -> Result<Option<String>> {
    let Some(form) = crate::inspection::well_known(asn) else {
        return Ok(None);
    };
    Ok(Some(match (form, kind) {
        ("Number", Kind::OctetArray(size)) => format!("json::Form::Number({})", size * 8),
        ("Number", Kind::Bits(range)) => match (range.lower, range.upper) {
            (Some(lower), Some(upper)) if lower == upper => format!("json::Form::Number({upper})"),
            _ => bail!("{asn}: a number of a size that the type does not give"),
        },
        ("Number", _) => bail!("{asn}: a number of a size that the type does not give"),
        (form, _) => format!("json::Form::{form}"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rasn_compiler::prelude::{Compiler, RasnBackend, RasnConfig};

    /// The bindings of the definitions `asn`, in a module of their own, as the generator
    /// of a protocol writes them.
    fn written(asn: &str, keys: Keys<'_>) -> Result<Written> {
        let config = RasnConfig {
            opaque_open_types: true,
            generate_from_impls: true,
            ..RasnConfig::default()
        };
        let module = format!("Toy DEFINITIONS AUTOMATIC TAGS ::= BEGIN\n{asn}\nEND\n");
        let resolved = Compiler::<RasnBackend, _>::new_with_config(config)
            .add_asn_literal(module)
            .compile_to_string()
            .map_err(|error| anyhow::anyhow!("{error}"))?;
        bindings(&resolved.generated, keys, &[], BTreeMap::new())
    }

    fn text(asn: &str) -> String {
        written(asn, Keys::default()).unwrap().text
    }

    /// A value of an INTEGER that has a name is a constant of the native type of its sign.
    #[test]
    fn a_named_number_is_a_constant_of_the_type_of_its_sign() {
        let text = text("zero INTEGER ::= 0\nmaxnoofItems INTEGER ::= 16\nminusOne INTEGER ::= -1");
        assert!(text.contains("pub const ZERO: u64 = 0;"), "{text}");
        assert!(
            text.contains("pub const MAXNOOF_ITEMS: u64 = 16;"),
            "{text}"
        );
        assert!(text.contains("pub const MINUS_ONE: i64 = -1;"), "{text}");
    }

    /// The bindings of a description written by hand, in a module `toy`.
    fn described(items: &str, keys: Keys<'_>) -> Result<Written> {
        let description = format!("pub mod toy {{ use rasn::prelude::*; {items} }}");
        bindings(&description, keys, &[], BTreeMap::new())
    }

    /// An INTEGER has the smallest native type that holds its range, and none past 64
    /// bits.
    #[test]
    fn an_integer_has_the_smallest_native_type_that_holds_its_range() {
        let native = |lower: i128, upper: i128| {
            let range = Range {
                lower: Some(lower),
                upper: Some(upper),
                extensible: false,
            };
            integer(range).map(|kind| match kind {
                Kind::Integer { native, .. } => native,
                _ => unreachable!(),
            })
        };
        let (i8, i16, i32, i64) = (
            i128::from(i8::MIN),
            i128::from(i16::MIN),
            i128::from(i32::MIN),
            i128::from(i64::MIN),
        );
        for (lower, upper, expected) in [
            (0, 255, "u8"),
            (0, 256, "u16"),
            (0, 65536, "u32"),
            (0, i128::from(u64::MAX), "u64"),
            (i8, 127, "i8"),
            (i8 - 1, 0, "i16"),
            (-1, 128, "i16"),
            (i16, 32767, "i16"),
            (i16 - 1, 0, "i32"),
            (-1, 32768, "i32"),
            (i32, i128::from(i32::MAX), "i32"),
            (i32 - 1, 0, "i64"),
            (-1, i128::from(i32::MAX) + 1, "i64"),
            (i64, i128::from(i64::MAX), "i64"),
        ] {
            assert_eq!(native(lower, upper).unwrap(), expected, "{lower}..{upper}");
        }
        for (lower, upper) in [
            (0, i128::from(u64::MAX) + 1),
            (i64 - 1, 0),
            (-1, i128::from(i64::MAX) + 1),
        ] {
            let error = native(lower, upper).unwrap_err();
            assert!(error.to_string().contains("more than 64 bits"), "{error}");
        }
    }

    /// An OCTET STRING of one size is an array, but for a size that PER writes with a
    /// length: 64K and more.
    #[test]
    fn an_octet_string_of_one_size_is_an_array_below_64k() {
        let text = text(
            "Holder ::= SEQUENCE { big OCTET STRING (SIZE (65536)), \
             edge OCTET STRING (SIZE (65535)) }",
        );
        for expected in [
            "pub big: Octets<'a>,",
            "reader.octet_string(65536, 65536, false)",
            "pub edge: [u8; 65535],",
            "reader.octet_array::<65535>()",
        ] {
            assert!(text.contains(expected), "{expected} in {text}");
        }
    }

    /// A key shows its length alone, in octets or in bits; and a type whose open type may
    /// hold one shows the length of its octets when it does, and has no optional one.
    #[test]
    fn a_key_shows_its_length_alone() {
        let keys = Keys {
            types: &["Key", "Mask"],
            holders: &[],
        };
        let asn = "Key ::= OCTET STRING (SIZE (32))\nMask ::= BIT STRING (SIZE (256))";
        let text = written(asn, keys).unwrap().text;
        for expected in [
            r#"write!(formatter, "Key({} octets)", self.0.len())"#,
            r#"write!(formatter, "Mask({} bits)", self.0.len())"#,
        ] {
            assert!(text.contains(expected), "{expected} in {text}");
        }
        let field = |value: &str| {
            format!(
                "#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)] \
                 #[rasn(automatic_tags)] \
                 pub struct Field {{ #[rasn(value(\"0..=65535\"))] pub id: u16, pub value: {value} }}"
            )
        };
        let keys = Keys {
            types: &[],
            holders: &[("Field", "self.id == 7")],
        };
        let text = described(&field("Any"), keys).unwrap().text;
        let expected = "match holds_key { true => shown.field(\"value\", \
                        &format_args!(\"{} octets\", self.value.len()))";
        assert!(text.contains(expected), "{expected} in {text}");
        let error = described(&field("Option<Any>"), keys).err().unwrap();
        let error = format!("{error:#}");
        assert!(
            error.contains("Field has an open type that is optional"),
            "{error}"
        );
    }

    /// A type that has a list of keys, or of what holds one, holds one too.
    #[test]
    fn a_list_of_keys_holds_keys() {
        let keys = Keys {
            types: &["Key"],
            holders: &[],
        };
        let asn = "Key ::= OCTET STRING (SIZE (32))\n\
                   Keys ::= SEQUENCE (SIZE (1..4)) OF Key\n\
                   Holder ::= SEQUENCE { keys SEQUENCE (SIZE (1..4)) OF Key }\n\
                   Other ::= SEQUENCE { count INTEGER (0..7) }";
        let written = written(asn, keys).unwrap();
        let held: Vec<&str> = written.keys.iter().map(String::as_str).collect();
        assert_eq!(held, ["Holder", "Key", "Keys"]);
    }

    /// A CHOICE is read and written where it is used when its alternatives are plain
    /// fields, or SEQUENCEs of them: a list is none, as a member or as a type of its own.
    #[test]
    fn a_choice_of_plain_fields_is_inlined_and_one_of_a_list_is_not() {
        let inlined = |text: &str, name: &str| {
            let at = text.find(&format!("Decode<'a> for {name} {{")).unwrap();
            let to = at + text[at..].find("fn decode").unwrap();
            text[at..to].contains("#[inline]")
        };
        let text = text(
            "Plain ::= SEQUENCE { count INTEGER (0..7) }\n\
             Listed ::= SEQUENCE { counts SEQUENCE (SIZE (1..4)) OF INTEGER (0..7) }\n\
             Inlined ::= CHOICE { plain Plain, ... }\n\
             Apart ::= CHOICE { listed Listed, ... }",
        );
        assert!(inlined(&text, "Inlined"), "{text}");
        assert!(!inlined(&text, "Apart"), "{text}");
        // A list as a member, which rasn-compiler writes as a type of its own
        let derive = "#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]";
        let items = format!(
            "{derive} #[rasn(automatic_tags)] \
             pub struct Listed {{ #[rasn(size(\"1..=4\"))] pub flags: SequenceOf<bool> }} \
             {derive} #[rasn(choice, automatic_tags)] #[non_exhaustive] \
             pub enum Apart {{ listed(Listed) }}"
        );
        let text = described(&items, Keys::default()).unwrap().text;
        assert!(!inlined(&text, "Apart"), "{text}");
    }

    /// `check()` compares each extension container with its set. One without a set stops the
    /// generator, whatever the name of its member.
    #[test]
    fn a_container_without_an_extension_set_stops_it() {
        let derive = "#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]";
        let items = format!(
            "{derive} #[rasn(delegate)] \
             pub struct ProtocolExtensionContainer(pub SequenceOf<bool>); \
             {derive} #[rasn(automatic_tags)] pub struct Item {{ \
             #[rasn(identifier = \"iE-Extension\")] \
             pub i_e_extension: Option<ProtocolExtensionContainer> }}"
        );
        let error = described(&items, Keys::default()).err().unwrap();
        let error = format!("{error:#}");
        assert!(
            error.contains("Item: no extension set for iE-Extension"),
            "{error}"
        );
    }

    /// An attribute that the description has and that the backend does not read stops it.
    #[test]
    fn an_attribute_that_the_backend_does_not_read_stops_it() {
        let item = |attribute: &str| {
            format!(
                "#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)] \
                 #[rasn(delegate, value(\"0..=7\"))] {attribute} pub struct Count(pub u8);"
            )
        };
        let text = described(&item("#[allow(dead_code)]"), Keys::default())
            .unwrap()
            .text;
        assert!(text.contains("pub struct Count(pub u8);"), "{text}");
        let error = described(&item("#[serde(transparent)]"), Keys::default())
            .err()
            .unwrap();
        let error = format!("{error:#}");
        assert!(
            error.contains("an attribute that the backend does not read: # [serde (transparent)]"),
            "{error}"
        );
    }

    /// A well-known number that is a bit string has one size, which is its number of
    /// bits; one whose size varies is refused.
    #[test]
    fn a_well_known_number_has_one_size() {
        let schema = written("CellIdentity ::= BIT STRING (SIZE (28))", Keys::default())
            .unwrap()
            .schema;
        assert!(schema.contains("form: Some(Form::Number(28))"), "{schema}");
        let error = written(
            "CellIdentity ::= BIT STRING (SIZE (20..28))",
            Keys::default(),
        )
        .err()
        .unwrap();
        let error = format!("{error:#}");
        assert!(
            error.contains("a number of a size that the type does not give"),
            "{error}"
        );
    }
}
