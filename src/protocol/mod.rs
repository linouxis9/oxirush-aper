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

//! The common part of the 3GPP application protocols in aligned PER, such as NGAP
//! (TS 38.413) and S1AP (TS 36.413).
//!
//! A PDU contains the message of a procedure. The message is a list of information
//! elements (IEs). An IE has an identifier, a criticality and a value. The criticality
//! says what a receiver does if it does not know the IE.
//!
//! The specification gives each message an object set: the IEs that it can have, with
//! their criticality and whether they are mandatory.
//!
//! # Traits
//!
//! The generated code of a protocol crate implements them:
//!
//! | Trait | Implemented by |
//! |---|---|
//! | [`Protocol`] | A marker type for the protocol, such as `oxirush_ngap::Ngap` |
//! | [`Pdu`] | The PDU |
//! | [`Message`] | Each message |
//! | [`Transfer`] | Each octet string that contains IEs |
//! | [`Container`] | Messages and transfers |
//! | [`Field`] | An IE in a message, not decoded |
//! | [`Ie`] | A marker type for each IE, such as `ie::Cause` |
//! | [`List`] | The marker types of the IEs that are lists of IEs |
//!
//! # Reading IEs
//!
//! `ie::<T>()`, `opt_ie::<T>()` and `ies::<T>()` of a PDU or a message decode only the
//! IE `T`. `items::<L>()` decodes the items of a list one by one. The iterators are
//! [`Ies`] and [`Items`].
//!
//! # Checking a PDU
//!
//! - [`check`] compares a PDU with its specification, and decodes each IE that the
//!   message can have.
//! - [`check_structure`] does not decode the values. Use it if your program reads only
//!   some IEs.
//! - [`check_transfer`] and [`check_transfer_structure`] check a transfer.

mod address;
mod build;
mod errors;
mod macros;
mod paths;
mod pdu;
mod read;

pub use address::__ip_addresses;
pub use build::{
    __Message, __assigned, __items_of, __message_of_protocol_ies, __pdu_of, __put_ie, __set_ie,
};
pub use errors::{__missing_ie, __missing_ie_of_pdu, __undecodable_ie, __wrong_message};
pub use pdu::{
    __Lists, __deviating, check, check_structure, check_transfer, check_transfer_structure,
    holds_key, message_octets, of_message, protocol_ies, put_ie, set_protocol_ies,
};
pub use read::{
    __Entry, __Holds, __Source, __Walk, __items_of_list, __pdu_holds, __read_items, __usual_pdu,
    Ies, Items, Source, items_of_fields,
};

use crate::check::Diagnostics;
use crate::{AsnType, Decode, Encode, Error, Faults, Octets, Reader, Writer};

/// What a receiver does with an IE or a procedure that it does not know.
///
/// `Display` and the trees show the name in ASN.1, such as `reject`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Criticality {
    /// Reject the procedure.
    Reject,
    /// Ignore the IE or the procedure.
    Ignore,
    /// Ignore the IE or the procedure, and notify the sender.
    Notify,
}

impl Criticality {
    /// The three values, in the order of the ASN.1.
    pub const ALL: [Self; 3] = [Self::Reject, Self::Ignore, Self::Notify];
    /// Their names, in the same order.
    pub const NAMES: [&'static str; 3] = ["reject", "ignore", "notify"];

    /// Returns the name in ASN.1: `reject`, `ignore` or `notify`.
    pub const fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

impl core::fmt::Display for Criticality {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.name())
    }
}

impl AsnType for Criticality {
    const NAME: &'static str = "Criticality";
}

impl<'a> Decode<'a> for Criticality {
    #[inline]
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        Ok(Self::ALL[reader.index(3, 0, false)? as usize])
    }
}

impl Encode for Criticality {
    #[inline]
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        writer.index(*self as u64, 3, false);
        Ok(())
    }
}

// The tree is the name.
#[cfg(feature = "tree")]
impl crate::json::Tree for Criticality {
    const NAME: &'static str = "Criticality";

    fn to_tree(&self) -> crate::json::Value {
        crate::json::text(self.name())
    }

    fn from_tree(
        value: &crate::json::Value,
        reading: &mut crate::json::Reading,
    ) -> Result<Self, crate::json::Refused> {
        Ok(Self::ALL[reading.named(value, &Self::NAMES)?])
    }
}

/// Whether a message must have an IE.
///
/// `Display` and the trees show the name in ASN.1, such as `mandatory`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Presence {
    /// The message may have the IE.
    Optional,
    /// The message has the IE under a condition, which is in the text of the
    /// specification.
    Conditional,
    /// The message must have the IE.
    Mandatory,
}

