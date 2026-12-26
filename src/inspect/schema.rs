/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! The table of the types of a protocol, which the generator writes from the ASN.1.
//!
//! [`tree`] and [`write`] convert between the PER octets of a value and its tree with
//! this table. The generated types read and write the same octets and return the same
//! errors.
//!
//! The tree of a SEQUENCE is an object with its members, by their names in ASN.1. A
//! CHOICE is an object with its alternative, an ENUMERATED is a name, and a list is a
//! list. Some types, such as an address, have a readable [`Form`].

use alloc::borrow::Cow;
use alloc::vec::Vec;

use oxirush_utils::tree::{self as utils, Map, Reading, Refused, Value};

use super::views::{Within, Written};
use crate::json::{self, Characters, Form};
use crate::{Bits, Error, ObjectIdentifier, Octets, Reader, UNBOUNDED, Writer};

/// A type of the table: the name that ASN.1 gives it, and what it is.
#[derive(Debug)]
pub struct Type {
    /// The name that ASN.1 gives the type, which is its `AsnType::NAME`.
    pub name: &'static str,
    /// The name of the type in the bindings, which the tables of the paths use.
    pub rust: &'static str,
    /// What the type is.
    pub kind: Kind,
}

/// What a type of the table is.
#[derive(Debug)]
pub enum Kind {
    /// A SEQUENCE: the names that ASN.1 gives its members, and the members in the same
    /// order. A later version adds members after an extension marker, which are skipped.
    Sequence {
        names: &'static [&'static str],
        members: &'static [Member],
        extensible: bool,
    },
    /// A CHOICE: the names of its alternatives and their fields in the same order, of
    /// which the first `root` are in its root and the others are additions.
    Choice {
        names: &'static [&'static str],
        alternatives: &'static [Field],
        root: u64,
        extensible: bool,
    },
    /// An ENUMERATED: the names of its values in the order of their indexes in PER, of
    /// which the first `root` are in its root.
    Enumerated {
        names: &'static [&'static str],
        root: u64,
        extensible: bool,
    },
    /// A name for a field: its readable form for a well-known type, and whether it
    /// holds a key, of which a refusal shows nothing.
    Alias {
        field: Field,
        form: Option<Form>,
        secret: bool,
    },
}

/// A member of a SEQUENCE: the name of its field in the bindings, which an error of the
/// writer names, its field, and whether a value may be without it.
#[derive(Debug)]
pub struct Member {
    pub field: &'static str,
    pub ty: Field,
    pub optional: bool,
}

/// The alphabet of a character string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Printable,
    Visible,
    Utf8,
}

