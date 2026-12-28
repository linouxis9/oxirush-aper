//! The procedures and the IEs of the protocol, read from its ASN.1 once: the list that
//! the macros of the crate and its trees both expand.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::{Result, anyhow, bail, ensure};
use regex::Regex;

/// The messages of a procedure, as ASN.1 labels each and as a PDU names it.
pub(crate) const DIRECTIONS: [(&str, &str); 3] = [
    ("INITIATING MESSAGE", "InitiatingMessage"),
    ("SUCCESSFUL OUTCOME", "SuccessfulOutcome"),
    ("UNSUCCESSFUL OUTCOME", "UnsuccessfulOutcome"),
];

/// A procedure: its name as the macros take it, the `CRITICALITY` of the elementary
/// procedure that has its code, and the message of each of the [`DIRECTIONS`] that it has.
pub(crate) struct Procedure {
    pub(crate) name: String,
    pub(crate) criticality: Option<String>,
    pub(crate) messages: [Option<Message>; 3],
}

/// A message: the name that ASN.1 gives it, its type, and the IEs of its object set in
/// the order of the set, each as its identifier, its `CRITICALITY` and its `PRESENCE`.
/// A message that has no container of protocol IEs, as a private message, has no
/// object set.
pub(crate) struct Message {
    pub(crate) name: String,
    pub(crate) ty: String,
    pub(crate) ies: Option<ObjectSet>,
}

/// The IEs of a set in their order: the identifier, the `CRITICALITY` and the `PRESENCE`.
pub(crate) type ObjectSet = Vec<(u16, String, String)>;

/// An IE: the name that ASN.1 gives it after `id-`, the types that its object sets give
/// it and the types that its octets contain, the criticalities that the object sets of
/// the single containers give it, and the name that the macros take it by, after its
/// identifier. An IE of an extension container has the type that the type which it extends gives
/// it: `extends` has each of these types with the types of the bindings that it
/// extends so.
#[derive(Default)]
pub(crate) struct Ie {
    pub(crate) name: String,
    pub(crate) types: BTreeSet<String>,
    pub(crate) extends: BTreeMap<String, BTreeSet<String>>,
    pub(crate) contents: BTreeSet<String>,
    pub(crate) items: BTreeSet<String>,
    pub(crate) marker: Option<String>,
}

/// A list of single containers: its type in the bindings, the identifier of the IE of its
/// items, the criticality that its object set gives this IE, its size, and the IEs whose
/// value it is. A list that is inside the value of an IE is the value of none.
struct List {
    ty: String,
    item: u16,
    criticality: String,
    size: (usize, usize),
    ies: Vec<u16>,
}

pub struct Registry {
    /// The name of the protocol, as `NGAP`.
    protocol: String,
    /// Rust names of the module and its types, indexed by exact ASN.1 name.
    module: String,
    types: BTreeMap<String, String>,
    /// The types of the bindings that borrow from the octets that they are decoded
    /// from: the list writes them with their lifetime.
    borrowing: BTreeSet<String>,
    /// The types of the bindings that hold a key: the list marks the IEs of such a type.
    keys: BTreeSet<String>,
    pub(crate) procedures: BTreeMap<u8, Procedure>,
    pub(crate) ies: BTreeMap<u16, Ie>,
    /// The alternatives of the `TriggeringMessage` of the bindings, in the order of the
    /// directions.
    triggering: Vec<String>,
    /// The lists of single containers, in the order of their types.
    lists: Vec<List>,
    /// The transfers of protocol IEs: each SEQUENCE of a container of protocol IEs that
    /// is no message, with its object set, in the order of the names.
    pub(crate) transfers: Vec<Message>,
    /// The IEs that can extend each type, by the name of the type in ASN.1.
    extension_sets: BTreeMap<String, ObjectSet>,
}

/// The one type of what has one.
pub(crate) fn alone(alternatives: &BTreeSet<String>) -> Option<String> {
    match alternatives.len() {
        1 => alternatives.first().cloned(),
        _ => None,
    }
}

pub(crate) fn canonical(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .flat_map(char::to_lowercase)
        .collect()
}

/// The name of an ASN.1 value after `id-`, as a Rust identifier.
fn ident(id_name: &str) -> String {
    id_name.trim_start_matches("id-").replace('-', "_")
}

/// The members that are octets of another type, as `OCTET STRING (CONTAINING X)`, by the
/// name that ASN.1 gives them, each with the name of the type.
pub(crate) fn contained(asn: &str) -> Result<BTreeMap<String, String>> {
    let contained = Regex::new(
        r"(?m)^\s*([A-Za-z][A-Za-z0-9-]*)\s+OCTET\s+STRING\s*\(\s*CONTAINING\s+([A-Za-z][A-Za-z0-9-]*)\s*\)",
    )?;
    let mut members = BTreeMap::new();
    for c in contained.captures_iter(asn) {
        let previous = members.insert(c[1].to_string(), c[2].to_string());
        ensure!(
            previous.is_none_or(|previous| previous == c[2]),
            "two members {} contain two types",
            &c[1]
        );
    }
    Ok(members)
}

/// The types that an OCTET STRING contains, of a member or of an IE, by their names in
/// ASN.1.
pub(crate) fn contained_types(asn: &str) -> Result<BTreeSet<String>> {
    let containing = Regex::new(r"\(\s*CONTAINING\s+([A-Za-z][A-Za-z0-9-]*)\s*\)")?;
    let types = containing.captures_iter(asn);
    Ok(types.map(|c| c[1].to_string()).collect())
}