impl Presence {
    /// The three values, in the order of the ASN.1.
    pub const ALL: [Self; 3] = [Self::Optional, Self::Conditional, Self::Mandatory];
    /// Their names, in the same order.
    pub const NAMES: [&'static str; 3] = ["optional", "conditional", "mandatory"];

    /// Returns the name in ASN.1: `optional`, `conditional` or `mandatory`.
    pub const fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

impl core::fmt::Display for Presence {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.name())
    }
}

impl AsnType for Presence {
    const NAME: &'static str = "Presence";
}

impl<'a> Decode<'a> for Presence {
    #[inline]
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        Ok(Self::ALL[reader.index(3, 0, false)? as usize])
    }
}

impl Encode for Presence {
    #[inline]
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        writer.index(*self as u64, 3, false);
        Ok(())
    }
}

// The tree is the name.
#[cfg(feature = "tree")]
impl crate::json::Tree for Presence {
    const NAME: &'static str = "Presence";

    fn to_tree(&self) -> crate::json::Value {
        crate::json::text(self.name())
    }

    fn from_tree(
        value: &crate::json::Value,
        reading: &mut crate::json::Reading,
    ) -> Result<Self, crate::json::Refused> {
        Ok(Self::ALL[reading.named(value, &Self::NAMES)?])
    }
}

/// Whether a PDU starts a procedure or ends it.
///
/// `Display` and the trees show the name in ASN.1, such as `InitiatingMessage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The PDU starts the procedure.
    Initiating,
    /// The PDU ends the procedure with success.
    Successful,
    /// The PDU ends the procedure with a failure.
    Unsuccessful,
}

impl Direction {
    /// The three directions, in the order of the ASN.1.
    pub const ALL: [Self; 3] = [Self::Initiating, Self::Successful, Self::Unsuccessful];

    /// Returns the name in ASN.1: `InitiatingMessage`, `SuccessfulOutcome` or
    /// `UnsuccessfulOutcome`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Initiating => "InitiatingMessage",
            Self::Successful => "SuccessfulOutcome",
            Self::Unsuccessful => "UnsuccessfulOutcome",
        }
    }

    /// Returns the direction with this [`name`](Self::name).
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|direction| direction.name() == name)
    }
}

impl core::fmt::Display for Direction {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A protocol: the marker type `oxirush_ngap::Ngap` or `oxirush_s1ap::S1ap`.
pub trait Protocol: Diagnostics + Copy + core::fmt::Debug + 'static {
    /// The name of the protocol, such as `NGAP`.
    const NAME: &'static str;
    /// The PDU, which borrows its octets.
    type Pdu<'a>: Pdu<'a, Protocol = Self>;
    /// An IE in a message, not decoded: `ProtocolIEField`.
    type Field<'a>: Field<'a, Protocol = Self>;
    // The object set of each message.
    #[doc(hidden)]
    const __OBJECT_SETS: &'static [ObjectSet];
    // The index in `__OBJECT_SETS`, by direction and procedure code.
    #[doc(hidden)]
    const __OBJECT_SET_INDEX: &'static [[u16; 256]; 3];
    // The identifier and the name of each IE, sorted by identifier.
    #[doc(hidden)]
    const __IE_NAMES: &'static [(u16, &'static str)];
    // The identifiers of the IEs that contain a key.
    #[doc(hidden)]
    const __KEY_IES: &'static [u16];
    /// Decodes `octets` as the IE `id`, and returns what is wrong with them:
    ///
    /// - the error of an encoding that refuses a value outside the root of a constraint
    /// - the faults of the encoding
    ///
    /// For an extension, `extended` names the type that assigns the IE its type.
    /// Returns `None` if the registry has no matching type.
    #[doc(hidden)]
    #[allow(clippy::type_complexity)]
    fn __decodes<'a>(
        id: u16,
        extended: Option<&str>,
        octets: &'a [u8],
        lists: &'a mut __Lists,
    ) -> Option<Result<(Option<Error>, Faults), Error>>;
}

/// A message of the specification, with the IEs that it can have.
///
/// The marker type of a protocol finds them:
/// `Ngap::object_set(Direction::Initiating, 42)` returns the UE CONTEXT RELEASE REQUEST.
#[derive(Debug, PartialEq, Eq)]
pub struct ObjectSet {
    /// The direction of the message.
    pub direction: Direction,
    /// The procedure code.
    pub procedure_code: u8,
    /// The name of the message in ASN.1.
    pub name: &'static str,
    /// The criticality of the procedure.
    pub criticality: Criticality,
    /// The identifier, the criticality and the presence of each IE, in the order of the
    /// specification. `None` for a private message, which has no protocol IEs.
    pub ies: Option<&'static [(u16, Criticality, Presence)]>,
}

