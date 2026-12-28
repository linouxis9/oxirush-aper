//! Reads, writes and checks the IEs of the message in a PDU.
//!
//! The protocol crates have these functions as methods of their PDU.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use super::errors::{__undecodable_ie, item_error};
use super::read::{field, read_field};
use super::{Direction, Field, Ie, Message, Pdu, Protocol, Transfer, object_set};
use crate::check::{Compared, Deviation, LARGEST_SET};
use crate::reader::{Held, Of};
use crate::{
    Criticality, Decode, Encode, Error, ErrorKind, Faults, Octets, Presence, Reader, Writer,
};

// A message with its protocol IEs and any faults in their envelopes.
struct Read<T> {
    ies: Vec<T>,
    faults: Faults,
    // The octet at which the extension additions start.
    additions: Option<usize>,
}

fn message_ies<P: Protocol>(octets: &[u8], noting: bool) -> Result<Read<P::Field<'_>>, Error> {
    let mut reader = match noting {
        true => Reader::noting(octets),
        false => Reader::new(octets),
    };
    let extended = reader.bit()?;
    let ies = (|| {
        let count = reader.size(0, 65535)?;
        let mut ies = reader.list(count);
        for _ in 0..count {
            // Each IE starts on an octet, as the count before it ends on one.
            ies.push(read_field(&mut reader)?);
        }
        Ok::<_, Error>(ies)
    })();
    let ies = ies.map_err(|error| error.in_field("protocol_ies"))?;
    // The container ends on an octet: its count and the value of each IE are aligned.
    let additions = extended.then(|| reader.position() / 8);
    if extended {
        reader.skip_additions()?;
    }
    // The bits after the message, up to the end of its last octet, are padding, and
    // octets after it trail: the message keeps them, as it keeps its octets.
    reader.finish();
    Ok(Read {
        ies,
        faults: *reader.faults(),
        additions,
    })
}

/// Encodes a message that has these IEs.
#[doc(hidden)]
pub fn message_octets<'f, F: Field<'f>>(ies: &[F]) -> Result<Vec<u8>, Error> {
    written(ies, None)
}

// Encodes a message that has these IEs, then the octets of its extension additions.
fn written<'f, F: Field<'f>>(ies: &[F], additions: Option<&[u8]>) -> Result<Vec<u8>, Error> {
    let values: usize = ies.iter().map(|ie| ie.value().len() + 5).sum();
    // The writer stores eight octets at once, and keeps those that it needs.
    let mut octets = Vec::with_capacity(3 + values + 8);
    let mut writer = Writer::new(&mut octets);
    writer.bit(additions.is_some());
    writer.size(ies.len(), 0, 65535)?;
    for ie in ies {
        ie.encode(&mut writer)?;
    }
    // The container ends on an octet, where the additions start.
    octets.extend_from_slice(additions.unwrap_or_default());
    Ok(octets)
}

// The name of the message in ASN.1, if the specification has the procedure. An error for
// a private message, which has no protocol IEs.
fn message_of_protocol_ies<'p, X: Pdu<'p>>(pdu: &X) -> Result<Option<&'static str>, Error> {
    let set = object_set::<X::Protocol>(pdu.direction(), pdu.procedure_code());
    match set {
        Some(set) if set.ies.is_none() => Err(Error::no_protocol_ies(set.name)),
        set => Ok(set.map(|set| set.name)),
    }
}

/// Returns the IEs of the message of `pdu`, as they were received.
///
/// # Errors
///
/// - `WrongMessage`: a private message, which has no protocol IEs.
/// - `Decode`: the message does not decode.
#[doc(hidden)]
pub fn protocol_ies<'s, 'p: 's, X: Pdu<'p>>(
    pdu: &'s X,
) -> Result<Vec<<X::Protocol as Protocol>::Field<'s>>, Error> {
    let name = message_of_protocol_ies(pdu)?;
    let value: &'s [u8] = pdu.value().as_slice();
    if value.is_empty() {
        let none = Error::new(ErrorKind::Decode, "there are no octets");
        return Err(none.of_message(name));
    }
    let ies = message_ies::<X::Protocol>(value, false).map_err(|error| error.of_message(name));
    ies.map(|read| read.ies)
}

/// Replaces the IEs of the message of `pdu`. The extension additions after the IEs stay.
///
/// The IEs are not checked. After an error, the PDU is unchanged.
///
/// # Errors
///
/// - `WrongMessage`: a private message, which has no protocol IEs.
/// - `Decode` when the original extension additions cannot be read.
/// - `Encode` for more than 65,535 IEs.
#[doc(hidden)]
pub fn set_protocol_ies<'p, 'f, X: Pdu<'p>>(
    pdu: &mut X,
    ies: &[<X::Protocol as Protocol>::Field<'f>],
) -> Result<(), Error> {
    let name = message_of_protocol_ies(pdu)?;
    let message = pdu.value().as_slice();
    let additions = if message.first().is_some_and(|first| first & 0x80 != 0) {
        let (_, start) = super::read::visit(message, |_, _, _, _, _| ())
            .map_err(|error| error.of_message(name))?;
        start.map(|at| &message[at..])
    } else {
        None
    };
    let octets = written(ies, additions).map_err(|error| error.of_protocol_ies(ies.len()))?;
    pdu.__set_value(Octets::owned(octets));
    Ok(())
}