/// A field of a value, with the constraints that PER reads it with: a lower and an
/// upper bound, and whether the constraint has an extension marker. A size without an
/// upper bound has [`UNBOUNDED`].
#[derive(Clone, Copy, Debug)]
pub enum Field {
    Boolean,
    Null,
    /// A whole number of a constraint whose lower bound is not below zero.
    Unsigned(u64, u64, bool),
    /// A whole number of a constraint whose lower bound is below zero.
    Signed(i64, i64, bool),
    /// An OCTET STRING of one size below 64K.
    OctetArray(usize),
    /// Another OCTET STRING, of a size constraint.
    Octets(usize, usize, bool),
    /// An open type, which is its octets.
    Open,
    /// A BIT STRING of 64 bits at most, without an extension marker.
    Bits(usize, usize),
    /// Another BIT STRING.
    BitString(usize, usize, bool),
    /// A character string of an alphabet, of a size constraint.
    Text(Text, usize, usize, bool),
    ObjectIdentifier,
    /// A type of the table, by its position.
    Named(u16),
    /// A list of a field, of a size constraint.
    List(&'static Field, usize, usize),
}

/// The position of the type that ASN.1 names `name` in `types`, which are in the order
/// of their names.
pub fn position(types: &[Type], name: &str) -> Option<usize> {
    types.binary_search_by(|ty| ty.name.cmp(name)).ok()
}

/// The rows of the containers of IEs in the table of the types.
#[derive(Clone, Copy, Debug)]
pub struct Containers {
    /// `ProtocolIE-Container`.
    pub ies: Option<usize>,
    /// `ProtocolIE-Field`.
    pub field: Option<usize>,
    /// `ProtocolExtensionContainer`.
    pub extensions: Option<usize>,
    /// `ProtocolExtensionField`.
    pub extension: Option<usize>,
}

/// The rows of the containers of IEs in `types`, made when the tables are compiled.
pub const fn containers(types: &[Type]) -> Containers {
    Containers {
        ies: const_position(types, "ProtocolIE-Container"),
        field: const_position(types, "ProtocolIE-Field"),
        extensions: const_position(types, "ProtocolExtensionContainer"),
        extension: const_position(types, "ProtocolExtensionField"),
    }
}

/// [`position`], when the tables are compiled.
const fn const_position(types: &[Type], name: &str) -> Option<usize> {
    let mut row = 0;
    while row < types.len() {
        let (known, name) = (types[row].name.as_bytes(), name.as_bytes());
        if known.len() == name.len() {
            let mut at = 0;
            while at < name.len() && known[at] == name[at] {
                at += 1;
            }
            if at == name.len() {
                return Some(row);
            }
        }
        row += 1;
    }
    None
}

/// The index in `ie_names`, which are in the order of their identifiers, of each
/// identifier below `N`: `u16::MAX` for one that no IE has. `N` is one more than the
/// last identifier. Made when the tables are compiled.
pub const fn ie_index<const N: usize>(ie_names: &[(u16, &str)]) -> [u16; N] {
    let mut index = [u16::MAX; N];
    let mut at = 0;
    while at < ie_names.len() {
        index[ie_names[at].0 as usize] = at as u16;
        at += 1;
    }
    index
}

// ── From octets to a tree ───────────────────────────────────────────────────

/// The tree of the value of the type `ty` of `types` that `octets` are, which are its
/// complete encoding, as `oxirush_aper::decode` reads them.
///
/// # Errors
///
/// Octets that are not a value of the type, with the error of the typed decoder.
pub fn tree(types: &'static [Type], ty: usize, octets: &[u8]) -> Result<Value, Error> {
    let name = types[ty].name;
    if octets.is_empty() {
        return Err(Error::decode("there are no octets").decoding(name));
    }
    let read = read_type(types, ty, &mut Reader::new(octets));
    read.map_err(|error| error.decoding(name))
}

/// The tree of a value of the type `ty`, read from `reader`.
fn read_type(types: &'static [Type], ty: usize, reader: &mut Reader<'_>) -> Result<Value, Error> {
    match &types[ty].kind {
        Kind::Sequence {
            names,
            members,
            extensible,
        } => {
            let extended = match extensible {
                true => reader.bit()?,
                false => false,
            };
            let optional = members.iter().filter(|member| member.optional).count();
            let present = match optional {
                0 => 0,
                count => reader.bits(count)?,
            };
            let there = members.len() - optional + present.count_ones() as usize;
            let mut tree = Map::with_capacity(there);
            let mut position = 0;
            for (name, member) in names.iter().zip(*members) {
                if member.optional {
                    position += 1;
                    if present & (1 << (optional - position)) == 0 {
                        continue;
                    }
                }
                let value = read_field(types, &member.ty, reader)
                    .map_err(|error| error.in_field(member.field))?;
                tree.push(*name, value);
            }
            if extended {
                reader.skip_additions()?;
            }
            Ok(Value::Object(tree))
        }
        Kind::Choice {
            names,
            alternatives,
            root,
            extensible,
        } => {
            let additions = alternatives.len() as u64 - root;
            let index = reader.index(*root, additions, *extensible)?;
            // The last alternative is the one of every other index.
            let index = (index as usize).min(alternatives.len() - 1);
            let value = match index < *root as usize {
                true => read_field(types, &alternatives[index], reader)?,
                // An addition is in an open type (X.691 §23.8).
                false => {
                    let octets = reader.open_type()?;
                    read_field(types, &alternatives[index], &mut Reader::new(&octets))?
                }
            };
            Ok(utils::alternative(names[index], value))
        }
        Kind::Enumerated {
            names,
            root,
            extensible,
        } => {
            let additions = names.len() as u64 - root;
            let index = reader.index(*root, additions, *extensible)?;
            Ok(utils::text(names[index as usize]))
        }
        Kind::Alias { field, form, .. } => match (form, field) {
            // A number of one size, or a PLMN identity, from its octets: what
            // `json::readable` makes of their hexadecimal digits, without them.
            (Some(Form::Number(bits)), Field::OctetArray(_) | Field::Bits(..)) => {
                let octets = match *field {
                    Field::OctetArray(size) if size > 2 => reader.octets(size)?.to_vec(),
                    Field::OctetArray(size) => (0..size)
                        .map(|_| reader.bits(8).map(|octet| octet as u8))
                        .collect::<Result<Vec<u8>, Error>>()?,
                    Field::Bits(lower, upper) => reader.bits_sized(lower, upper)?.to_vec(),
                    _ => Vec::new(),
                };
                Ok(number(&octets, *bits))
            }
            (Some(Form::Plmn), Field::OctetArray(3)) => {
                // Three octets are aligned (X.691 §17.6).
                let mut octets = [0; 3];
                octets.copy_from_slice(reader.octets(3)?);
                let plmn = oxirush_utils::identity::Plmn::from_ap_octets(octets);
                // The octets that a PLMN is read from are the ones that it writes.
                Ok(match plmn {
                    Ok(plmn) => {
                        Value::String(alloc::format!("{}-{}", plmn.mcc(), plmn.mnc()).into())
                    }
                    Err(_) => utils::octets(&octets),
                })
            }
            // A transport layer address from its bits, without their hexadecimal digits:
            // what `json::readable` makes of them.
            (Some(Form::Address), Field::BitString(lower, upper, extensible)) => {
                let value = reader.bit_string(*lower, *upper, *extensible)?;
                let jer = |value| json::bit_string(value, *lower, *upper, *extensible);
                // The form of the JSON Encoding Rules is the octets alone for a string of one
                // size, which no address is read from.
                let alone = lower == upper && (value.len() == *lower || !*extensible);
                let text = json::address(value.as_octets(), value.len()).filter(|_| !alone);
                let shown = text.map_or_else(|| jer(&value), |text| Value::String(text.into()));
                debug_assert_eq!(shown, json::readable(Form::Address, jer(&value)));
                Ok(shown)
            }
            (form, field) => {
                let jer = read_field(types, field, reader)?;
                Ok(match form {
                    Some(form) => json::readable(*form, jer),
                    None => jer,
                })
            }
        },
    }
}

/// The number of `bits` bits that `octets` hold, the most significant first, as the
/// readable form of a well-known number shows it: the octets in hexadecimal where the
/// bits after the number are not zero.
fn number(octets: &[u8], bits: u32) -> Value {
    let read = octets
        .iter()
        .fold(0u64, |number, octet| number << 8 | u64::from(*octet));
    let padding = (octets.len() as u32 * 8).saturating_sub(bits);
    match octets.len() <= 8 && octets.len() as u32 == bits.div_ceil(8) && read % (1 << padding) == 0
    {
        true => utils::unsigned(read >> padding),
        false => utils::octets(octets),
    }
}

/// The octets of a value of the type `ty`, a name for an OCTET STRING, read from
/// `reader`.
pub(super) fn read_octets<'a>(
    types: &'static [Type],
    ty: usize,
    reader: &mut Reader<'a>,
) -> Option<Octets<'a>> {
    match types[ty].kind {
        Kind::Alias {
            field: Field::Octets(lower, upper, extensible),
            ..
        } => reader.octet_string(lower, upper, extensible).ok(),
        _ => None,
    }
}