impl Registry {
    /// Read the registry of `protocol` from its ASN.1 and the bindings `generated` from it.
    pub fn read(
        protocol: &str,
        generated: &str,
        asn: &str,
        types: BTreeMap<String, String>,
        borrowing: BTreeSet<String>,
        keys: BTreeSet<String>,
    ) -> Result<Self> {
        let mut registry = Self {
            protocol: protocol.to_string(),
            module: protocol.to_ascii_lowercase(),
            types,
            borrowing,
            keys,
            procedures: BTreeMap::new(),
            ies: BTreeMap::new(),
            triggering: triggering(generated)?,
            lists: Vec::new(),
            transfers: Vec::new(),
            extension_sets: extension_sets(protocol, asn)?,
        };
        registry.procedures = registry.read_procedures(protocol, asn)?;
        registry.ies = registry.read_ies(protocol, asn)?;
        registry.lists = registry.read_lists(protocol, asn)?;
        registry.transfers = registry.read_transfers(protocol, asn)?;
        Ok(registry)
    }

    /// The transfers of protocol IEs: each type that ASN.1 writes as a SEQUENCE of a
    /// container of protocol IEs and that is no message of a procedure, with the object
    /// set of the container, as a message has one.
    fn read_transfers(&self, protocol: &str, asn: &str) -> Result<Vec<Message>> {
        let container = Regex::new(
            r"(?m)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s*::=\s*SEQUENCE\s*\{\s*protocolIEs\s+ProtocolIE-Container\b",
        )?;
        let messages: BTreeSet<&str> = (self.procedures.values())
            .flat_map(|procedure| procedure.messages.iter().flatten())
            .map(|message| message.name.as_str())
            .collect();
        let names: BTreeSet<&str> = (container.captures_iter(asn))
            .map(|c| c.get(1).expect("a name").as_str())
            .filter(|name| !messages.contains(name))
            .collect();
        let mut transfers = Vec::new();
        for name in names {
            let ty = self.resolve(name)?;
            let ies = message_ies(protocol, asn, name)?;
            ensure!(
                ies.is_some(),
                "{name}: the object set of a transfer was not read"
            );
            transfers.push(Message {
                name: name.to_string(),
                ty,
                ies,
            });
        }
        Ok(transfers)
    }

    /// The lists of single containers, each with the IE of its items, which its object set
    /// has alone, and its size, as the ASN.1 defines them: a
    /// `SEQUENCE (SIZE (lower..upper)) OF ProtocolIE-SingleContainer { {Set} }`, or a type
    /// of a parameterized `ProtocolIE-ContainerList { lower, upper, {Set} }`.
    fn read_lists(&self, protocol: &str, asn: &str) -> Result<Vec<List>> {
        let constant = Regex::new(r"(?m)^\s*([A-Za-z][A-Za-z0-9-]*)\s+INTEGER\s*::=\s*(\d+)")?;
        let constants: BTreeMap<&str, usize> = constant
            .captures_iter(asn)
            .filter_map(|c| Some((c.get(1)?.as_str(), c[2].parse().ok()?)))
            .collect();
        let bound = |value: &str| -> Result<usize> {
            match value.parse() {
                Ok(value) => Ok(value),
                Err(_) => constants
                    .get(value)
                    .copied()
                    .ok_or_else(|| anyhow!("unknown bound {value} of a list")),
            }
        };
        // The lists of a parameterized type, by its name, with their size.
        let parameterized = Regex::new(
            r"(?m)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s*\{[^}]*\}\s*::=\s*ProtocolIE-ContainerList\s*\{\s*([A-Za-z0-9-]+)\s*,\s*([A-Za-z0-9-]+)\s*,",
        )?;
        let mut sizes: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for c in parameterized.captures_iter(asn) {
            let name = c.get(1).expect("a name").as_str();
            sizes.insert(name, (bound(&c[2])?, bound(&c[3])?));
        }
        let direct = Regex::new(
            r"(?m)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s*::=\s*SEQUENCE\s*\(\s*SIZE\s*\(\s*([A-Za-z0-9-]+)\s*\.\.\s*([A-Za-z0-9-]+)\s*\)\s*\)\s*OF\s+ProtocolIE-SingleContainer\s*\{\s*\{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}\s*\}",
        )?;
        let of_parameterized = Regex::new(
            r"(?m)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s*::=\s*([A-Za-z][A-Za-z0-9-]*)\s*\{\s*\{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}\s*\}",
        )?;
        let mut lists: Vec<(String, usize, usize, String)> = Vec::new();
        for c in direct.captures_iter(asn) {
            lists.push((
                c[1].to_string(),
                bound(&c[2])?,
                bound(&c[3])?,
                c[4].to_string(),
            ));
        }
        for c in of_parameterized.captures_iter(asn) {
            if let Some((lower, upper)) = sizes.get(&c[2]) {
                lists.push((c[1].to_string(), *lower, *upper, c[3].to_string()));
            }
        }
        let ids = identifiers(asn)?;
        let object = Regex::new(
            r"\{\s*ID\s+(id-[A-Za-z][A-Za-z0-9-]*)\s+CRITICALITY\s+(reject|ignore|notify)\b",
        )?;
        let mut found = Vec::new();
        for (name, lower, upper, set) in lists {
            let block = Regex::new(&format!(
                r"(?ms)^[\t ]*{}\s+{protocol}-PROTOCOL-IES\s*::=\s*\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}",
                regex::escape(&set)
            ))?;
            let block = block.captures(asn);
            let block = block.ok_or_else(|| anyhow!("{name}: no set {set}"))?;
            let items: Vec<_> = object.captures_iter(&block[1]).collect();
            // The bindings have an item of one IE.
            let [object] = items.as_slice() else {
                bail!("{name}: the items of a list are {} IEs", items.len());
            };
            let item = ids.get(&object[1]).map(|(id, _)| *id);
            let item = item.ok_or_else(|| anyhow!("{name}: an item that is no IE"))?;
            let ty = self.resolve(&name)?;
            // The macros do not reach an IE of an extension container, which has no name.
            let of_the_list =
                |ie: &Ie| ie.marker.is_some() && alone(&ie.types).as_ref() == Some(&ty);
            let ies = self.ies.iter().filter(|(_, ie)| of_the_list(ie));
            found.push(List {
                item,
                criticality: object[2].to_string(),
                size: (lower, upper),
                ies: ies.map(|(id, _)| *id).collect(),
                ty,
            });
        }
        found.sort_by(|list, other| list.ty.cmp(&other.ty));
        Ok(found)
    }

