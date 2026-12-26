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

//! What the bindings of the application protocols of 3GPP share with the `inspect`
//! feature: the tree of a PDU, the paths into it, read against the types and the object
//! sets of the protocol on the engine of `oxirush_utils::tree`, and the view that the
//! tree is decoded and encoded through, which keeps the octets received.
//!
//! A protocol crate gives its tables, which its generator writes, as a [`Protocol`],
//! and its own calls take it: `select`, `check_path`, `enumerated_at`, `paths`, `set`,
//! `remove`, `insert` and `open` of `oxirush-ngap` and of `oxirush-s1ap` are these
//! functions with the tables of the protocol. The root is short for the IEs of the
//! message, and an IE goes by its name, its position or `@id=N` to its value, as the IEs
//! of a NAS message do; the IEs of a container go by name in its place.
//!
//! It is the plumbing of the generated crates, which takes their tables as they are
//! written today: hidden from the documentation, and no part of the API that a version
//! number of this crate promises. A program calls the functions of oxirush-ngap and of
//! oxirush-s1ap, which are.

mod at;
pub mod hashed;
mod kinds;
mod paths;
pub mod schema;
mod takes;
mod trees;
mod views;

use alloc::vec::Vec;
use oxirush_utils::tree::Value;

use crate::{Error, ErrorKind};

pub use crate::json::Form;
pub use at::{At, Ies, at, tree_at};
pub use hashed::Hashed;
pub use kinds::kinds;
pub use paths::{listed_ies, named_ies};
pub use takes::takes;
pub use trees::{check_path, enumerated_at, insert, open, paths, remove, select, set};
pub use views::{
    Parts, message_in_one_pass, tree, tree_of_ie, tree_of_jer, tree_parts, tree_with_ie_alone,
};

/// What a type of a protocol makes of octets: the JSON form of their value, whether that
/// value encodes back to them, and why a reader that takes the one encoding of X.691
/// alone refuses them. The value does not encode back to octets that hold what a later
/// version of the type adds, which the value has no place for, nor to octets in another
/// form than the canonical one, which that reader refuses.
pub type Decoded = (Value, bool, Option<Error>);

/// The functions of a type of a protocol: the JSON form of the value that octets are,
/// and the octets of the value that a JSON form writes.
#[derive(Clone, Copy)]
pub struct Typed {
    /// The JSON form of the value of the type that the octets are, and whether that
    /// value encodes back to them.
    pub decode: fn(&[u8]) -> Result<Decoded, Error>,
    /// The octets of the value of the type that the JSON form writes.
    pub encode: fn(&Value) -> Result<Vec<u8>, Error>,
    /// The row of the type in the table of the types of the protocol.
    pub row: fn() -> usize,
}

/// A message of a protocol, as its tables have it: its object set, the functions of its
/// type, and the path of its type in the bindings.
pub type Message = (&'static crate::ObjectSet, fn() -> Typed, &'static str);

/// The IEs that the extension container of each type may hold: the name of the type in
/// the bindings, and the identifier, the criticality and the presence of each IE of its
/// extension set.
pub type ExtensionSets = &'static [(
    &'static str,
    &'static [(u16, crate::Criticality, crate::Presence)],
)];

/// A transfer of protocol IEs of a protocol, as its tables have it: the name that ASN.1
/// gives it, the name of its type in the bindings, and the IEs of its object set.
pub type Transfer = (
    &'static str,
    &'static str,
    &'static [(u16, crate::Criticality, crate::Presence)],
);