/// The tree of a field, read from `reader`.
pub(crate) fn read_field(
    types: &'static [Type],
    field: &Field,
    reader: &mut Reader<'_>,
) -> Result<Value, Error> {
    Ok(match *field {
        Field::Boolean => Value::Bool(reader.bit()?),
        Field::Null => Value::Null,
        Field::Unsigned(lower, upper, extensible) => {
            utils::unsigned(reader.unsigned(lower, upper, extensible)?)
        }
        Field::Signed(lower, upper, extensible) => {
            utils::signed(reader.signed(lower, upper, extensible)?)
        }
        Field::OctetArray(size) => {
            let octets = match size > 2 {
                true => Cow::Borrowed(reader.octets(size)?),
                false => Cow::Owned(
                    (0..size)
                        .map(|_| reader.bits(8).map(|octet| octet as u8))
                        .collect::<Result<Vec<u8>, Error>>()?,
                ),
            };
            utils::octets(&octets)
        }
        Field::Octets(lower, upper, extensible) => {
            utils::octets(&reader.octet_string(lower, upper, extensible)?)
        }
        Field::Open => utils::octets(&reader.open_type()?),
        Field::Bits(lower, upper) => json::bits(reader.bits_sized(lower, upper)?, lower, upper),
        Field::BitString(lower, upper, extensible) => json::bit_string(
            &reader.bit_string(lower, upper, extensible)?,
            lower,
            upper,
            extensible,
        ),
        Field::Text(of, lower, upper, extensible) => {
            let text = match of {
                Text::Printable => reader.printable_string(lower, upper, extensible)?,
                Text::Visible => reader.visible_string(lower, upper, extensible)?,
                // A size constraint on a UTF8String is not PER-visible (X.691 §10.3.7).
                Text::Utf8 => reader.utf8_string()?,
            };
            utils::text(text.into_owned())
        }
        Field::ObjectIdentifier => json::object_identifier(&reader.object_identifier()?),
        Field::Named(ty) => read_type(types, ty.into(), reader)?,
        Field::List(of, lower, upper) => {
            let mut list = Vec::new();
            match upper {
                // A count below 64K is a constrained whole number (X.691 §20.6).
                upper if upper < 65536 => {
                    let count = reader.size(lower, upper)?;
                    list = reader.list(count);
                    for _ in 0..count {
                        list.push(read_field(types, of, reader)?);
                    }
                }
                // Otherwise an unconstrained one, in fragments, checked as the typed
                // decoder checks it.
                upper => {
                    let (mut count, mut more) = reader.length()?;
                    loop {
                        let size = list.len().saturating_add(count);
                        if !more || (upper != UNBOUNDED && size > upper) {
                            Reader::check_size(size, lower, upper)?;
                        }
                        for _ in 0..count {
                            list.push(read_field(types, of, reader)?);
                        }
                        if !more {
                            break;
                        }
                        (count, more) = reader.length_after(count)?;
                    }
                }
            }
            Value::Array(list)
        }
    })
}