    /// The members of [`contained`], each with the path of the type in the crate.
    pub(crate) fn contained(&self, asn: &str) -> Result<BTreeMap<String, String>> {
        let members = contained(asn)?;
        let members = members.into_iter();
        members
            .map(|(member, ty)| Ok((member, self.resolve(&ty)?)))
            .collect()
    }

    /// The path in the crate of the generated type that ASN.1 names `name`.
    pub(crate) fn resolve(&self, name: &str) -> Result<String> {
        let ty = self
            .types
            .get(name)
            .ok_or_else(|| anyhow!("unknown ASN.1 type {name}"))?;
        Ok(format!("crate::{}::{ty}", self.module))
    }

    fn object_type(&self, name: &str) -> Result<String> {
        // An inline OCTET STRING has no generated type.
        if name.split_whitespace().next() == Some("OCTET") {
            return Ok("oxirush_aper::Octets<'a>".to_string());
        }
        self.resolve(name)
    }

    /// The path of a type as the list writes it: with its lifetime when the type
    /// borrows.
    /// The name of the type of each message, in the bindings.
    pub(crate) fn message_types(&self) -> impl Iterator<Item = &str> {
        let messages = self
            .procedures
            .values()
            .flat_map(|procedure| &procedure.messages);
        let types = messages.flatten().map(|message| message.ty.as_str());
        types.map(|ty| ty.rsplit(':').next().unwrap_or(ty))
    }

    fn written(&self, path: &str) -> String {
        let name = path.rsplit(':').next().unwrap_or(path);
        match self.borrowing.contains(name) {
            true => format!("{path}<'a>"),
            false => path.to_string(),
        }
    }

