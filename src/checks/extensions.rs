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

//! Makes a tree of a message for each extension of the specification, for a test of the
//! criticality of each.
//!
//! The way from a message to a type that has extensions is the shortest one that the tables
//! have. Everything beside it is as small as it can be.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use oxirush_utils::tree::{Map, Value, alternative};

use super::generated::{Choices, Made, entry};
use crate::Criticality;
use crate::inspect::schema::{Field, Kind};
use crate::inspect::{Message, Protocol};

/// The name of an extension that no type has.
const UNKNOWN: &str = "65000";

/// A message with one extension.
pub struct Extended {
    /// The tree of the message, without the criticality of the extension.
    pub tree: Value,
    /// The criticality of the extension set. `None` for an extension that the type does not
    /// have.
    pub assigned: Option<Criticality>,
    /// The name of the type in the bindings and the name of the extension.
    pub of: (&'static str, &'static str),
    /// The path of the octets to open in a tree that was read, for a value that another
    /// type of the protocol contains.
    pub opens: Option<String>,
}

impl Extended {
    /// The tree with the criticality of the extension.
    pub fn with(&self, criticality: Criticality) -> Value {
        let (mut tree, mut at) = (self.tree.clone(), Vec::new());
        assert!(innermost(&tree, self.of.1, &mut at), "no {}", self.of.1);
        let mut entry = &mut tree;
        for position in at {
            entry = match entry {
                Value::Array(entries) => &mut entries[position],
                Value::Object(members) => members.iter_mut().nth(position).expect("a member").1,
                _ => panic!("a value holds nothing"),
            };
        }
        let entry = entry.as_object_mut().expect("an entry");
        entry.insert("criticality", criticality.name());
        tree
    }
}

/// Adds to `at` the way to the innermost extension of this name in `value`, as the position of
/// each member and entry.
fn innermost(value: &Value, name: &str, at: &mut Vec<usize>) -> bool {
    let mut inside = |value: &Value, position| {
        at.push(position);
        let found = innermost(value, name, at);
        if !found {
            at.pop();
        }
        found
    };
    match value {
        Value::Array(entries) => {
            let mut entries = entries.iter().enumerate();
            entries.any(|(position, entry)| inside(entry, position))
        }
        Value::Object(members) => {
            let mut inner = members.iter().enumerate();
            if inner.any(|(position, (_, value))| inside(value, position)) {
                return true;
            }
            let extension = members.iter().position(|(member, value)| {
                let entry = value.as_array().and_then(|entries| entries.first());
                member.starts_with("iE-Extension")
                    && entry.is_some_and(|entry| entry.get(name).is_some())
            });
            at.extend(
                extension
                    .map(|position| [position, 0])
                    .into_iter()
                    .flatten(),
            );
            extension.is_some()
        }
        _ => false,
    }
}

/// How a value is reached from another one: the member or the alternative, and the IE of a
/// container in it.
#[derive(Clone, Copy)]
struct Step {
    row: usize,
    member: usize,
    ie: Option<u16>,
}

/// How a type is reached.
#[derive(Clone, Copy)]
enum Origin {
    /// As the IE of a message. The octets of the IE may carry the type by this name.
    Message(&'static Message, u16, Option<&'static str>),
    Value(Step),
}

/// The messages with each extension of each type that has extensions, and for each of these
/// types a message with an extension that it does not have.
///
/// A type that no other one has is in no message. `PeriodicityList` of TS 38.413 is one.
pub fn each(protocol: &'static Protocol) -> Vec<Extended> {
    let ways = ways(protocol);
    let mut each = Vec::new();
    for (extended, set) in protocol.extension_sets {
        let row = protocol.schema.iter().position(|ty| ty.rust == *extended);
        let row = row.expect("a type of the table");
        if ways[row].is_none() {
            let mut rows = 0..protocol.schema.len();
            let of = rows.find(|of| inside(protocol, *of).iter().any(|(held, ..)| *held == row));
            let of = of.map(|of| protocol.schema[of].rust);
            assert_eq!(of, None, "no message has {extended}");
            continue;
        }
        let mut made = Way {
            made: Made {
                protocol,
                choices: &mut Choices::new(&[]),
            },
            ways: &ways,
        };
        for (id, criticality, _) in *set {
            let name = made.made.name(*id);
            let value = made.made.extension(*id, extended, 0);
            each.push(made.message(row, (extended, name), value, Some(*criticality)));
        }
        let octets = alternative("octets", Value::from("00"));
        each.push(made.message(row, (extended, UNKNOWN), octets, None));
    }
    each
}