/// Replaces the first occurrence of `T` or inserts a new IE.
///
/// Preserves the other IEs and any extension additions byte for byte.
/// An existing IE keeps its position and criticality, even for an unknown procedure.
///
/// # Errors
///
/// - `Argument` if the IE is absent and the message has no assignment for it.
/// - `Encode` if the value cannot be encoded or the list is full.
/// - The errors of [`protocol_ies`].
#[doc(hidden)]
pub fn put_ie<'p, X: Pdu<'p>, T: Ie<Protocol = X::Protocol>>(
    pdu: &mut X,
    value: &T::Value<'_>,
) -> Result<(), Error> {
    let message_name = message_of_protocol_ies(pdu)?;
    let set = object_set::<X::Protocol>(pdu.direction(), pdu.procedure_code())
        .and_then(|set| set.ies)
        .unwrap_or_default();
    let name = message_name.unwrap_or("the message of an unknown procedure");
    let (before, assigned) = super::build::placement::<T>(set);
    let message = pdu.value().as_slice();
    let mut existing = None;
    let mut insert = 3;
    let (count, _) = super::read::visit(message, |_, id, criticality, _, range| {
        if existing.is_none() {
            if id == T::ID {
                existing = Some((range, criticality));
            } else if before(id) {
                insert = range.end;
            }
        }
    })
    .map_err(|error| error.of_message(message_name))?;
    let count = count + usize::from(existing.is_none());
    let (span, criticality) = match existing {
        Some(existing) => existing,
        None => (
            insert..insert,
            assigned.ok_or_else(|| super::build::unassigned::<T>(name))?,
        ),
    };
    Writer::check_size(count, 0, 65535).map_err(|error| error.of_protocol_ies(count))?;
    let encoded = crate::encode(value)?;
    let field = <X::Protocol as Protocol>::Field::__new(T::ID, criticality, Octets::owned(encoded));
    // Reserve room for the ID, criticality and lengths, including one per 64 KiB.
    // The writer stores eight octets at a time.
    let len = field.value().len();
    let mut changed = Vec::with_capacity(message.len() - span.len() + len + len / 65536 + 6 + 8);
    changed.extend_from_slice(&message[..span.start]);
    changed[1..3].copy_from_slice(&(count as u16).to_be_bytes());
    field.encode(&mut Writer::new(&mut changed))?;
    changed.extend_from_slice(&message[span.end..]);
    pdu.__set_value(Octets::owned(changed));
    Ok(())
}

/// Creates the PDU that contains `message`.
///
/// # Errors
///
/// A value of the message is outside its constraint.
#[doc(hidden)]
pub fn of_message<'m, M: Message<'m>>(
    message: &M,
    criticality: Criticality,
) -> Result<<M::Protocol as Protocol>::Pdu<'static>, Error> {
    let octets = Octets::owned(crate::encode(message)?);
    Ok(
        <<M::Protocol as Protocol>::Pdu<'static> as Pdu<'static>>::__of(
            M::DIRECTION,
            M::PROCEDURE_CODE,
            criticality,
            octets,
        ),
    )
}

/// Returns whether the message's object set permits an IE that holds a key.
/// This does not inspect the received bytes or detect misplaced values.
#[doc(hidden)]
pub fn holds_key<P: Protocol>(direction: Direction, code: u8) -> bool {
    let ies = object_set::<P>(direction, code).and_then(|set| set.ies);
    ies.is_some_and(|ies| ies.iter().any(|(id, ..)| P::__KEY_IES.contains(id)))
}

/// Compares a PDU with its specification, and returns the deviations.
///
/// The list is empty if the PDU has no deviation. The order is: the criticality of the
/// PDU, the encoding of the message, each IE in the order of the message, the missing
/// IEs, and the extension additions.
///
/// | [`Deviation`] | Meaning |
/// | --- | --- |
/// | `PduCriticality` | The PDU has another criticality than its procedure |
/// | `UnexpectedIe` | The message cannot have this IE |
/// | `RepeatedIe` | The IE is there more than once |
/// | `OutOfOrder` | The IE comes after one that it must precede |
/// | `IeCriticality` | The IE has another criticality than in the specification |
/// | `MissingIe` | A mandatory IE is missing |
/// | `UndecodableIe` | The value of the IE does not decode |
/// | `OutsideRoot` | A later version of the type defines the value of the IE |
/// | `UnknownChoice` | An unknown single container is the only selected alternative of the IE. An `InExtensions` for the container follows |
/// | `NotCanonical` | X.691 requires another encoding of the value |
/// | `InList` | An item of a list deviates, such as an E-RAB of S1AP |
/// | `InExtensions` | An extension of a value deviates |
/// | `ExtensionAdditions` | The message has additions of a later version after its IEs |
/// | `UnknownProcedure` | The specification does not have the procedure in this direction |
///
/// [`answer`](crate::check::answer) selects a cause from the complete list.
/// The receiver decides whether to reply.
///
/// `check` decodes known IEs, including list items and assigned extension values.
/// Use [`check_structure`] for the procedure and IE headers alone.
///
/// # What is not checked
///
/// - Conditions for conditional IEs. These are in the text of the specification.
/// - Payloads carried in octet strings. Use [`check_transfer`] for a contained transfer.
/// - The IEs of a private message or an unknown procedure.
///
/// # Errors
///
/// - `Decode` if the IE container cannot be read.
/// - `Limit` if a value exceeds the decoder's range or containers nest more than 32 levels deep.
pub fn check<'p, X: Pdu<'p>>(pdu: &X) -> Result<Vec<Deviation<X::Protocol>>, Error> {
    checked(pdu, true)
}

/// Checks the procedure and IE headers without decoding the IE values.
///
/// This omits the `UndecodableIe`, `OutsideRoot`, `UnknownChoice`, `NotCanonical`,
/// `InList` and `InExtensions` reports from [`check`].
/// A well-formed header can still contain an invalid value.
///
/// # Errors
///
/// Returns `Decode` if the IE container cannot be read.
pub fn check_structure<'p, X: Pdu<'p>>(pdu: &X) -> Result<Vec<Deviation<X::Protocol>>, Error> {
    checked(pdu, false)
}