// ── From a tree to octets ───────────────────────────────────────────────────

/// The octets of the value of the type `ty` of `types` that `value` writes: what the
/// typed value that the tree reads as encodes to, with the same errors. A tree that is
/// not a value of the type is refused first; then a value outside a constraint of the
/// type does not encode.
///
/// # Errors
///
/// A tree that is not a value of the type, and a value that does not encode.
pub fn write(types: &'static [Type], ty: usize, value: &Value) -> Result<Vec<u8>, Error> {
    let name = types[ty].name;
    let mut octets = Vec::new();
    let mut failed = None;
    let mut written = |secret: bool| {
        octets.clear();
        utils::read(value, name, |value, reading| {
            let mut writer = Writer::new(&mut octets);
            let mut walk = Walk {
                types,
                writer: &mut writer,
                failed: &mut failed,
                pdu: None,
            };
            match secret {
                true => reading.secret(|reading| walk.write_type(ty, value, reading)),
                false => walk.write_type(ty, value, reading),
            }
        })
    };
    let read = written(false);
    // A key may be written in the place of any value of its type, so the error of such a
    // type shows no value.
    let read = match read.is_err() && holds_key(types, ty) {
        true => written(true),
        false => read,
    };
    read.map_err(json::refused)?;
    if let Some(error) = failed {
        return Err(error.encoding(name).outside_its_type(name));
    }
    if octets.is_empty() {
        octets.push(0);
    }
    Ok(octets)
}

