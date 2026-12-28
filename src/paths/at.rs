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

//! The type of the value at a path in the tree of a PDU.
//!
//! A path starts at an IE of a message, such as `/ngap/Cause`. After it come members of
//! a SEQUENCE, alternatives of a CHOICE, positions of items or `*`, and the IEs of a
//! transfer or of an extension container.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use oxirush_utils::tree::{self, Error, ErrorKind, Takes, Value, same_name};

use super::places::{no_position, remade, told};
use super::schema::{Field, Kind};
use super::views::Within;
use super::{Protocol, Sent};
use crate::{Criticality, Presence, Reader};

/// The identifier, the criticality and the presence of each IE of an object set.
pub type Ies = &'static [(u16, Criticality, Presence)];

/// The type of the value at a path.
#[derive(Clone, Copy, Debug)]
pub struct At {
    /// The name of the type in ASN.1. For a member without a type of its own, it is such
    /// as `INTEGER`, `OCTET STRING` or `SEQUENCE OF`.
    pub name: &'static str,
    /// The identifier of the IE, if the path ends at an IE.
    pub ie: Option<u16>,
    /// What the tree of the value takes.
    pub takes: Takes,
    /// The IEs that a transfer or an extension container can have. `None` for another
    /// value.
    pub ies: Option<Ies>,
    /// The field of the value, and what holds it.
    field: Field,
    within: Within,
}

impl Protocol {
    /// The IEs that can extend the type that the bindings name `rust`.
    pub fn extension_set(&self, rust: &str) -> Option<Ies> {
        let sets = self.extension_sets;
        let at = sets
            .binary_search_by(|(known, _)| (*known).cmp(rust))
            .ok()?;
        Some(sets[at].1.ies)
    }
}

/// Returns the type of the value at `path`. `rows` is the result of `takes`.
///
/// # Errors
///
/// `path` does not start at an IE, or has a name that the type cannot have.
pub fn at(protocol: &'static Protocol, rows: &[&'static Takes], path: &str) -> Result<At, Error> {
    let segments = tree::segments(path)?;
    let [first, ie, rest @ ..] = &segments[..] else {
        return Err(no_ie_path(protocol, path));
    };
    if !same_name(first, protocol.root) {
        return Err(no_ie_path(protocol, path));
    }
    let of_path = |error: Error| remade(&error, error.kind(), path, error.reason());
    let mut place = ie_place(protocol, ie, None, Within::Ie).map_err(of_path)?;
    for segment in rest {
        place = next(protocol, place, segment).map_err(of_path)?;
    }
    Ok(described(protocol, rows, place))
}

fn no_ie_path(protocol: &Protocol, path: &str) -> Error {
    let reason = format!("expected the path of an IE, /{}/NAME", protocol.root);
    Error::new(ErrorKind::Path, path, reason)
}

/// Returns the tree of `octets`, the encoding of the value at `at`.
///
/// # Errors
///
/// `octets` are not a value of the type.
pub fn tree_at(protocol: &'static Protocol, at: &At, octets: &[u8]) -> Result<Value, Error> {
    let reader = &mut Reader::new(octets);
    Ok(super::views::field_tree(
        protocol, &at.field, at.within, reader,
    )?)
}

/// A place of a path: the field of its value, what holds it, and the IE whose value it
/// is.
#[derive(Clone, Copy)]
struct Place {
    field: Field,
    within: Within,
    ie: Option<u16>,
}

/// The value of the IE `name`: what its octets contain for an IE of octets that contain
/// a type, and the type that the type `extended` gives an IE of its extension container.
/// `set` is the object set of what holds it, where the tables have one.
fn ie_place(
    protocol: &'static Protocol,
    name: &str,
    set: Option<Ies>,
    within: Within,
) -> Result<Place, Error> {
    let id = (protocol.ie_id)(name).ok_or_else(|| told(protocol.no_ie(name)))?;
    if let Some(set) = set
        && !set.iter().any(|(known, ..)| *known == id)
    {
        let names: Vec<&str> = set
            .iter()
            .filter_map(|(id, ..)| protocol.ie_name_of(*id))
            .collect();
        return Err(no_member(
            name,
            format!(
                "{name} is no IE that it holds, which are {}",
                listed(&names)
            ),
        ));
    }
    let extended = match within {
        Within::Extensions(extended) => (protocol.extension_typed)(id, extended),
        _ => None,
    };
    let typed = match (protocol.ie_contents)(id) {
        Some(contents) => contents,
        None => match extended {
            Some(typed) => typed,
            None => (protocol.ie_typed)(id)?,
        },
    };
    Ok(Place {
        field: Field::Named((typed.row)() as u16),
        within: Within::Ie,
        ie: Some(id),
    })
}

fn no_member(name: &str, reason: String) -> Error {
    Error::new(ErrorKind::NoSuchMember, "", reason).with_member(name)
}