    /// The list: one line for each procedure, for each IE and for each transfer of
    /// protocol IEs, which the macros `__procedures!`, `__ies!` and `__transfer_sets!` of
    /// oxirush-aper expand in the crate, with the names of the protocol that
    /// `__protocol!` takes.
    pub fn list(&self) -> Result<String> {
        // rustfmt leaves the lines of a macro called with braces as they are.
        let mut out = String::from(
            "// Auto-generated from ASN.1 by the generator of oxirush-aper; do not edit.\n",
        );
        let name = &self.protocol;
        let marker: String = name
            .chars()
            .take(1)
            .chain(self.module.chars().skip(1))
            .collect();
        let module = &self.module;
        // The marker type of the protocol, and the names of its types.
        let [initiating, successful, unsuccessful] = self.triggering.as_slice() else {
            bail!(
                "a TriggeringMessage of {} alternatives",
                self.triggering.len()
            );
        };
        writeln!(
            out,
            "oxirush_aper::__protocol! {{ protocol {marker} {name:?}, bindings {module}, pdu {name}PDU, \
             triggering {initiating} {successful} {unsuccessful} }}"
        )?;
        // The procedure code, the name and the criticality, then for each message its
        // direction, the name of its type, the name that ASN.1 gives it and the IEs of its
        // object set, in brackets: a message without an object set has none.
        writeln!(
            out,
            "oxirush_aper::__procedures! {{\n    protocol {marker} {name:?}, bindings {module}, pdu \
             {name}PDU, kind {marker}PduKind;"
        )?;
        for (code, procedure) in &self.procedures {
            // The class of an elementary procedure has `ignore` by default.
            let criticality = procedure.criticality.as_deref().unwrap_or("ignore");
            write!(out, "    {code} {} {criticality} {{", procedure.name)?;
            for ((_, direction), message) in DIRECTIONS.iter().zip(&procedure.messages) {
                if let Some(Message { name, ty, ies }) = message {
                    // A message borrows, and is a type of the module of the bindings: the
                    // macros write its path and its lifetime.
                    let ty = self.written(ty);
                    let bare = ty.strip_prefix(&format!("crate::{module}::"));
                    let bare = bare.and_then(|ty| ty.strip_suffix("<'a>"));
                    let Some(ty) = bare else {
                        bail!(
                            "{name} is a message of the type {ty}, which the macros do not write"
                        );
                    };
                    write!(out, " {direction} {ty} {name:?}")?;
                    if let Some(ies) = ies {
                        write!(out, " [{}]", listed(ies))?;
                    }
                    write!(out, ";")?;
                }
            }
            writeln!(out, " }}")?;
        }
        writeln!(out, "}}")?;
        // The identifier, the criticality of the IE in a single container when its object
        // sets give it one, the name, `@key` for an IE whose type holds a key, the type,
        // the type that the octets of the IE contain, then the names that the macros
        // take the IE by. An IE of an extension
        // container that has several types has them in brackets, each with the types
        // that it extends so.
        writeln!(
            out,
            "oxirush_aper::__ies! {{\n    protocol {marker} {name:?}, bindings {module};"
        )?;
        for (id, ie) in &self.ies {
            write!(out, "    {id}")?;
            if let Some(criticality) = alone(&ie.items) {
                write!(out, " {criticality}")?;
            }
            write!(out, " {:?}", ie.name)?;
            let holds_key = |path: &String| {
                let name = path.rsplit(':').next().unwrap_or(path);
                self.keys.contains(name)
            };
            if ie.types.iter().chain(&ie.contents).any(holds_key) {
                write!(out, " @key")?;
            }
            match (alone(&ie.types), alone(&ie.contents)) {
                (Some(ty), Some(contained)) => {
                    write!(out, " {}, {}", self.written(&ty), self.written(&contained))?
                }
                (Some(ty), None) => write!(out, " {}", self.written(&ty))?,
                (None, None) => {
                    ensure!(
                        ie.marker.is_none(),
                        "{}: the macros take an IE that has several types",
                        ie.name
                    );
                    // Each type has the types that the IE extends with it, and no type
                    // is extended with two.
                    let extended = ie.extends.values().flatten();
                    let extended: Vec<_> = extended.collect();
                    let distinct: BTreeSet<_> = extended.iter().collect();
                    ensure!(
                        ie.extends.keys().eq(ie.types.iter()) && distinct.len() == extended.len(),
                        "{}: an IE has several types, and not one for each type that it extends",
                        ie.name
                    );
                    let types = ie.extends.iter().map(|(ty, extended)| {
                        let extended: Vec<_> = extended.iter().map(String::as_str).collect();
                        format!("{}: {}", self.written(ty), extended.join(" "))
                    });
                    write!(out, " where [{}]", types.collect::<Vec<_>>().join(", "))?;
                }
                (None, Some(_)) => bail!("{} contains a type and has several", ie.name),
            }
            if let Some(marker) = &ie.marker {
                write!(out, " => {marker}")?;
            }
            writeln!(out, ";")?;
        }
        writeln!(out, "}}")?;
        // The lists of single containers: the type of the list, the marker of its items,
        // their type, the criticality that the list gives them and its size, then the
        // markers of the IEs whose value it is.
        writeln!(out, "oxirush_aper::__lists! {{")?;
        if !self.lists.is_empty() {
            writeln!(out, "    bindings {module};")?;
        }
        for list in &self.lists {
            let name = list.ty.rsplit(':').next().unwrap_or(&list.ty);
            let marker = |id: &u16| {
                let marker = self.ies.get(id).and_then(|ie| ie.marker.as_deref());
                marker.ok_or_else(|| anyhow!("{name}: the IE {id} has no name"))
            };
            let item = marker(&list.item)?;
            let ty = self.ies.get(&list.item).and_then(|ie| alone(&ie.types));
            let ty = ty.ok_or_else(|| anyhow!("{name}: the type of its items is not one"))?;
            let ies: Vec<_> = list.ies.iter().map(marker).collect::<Result<_>>()?;
            writeln!(
                out,
                "    {name} {item} {}, {} {} {} [{}];",
                self.written(&ty),
                list.criticality,
                list.size.0,
                list.size.1,
                ies.join(" ")
            )?;
        }
        writeln!(out, "}}")?;
        // The transfers of protocol IEs: the name that ASN.1 gives each, its type in the
        // bindings, and the IEs of its object set, each with its identifier, its
        // criticality and its presence.
        writeln!(
            out,
            "oxirush_aper::__transfer_sets! {{\n    protocol {marker}, bindings {module};"
        )?;
        for Message { name, ty, ies } in &self.transfers {
            let ty = ty.rsplit(':').next().unwrap_or(ty);
            ensure!(
                self.borrowing.contains(ty),
                "{name} is a transfer that borrows nothing"
            );
            let ies = ies.as_deref().unwrap_or_default();
            writeln!(out, "    {name:?} {ty} [{}];", listed(ies))?;
        }
        writeln!(out, "}}")?;
        // The IEs that can extend each type: the type in the bindings, its name in ASN.1 and
        // its extension set.
        let mut sets = Vec::new();
        for (name, ies) in &self.extension_sets {
            let ty = self.resolve(name)?;
            sets.push((ty.rsplit(':').next().unwrap_or(&ty).to_string(), name, ies));
        }
        // The tree finds a set by the name of the type.
        sets.sort();
        writeln!(out, "oxirush_aper::__extension_sets! {{")?;
        for (ty, name, ies) in sets {
            writeln!(out, "    {name:?} {ty} [{}];", listed(ies))?;
        }
        writeln!(out, "}}")?;
        ensure!(
            self.procedures
                .values()
                .any(|p| p.messages.iter().any(Option::is_some))
                && !self.ies.is_empty(),
            "empty registry"
        );
        Ok(out)
    }