/// Returns the message with this direction and procedure code.
#[doc(hidden)]
pub fn object_set<P: Protocol>(direction: Direction, code: u8) -> Option<&'static ObjectSet> {
    let at = P::__OBJECT_SET_INDEX[direction as usize][usize::from(code)];
    P::__OBJECT_SETS.get(usize::from(at))
}

/// Returns the message with this name. Only letters and digits are compared, without
/// case: `ue context release request` works too.
#[doc(hidden)]
pub fn object_set_named<P: Protocol>(name: &str) -> Option<&'static ObjectSet> {
    let letters = |name: &'_ str| {
        let letters = name.bytes().filter(u8::is_ascii_alphanumeric);
        letters
            .map(|letter| letter.to_ascii_lowercase())
            .collect::<alloc::vec::Vec<_>>()
    };
    let name = letters(name);
    P::__OBJECT_SETS
        .iter()
        .find(|set| letters(set.name) == name)
}

/// Returns the criticality that the specification gives a procedure.
#[doc(hidden)]
pub const fn __criticality_of(
    sets: &[ObjectSet],
    index: &[[u16; 256]; 3],
    direction: Direction,
    code: u8,
) -> Criticality {
    sets[index[direction as usize][code as usize] as usize].criticality
}

/// Makes the index of the object sets, by direction and procedure code. `u16::MAX` means
/// no message.
#[doc(hidden)]
pub const fn __object_set_index(sets: &[ObjectSet]) -> [[u16; 256]; 3] {
    let mut index = [[u16::MAX; 256]; 3];
    let mut at = 0;
    while at < sets.len() {
        let set = &sets[at];
        index[set.direction as usize][set.procedure_code as usize] = at as u16;
        at += 1;
    }
    index
}

/// Returns the name of an IE in ASN.1, without `id-`.
#[doc(hidden)]
pub fn name<P: Protocol>(id: u16) -> Option<&'static str> {
    let names = P::__IE_NAMES;
    let at = names.binary_search_by_key(&id, |(known, _)| *known);
    at.ok().map(|at| names[at].1)
}

/// The protocol of a PDU, a message, a transfer or an IE.
pub trait InProtocol {
    /// The protocol.
    type Protocol: Protocol;
}

// The criticality of the IE `id` in an object set.
const fn assigned_in(ies: &[(u16, Criticality, Presence)], id: u16) -> Option<Criticality> {
    // A `const fn` has no iterator.
    let mut at = 0;
    while at < ies.len() {
        if ies[at].0 == id {
            return Some(ies[at].1);
        }
        at += 1;
    }
    None
}

/// Returns the name of a type from its path, without modules and lifetime.
#[doc(hidden)]
pub fn __type_name(path: &'static str) -> &'static str {
    let name = path.rsplit(':').next().unwrap_or(path);
    name.split('<').next().unwrap_or(name).trim()
}

/// A PDU, which borrows its octets for `'a`.
pub trait Pdu<'a>: Decode<'a> + Encode + InProtocol + Sized {
    /// Returns the direction.
    fn direction(&self) -> Direction;
    /// Returns the procedure code.
    fn procedure_code(&self) -> u8;
    /// Returns the criticality.
    fn criticality(&self) -> Criticality;
    /// Returns the octets of the message.
    fn value(&self) -> &Octets<'a>;
    /// Replaces the octets of the message.
    #[doc(hidden)]
    fn __set_value(&mut self, value: Octets<'a>);
    /// Creates a PDU.
    #[doc(hidden)]
    fn __of(
        direction: Direction,
        procedure_code: u8,
        criticality: Criticality,
        value: Octets<'a>,
    ) -> Self;
}

/// An IE in a message, not decoded: `ProtocolIEField` of a protocol crate.
pub trait Field<'a>: Decode<'a> + Encode + InProtocol + Clone {
    /// Returns the identifier.
    fn id(&self) -> u16;
    /// Returns the criticality.
    fn criticality(&self) -> Criticality;
    /// Returns the octets of the value.
    fn value(&self) -> &Octets<'a>;
    /// Creates an IE.
    #[doc(hidden)]
    fn __new(id: u16, criticality: Criticality, value: Octets<'a>) -> Self;
}

/// A type that contains protocol IEs: a message or a transfer.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a list of IEs",
    label = "a message, or a transfer that is a list of IEs, is expected here",
    note = "expected a message, such as `UEContextReleaseRequest`, or a transfer that is a \
            list of IEs. For another transfer, use the fields of the struct"
)]
pub trait Container<'a>: Decode<'a> + Encode + AsnType + InProtocol {
    // False for a private message only.
    #[doc(hidden)]
    const __OF_PROTOCOL_IES: bool;
    // The object set. Empty for a private message.
    #[doc(hidden)]
    const __IES: &'static [(u16, Criticality, Presence)];
    /// Returns the IEs, in their order. A private message has none.
    #[doc(hidden)]
    fn __fields<'s>(&'s self) -> &'s [<Self::Protocol as Protocol>::Field<'s>];
    // What the macro that builds it returns: a PDU, or an octet string that contains it.
    #[doc(hidden)]
    type __Built;
    #[doc(hidden)]
    fn __built(octets: Octets<'static>) -> Self::__Built;
}