/// The shortest way to each row of the types from a message.
fn ways(protocol: &'static Protocol) -> Vec<Option<Origin>> {
    let mut ways = alloc::vec![None; protocol.schema.len()];
    let mut next = Vec::new();
    let mut reach = |row: usize, from, next: &mut Vec<usize>| {
        if ways[row].is_none() {
            ways[row] = Some(from);
            next.push(row);
        }
    };
    for message in protocol.messages {
        for (id, ..) in message.0.ies.into_iter().flatten() {
            if let Some(row) = of_ie(protocol, *id, "") {
                reach(row, Origin::Message(message, *id, None), &mut next);
            }
            for (_, name, _) in protocol.carried.iter().filter(|(of, ..)| of == id) {
                if let Some(typed) = (protocol.carried_typed)(name) {
                    let from = Origin::Message(message, *id, Some(name));
                    reach((typed.row)(), from, &mut next);
                }
            }
        }
    }
    while !next.is_empty() {
        for row in core::mem::take(&mut next) {
            for (to, member, ie) in inside(protocol, row) {
                reach(to, Origin::Value(Step { row, member, ie }), &mut next);
            }
        }
    }
    ways
}

/// The row of the value of the IE `id`, or of what its octets contain, where it extends the
/// type `extended`.
fn of_ie(protocol: &'static Protocol, id: u16, extended: &str) -> Option<usize> {
    let typed = (protocol.extension_typed)(id, extended)
        .or_else(|| (protocol.ie_contents)(id))
        .or_else(|| (protocol.ie_typed)(id).ok())?;
    Some((typed.row)())
}

/// The rows of the values that a value of the row `row` can hold, each with its member and
/// its IE.
fn inside(protocol: &'static Protocol, row: usize) -> Vec<(usize, usize, Option<u16>)> {
    let ty = &protocol.schema[row];
    let containers = protocol.containers;
    let list = protocol.lists.iter().find(|(name, _)| *name == ty.rust);
    if let Some((_, set)) = list {
        let item = of_ie(protocol, set.id, "");
        return item
            .map(|item| (item, 0, Some(set.id)))
            .into_iter()
            .collect();
    }
    let (names, fields): (&[&str], Vec<&Field>) = match &ty.kind {
        Kind::Sequence { names, members, .. } => {
            (names, members.iter().map(|member| &member.ty).collect())
        }
        Kind::Choice {
            names,
            alternatives,
            ..
        } => (names, alternatives.iter().collect()),
        Kind::Alias { field, .. } => (&[""], alloc::vec![field]),
        Kind::Enumerated { .. } => return Vec::new(),
    };
    let mut rows = Vec::new();
    for (member, (name, field)) in names.iter().zip(fields).enumerate() {
        let mut ies = |ids: &mut dyn Iterator<Item = u16>, extended| {
            for id in ids {
                rows.extend(of_ie(protocol, id, extended).map(|row| (row, member, Some(id))));
            }
        };
        match held(field) {
            Some(at) if Some(at) == containers.ies => {
                let transfers = protocol.transfers.iter();
                let mut sets = transfers.filter(|(_, rust, _)| *rust == ty.rust);
                let set = sets.next().map_or(&[][..], |(.., set)| set);
                ies(&mut set.iter().map(|(id, ..)| *id), "");
            }
            Some(at) if Some(at) == containers.extensions => {
                let set = protocol.extension_set(ty.rust).unwrap_or_default();
                ies(&mut set.iter().map(|(id, ..)| *id), ty.rust);
            }
            // The tables do not have the IEs of a CHOICE: any IE of one type.
            Some(at) if Some(at) == containers.field => {
                ies(&mut protocol.ie_types.iter().map(|(id, ..)| *id), "");
            }
            Some(at) => rows.push((at, member, None)),
            None if protocol.transfer_fields.contains(name) => {
                let typed = (protocol.transfer_typed)(name).ok();
                rows.extend(typed.map(|typed| ((typed.row)(), member, None)));
            }
            None => {}
        }
    }
    rows
}

/// The row that a field has as its value or as its items.
fn held(field: &Field) -> Option<usize> {
    match field {
        Field::Named(at) => Some(usize::from(*at)),
        Field::List(of, ..) => held(of),
        _ => None,
    }
}

struct Way<'m, 'o> {
    made: Made<'m, 'o>,
    ways: &'m [Option<Origin>],
}

