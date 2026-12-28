//! The errors that name what the registry of a protocol has: the message of a PDU, and an
//! IE by its identifier.

use alloc::format;
use alloc::string::{String, ToString};

use super::{Container, Direction, Pdu, Presence, Protocol, name, object_set};
use crate::{Criticality, Error, ErrorIe};

/// The IE of an identifier, as an error names it: the name that ASN.1 gives it after
/// `id-`, or its number for one that the protocol does not have.
pub(crate) fn ie_name<P: Protocol>(id: u16) -> String {
    match name::<P>(id) {
        Some(name) => name.to_string(),
        None => format!("IE {id}"),
    }
}

/// Creates the error for a PDU that is read as the message `expected` and has another
/// one.
#[doc(hidden)]
pub fn __wrong_message<P: Protocol>(expected: &str, direction: Direction, code: u8) -> Error {
    let held = object_set::<P>(direction, code).map(|set| set.name);
    Error::wrong_message(expected, held, direction, code)
}

/// Creates the error for the IE `id`, which a message or a transfer of the type `M` does
/// not have.
#[cold]
#[doc(hidden)]
pub fn __missing_ie<'a, M: Container<'a>>(id: u16) -> Error {
    missing_ie::<M::Protocol>(M::NAME, M::__IES, id)
}

/// Creates the error for the IE `id`, which the message of `pdu` does not have.
#[cold]
#[doc(hidden)]
pub fn __missing_ie_of_pdu<'a, X: Pdu<'a>>(pdu: &X, id: u16) -> Error {
    match object_set::<X::Protocol>(pdu.direction(), pdu.procedure_code()) {
        Some(set) => missing_ie::<X::Protocol>(set.name, set.ies.unwrap_or_default(), id),
        None => missing_ie::<X::Protocol>("message", &[], id),
    }
}

// `ies` is the object set of `message`. An IE that it does not have has no criticality to
// report.
fn missing_ie<P: Protocol>(message: &str, ies: &[(u16, Criticality, Presence)], id: u16) -> Error {
    let error = Error::missing_ie(message, &ie_name::<P>(id));
    match super::assigned_in(ies, id) {
        Some(assigned) => error.about_ie(ErrorIe::new(id, assigned, None)),
        None => error,
    }
}

/// Creates the error for the IE `id`, whose value does not decode because of `error`.
#[doc(hidden)]
pub fn __undecodable_ie<P: Protocol>(
    error: Error,
    message: &str,
    id: u16,
    criticality: Criticality,
    position: usize,
) -> Error {
    let about = ErrorIe::new(id, criticality, Some(position));
    error
        .undecodable_ie(message, &ie_name::<P>(id))
        .about_ie(about)
}

// The error of the item at `position` of the type `list`. `ie` is the IE that has the
// list, if it is known. Without `error`, the item is another IE than that of the list.
#[cold]
pub(crate) fn item_error<P: Protocol>(
    list: &'static str,
    ie: Option<(u16, usize)>,
    (id, criticality, position): (u16, Criticality, usize),
    error: Option<Error>,
) -> Error {
    let name = ie_name::<P>(id);
    let error = match error {
        Some(error) => error.undecodable_ie(list, &name),
        None => Error::unexpected_ie(list, &name),
    };
    error.about_ie(ErrorIe::new(id, criticality, Some(position)).in_list(list, ie))
}