    /// The procedures: every procedure code, with the criticality and the messages of the
    /// elementary procedure that has it.
    fn read_procedures(&self, protocol: &str, asn: &str) -> Result<BTreeMap<u8, Procedure>> {
        let constant =
            Regex::new(r"(?m)^\s*(id-[A-Za-z][A-Za-z0-9-]*)\s+ProcedureCode\s+::=\s+(\d+)")?;
        let mut codes = BTreeMap::new();
        let mut procedures = BTreeMap::new();
        for c in constant.captures_iter(asn) {
            let code: u8 = c[2].parse()?;
            ensure!(
                codes.insert(c[1].to_string(), code).is_none(),
                "duplicate procedure {}",
                &c[1]
            );
            let procedure = Procedure {
                name: ident(&c[1]),
                criticality: None,
                messages: Default::default(),
            };
            ensure!(
                procedures.insert(code, procedure).is_none(),
                "procedure code {code} has two names"
            );
        }
        // Procedure objects start with a lower-case letter. Object sets start with a capital.
        let block = Regex::new(&format!(
            r"(?ms)^[\t ]*[a-z][A-Za-z0-9-]*\s+{protocol}-ELEMENTARY-PROCEDURE\s+::=\s*\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}"
        ))?;
        let reference = Regex::new(r"PROCEDURE\s+CODE\s+(id-[A-Za-z][A-Za-z0-9-]*)")?;
        let criticality = Regex::new(r"\bCRITICALITY\s+(reject|ignore|notify)\b")?;
        for c in block.captures_iter(asn) {
            let code = reference
                .captures(&c[1])
                .ok_or_else(|| anyhow!("missing PROCEDURE CODE"))?;
            let procedure = codes
                .get(&code[1])
                .and_then(|id| procedures.get_mut(id))
                .ok_or_else(|| anyhow!("unknown procedure code {}", &code[1]))?;
            ensure!(
                procedure.criticality.is_none(),
                "duplicate procedure code {}",
                &code[1]
            );
            let stated = criticality.captures(&c[1]);
            let stated = stated.ok_or_else(|| anyhow!("{} has no CRITICALITY", procedure.name))?;
            procedure.criticality = Some(stated[1].to_string());
            for ((label, _), message) in DIRECTIONS.iter().zip(&mut procedure.messages) {
                // The label of an unsuccessful outcome ends with that of a successful one.
                let label = label.replace(' ', r"\s+");
                let name = Regex::new(&format!(r"\b{label}\s+([A-Za-z][A-Za-z0-9-]*)"))?;
                if let Some(name) = name.captures(&c[1]) {
                    let ty = self.resolve(&name[1])?;
                    *message = Some(Message {
                        name: name[1].to_string(),
                        ty,
                        ies: message_ies(protocol, asn, &name[1])?,
                    });
                }
            }
        }
        for procedure in procedures.values() {
            ensure!(
                procedure.messages[0].is_some(),
                "{} has no initiating message",
                procedure.name
            );
        }
        Ok(procedures)
    }

    /// The IEs of the object sets, and of the extension sets, which the macros do not reach.
    fn read_ies(&self, protocol: &str, asn: &str) -> Result<BTreeMap<u16, Ie>> {
        let ids = identifiers(asn)?;
        let object = Regex::new(
            r"(?s)\{\s*ID\s+(id-[A-Za-z][A-Za-z0-9-]*)\s+CRITICALITY\s+[A-Za-z-]+\s+(TYPE|EXTENSION)\s+(OCTET\s+STRING(?:\s*\(CONTAINING\s+[A-Za-z][A-Za-z0-9-]*\s*\))?|[A-Za-z][A-Za-z0-9-]*)\s+PRESENCE",
        )?;
        // The type in the OCTET STRING of an IE declared `OCTET STRING (CONTAINING ...)`.
        let containing = Regex::new(r"CONTAINING\s+([A-Za-z][A-Za-z0-9-]*)")?;
        let mut ies: BTreeMap<u16, Ie> = BTreeMap::new();
        // The names of the macros: the identifier and the type that each one stands for.
        let mut names: BTreeMap<String, (u16, String)> = BTreeMap::new();
        let mut objects = 0;
        for c in object.captures_iter(asn) {
            objects += 1;
            let (id, protocol_ie) = ids
                .get(&c[1])
                .copied()
                .ok_or_else(|| anyhow!("unknown IE identifier {}", &c[1]))?;
            let ie = ies.entry(id).or_default();
            if let Some(contained) = containing.captures(&c[3]) {
                ie.contents.insert(self.resolve(&contained[1])?);
            }
            let ty = self.object_type(&c[3])?;
            if ie.name.is_empty() {
                ie.name = c[1].trim_start_matches("id-").to_string();
            }
            ie.types.insert(ty.clone());
            if &c[2] == "TYPE" && protocol_ie {
                // The name of an IE names that IE, in the type that its first object has.
                names.entry(ident(&c[1])).or_insert((id, ty.clone()));
            }
        }
        let starts = Regex::new(r"\{\s*ID\s+id-[A-Za-z][A-Za-z0-9-]*\s+CRITICALITY\b")?;
        ensure!(
            starts.find_iter(asn).count() == objects,
            "unresolved object in {protocol}"
        );
        // The type that an IE has where it extends each type.
        for Extension {
            constant,
            extended,
            ty,
            ..
        } in extensions(protocol, asn)?.1
        {
            let id = ids.get(&constant).map(|(id, _)| id);
            let ie = id.and_then(|id| ies.get_mut(id));
            let ie = ie.ok_or_else(|| anyhow!("unknown extension {constant}"))?;
            let extended = self.resolve(&extended)?;
            let extended = extended.rsplit("::").next().expect("a path").to_string();
            ie.extends
                .entry(self.object_type(&ty)?)
                .or_default()
                .insert(extended);
        }
        // The criticalities of the IEs that a value holds alone, in a single container.
        for (name, criticalities) in single_containers(protocol, asn)? {
            let id = ids.get(&name).map(|(id, _)| id);
            let ie = id.and_then(|id| ies.get_mut(id));
            ie.ok_or_else(|| anyhow!("{name} names no IE"))?.items = criticalities;
        }
        for (name, (id, ty)) in names {
            let ie = ies
                .get_mut(&id)
                .ok_or_else(|| anyhow!("{name} names no IE"))?;
            ensure!(
                alone(&ie.types).as_ref() == Some(&ty),
                "{name}: the macros and the trees have two types for the IE"
            );
            ie.marker = Some(name);
        }
        Ok(ies)
    }
}