fn checked<'p, X: Pdu<'p>>(pdu: &X, values: bool) -> Result<Vec<Deviation<X::Protocol>>, Error> {
    const {
        let mut sets = <X::Protocol as Protocol>::__OBJECT_SETS;
        while let [set, rest @ ..] = sets {
            assert!(match set.ies {
                Some(ies) => ies.len() <= LARGEST_SET,
                None => true,
            });
            sets = rest;
        }
    }
    let (direction, code) = (pdu.direction(), pdu.procedure_code());
    let criticality = pdu.criticality();
    let Some(message) = object_set::<X::Protocol>(direction, code) else {
        return Ok(vec![Deviation::UnknownProcedure {
            procedure_code: code,
            direction,
            criticality,
        }]);
    };
    let mut found = Vec::new();
    if criticality != message.criticality {
        found.push(Deviation::PduCriticality {
            criticality,
            assigned: message.criticality,
        });
    }
    let Some(set) = message.ies else {
        return Ok(found);
    };
    let octets = pdu.value().as_slice();
    let checked = container_deviations(message.name, set, octets, values, &mut found);
    checked.map_err(|error| error.of_message(Some(message.name)))?;
    Ok(found)
}

/// Checks the IEs of a contained transfer.
///
/// Pass the contents of the transfer's octet string, such as a
/// `PDUSessionResourceSetupRequestTransfer` in NGAP.
/// The checks are those of [`check`], except for the outer PDU and procedure.
///
/// # Errors
///
/// - `Decode` if the IE container cannot be read.
/// - `Limit` if a value exceeds the decoder's range or containers nest more than 32 levels deep.
pub fn check_transfer<'a, T: Transfer<'a>>(
    octets: &[u8],
) -> Result<Vec<Deviation<T::Protocol>>, Error> {
    transfer_checked::<T>(octets, true)
}

/// Checks the IE headers in a transfer without decoding the IE values.
///
/// See [`check_structure`].
///
/// # Errors
///
/// Returns `Decode` if the IE container cannot be read.
pub fn check_transfer_structure<'a, T: Transfer<'a>>(
    octets: &[u8],
) -> Result<Vec<Deviation<T::Protocol>>, Error> {
    transfer_checked::<T>(octets, false)
}

fn transfer_checked<'a, T: Transfer<'a>>(
    octets: &[u8],
    values: bool,
) -> Result<Vec<Deviation<T::Protocol>>, Error> {
    const {
        assert!(
            T::__IES.len() <= LARGEST_SET,
            "the object set of a transfer has at most 128 IEs"
        )
    }
    let mut found = Vec::new();
    let checked = container_deviations(T::NAME, T::__IES, octets, values, &mut found);
    checked.map_err(|error| error.decoding(T::NAME))?;
    Ok(found)
}

// Adds to `found` the deviations of the IEs in `octets`, a container of the type `name`
// with the object set `set`.
fn container_deviations<P: Protocol>(
    name: &'static str,
    set: &'static [(u16, Criticality, Presence)],
    octets: &[u8],
    values: bool,
    found: &mut Vec<Deviation<P>>,
) -> Result<(), Error> {
    if octets.is_empty() {
        return Err(Error::new(ErrorKind::Decode, "there are no octets"));
    }
    let additions = match values {
        true => value_deviations(name, set, octets, found)?,
        false => {
            let mut compared = Compared::new(set, found);
            let (_, additions) = super::read::visit(octets, |_, id, criticality, _, _| {
                compared.ie(id, criticality);
            })?;
            compared.end();
            additions
        }
    };
    // What a later version of the type adds after the container, after the IEs.
    found.extend(additions.map(|at| Deviation::ExtensionAdditions { bit: 8 * at }));
    Ok(())
}

// [`container_deviations`] with the value of each IE. Returns the octet at which the
// extension additions start.
fn value_deviations<P: Protocol>(
    name: &'static str,
    set: &'static [(u16, Criticality, Presence)],
    octets: &[u8],
    found: &mut Vec<Deviation<P>>,
) -> Result<Option<usize>, Error> {
    let Read {
        ies,
        faults,
        additions,
    } = message_ies::<P>(octets, true)?;
    // What of the container itself is in another form than the one of X.691.
    found.extend(faults.iter().map(|noted| Deviation::NotCanonical {
        ie: None,
        fault: noted.fault,
        bit: noted.bit,
    }));
    // What is wrong with the value of each IE: why it does not decode, as the macro that
    // extracts it says it, or what of it is outside the root of an extensible constraint.
    // And what of its encoding is in another form than the one of X.691.
    let mut compared = Compared::new(set, found);
    let mut lists = __Lists::default();
    for (position, ie) in ies.iter().enumerate() {
        let (id, criticality) = (ie.id(), ie.criticality());
        if !compared.ie(id, criticality) {
            continue;
        }
        let about = (id, criticality, position);
        value_checked(
            about,
            None,
            0,
            ie.value(),
            &mut lists,
            compared.found,
            |error| __undecodable_ie::<P>(error, name, id, criticality, position),
        )?;
    }
    compared.end();
    Ok(additions)
}