/// A message of the protocol, such as `UEContextReleaseRequest`.
///
/// [`AsnType::NAME`] is its name in ASN.1.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a message",
    label = "a message is expected here",
    note = "expected a message, such as `UEContextReleaseRequest`"
)]
pub trait Message<'a>: Container<'a> {
    /// The direction of its PDU.
    const DIRECTION: Direction;
    /// Its procedure code.
    const PROCEDURE_CODE: u8;
    /// The criticality that the specification gives its procedure.
    const CRITICALITY: Criticality;
}

/// An octet string that contains protocol IEs, such as
/// `PDUSessionResourceSetupRequestTransfer` of NGAP.
///
/// [`check_transfer`] compares one with its specification.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a transfer that is a list of IEs",
    label = "a transfer that is a list of IEs is expected here",
    note = "expected a transfer such as `PDUSessionResourceSetupRequestTransfer` of NGAP"
)]
pub trait Transfer<'a>: Container<'a> {}

/// A marker type for an IE, such as `oxirush_ngap::ie::AMF_UE_NGAP_ID`.
///
/// `ie::<T>()`, `opt_ie::<T>()` and `ies::<T>()` of a PDU or a message take it.
pub trait Ie: Copy + core::fmt::Debug + 'static {
    /// The protocol of the IE.
    type Protocol: Protocol;
    /// The identifier of the IE.
    const ID: u16;
    /// The name of the IE in ASN.1 without `id-`, such as `AMF-UE-NGAP-ID`.
    const NAME: &'static str;
    /// The type of the value.
    type Value<'a>: Decode<'a> + Encode;

    /// Converts `value` to the type of this IE, such as a number to an `AMF_UE_NGAP_ID`.
    #[inline]
    fn value<'a>(value: impl Into<Self::Value<'a>>) -> Self::Value<'a> {
        value.into()
    }

    /// Creates an IE with this criticality.
    ///
    /// Use it for an IE that the message should not have, or with another criticality
    /// than in the specification. Otherwise, use [`field_of`](Self::field_of).
    ///
    /// # Errors
    ///
    /// `Encode`: the value does not encode.
    fn field<'a>(
        criticality: Criticality,
        value: impl Into<Self::Value<'a>>,
    ) -> Result<<Self::Protocol as Protocol>::Field<'static>, Error> {
        build::field::<Self::Protocol, _>(Self::ID, criticality, &value.into())
    }

    /// Creates an IE of the message or transfer `M`, with the criticality of the
    /// specification.
    ///
    /// If `M` cannot have this IE, `cargo build` refuses the call. `cargo check` does not.
    /// [`field`](Self::field) creates such an IE.
    ///
    /// # Errors
    ///
    /// `Encode`: the value does not encode.
    fn field_of<'m, 'a, M: Container<'m, Protocol = Self::Protocol>>(
        value: impl Into<Self::Value<'a>>,
    ) -> Result<<Self::Protocol as Protocol>::Field<'static>, Error> {
        let criticality = const {
            build::__assigned::<M>(
                Self::ID,
                "the message cannot have this IE: use `field` with a criticality",
            )
        };
        build::field::<Self::Protocol, _>(Self::ID, criticality, &value.into())
    }

    /// Decodes a value that borrows nothing from `octets`.
    #[doc(hidden)]
    // The marker of an IE names the lifetime of the octets, which its type borrows.
    #[allow(clippy::needless_lifetimes)]
    fn __owned<'a, 'b>(octets: &'a [u8]) -> Result<Self::Value<'b>, Error>;
}