/// An object set as the macros take it.
fn listed(ies: &[(u16, String, String)]) -> String {
    let ies: Vec<_> = ies
        .iter()
        .map(|(id, c, p)| format!("{id} {c} {p}"))
        .collect();
    ies.join(", ")
}

/// The alternatives of the `TriggeringMessage` of the bindings `generated`, in their order.
fn triggering(generated: &str) -> Result<Vec<String>> {
    let block = Regex::new(r"(?s)pub enum TriggeringMessage \{(.*?)\}")?;
    let block = block.captures(generated);
    let block = block.ok_or_else(|| anyhow!("no TriggeringMessage in the bindings"))?;
    let alternative = Regex::new(r"(?m)^\s*([a-z][a-z0-9_]*)\s*(?:=\s*\d+\s*)?,")?;
    let alternatives = alternative.captures_iter(&block[1]);
    Ok(alternatives.map(|c| c[1].to_string()).collect())
}

/// The identifier of each constant of an IE, and whether it is that of a protocol IE.
pub(crate) fn identifiers(asn: &str) -> Result<BTreeMap<String, (u16, bool)>> {
    let constant = Regex::new(
        r"(?m)^\s*(id-[A-Za-z][A-Za-z0-9-]*)\s+(ProtocolIE-ID|ProtocolExtensionID)\s+::=\s+(\d+)",
    )?;
    constant
        .captures_iter(asn)
        .map(|c| Ok((c[1].to_string(), (c[3].parse()?, &c[2] == "ProtocolIE-ID"))))
        .collect()
}

/// An object of an extension set: the constant of the IE, the type that the set extends
/// and the type that the object gives the IE there, each as ASN.1 names it, and the
/// criticality and the presence of the object.
pub(crate) struct Extension {
    pub(crate) constant: String,
    pub(crate) extended: String,
    pub(crate) ty: String,
    pub(crate) criticality: String,
    pub(crate) presence: String,
}

/// The types that have an extension container, by the names that ASN.1 gives them, and
/// the objects of their extension sets, in the order of each set. A set extends the type
/// whose definition has it in its extension container.
pub(crate) fn extensions(protocol: &str, asn: &str) -> Result<(BTreeSet<String>, Vec<Extension>)> {
    let set = Regex::new(&format!(
        r"(?ms)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s+{protocol}-PROTOCOL-EXTENSION\s*::=\s*\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}"
    ))?;
    let object = Regex::new(
        r"\{\s*ID\s+(id-[A-Za-z][A-Za-z0-9-]*)\s+CRITICALITY\s+(reject|ignore|notify)\s+EXTENSION\s+(OCTET\s+STRING(?:\s*\(CONTAINING\s+[A-Za-z][A-Za-z0-9-]*\s*\))?|[A-Za-z][A-Za-z0-9-]*)\s+PRESENCE\s+(mandatory|optional|conditional)\b",
    )?;
    let mut extended = users(
        asn,
        r"ProtocolExtensionContainer\s*\{\s*\{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}\s*\}",
    )?;
    let mut found = Vec::new();
    let mut types = BTreeSet::new();
    for set in set.captures_iter(asn) {
        for extended in extended.remove(&set[1]).into_iter().flatten() {
            types.insert(extended.to_string());
            let mut objects = 0;
            for object in object.captures_iter(&set[2]) {
                found.push(Extension {
                    constant: object[1].to_string(),
                    extended: extended.to_string(),
                    ty: object[3].to_string(),
                    criticality: object[2].to_string(),
                    presence: object[4].to_string(),
                });
                objects += 1;
            }
            ensure!(
                set[2].matches("PRESENCE").count() == objects,
                "{}: an object of the set was not read",
                &set[1]
            );
        }
    }
    if let Some((set, users)) = extended.first_key_value() {
        bail!("unknown extension set {set} in {}", users[0]);
    }
    Ok((types, found))
}