/// The octets that `value` writes, of an open type or of an OCTET STRING without a size: a
/// value, another message or a container. It can have a key in it, so an error shows the length
/// of the text alone.
fn contained(value: &Value, reading: &mut Reading) -> Result<Vec<u8>, Refused> {
    let Some(text) = value.as_str() else {
        return Err(reading.mismatch("octets of two hexadecimal digits each", value));
    };
    json::unhex(text).ok_or_else(|| {
        let why = alloc::format!(
            "expected octets of two hexadecimal digits each, found a string of {} characters",
            text.chars().count()
        );
        reading.refuse(utils::ErrorKind::Value, why)
    })
}

/// Whether a value of the type `ty` of `types` may hold a key.
fn holds_key(types: &[Type], ty: usize) -> bool {
    fn field(types: &[Type], of: &Field, seen: &mut Vec<usize>) -> bool {
        match of {
            Field::Named(row) => row_of(types, usize::from(*row), seen),
            Field::List(of, ..) => field(types, of, seen),
            _ => false,
        }
    }
    fn row_of(types: &[Type], row: usize, seen: &mut Vec<usize>) -> bool {
        if seen.contains(&row) {
            return false;
        }
        seen.push(row);
        match &types[row].kind {
            Kind::Sequence { members, .. } => {
                let mut members = members.iter();
                members.any(|member| field(types, &member.ty, seen))
            }
            Kind::Choice { alternatives, .. } => {
                let mut alternatives = alternatives.iter();
                alternatives.any(|alternative| field(types, alternative, seen))
            }
            Kind::Alias {
                field: of, secret, ..
            } => *secret || field(types, of, seen),
            Kind::Enumerated { .. } => false,
        }
    }
    row_of(types, ty, &mut Vec::new())
}

/// A tree that is being written: the writer, the first error of the writer, which is
/// told once the whole tree is read, and the PDU whose message it is, if it is one.
pub(super) struct Walk<'w, 'o> {
    pub(super) types: &'static [Type],
    pub(super) writer: &'w mut Writer<'o>,
    pub(super) failed: &'w mut Option<Error>,
    /// The writing of the message of a PDU, which writes its IEs and its transfers: none
    /// for a value of a type alone.
    pub(super) pdu: Option<&'w Written>,
}

impl Walk<'_, '_> {
    /// Keep the first error of the writer.
    pub(super) fn wrote(&mut self, written: Result<(), Error>) {
        if let (Err(error), None) = (written, &self.failed) {
            *self.failed = Some(error);
        }
    }