// Adds to `found` the deviations of `octets`, the value of the IE `ie` (identifier,
// criticality and position). `undecodable` makes the error of a value that does not
// decode. `lists` is empty before and after.
fn value_checked<P: Protocol>(
    ie: (u16, Criticality, usize),
    extended: Option<&str>,
    depth: usize,
    octets: &[u8],
    lists: &mut __Lists,
    found: &mut Vec<Deviation<P>>,
    undecodable: impl FnOnce(Error) -> Error,
) -> Result<(), Error> {
    let (id, criticality, position) = ie;
    let named = || super::name::<P>(id).unwrap_or_default();
    if depth > 32 {
        return Err(undecodable(Error::new(
            ErrorKind::Limit,
            "more than 32 nested IE containers",
        )));
    }
    match P::__decodes(id, extended, octets, lists) {
        None => {
            return Err(undecodable(Error::new(
                ErrorKind::Limit,
                "no decoder for this IE",
            )));
        }
        Some(Ok((outside, faults))) => {
            if let Some(error) = outside {
                found.push(Deviation::OutsideRoot {
                    id,
                    name: named(),
                    position,
                    criticality,
                    error,
                });
            }
            found.extend(faults.iter().map(|noted| Deviation::NotCanonical {
                ie: Some((id, named(), position)),
                fault: noted.fault,
                bit: noted.bit,
            }));
            let __Lists {
                held,
                gathered,
                root,
            } = core::mem::take(lists);
            for list in held {
                let octets = list.gathered.map_or(octets, |index| &gathered[index]);
                held_deviations(octets, list, ie, root, depth + 1, found)?;
            }
        }
        Some(Err(error)) => {
            *lists = __Lists::default();
            let error = undecodable(error);
            if error.kind() == ErrorKind::Limit {
                return Err(error);
            }
            found.push(Deviation::of_undecodable(ie, named(), error));
        }
    }
    Ok(())
}

// Adds to `found` the deviations of the lists and extensions inside a value.
fn held_deviations<P: Protocol>(
    octets: &[u8],
    Held { of, at, count, .. }: Held,
    (id, criticality, position): (u16, Criticality, usize),
    root: &str,
    depth: usize,
    found: &mut Vec<Deviation<P>>,
) -> Result<(), Error> {
    let ie = (id, position);
    // A CHOICE is one single container. A SEQUENCE extension container
    // has a length determinant, even if it contains exactly one IE.
    let direct = count == Some(1) && matches!(of, Of::Extended(set) if set.name == root);
    let (mut wrong, mut lists) = (Vec::new(), __Lists::default());
    let set = match of {
        Of::List(_) => &[],
        Of::Extended(set) => set.ies,
    };
    let mut compared = Compared::new(set, &mut wrong);
    let is_container = count.is_none();
    let (mut at, count) = match (count, octets.get(at..at + 2)) {
        (Some(count), _) => (at, count),
        // The number of the extensions, 1 to 65535.
        (None, Some(&[high, low])) => (at + 2, usize::from(u16::from_be_bytes([high, low])) + 1),
        (None, _) => return Err(Error::ended()),
    };
    for position in 0..count {
        // The value was decoded, and each of its IEs was read.
        let (id, criticality, value, next) = field(octets, at)?;
        at = next;
        match of {
            Of::List(list) if list.id != id => {
                compared.found.push(Deviation::UnexpectedIe {
                    id,
                    name: super::name::<P>(id),
                    position,
                    criticality,
                });
                continue;
            }
            Of::List(list) if list.criticality != criticality => {
                compared.found.push(Deviation::IeCriticality {
                    id,
                    name: super::name::<P>(id).unwrap_or_default(),
                    position,
                    criticality,
                    assigned: list.criticality,
                });
            }
            Of::List(_) => {}
            Of::Extended(_) if compared.ie(id, criticality) => {}
            Of::Extended(_) => continue,
        }
        let value = value.octets()?;
        let item = (id, criticality, position);
        let extended = match of {
            Of::List(_) => None,
            Of::Extended(set) => Some(set.name),
        };
        value_checked(
            item,
            extended,
            depth,
            &value,
            &mut lists,
            compared.found,
            |error| match of {
                Of::List(list) => item_error::<P>(list.list, Some(ie), item, Some(error)),
                Of::Extended(set) => {
                    __undecodable_ie::<P>(error, set.name, id, criticality, position)
                }
            },
        )?;
    }
    // A CHOICE has one of the IEs of its set, so the others are not missing.
    if is_container {
        compared.end();
    }
    let ie = (id, super::name::<P>(id).unwrap_or_default(), position);
    if direct && let [Deviation::UnexpectedIe { id: extension, .. }] = wrong.as_slice() {
        found.push(Deviation::UnknownChoice {
            id,
            name: ie.1,
            position,
            criticality,
            extension: *extension,
        });
    }
    found.extend(wrong.into_iter().map(|wrong| match of {
        Of::List(list) => Deviation::InList {
            list: list.list,
            ie: Some(ie),
            item: Box::new(wrong),
        },
        Of::Extended(set) => Deviation::InExtensions {
            extended: set.name,
            ie,
            extension: Box::new(wrong),
        },
    }));
    Ok(())
}

// The lists of single containers and the extension containers that a reader found in a
// value.
#[doc(hidden)]
#[derive(Default)]
pub struct __Lists {
    // The declared type of this IE, distinct from any CHOICE inside it.
    root: &'static str,
    pub(crate) held: Vec<Held>,
    // The octets of the extension additions in fragments that hold some of them.
    gathered: Vec<Vec<u8>>,
}

impl __Lists {
    // The entries from the index `first` are in `octets`, an addition in fragments, unless
    // they are in one inside it.
    pub(crate) fn gathered(&mut self, first: usize, octets: Vec<u8>) {
        let index = self.gathered.len();
        let own = self.held.iter_mut().skip(first);
        let mut own = own.filter(|held| held.gathered.is_none()).peekable();
        if own.peek().is_some() {
            own.for_each(|held| held.gathered = Some(index));
            self.gathered.push(octets);
        }
    }
}

/// Decodes `octets` as a `T`, and returns the error for a value outside the root of a
/// constraint and the faults of the encoding.
#[doc(hidden)]
pub fn __deviating<'a, T: Decode<'a> + Encode>(
    octets: &'a [u8],
    lists: &'a mut __Lists,
) -> Result<(Option<Error>, Faults), Error> {
    lists.root = T::NAME;
    let reader = Reader::noting_lists(octets, lists);
    let (value, faults, later) = crate::decode_noting::<T>(octets, reader)?;
    // A UTF8String can exceed its root without an extension bit.
    let outside = match later {
        true => crate::encode_strict(&value).err(),
        false => None,
    };
    Ok((outside, faults))
}