/// The types that use each set in a container, by the name of the set. `container` finds a
/// container, with the name of its set. The container is in the definition that starts last
/// before it.
fn users<'a>(asn: &'a str, container: &str) -> Result<BTreeMap<&'a str, Vec<&'a str>>> {
    let definition = Regex::new(r"(?m)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s*::=")?;
    let definitions: Vec<_> = definition.captures_iter(asn).collect();
    let mut users: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for used in Regex::new(container)?.captures_iter(asn) {
        let at = used.get(0).expect("a match").start();
        let before = definitions.partition_point(|c| c.get(0).expect("a match").start() < at);
        if let Some(definition) = before.checked_sub(1).map(|last| &definitions[last]) {
            let name = definition.get(1).expect("a name").as_str();
            let set = used.get(1).expect("a set").as_str();
            users.entry(set).or_default().push(name);
        }
    }
    Ok(users)
}

/// The extension set of each type that has one, by the name that ASN.1 gives the type: the
/// set of the extension container of a SEQUENCE, or of the single container of a CHOICE.
fn extension_sets(protocol: &str, asn: &str) -> Result<BTreeMap<String, ObjectSet>> {
    let ids = identifiers(asn)?;
    let id = |constant: &str| -> Result<u16> {
        let id = ids.get(constant).map(|(id, _)| *id);
        id.ok_or_else(|| anyhow!("{constant} has no identifier"))
    };
    let (types, extensions) = extensions(protocol, asn)?;
    let mut sets: BTreeMap<_, _> = types.into_iter().map(|ty| (ty, Vec::new())).collect();
    for extension in extensions {
        let ie = (
            id(&extension.constant)?,
            extension.criticality,
            extension.presence,
        );
        let set: &mut ObjectSet = sets.entry(extension.extended).or_default();
        if !set.contains(&ie) {
            set.push(ie);
        }
    }
    // The alternative of a CHOICE begins in lower case, and `OF` a list does not. Its type
    // is the container, or a type that is one.
    let container = r"ProtocolIE-SingleContainer\s*\{\s*\{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}\s*\}";
    let mut choices = users(asn, &format!(r"\b[a-z][A-Za-z0-9-]*\s+{container}"))?;
    let named = users(asn, &format!(r"::=\s*{container}"))?;
    let of_type = users(asn, r"\b[a-z][A-Za-z0-9-]*\s+([A-Z][A-Za-z0-9-]*)")?;
    for (set, names) in named {
        let types = names.iter().filter_map(|name| of_type.get(name)).flatten();
        choices.entry(set).or_default().extend(types);
    }
    for (set, objects) in single_sets(protocol, asn)? {
        let objects = objects
            .into_iter()
            .map(|(constant, criticality, presence)| Ok((id(&constant)?, criticality, presence)))
            .collect::<Result<ObjectSet>>()?;
        for ty in choices.remove(set.as_str()).into_iter().flatten() {
            let other = sets.insert(ty.to_string(), objects.clone());
            ensure!(other.is_none(), "{ty}: more than one extension set");
        }
    }
    if let Some((set, _)) = choices.first_key_value() {
        bail!("unknown single-container set {set}");
    }
    Ok(sets)
}

/// The criticalities that each IE has in the object sets of the single containers, by the
/// constant of the IE. A set of IEs that no `ProtocolIE-Container` has is that of a
/// `ProtocolIE-SingleContainer`, which a value holds alone or as each entry of a list.
fn single_containers(protocol: &str, asn: &str) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let mut items: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (constant, criticality, _) in single_sets(protocol, asn)?
        .into_iter()
        .flat_map(|set| set.1)
    {
        items.entry(constant).or_default().insert(criticality);
    }
    Ok(items)
}

/// The object sets of IEs that no `ProtocolIE-Container` has, each with the constant, the
/// criticality and the presence of its objects.
#[allow(clippy::type_complexity)]
fn single_sets(protocol: &str, asn: &str) -> Result<Vec<(String, Vec<(String, String, String)>)>> {
    let container =
        Regex::new(r"ProtocolIE-Container\s*\{\s*\{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}\s*\}")?;
    let containers = container.captures_iter(asn).map(|c| c[1].to_string());
    let containers: BTreeSet<String> = containers.collect();
    let set = Regex::new(&format!(
        r"(?ms)^[\t ]*([A-Za-z][A-Za-z0-9-]*)\s+{protocol}-PROTOCOL-IES\s*::=\s*\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}"
    ))?;
    let object = Regex::new(
        r"\{\s*ID\s+(id-[A-Za-z][A-Za-z0-9-]*)\s+CRITICALITY\s+(reject|ignore|notify)\b[^{}]*?\bPRESENCE\s+(mandatory|optional|conditional)\b",
    )?;
    let mut sets = Vec::new();
    for set in set.captures_iter(asn) {
        if containers.contains(&set[1]) {
            continue;
        }
        let objects = object.captures_iter(&set[2]);
        let objects: Vec<_> = objects
            .map(|c| (c[1].to_string(), c[2].to_string(), c[3].to_string()))
            .collect();
        ensure!(
            set[2].matches("PRESENCE").count() == objects.len(),
            "{}: an object of the set was not read",
            &set[1]
        );
        sets.push((set[1].to_string(), objects));
    }
    Ok(sets)
}