    /// Write `value`, a tree of the type `ty`.
    pub(super) fn write_type(
        &mut self,
        ty: usize,
        value: &Value,
        reading: &mut Reading,
    ) -> Result<(), Refused> {
        match &self.types[ty].kind {
            Kind::Sequence {
                names,
                members,
                extensible,
            } => {
                let read = reading.members(value, names)?;
                // Which optional members are there, whose bits come first.
                if *extensible {
                    self.writer.bit(false);
                }
                for (held, member) in read.values().zip(*members) {
                    if member.optional {
                        self.writer.bit(held.is_some());
                    }
                }
                for ((name, member), held) in names.iter().zip(*members).zip(read.values()) {
                    let before = self.failed.is_some();
                    let mut write = |held: &Value, reading: &mut Reading| match self.pdu {
                        Some(pdu) => pdu.member(self, ty, (name, &member.ty), value, held, reading),
                        None => self.write_field(&member.ty, held, reading),
                    };
                    match held {
                        Some(held) => reading.within(*name, held, &mut write)?,
                        None if member.optional => {}
                        // Refused, as a member that is missing.
                        None => reading.member(&read, name, &mut write)?,
                    }
                    if !before && let Some(error) = self.failed.take() {
                        *self.failed = Some(error.in_field(member.field));
                    }
                }
                Ok(())
            }
            Kind::Choice {
                names,
                alternatives,
                root,
                extensible,
            } => {
                let (index, value) = reading.alternative(value, names)?;
                let written = self.writer.index(index as u64, *root, *extensible);
                self.wrote(written);
                let field = &alternatives[index];
                match index < *root as usize {
                    true => reading.within(names[index], value, |value, reading| {
                        self.write_field(field, value, reading)
                    }),
                    false => {
                        let start = self.writer.begin_open_type();
                        let written = reading.within(names[index], value, |value, reading| {
                            self.write_field(field, value, reading)
                        });
                        self.writer.end_open_type(start);
                        written
                    }
                }
            }
            Kind::Enumerated {
                names,
                root,
                extensible,
            } => {
                let index = reading.named(value, names)?;
                let written = self.writer.index(index as u64, *root, *extensible);
                self.wrote(written);
                Ok(())
            }
            Kind::Alias {
                field,
                form,
                secret,
            } => {
                // A number, without the hexadecimal digits that `json::read_readable` makes
                // of it, as `read_type` reads one.
                if let (Some(Form::Number(bits)), Some(number)) = (form, value.as_u64())
                    && self.number(field, *bits, number)
                {
                    return Ok(());
                }
                let shown;
                let value = match form {
                    Some(form) => {
                        shown = json::read_readable(reading, *form, value)?;
                        &shown
                    }
                    None => value,
                };
                match secret {
                    true => reading.secret(|reading| self.write_field(field, value, reading)),
                    false => self.write_field(field, value, reading),
                }
            }
        }
    }

    /// Write `number` as a field of `bits` bits, or of the octets that these bits begin.
    /// `false`, and nothing is written, when the number or the field is of another size.
    fn number(&mut self, field: &Field, bits: u32, number: u64) -> bool {
        if number.checked_shr(bits).is_some_and(|over| over != 0) {
            return false;
        }
        let size = bits.div_ceil(8) as usize;
        match *field {
            Field::OctetArray(of) if of == size && size <= 8 => {
                let octets = (number << (8 * size as u32 - bits)).to_be_bytes();
                self.octets(&octets[octets.len() - size..]);
                true
            }
            Field::Bits(lower, upper) if lower == upper && upper == bits as usize => {
                let written = self
                    .writer
                    .bits_sized(Bits::low(number, upper), lower, upper);
                self.wrote(written);
                true
            }
            _ => false,
        }
    }

    /// Write an OCTET STRING of one size, which is aligned when it has more than two
    /// octets (X.691 §17.6).
    fn octets(&mut self, octets: &[u8]) {
        match *octets {
            [] => {}
            [octet] => self.writer.octet_array(&[octet]),
            [first, second] => self.writer.octet_array(&[first, second]),
            _ => self.writer.octets(octets),
        }
    }