/// The tables of an application protocol that the paths read, which its generator
/// writes from the ASN.1 of the specification. Each list is in the order that its
/// documentation says, which the lookups take.
pub struct Protocol {
    /// The name of the protocol: `NGAP`.
    pub name: &'static str,
    /// The first segment of the paths into the IEs of the message of a PDU: `ngap`.
    pub root: &'static str,
    /// The table of the types, which the trees are read and written with.
    pub schema: &'static [schema::Type],
    /// The messages.
    pub messages: &'static [Message],
    /// The identifier of each IE with the name that ASN.1 gives it after `id-`, in the
    /// order of the identifiers.
    pub ie_names: &'static [(u16, &'static str)],
    /// The index in `ie_names` of each identifier, which `schema::ie_index` makes.
    pub ie_index: &'static [u16],
    /// The rows of the containers of IEs in `schema`, which `schema::containers` makes.
    pub containers: schema::Containers,
    /// The path of the type of each IE that has one type, and that of the type that its
    /// octets contain, which is empty for octets that contain none.
    pub ie_types: &'static [(u16, &'static str, &'static str)],
    /// The IEs of an extension container that have the type which the type that they
    /// extend gives them: the identifier, the name of the type that is extended and the
    /// path of the type that the IE has there.
    pub extension_types: &'static [(u16, &'static str, &'static str)],
    /// The IEs that the extension container of each type may hold, by the name of the
    /// type in the bindings, in the order of the names: its extension set.
    pub extension_sets: ExtensionSets,
    /// The IEs whose octets may carry a type that the specification names and the
    /// ASN.1 does not: the identifier, the name that ASN.1 gives the type, and its path.
    pub carried: &'static [(u16, &'static str, &'static str)],
    /// The IEs whose octets may carry a type of another protocol, as a handover to
    /// another system has them: the identifier, the name that the other protocol gives
    /// the type, which it carries itself, and the name of that protocol. The tables of
    /// the other protocol read and write the type, once it is [registered](register).
    pub foreign: &'static [(u16, &'static str, &'static str)],
    /// The criticality that ASN.1 assigns to each IE that a value holds alone, in a
    /// single container.
    pub item_criticalities: &'static [(u16, crate::Criticality)],
    /// The identifiers of the IEs whose type holds a key: an error shows nothing of what a
    /// tree writes for one.
    pub keys: &'static [u16],
    /// The object set of the items of each list of single containers, by the name of its
    /// type in the bindings.
    pub lists: &'static [(&'static str, &'static crate::protocol::__ItemSet)],
    /// The transfers of protocol IEs, each with its object set.
    pub transfers: &'static [Transfer],
    /// The identifier of the IE of a name, however the name is written: the protocol
    /// keeps the index that it reads, made once.
    pub ie_id: fn(&str) -> Option<u16>,
    /// What a type is, by its name in the bindings: each SEQUENCE with its members and
    /// each CHOICE with its alternatives, by the names that ASN.1 gives them, and each
    /// type that is a list or a bit string whose size varies, as `kinds` makes them
    /// from the table of the types. The protocol keeps the index that it reads, made
    /// once.
    pub kind_of: fn(&str) -> Option<&'static Kind>,
    /// The names of the values of the ENUMERATED that the bindings name so, as the
    /// specification spells them, in the order of their indexes in PER.
    pub enumerated: fn(&str) -> Option<&'static [&'static str]>,
    /// The functions of the type of each IE that has one type, by its identifier: an
    /// error that says why for one that has none.
    pub ie_typed: fn(u16) -> Result<Typed, Error>,
    /// The functions of the type of an IE of an extension container where it extends
    /// the type that the bindings give this name; `None` for an IE that has its type
    /// whatever it extends.
    pub extension_typed: fn(u16, &str) -> Option<Typed>,
    /// The functions of the type that the octets of an IE contain, for an IE whose type
    /// is `OCTET STRING (CONTAINING ...)`.
    pub ie_contents: fn(u16) -> Option<Typed>,
    /// The readable form of each well-known type, by the name that the bindings give it,
    /// which its tree shows: what the JSON Encoding Rules write otherwise.
    pub type_form: fn(&str) -> Option<Form>,
    /// The members that hold a transfer: octets that contain a value of a type.
    pub transfer_fields: &'static [&'static str],
    /// The functions of the type that a transfer of a member contains; an error for a
    /// member that has several types, or none.
    pub transfer_typed: fn(&str) -> Result<Typed, Error>,
    /// The functions of a type that the octets of an IE may carry, by the name that
    /// ASN.1 gives it.
    pub carried_typed: fn(&str) -> Option<Typed>,
    /// The functions of the message of a procedure that the protocol does not have in
    /// that direction, which is read and written as what every message of the protocol
    /// but the private one is: a container of protocol IEs and nothing else.
    pub any_message: fn() -> Typed,
}