/// The IEs of the object set that the message `name` has for its `protocolIEs`: `None`
/// for a message that has no such container, as a private message.
fn message_ies(protocol: &str, asn: &str, name: &str) -> Result<Option<ObjectSet>> {
    let container = Regex::new(&format!(
        r"(?m)^[\t ]*{name}\s*::=\s*SEQUENCE\s*\{{\s*protocolIEs\s+ProtocolIE-Container\s*\{{\s*\{{\s*([A-Za-z][A-Za-z0-9-]*)\s*\}}\s*\}}(\s*,\s*\.\.\.\s*\}})?"
    ))?;
    let Some(set) = container.captures(asn) else {
        let private = Regex::new(&format!(
            r"(?m)^[\t ]*{name}\s*::=\s*SEQUENCE\s*\{{\s*privateIEs\s+PrivateIE-Container\b"
        ))?;
        ensure!(private.is_match(asn), "{name} has no protocol IE container");
        return Ok(None);
    };
    // The crate reads the IEs of a PDU without the type of its message: a message is
    // this container, and what a later release adds.
    ensure!(
        set.get(2).is_some(),
        "{name} has more than a container of protocol IEs"
    );
    let block = Regex::new(&format!(
        r"(?ms)^[\t ]*{}\s+{protocol}-PROTOCOL-IES\s*::=\s*\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}",
        &set[1]
    ))?;
    let block = block.captures(asn);
    let block = block.ok_or_else(|| anyhow!("missing object set {}", &set[1]))?;
    let object = Regex::new(
        r"(?s)\{\s*ID\s+(id-[A-Za-z][A-Za-z0-9-]*)\s+CRITICALITY\s+(reject|ignore|notify)\b.*?PRESENCE\s+(mandatory|optional|conditional)\s*\}",
    )?;
    let ids = identifiers(asn)?;
    let mut ies = Vec::new();
    for c in object.captures_iter(&block[1]) {
        let (id, _) = ids
            .get(&c[1])
            .ok_or_else(|| anyhow!("{} has no identifier", &c[1]))?;
        ies.push((*id, c[2].to_string(), c[3].to_string()));
    }
    ensure!(
        block[1].matches("PRESENCE").count() == ies.len(),
        "{}: an object of the set was not read",
        &set[1]
    );
    Ok(Some(ies))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GENERATED: &str = r#"
pub mod toy {
    #[rasn(enumerated)]
    pub enum TriggeringMessage {
        initiating_message = 0,
    }
    #[rasn(delegate, size("1..=65535"))]
    pub struct ECGIList(pub SequenceOf<bool>);
    #[rasn(delegate, size("1..=256"), identifier = "ECGI-List")]
    pub struct ECGI_List(pub SequenceOf<bool>);
}"#;

    fn read(asn: &str) -> Result<Registry> {
        let parsed = crate::bindings::bindings(GENERATED, "", &[], &[])?;
        Registry::read(
            "TOY",
            GENERATED,
            asn,
            parsed.types,
            parsed.borrowing,
            parsed.keys,
        )
    }

    #[test]
    fn exact_asn_names_distinguish_the_two_ecgi_lists() {
        let asn = "id-Long ProtocolIE-ID ::= 1\nid-Short ProtocolIE-ID ::= 2\n\
        Fields TOY-PROTOCOL-IES ::= {\n\
        { ID id-Long CRITICALITY ignore TYPE ECGIList PRESENCE optional }|\n\
        { ID id-Short CRITICALITY reject TYPE ECGI-List PRESENCE optional }\n}";
        let registry = read(asn).unwrap();
        assert_eq!(
            alone(&registry.ies[&1].types).as_deref(),
            Some("crate::toy::ECGIList")
        );
        assert_eq!(
            alone(&registry.ies[&2].types).as_deref(),
            Some("crate::toy::ECGI_List")
        );
    }

    #[test]
    fn a_set_of_procedures_is_not_a_procedure() {
        let asn = "AllProcedures TOY-ELEMENTARY-PROCEDURE ::= { ... }";
        assert!(read(asn).unwrap().procedures.is_empty());
    }

    #[test]
    fn unresolved_object_references_stop_generation() {
        for (asn, name) in [
            (
                "id-Long ProtocolIE-ID ::= 1\n{ ID id-Long CRITICALITY ignore TYPE UnknownValue PRESENCE optional }",
                "UnknownValue",
            ),
            (
                "{ ID id-Missing CRITICALITY ignore TYPE ECGIList PRESENCE optional }",
                "id-Missing",
            ),
            (
                "part OCTET STRING (CONTAINING NoSuchTransfer)",
                "NoSuchTransfer",
            ),
            (
                "request TOY-ELEMENTARY-PROCEDURE ::= {\nPROCEDURE CODE id-Absent\nCRITICALITY reject\n}",
                "id-Absent",
            ),
        ] {
            let error = read(asn)
                .and_then(|registry| registry.contained(asn))
                .unwrap_err();
            assert!(error.to_string().contains(name), "{error}");
        }
    }

    #[test]
    fn indented_empty_and_unresolved_extension_sets_are_distinct() {
        let asn = "   Owner ::= SEQUENCE {\n  iE-Extensions ProtocolExtensionContainer {{ TheSet }} OPTIONAL\n}";
        let linked = format!("{asn}\n TheSet TOY-PROTOCOL-EXTENSION ::= {{ ... }}");
        assert_eq!(extension_sets("TOY", &linked).unwrap()["Owner"], []);
        let error = extension_sets("TOY", asn).unwrap_err();
        assert!(error.to_string().contains("TheSet"), "{error}");
    }
}