    /// Write `value`, a tree of a field.
    pub(super) fn write_field(
        &mut self,
        field: &Field,
        value: &Value,
        reading: &mut Reading,
    ) -> Result<(), Refused> {
        match *field {
            Field::Boolean => {
                let boolean = reading.boolean(value)?;
                self.writer.bit(boolean);
            }
            Field::Null => reading.null(value)?,
            Field::Unsigned(lower, upper, extensible) => {
                // A constraint with an extension marker holds what 64 bits hold.
                let (least, most) = match extensible {
                    true => (u64::MIN, u64::MAX),
                    false => (lower, upper),
                };
                let number = reading.unsigned(value, least, most)?;
                let written = self.writer.unsigned(number, lower, upper, extensible);
                self.wrote(written);
            }
            Field::Signed(lower, upper, extensible) => {
                let (least, most) = match extensible {
                    true => (i64::MIN, i64::MAX),
                    false => (lower, upper),
                };
                let number = reading.signed(value, least, most)?;
                let written = self.writer.signed(number, lower, upper, extensible);
                self.wrote(written);
            }
            Field::OctetArray(size) => {
                let octets = reading.octets_sized(value, size)?;
                self.octets(&octets);
            }
            Field::Octets(lower, upper, extensible) => {
                let octets = match upper {
                    UNBOUNDED => contained(value, reading)?,
                    _ => reading.octets(value)?,
                };
                let written = self.writer.octet_string(&octets, lower, upper, extensible);
                self.wrote(written);
            }
            Field::Open => {
                let octets = contained(value, reading)?;
                self.writer.open_type(&octets);
            }
            Field::Bits(lower, upper) => {
                let bits = json::read_bits(reading, value, lower, upper)?;
                let written = self.writer.bits_sized(bits, lower, upper);
                self.wrote(written);
            }
            Field::BitString(lower, upper, extensible) => {
                let bits = json::read_bit_string(reading, value, lower, upper, extensible)?;
                let written = self.writer.bit_string(&bits, lower, upper, extensible);
                self.wrote(written);
            }
            Field::Text(of, lower, upper, extensible) => {
                let characters = match of {
                    Text::Printable => Characters::Printable,
                    Text::Visible => Characters::Visible,
                    Text::Utf8 => Characters::Utf8,
                };
                let text = json::characters(reading, value, characters)?;
                let written = match of {
                    Text::Printable => self.writer.printable_string(text, lower, upper, extensible),
                    Text::Visible => self.writer.visible_string(text, lower, upper, extensible),
                    Text::Utf8 => {
                        self.writer.utf8_string(text);
                        Ok(())
                    }
                };
                self.wrote(written);
            }
            Field::ObjectIdentifier => {
                let identifier: ObjectIdentifier = json::read_object_identifier(reading, value)?;
                self.writer.object_identifier(&identifier);
            }
            Field::Named(ty) => match self.pdu {
                // An IE that a value holds alone, or as an entry of a list.
                Some(pdu) if pdu.is_ie(ty) => {
                    pdu.ie(self, ty.into(), value, reading, Within::Ie, &mut &[][..])?
                }
                _ => self.write_type(ty.into(), value, reading)?,
            },
            Field::List(of, lower, upper) => {
                let Some(entries) = value.as_array() else {
                    // As the reading of a list refuses it.
                    reading.list(value, |_, _| Ok(()))?;
                    return Ok(());
                };
                match upper {
                    upper if upper < 65536 => {
                        let written = self.writer.size(entries.len(), lower, upper);
                        self.wrote(written);
                        reading
                            .list(value, |entry, reading| self.write_field(of, entry, reading))?;
                    }
                    upper => {
                        let written = Writer::check_size(entries.len(), lower, upper);
                        self.wrote(written);
                        // The entries in fragments, each after its length: `left` is
                        // where the next length goes, and `more` says that one does.
                        let (mut left, mut more, mut position) = (0, true, 0);
                        reading.list(value, |entry, reading| {
                            if position == left {
                                let count;
                                (count, more) = self.writer.length(entries.len() - left);
                                left += count;
                            }
                            position += 1;
                            self.write_field(of, entry, reading)
                        })?;
                        // The length that ends a list of a whole number of fragments, or
                        // an empty one.
                        while more && position == left {
                            let count;
                            (count, more) = self.writer.length(entries.len() - left);
                            left += count;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