/// What a value of a tree is, as its ASN.1 type has it: what a path can select in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// A value that the tables do not describe: it has the members that the tree has.
    #[default]
    Unknown,
    /// The octets of a value that did not decode: nothing is selected in them.
    Undecoded,
    /// The tree of a PDU, of this message when the tables have it.
    Pdu(Option<Sent>),
    /// The message of a PDU.
    Message(Sent),
    /// The message of a procedure that the tables do not have: a container of IEs
    /// without an object set, which each message of a protocol but the private one is.
    AnyMessage,
    /// A value without members.
    Plain,
    /// The one value of the type NULL, which a CHOICE has as an alternative: `null`,
    /// which is a value at a place of this shape, where it is the absence of a value
    /// elsewhere.
    Null,
    /// A bit string whose size varies: its `value` and its `length`, unless the tree
    /// shows it as it is usually written.
    Bits,
    /// A SEQUENCE or a CHOICE, or a type that is a list or a bit string, by the name
    /// that the bindings give it. A name that `kind_of` does not know
    /// is that of a value without members: an ENUMERATED, which has its names.
    Named(&'static str),
    /// A list.
    List(&'static Shape),
    /// The IEs of a container: those of the object set of this message, or of a set
    /// that the tables do not have.
    Ies(Option<Sent>),
    /// The IEs of an extension container, which extends the type that the bindings give
    /// this name. No name: the tables do not say what the container extends.
    Extensions(&'static str),
    /// An IE of a container, of this identifier when the path says it.
    Ie(Option<u16>),
    /// An IE of an extension container, of this identifier when the path says it, where
    /// the container extends the type of this name.
    Extension(Option<u16>, &'static str),
    /// Octets that contain a value of the type of this name, which the view shows
    /// decoded beside them. No name: the octets have one of several types.
    Transfer(&'static str),
    /// The octets of the IE of this identifier, which may carry a type that the
    /// specification names and the ASN.1 does not. The view shows them as they are, or
    /// as the transfer of that type under its name, once they are written or opened so.
    Carrier(u16),
    /// Octets that carry the type of another protocol, by the name that that protocol
    /// gives it and its own name: the tables of that protocol read it, as the transfer
    /// that they carry it as.
    Foreign(&'static str, &'static str),
}

/// The protocols that a program registered.
#[cfg(feature = "std")]
static REGISTERED: std::sync::RwLock<Vec<&'static Protocol>> = std::sync::RwLock::new(Vec::new());

/// Register `protocol`, so that the trees and the paths of another protocol
/// read and write the types of `protocol` that the octets of its IEs carry, as its
/// [`foreign`](Protocol::foreign) IEs have them. A protocol that is registered again is
/// registered once. Without the feature `std`, which has the register, it does nothing.
pub fn register(protocol: &'static Protocol) {
    #[cfg(feature = "std")]
    {
        let mut registered = REGISTERED
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !registered.iter().any(|known| known.name == protocol.name) {
            registered.push(protocol);
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = protocol;
}

/// The registered protocol of the name `protocol`.
pub(crate) fn registered(protocol: &str) -> Option<&'static Protocol> {
    #[cfg(feature = "std")]
    {
        let registered = REGISTERED
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        registered
            .iter()
            .find(|known| known.name == protocol)
            .copied()
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = protocol;
        None
    }
}

/// The registered protocol `protocol`, whose type `name` the octets of an IE carry, or
/// the error that says which call registers it.
pub(crate) fn foreign(name: &str, protocol: &str) -> Result<&'static Protocol, Error> {
    if let Some(found) = registered(protocol) {
        return Ok(found);
    }
    Err(Error::new(
        ErrorKind::Value,
        alloc::format!(
            "{name} is a type of {protocol}: call oxirush_{}::inspect::register() once, and its \
         tables read and write it",
            protocol.to_ascii_lowercase()
        ),
    ))
}

/// Returns the raw octets of a contained type in either spelling.
pub(crate) fn octets_of(value: &Value) -> Option<&Value> {
    match value.as_object() {
        Some(members) if members.len() == 1 => members.get("octets"),
        Some(_) => None,
        None => value.is_string().then_some(value),
    }
}

impl Protocol {
    /// Whether the octets of the IE `id` may carry a type, of this protocol or of
    /// another.
    pub(crate) fn carries(&self, id: u16) -> bool {
        let own = self.carried.iter().map(|(carrier, ..)| carrier);
        let other = self.foreign.iter().map(|(carrier, ..)| carrier);
        own.chain(other).any(|carrier| *carrier == id)
    }

    /// The type of another protocol that ASN.1 names `name` and the octets of an IE of
    /// this one may carry, with the name of that protocol.
    pub(crate) fn foreign_type(&self, name: &str) -> Option<(&'static str, &'static str)> {
        let mut foreign = self.foreign.iter();
        let found = foreign.find(|(_, known, _)| same_name(known, name));
        found.map(|(_, known, protocol)| (*known, *protocol))
    }

    /// The functions of a type that the octets of an IE may carry, by the name that
    /// ASN.1 gives it: one of this protocol, or one of another that is registered.
    pub(crate) fn carried_or_foreign(&self, name: &str) -> Option<Typed> {
        (self.carried_typed)(name).or_else(|| {
            let (name, protocol) = self.foreign_type(name)?;
            (foreign(name, protocol).ok()?.carried_typed)(name)
        })
    }
}

/// A message, as the paths need it: the name that ASN.1 gives it, the path of its type
/// in the bindings, and the IEs of its object set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sent {
    pub(crate) name: &'static str,
    pub(crate) ty: &'static str,
    pub(crate) ies: &'static [(u16, crate::Criticality, crate::Presence)],
}

impl Sent {
    /// The message as its tables have it.
    pub(crate) fn of((set, _, ty): &Message) -> Self {
        Self {
            name: set.name,
            ty,
            ies: set.ies.unwrap_or_default(),
        }
    }
}

/// A member of a SEQUENCE or an alternative of a CHOICE: the name that ASN.1 gives it,
/// the shape of its value, and whether a value may be without it.
pub type Member = (&'static str, Shape, bool);

/// What a type is, as the paths read it: what `kinds` makes of a row of the table of
/// the types.
#[derive(Debug)]
pub enum Kind {
    /// A SEQUENCE, with its members.
    Sequence(&'static [Member]),
    /// A CHOICE, with its alternatives.
    Choice(&'static [Member]),
    /// A type that is a list, a bit string, or another type.
    Is(Shape),
}

/// The IE of a message that `path`, a path of the tree of a PDU of `protocol`, names
/// after the root, by its name: `None` for a path that names none by its name, as `*`, a
/// position, `-`, an identifier (`@id=N`), or a path of no message. [`tree_of_ie`] of
/// that IE is the tree in which the path selects and edits as in the tree of the PDU.
pub fn named_ie<'p>(protocol: &Protocol, path: &'p oxirush_utils::tree::Path) -> Option<&'p str> {
    match path.segments() {
        [root, ie, ..]
            if same_name(root, protocol.root)
                && !matches!(ie.as_str(), "*" | "-")
                && !ie.starts_with("@id=")
                && oxirush_utils::tree::position(ie).is_none() =>
        {
            Some(ie)
        }
        _ => None,
    }
}

/// Whether two names are the same: they have the same letters and digits, whatever their
/// case and whatever is between them. A name without a letter or a digit is no name.
pub fn same_name(a: &str, b: &str) -> bool {
    oxirush_utils::tree::same_name(a, b)
}

/// The last segment of the path of a type in the bindings, without the lifetime after
/// it: its name.
pub fn type_name(path: &'static str) -> &'static str {
    let name = path.rsplit(':').next().unwrap_or(path);
    name.split('<').next().unwrap_or(name).trim()
}