/// An IE that is a list of IEs, such as `E-RABToBeSetupListCtxtSUReq` of S1AP. Each item
/// is an IE in a container of its own.
///
/// The type of the list has `from_items` to create it and `items` to read it.
pub trait List: Ie {
    /// The IE of each item.
    type Item: Ie<Protocol = Self::Protocol>;
    // The object set of the items, and the size of the list.
    #[doc(hidden)]
    const __ITEMS: &'static __ItemSet;
}

/// A type that is a list of IEs, each in a container of its own.
#[doc(hidden)]
pub trait __ListOfIes {
    // The object set of the items, and the size of the list.
    const __ITEMS: &'static __ItemSet;
}

/// The object set of the items of a list, which has one IE, and the size of the list.
#[doc(hidden)]
#[derive(Debug, PartialEq, Eq)]
pub struct __ItemSet {
    /// The name of the type of the list in ASN.1.
    pub list: &'static str,
    /// The identifier of the IE.
    pub id: u16,
    /// The criticality of the IE.
    pub criticality: Criticality,
    /// The minimum and maximum number of items.
    pub size: (usize, usize),
}

/// The IEs that can extend a type.
#[doc(hidden)]
#[derive(Debug)]
pub struct __ExtensionSet {
    // The name of the type in ASN.1.
    pub(crate) name: &'static str,
    pub(crate) ies: &'static [(u16, Criticality, Presence)],
}

impl __ExtensionSet {
    pub const fn new(name: &'static str, ies: &'static [(u16, Criticality, Presence)]) -> Self {
        assert!(ies.len() <= crate::check::LARGEST_SET);
        Self { name, ies }
    }
}

/// `into_owned()` for a type that borrows nothing. A type that borrows has its own
/// method, which a call prefers.
#[doc(hidden)]
pub trait __IntoOwned: Sized {
    #[inline]
    fn into_owned(self) -> Self {
        self
    }
}

impl<T> __IntoOwned for T {}

#[cfg(test)]
mod tests {
    use super::{Criticality, Direction, Presence};
    use alloc::string::ToString;
    use alloc::vec::Vec;

    #[test]
    fn a_criticality_and_a_direction_have_the_names_of_asn1() {
        let names: Vec<_> = Criticality::ALL.iter().map(ToString::to_string).collect();
        assert_eq!(names, Criticality::NAMES);
        assert_eq!(names, ["reject", "ignore", "notify"]);
        let names: Vec<_> = Direction::ALL.iter().map(ToString::to_string).collect();
        assert_eq!(
            names,
            [
                "InitiatingMessage",
                "SuccessfulOutcome",
                "UnsuccessfulOutcome"
            ]
        );
        for direction in Direction::ALL {
            assert_eq!(Direction::named(direction.name()), Some(direction));
        }
        assert_eq!(Direction::named("initiatingMessage"), None);
    }

    #[test]
    fn a_presence_has_the_name_and_the_index_of_asn1() {
        let names: Vec<_> = Presence::ALL.iter().map(ToString::to_string).collect();
        assert_eq!(names, ["optional", "conditional", "mandatory"]);
        for (index, presence) in Presence::ALL.into_iter().enumerate() {
            let octets = crate::encode(&presence).unwrap();
            assert_eq!(octets, [(index as u8) << 6]);
            assert_eq!(crate::decode::<Presence>(&octets), Ok(presence));
        }
        assert!(crate::decode::<Presence>(&[0xc0]).is_err());
    }

    #[test]
    fn a_criticality_is_its_index_in_two_bits() {
        for (index, criticality) in Criticality::ALL.into_iter().enumerate() {
            let octets = crate::encode(&criticality).unwrap();
            assert_eq!(octets, [(index as u8) << 6]);
            assert_eq!(crate::decode::<Criticality>(&octets), Ok(criticality));
        }
        // The fourth value of the two bits is none.
        assert!(crate::decode::<Criticality>(&[0xc0]).is_err());
    }

    #[cfg(feature = "tree")]
    #[test]
    fn the_tree_of_a_criticality_is_its_name() {
        use crate::json::{Tree, Value, from_value};
        for criticality in Criticality::ALL {
            let tree = criticality.to_tree();
            assert_eq!(tree, Value::from(criticality.name()));
            assert_eq!(from_value::<Criticality>(&tree).unwrap(), criticality);
        }
        assert!(from_value::<Criticality>(&Value::from("rejected")).is_err());
    }

    #[cfg(feature = "tree")]
    #[test]
    fn the_tree_of_a_presence_is_its_name() {
        use crate::json::{Tree, Value, from_value};
        for presence in Presence::ALL {
            let tree = presence.to_tree();
            assert_eq!(tree, Value::from(presence.name()));
            assert_eq!(from_value::<Presence>(&tree).unwrap(), presence);
        }
    }
}