/// The place after `segment`, at `place`.
fn next(protocol: &'static Protocol, place: Place, segment: &str) -> Result<Place, Error> {
    let containers = protocol.containers;
    let row = |field: &Field| match *field {
        Field::Named(row) => Some(usize::from(row)),
        _ => None,
    };
    let position = segment == "*" || segment.parse::<usize>().is_ok();
    let without_members = |name: &str| {
        let reason = format!("{segment}: a value of {name} has no members");
        Error::new(ErrorKind::Scalar, "", reason)
    };
    match row(&place.field) {
        // The IEs of a container, after the position of one of them or by name.
        Some(at) if Some(at) == containers.ies || Some(at) == containers.extensions => {
            if position {
                return Ok(place);
            }
            let set = match place.within {
                Within::Ies(sent) => sent.map(|sent| sent.ies),
                Within::Extensions(extended) => protocol.extension_set(extended),
                Within::Ie => None,
            };
            ie_place(protocol, segment, set, place.within)
        }
        // An IE that a value holds alone, by its name.
        Some(at) if Some(at) == containers.field => ie_place(protocol, segment, None, Within::Ie),
        Some(at) => {
            let ty = &protocol.schema[at];
            match &ty.kind {
                Kind::Sequence { names, members, .. } => {
                    let found =
                        (names.iter().zip(*members)).find(|(name, _)| same_name(name, segment));
                    if let Some((name, member)) = found {
                        return Ok(self::member(protocol, ty.rust, name, &member.ty));
                    }
                    // The IEs of a transfer go by name after it.
                    if let Some(sent) = protocol.transfer(ty.rust) {
                        return ie_place(
                            protocol,
                            segment,
                            Some(sent.ies),
                            Within::Ies(Some(sent)),
                        );
                    }
                    let names = listed(names);
                    Err(no_member(
                        segment,
                        format!("{segment} is no member of {}, which has {names}", ty.name),
                    ))
                }
                Kind::Choice {
                    names,
                    alternatives,
                    ..
                } => {
                    let found = (names.iter().zip(*alternatives))
                        .find(|(name, _)| same_name(name, segment));
                    let (_, field) = found.ok_or_else(|| {
                        let names = listed(names);
                        no_member(
                            segment,
                            format!(
                                "{segment} is no alternative of {}, which has {names}",
                                ty.name
                            ),
                        )
                    })?;
                    Ok(Place {
                        field: *field,
                        within: Within::Ie,
                        ie: None,
                    })
                }
                Kind::Alias {
                    field, form: None, ..
                } => next(
                    protocol,
                    Place {
                        field: *field,
                        ..place
                    },
                    segment,
                ),
                _ => Err(without_members(ty.name)),
            }
        }
        None => match place.field {
            Field::List(of, ..) if position => Ok(Place {
                field: *of,
                within: Within::Ie,
                ie: None,
            }),
            Field::List(..) => Err(told(no_position(segment))),
            _ => Err(without_members(named(&place.field))),
        },
    }
}

/// The place of the member `name` of a value of the type that the bindings name `of`,
/// whose field is `field`: a transfer is the value that its octets contain, and the IEs
/// of a container those of the set of the transfer or of the extensions of the type.
fn member(protocol: &'static Protocol, of: &'static str, name: &str, field: &Field) -> Place {
    let containers = protocol.containers;
    let at = match *field {
        Field::Named(row) => Some(usize::from(row)),
        _ => None,
    };
    let within = match at {
        Some(at) if Some(at) == containers.ies => Within::Ies(protocol.transfer(of)),
        Some(at) if Some(at) == containers.extensions => Within::Extensions(of),
        _ => Within::Ie,
    };
    let field = match protocol.transfer_fields.contains(&name) {
        true => match (protocol.transfer_typed)(name) {
            Ok(typed) => Field::Named((typed.row)() as u16),
            Err(_) => *field,
        },
        false => *field,
    };
    Place {
        field,
        within,
        ie: None,
    }
}

/// What the value at `place` is.
fn described(protocol: &'static Protocol, rows: &[&'static Takes], place: Place) -> At {
    let row = match place.field {
        Field::Named(row) => Some(usize::from(row)),
        _ => None,
    };
    let (name, takes) = match row {
        Some(row) => (protocol.schema[row].name, *rows[row]),
        None => (
            named(&place.field),
            super::takes::field(protocol, rows, &place.field),
        ),
    };
    let ies = match place.within {
        Within::Ies(sent) => sent.map(|sent| sent.ies),
        Within::Extensions(extended) => protocol.extension_set(extended),
        // A transfer holds the IEs of its set.
        Within::Ie => row
            .and_then(|row| protocol.transfer(protocol.schema[row].rust))
            .map(|sent: Sent| sent.ies),
    };
    At {
        name,
        ie: place.ie,
        takes,
        ies,
        field: place.field,
        within: place.within,
    }
}

/// What a field of no name is, as ASN.1 writes it.
fn named(field: &Field) -> &'static str {
    match field {
        Field::Boolean => "BOOLEAN",
        Field::Null => "NULL",
        Field::Unsigned(..) | Field::Signed(..) => "INTEGER",
        Field::OctetArray(_) | Field::Octets(..) => "OCTET STRING",
        Field::Open => "an open type",
        Field::Bits(..) | Field::BitString(..) => "BIT STRING",
        Field::Text(..) => "a character string",
        Field::ObjectIdentifier => "OBJECT IDENTIFIER",
        Field::Named(_) => "a type",
        Field::List(..) => "SEQUENCE OF",
    }
}

/// Names with a comma between them.
fn listed(names: &[&str]) -> String {
    names.join(", ")
}