impl Way<'_, '_> {
    /// The message that has a value of the row `row` with the extension `of.1`.
    fn message(
        &mut self,
        row: usize,
        of: (&'static str, &'static str),
        value: Value,
        assigned: Option<Criticality>,
    ) -> Extended {
        let protocol = self.made.protocol;
        let extensions = Value::Array(alloc::vec![entry(of.1, value, None)]);
        let container = protocol.containers.extensions;
        let mut value = match &protocol.schema[row].kind {
            Kind::Sequence { members, .. } => {
                let mut fields = members.iter().map(|member| held(&member.ty));
                let member = fields.position(|field| field == container);
                self.with_member(row, member.expect("an extension container"), extensions)
            }
            _ => panic!("{} is no SEQUENCE", of.0),
        };
        let mut at = row;
        loop {
            match self.ways[at].expect("a way") {
                Origin::Value(step) => {
                    value = self.holding(step, value);
                    at = step.row;
                }
                Origin::Message(message, id, carried) => {
                    let name = self.made.name(id);
                    let opens =
                        carried.map(|carried| format!("/{}/{name}/{carried}", protocol.root));
                    if let Some(carried) = carried {
                        value = alternative(carried, value);
                    }
                    let mut tree = Map::new();
                    tree.push("message", message.0.name);
                    let set = message.0.ies.unwrap_or_default();
                    tree.push("ies", self.ies(set, id, value));
                    return Extended {
                        tree: Value::Object(tree),
                        assigned,
                        of,
                        opens,
                    };
                }
            }
        }
    }

    /// The mandatory IEs of an object set, and `value` as the IE `with`.
    fn ies(
        &mut self,
        set: &[(u16, Criticality, crate::Presence)],
        with: u16,
        value: Value,
    ) -> Value {
        let mut value = Some(value);
        let mut ies = Vec::new();
        for (id, _, presence) in set {
            let value = match *id == with {
                true => value.take(),
                false if *presence == crate::Presence::Mandatory => self.made.ie(*id, 0),
                false => None,
            };
            ies.extend(value.map(|value| entry(self.made.name(*id), value, None)));
        }
        Value::Array(ies)
    }

    /// The smallest value of the SEQUENCE `row` with `value` as its member `member`.
    fn with_member(&mut self, row: usize, member: usize, value: Value) -> Value {
        let Kind::Sequence { names, .. } = &self.made.protocol.schema[row].kind else {
            panic!("a member of no SEQUENCE");
        };
        let mut smallest = self.made.row(row, 0);
        let smallest = smallest.as_object_mut().expect("the members");
        let mut value = Some(value);
        let mut tree = Map::new();
        for (at, name) in names.iter().enumerate() {
            let kept = smallest.shift_remove(name);
            if let Some(value) = value.take_if(|_| at == member).or(kept) {
                tree.push(*name, value);
            }
        }
        Value::Object(tree)
    }

    /// The smallest value of the row of `step` that holds `value` where `step` says.
    fn holding(&mut self, step: Step, value: Value) -> Value {
        let protocol = self.made.protocol;
        let ty = &protocol.schema[step.row];
        let containers = protocol.containers;
        let list = protocol.lists.iter().find(|(name, _)| *name == ty.rust);
        if let Some((_, set)) = list {
            let assigned = self.made.assigned(set.id);
            let criticality = Some(set.criticality).filter(|known| Some(*known) != assigned);
            let mut items = alloc::vec![entry(self.made.name(set.id), value, criticality)];
            while items.len() < set.size.0 {
                items.push(items[0].clone());
            }
            return Value::Array(items);
        }
        let field = match &ty.kind {
            Kind::Sequence { members, .. } => members[step.member].ty,
            Kind::Choice { alternatives, .. } => alternatives[step.member],
            Kind::Alias { field, .. } => *field,
            Kind::Enumerated { .. } => panic!("{} holds nothing", ty.rust),
        };
        let value = match (step.ie, held(&field)) {
            (Some(id), row) if row == containers.ies => {
                let mut transfers = protocol.transfers.iter();
                let transfer = transfers.find(|(_, rust, _)| *rust == ty.rust);
                let (.., set) = transfer.expect("the object set of a transfer");
                self.ies(set, id, value)
            }
            (Some(id), row) if row == containers.extensions => {
                Value::Array(alloc::vec![entry(self.made.name(id), value, None)])
            }
            (Some(id), _) => {
                let criticality = match self.made.assigned(id) {
                    Some(_) => None,
                    None => Some(Criticality::Ignore),
                };
                entry(self.made.name(id), value, criticality)
            }
            (None, _) => self.list(&field, value),
        };
        match &ty.kind {
            Kind::Sequence { .. } => self.with_member(step.row, step.member, value),
            Kind::Choice { names, .. } => alternative(names[step.member], value),
            _ => value,
        }
    }

    /// `value` as a value of `field`: itself, or the items of a list.
    fn list(&mut self, field: &Field, value: Value) -> Value {
        let Field::List(of, lower, _) = field else {
            return value;
        };
        let mut items = alloc::vec![self.list(of, value)];
        while items.len() < *lower {
            items.push(items[0].clone());
        }
        Value::Array(items)
    }
}