/// Writes the methods of the PDU of a protocol, and its `Display`.
///
/// A protocol crate calls it with:
///
/// - The type of its PDU, its marker type, and the names of its crate and its module.
/// - Its specification, and the clauses that the documentation cites.
/// - The octets of a UE CONTEXT RELEASE REQUEST, and its `Display`.
/// - The IEs with the identifiers of a UE, which `Display` shows.
#[doc(hidden)]
#[macro_export]
// A protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __pdu {
    (
        pdu $pdu:ident, protocol $protocol:ident, name $name:ident, bindings $bindings:ident,
        specification $specification:literal, construction $construction:literal,
        diagnostics $diagnostics:literal,
        release $release:literal, display $display:literal,
        ue $first:ident $second:ident,
        pair $pair:ident $choice:ident $both:ident($first_member:ident, $second_member:ident) $alone:ident
    ) => {
        impl<'a> crate::$bindings::$pdu<'a> {
            /// Decodes the outer PDU from one SCTP message.
            ///
            /// [`decode_value`](Self::decode_value) reads the message.
            /// [`ie`](Self::ie) reads one IE. [`check`](Self::check) checks the known IEs.
            ///
            /// The PDU borrows contiguous message bytes and owns fragmented ones.
            /// Call `into_owned()` before reusing the input buffer.
            ///
            /// Trailing bytes are ignored. Use
            /// [`decode_with_faults`](Self::decode_with_faults) to detect them.
            /// Bound the input size before decoding.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{Direction, ErrorKind, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// assert_eq!(pdu.direction(), Direction::Initiating);
            /// assert!(pdu.to_string().starts_with("UEContextReleaseRequest"));
            ///
            /// // The octets of a PDU that end early
            #[doc = concat!("let error = ", stringify!($pdu), "::decode(&octets[..octets.len() - 1]).unwrap_err();")]
            /// assert_eq!(error.kind(), ErrorKind::Decode);
            ///
            /// // A PDU that is kept after the octets that it was read from
            #[doc = concat!("let kept: ", stringify!($pdu), "<'static> = pdu.into_owned();")]
            /// drop(octets);
            /// assert!(kept.to_string().starts_with("UEContextReleaseRequest"));
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// `Decode` if `bytes` cannot be decoded as a PDU.
            pub fn decode(bytes: &'a [u8]) -> Result<Self, $crate::Error> {
                match $crate::protocol::__usual_pdu(bytes) {
                    Some((direction, code, criticality, value)) => {
                        let value = value.into();
                        Ok($crate::protocol::Pdu::__of(direction, code, criticality, value))
                    }
                    None => $crate::decode(bytes),
                }
            }

            /// Decodes the outer PDU like [`decode`](Self::decode), and reports what is wrong
            /// in its encoding, such as bytes after the PDU.
            ///
            /// The faults are those of the PDU itself. [`check`](Self::check) finds those of
            /// the message and its IEs.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{Fault, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST and one byte after it
            #[doc = concat!("let mut octets = hex::decode(\"", $release, "\").unwrap();")]
            /// octets.push(0);
            #[doc = concat!("let (pdu, faults) = ", stringify!($pdu), "::decode_with_faults(&octets)?;")]
            /// assert!(pdu.to_string().starts_with("UEContextReleaseRequest"));
            /// assert_eq!(faults[0].fault, Fault::TrailingOctets);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// `Decode` if `bytes` cannot be decoded as a PDU.
            pub fn decode_with_faults(
                bytes: &'a [u8],
            ) -> Result<(Self, $crate::Faults), $crate::Error> {
                $crate::decode_with_faults(bytes)
            }

            /// Encodes this PDU.
            ///
            /// # Errors
            ///
            /// None at present: every PDU encodes.
            pub fn encode(&self) -> Result<alloc::vec::Vec<u8>, $crate::Error> {
                // The octets of the message, after the few of the header and of its length.
                let message = $crate::protocol::Pdu::value(self).len();
                let mut octets = alloc::vec::Vec::with_capacity(message + 8);
                self.encode_into(&mut octets)?;
                Ok(octets)
            }

            /// Appends the encoding of this PDU to `octets`.
            ///
            /// Use it to encode many PDUs into one buffer.
            ///
            /// # Errors
            ///
            /// None at present: every PDU encodes. After an error, `octets` is
            /// unchanged.
            pub fn encode_into(&self, octets: &mut alloc::vec::Vec<u8>) -> Result<(), $crate::Error> {
                $crate::encode_into(self, octets)
            }

            /// Decodes the message of this PDU as the type `T`.
            ///
            /// [`kind`](Self::kind) returns which message the PDU has. The message
            /// borrows its octets from the PDU. Call `into_owned()` to keep the message
            /// after the PDU.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{ErrorKind, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// let request: UEContextReleaseRequest = pdu.decode_value()?;
            /// assert_eq!(request.protocol_ies.0.len(), 3);
            ///
            /// let other = pdu.decode_value::<ErrorIndication>().unwrap_err();
            /// assert_eq!(other.kind(), ErrorKind::WrongMessage);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// `T` must be a message. The type of an IE or a transfer does not compile:
            ///
            /// ```compile_fail
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            #[doc = concat!("fn held(pdu: &", stringify!($pdu), ") {")]
            ///     let _ = pdu.decode_value::<Cause>();
            /// }
            /// ```
            ///
            #[doc = concat!("Use `", stringify!($name), "::decode` for these types.")]
            ///
            /// # Errors
            ///
            /// - `WrongMessage`: the PDU has another message.
            /// - `Decode`: the message does not decode.
            pub fn decode_value<'s, T: $crate::protocol::Message<'s, Protocol = crate::$protocol>>(
                &'s self,
            ) -> Result<T, $crate::Error> {
                let (direction, code) = (self.direction(), self.procedure_code());
                if (direction, code) != (T::DIRECTION, T::PROCEDURE_CODE) {
                    return Err($crate::protocol::__wrong_message::<crate::$protocol>(
                        T::NAME, direction, code,
                    ));
                }
                $crate::decode(<Self as $crate::protocol::Pdu<'a>>::value(self))
            }

            /// Returns the procedure code.
            pub fn procedure_code(&self) -> u8 {
                match self {
                    Self::initiatingMessage(message) => message.procedure_code.0,
                    Self::successfulOutcome(message) => message.procedure_code.0,
                    Self::unsuccessfulOutcome(message) => message.procedure_code.0,
                }
            }

            /// Returns the direction: initiating message, successful outcome or
            /// unsuccessful outcome.
            pub fn direction(&self) -> $crate::Direction {
                match self {
                    Self::initiatingMessage(_) => $crate::Direction::Initiating,
                    Self::successfulOutcome(_) => $crate::Direction::Successful,
                    Self::unsuccessfulOutcome(_) => $crate::Direction::Unsuccessful,
                }
            }

            /// Returns the criticality of this PDU.
            ///
            /// `Message::CRITICALITY` is the one that the specification assigns.
            pub fn criticality(&self) -> $crate::Criticality {
                <Self as $crate::protocol::Pdu<'a>>::criticality(self)
            }

            /// Returns the IEs of the message, without decoding their values.
            ///
            /// Use it for a message of any type. The result has every IE in the received
            /// order, with its identifier, its criticality and its octets. It includes
            /// unknown and repeated IEs.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            /// // Returns the Cause of any message
            #[doc = concat!("fn cause(pdu: &", stringify!($pdu), ") -> Result<Option<Cause>, ", stringify!($name), "::Error> {")]
            ///     let ies = pdu.protocol_ies()?;
            ///     let Some(ie) = ies.0.iter().find(|ie| ie.id == ID_CAUSE) else {
            ///         return Ok(None);
            ///     };
            #[doc = concat!("    Ok(Some(", stringify!($name), "::decode(&ie.value)?))")]
            /// }
            ///
            /// // A UE CONTEXT RELEASE REQUEST, which has one
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// assert!(matches!(cause(&pdu)?, Some(Cause::radioNetwork(_))));
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// - `WrongMessage`: the private message, which has no protocol IEs.
            /// - `Decode`: the list of IEs cannot be read, for example because the
            ///   octets end too early.
            pub fn protocol_ies(&self) -> Result<crate::$bindings::ProtocolIEContainer<'_>, $crate::Error> {
                $crate::protocol::protocol_ies(self).map(crate::$bindings::ProtocolIEContainer)
            }

            /// Replaces the IEs of the message.
            ///
            /// With [`protocol_ies`](Self::protocol_ies), this changes a message of any
            /// type:
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{Ie, ie, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            ///
            /// // Deliberately add an IE outside this message's object set.
            /// // The setter accepts raw fields. Use check() to validate them.
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// ies.0.push(ie::TimeToWait::field(Criticality::Ignore, TimeToWait::v5s)?);
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let request: UEContextReleaseRequest = pdu.decode_value()?;
            /// assert_eq!(request.protocol_ies.0.len(), 4);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// Rewrites the IE headers and preserves readable extension additions.
            /// The IEs are not checked. After an error, the PDU is unchanged.
            ///
            /// # Errors
            ///
            /// - `WrongMessage` for a private message.
            /// - `Decode` if the original extensions cannot be read.
            /// - `Encode` for more than 65,535 IEs.
            pub fn set_protocol_ies(
                &mut self,
                protocol_ies: crate::$bindings::ProtocolIEContainer<'_>,
            ) -> Result<(), $crate::Error> {
                $crate::protocol::set_protocol_ies(self, &protocol_ies.0)
            }

            /// Replaces the first occurrence of `T` or inserts a new IE.
            ///
            /// An existing IE keeps its position and criticality, even for an unknown procedure.
            /// A new IE gets the assigned criticality and follows the last of its predecessors
            /// in the object set.
            ///
            /// Other IEs and extension additions stay byte-for-byte unchanged.
            /// After an error, the PDU is unchanged.
            ///
            /// # Errors
            ///
            /// - `Argument` if the IE is absent and the message has no assignment for it.
            /// - `Encode` if the value cannot be encoded or the list is full.
            /// - `WrongMessage` for a private message.
            /// - `Decode` if the IE list or its extension additions cannot be read.
            pub fn put_ie<'v, T: $crate::protocol::Ie<Protocol = crate::$protocol>>(
                &mut self,
                value: impl Into<T::Value<'v>>,
            ) -> Result<(), $crate::Error> {
                $crate::protocol::put_ie::<_, T>(self, &value.into())
            }

            /// Returns an iterator over every occurrence of the IE `T`.
            ///
            /// No other IE is decoded. A message should have an IE once:
            /// [`ie`](Self::ie) returns the first one, and [`check`](Self::check)
            /// reports the others.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{ie, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST, with its Cause twice
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?.into_owned();")]
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// ies.0.push(ies.0[2].clone());
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let causes: Vec<_> = pdu.ies::<ie::Cause>().collect::<Result<_, _>>()?;
            /// assert_eq!(causes.len(), 2);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// - `UndecodableIe` if a value cannot be decoded. The iterator continues.
            /// - `Limit` if a value exceeds the decoder's range. The iterator continues.
            /// - `WrongMessage`: the private message, which has no protocol IEs.
            /// - `Decode`: the list of IEs cannot be read, for example because the
            ///   octets end too early. The iterator ends.
            #[inline]
            pub fn ies<T: $crate::protocol::Ie<Protocol = crate::$protocol>>(
                &self,
            ) -> $crate::protocol::Ies<'_, T> {
                $crate::protocol::Source::__of_pdu(self).ies::<T>()
            }

            /// Decodes the first IE `T`.
            ///
            /// No other IE is decoded. Use [`opt_ie`](Self::opt_ie) for an IE that can be
            /// absent.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{ErrorKind, ie, ", stringify!($bindings), "::*};")]
            ///
            /// // The Cause of a UE CONTEXT RELEASE REQUEST
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// let cause = pdu.ie::<ie::Cause>()?;
            /// assert!(matches!(cause, Cause::radioNetwork(_)));
            ///
            /// // An IE that the message does not have
            /// let missing = pdu.ie::<ie::TimeToWait>().unwrap_err();
            /// assert_eq!(missing.kind(), ErrorKind::MissingIe);
            /// assert_eq!(missing.to_string(), "this UEContextReleaseRequest has no TimeToWait");
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// `Deviation::of` converts the error into the deviation that
            /// [`check`](Self::check) reports for the IE, which gives the cause to answer.
            ///
            /// # Errors
            ///
            /// - `MissingIe`: the message does not have the IE.
            /// - `UndecodableIe` if the value cannot be decoded.
            /// - `Limit` if the value exceeds the decoder's range.
            /// - `WrongMessage`: the private message, which has no protocol IEs.
            /// - `Decode`: the list of IEs cannot be read, for example because the
            ///   octets end too early.
            #[inline]
            pub fn ie<T: $crate::protocol::Ie<Protocol = crate::$protocol>>(
                &self,
            ) -> Result<T::Value<'_>, $crate::Error> {
                self.opt_ie::<T>()?
                    .ok_or_else(|| $crate::protocol::__missing_ie_of_pdu(self, T::ID))
            }

            /// Decodes the first IE `T`, or returns `None` if the message does not have
            /// it.
            ///
            /// No other IE is decoded.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{ie, ", stringify!($bindings), "::*};")]
            ///
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// assert_eq!(pdu.opt_ie::<ie::TimeToWait>()?, None);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// Those of [`ie`](Self::ie), without `MissingIe`.
            #[inline]
            pub fn opt_ie<T: $crate::protocol::Ie<Protocol = crate::$protocol>>(
                &self,
            ) -> Result<Option<T::Value<'_>>, $crate::Error> {
                self.ies::<T>().next().transpose()
            }

            /// Returns an iterator over the items of the first list `L`.
            ///
            /// The items are decoded one by one, and the list is not allocated. The
            /// iterator is empty if the message does not have the list.
            ///
            /// An item of another IE is skipped, unless its criticality is `reject`.
            /// `oxirush_aper::protocol::Items` lists the errors.
            #[inline]
            pub fn items<L: $crate::protocol::List<Protocol = crate::$protocol>>(
                &self,
            ) -> $crate::protocol::Items<'_, L::Item> {
                $crate::protocol::Source::__of_pdu(self).items::<L>()
            }

            /// Creates the PDU that contains `message`.
            ///
            /// `M::CRITICALITY` is the criticality that the specification assigns. The
            /// IEs are not checked.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            /// // Change a message, and make a PDU of it
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
            /// let mut message: UEContextReleaseRequest = pdu.decode_value()?;
            /// message.protocol_ies.0.swap(0, 1);
            ///
            #[doc = concat!("let again = ", stringify!($pdu), "::of_message(&message, Criticality::Ignore)?;")]
            /// assert_eq!(again.decode_value::<UEContextReleaseRequest>()?, message);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// `Encode`: a value of the message is outside its constraint.
            pub fn of_message<'m, M: $crate::protocol::Message<'m, Protocol = crate::$protocol>>(
                message: &M,
                criticality: $crate::Criticality,
            ) -> Result<crate::$bindings::$pdu<'static>, $crate::Error> {
                $crate::protocol::of_message(message, criticality)
            }

            /// Checks the procedure and the message's known IEs.
            ///
            /// Returns an empty list if no deviations were found. This includes
            /// checks of list items and assigned extensions. Use
            /// `oxirush_aper::protocol::check` for the scope of the checks.
            ///
            /// Pass all deviations to `oxirush_aper::check::answer`
            /// to choose a cause. Check the direction and procedure before replying.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::{Deviation, ", stringify!($bindings), "::*};")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST without its Cause, and with its two identifiers
            /// // in the other order
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?.into_owned();")]
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// ies.0.pop();
            /// ies.0.swap(0, 1);
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let deviations = pdu.check()?;
            /// assert_eq!(deviations.len(), 2);
            /// assert!(matches!(deviations[0], Deviation::OutOfOrder { .. }));
            /// assert!(matches!(deviations[1], Deviation::MissingIe { name: "Cause", .. }));
            /// assert_eq!(
            ///     deviations[1].to_string(),
            ///     format!("Cause (IE {}) is mandatory, and the message does not have it", ID_CAUSE.0)
            /// );
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// - `Decode` if the IE container cannot be read.
            /// - `Limit` if a value exceeds the decoder's range or containers nest more than 32 levels deep.
            pub fn check(&self) -> Result<alloc::vec::Vec<crate::Deviation>, $crate::Error> {
                $crate::protocol::check(self)
            }

            /// Checks the procedure and IE headers without decoding the IE values.
            ///
            /// Checks presence, order and criticality. Use [`check`](Self::check)
            /// to validate values, list items and assigned extensions.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST without its Cause
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?.into_owned();")]
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// ies.0.pop();
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let deviations = pdu.check_structure()?;
            /// let missing = format!("Cause (IE {}) is mandatory", ID_CAUSE.0);
            /// assert!(deviations[0].to_string().starts_with(&missing));
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// # Errors
            ///
            /// `Decode`: the list of IEs cannot be read, for example because the octets
            /// end too early.
            pub fn check_structure(&self) -> Result<alloc::vec::Vec<crate::Deviation>, $crate::Error> {
                $crate::protocol::check_structure(self)
            }

            /// Creates the Criticality Diagnostics IE of an ERROR INDICATION that
            /// answers this PDU.
            ///
            /// `deviations` is the result of [`check`](Self::check). The IE has the
            /// procedure code, the direction and the criticality of this PDU, and up to
            /// 256 IEs with errors.
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST without its second identifier, which is
            /// // mandatory and of the criticality reject
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?.into_owned();")]
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// let second = ies.0.remove(1);
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let deviations = pdu.check()?;
            /// let diagnostics = pdu.criticality_diagnostics(&deviations);
            /// assert_eq!(diagnostics.procedure_code, Some(ProcedureCode(pdu.procedure_code())));
            /// assert_eq!(diagnostics.triggering_message, Some(TriggeringMessage::initiating_message));
            /// assert_eq!(diagnostics.procedure_criticality, Some(pdu.criticality()));
            /// let items = diagnostics.ies_criticality_diagnostics.unwrap();
            /// assert_eq!(items.0[0].ie_id, second.id);
            /// assert_eq!(items.0[0].type_of_error, TypeOfError::missing);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            ///
            /// In a response or a failure message, use
            /// [`criticality_diagnostics_for_response`](Self::criticality_diagnostics_for_response).
            pub fn criticality_diagnostics(
                &self,
                deviations: &[crate::Deviation],
            ) -> crate::$bindings::CriticalityDiagnostics {
                $crate::check::criticality_diagnostics(
                    self.procedure_code(),
                    self.direction(),
                    self.criticality(),
                    deviations,
                )
            }

            /// Creates the Criticality Diagnostics IE of a response or a failure message
            /// that answers this PDU.
            ///
            #[doc = concat!("It has no procedure code and no triggering message (", $specification, " clause ", $diagnostics, ").")]
            ///
            /// ```
            #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::*;")]
            ///
            /// // A UE CONTEXT RELEASE REQUEST without its second identifier
            #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
            #[doc = concat!("let mut pdu = ", stringify!($pdu), "::decode(&octets)?.into_owned();")]
            /// let mut ies = pdu.protocol_ies()?.into_owned();
            /// let second = ies.0.remove(1);
            /// pdu.set_protocol_ies(ies)?;
            ///
            /// let deviations = pdu.check()?;
            /// let diagnostics = pdu.criticality_diagnostics_for_response(&deviations);
            /// assert_eq!(diagnostics.procedure_code, None);
            /// assert_eq!(diagnostics.triggering_message, None);
            /// assert_eq!(diagnostics.procedure_criticality, Some(pdu.criticality()));
            /// let items = diagnostics.ies_criticality_diagnostics.unwrap();
            /// assert_eq!(items.0[0].ie_id, second.id);
            #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
            /// ```
            pub fn criticality_diagnostics_for_response(
                &self,
                deviations: &[crate::Deviation],
            ) -> crate::$bindings::CriticalityDiagnostics {
                $crate::check::criticality_diagnostics_for_response(self.criticality(), deviations)
            }
        }

        /// Shows the name of the message, its procedure code, its direction and the
        /// identifiers of the UE:
        ///
        /// ```
        #[doc = concat!("use ", stringify!($name), "::", stringify!($bindings), "::", stringify!($pdu), ";")]
        ///
        #[doc = concat!("let octets = hex::decode(\"", $release, "\").unwrap();")]
        #[doc = concat!("let pdu = ", stringify!($pdu), "::decode(&octets)?;")]
        #[doc = concat!("assert_eq!(pdu.to_string(), \"", $display, "\");")]
        #[doc = concat!("# Ok::<(), ", stringify!($name), "::Error>(())")]
        /// ```
        ///
        /// An unknown procedure is shown by its code.
        impl core::fmt::Display for crate::$bindings::$pdu<'_> {
            fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                use $crate::protocol::Ie;
                let direction = match self.direction() {
                    $crate::Direction::Initiating => "initiating message",
                    $crate::Direction::Successful => "successful outcome",
                    $crate::Direction::Unsuccessful => "unsuccessful outcome",
                };
                let code = self.procedure_code();
                let set = $crate::protocol::object_set::<crate::$protocol>(self.direction(), code);
                match set.map(|set| set.name) {
                    Some(name) => write!(formatter, "{name} (procedure {code}, {direction})")?,
                    None => write!(formatter, "an unknown message (procedure {code}, {direction})")?,
                }
                let (first, second) = (crate::ie::$first::NAME, crate::ie::$second::NAME);
                if let Ok(Some(id)) = self.opt_ie::<crate::ie::$first>() {
                    write!(formatter, ", {first} {}", id.0)?;
                }
                if let Ok(Some(id)) = self.opt_ie::<crate::ie::$second>() {
                    write!(formatter, ", {second} {}", id.0)?;
                }
                match self.opt_ie::<crate::ie::$pair>() {
                    Ok(Some(crate::$bindings::$choice::$both(pair))) => {
                        let (one, other) = (pair.$first_member.0, pair.$second_member.0);
                        write!(formatter, ", {first} {one}, {second} {other}")?;
                    }
                    Ok(Some(crate::$bindings::$choice::$alone(id))) => {
                        write!(formatter, ", {first} {}", id.0)?;
                    }
                    _ => {}
                }
                Ok(())
            }
        }
    };
}
