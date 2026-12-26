//! Reads the IEs of a container in one pass, and decodes only those that are asked for.

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::errors::{__undecodable_ie, __wrong_message, item_error};
use super::{
    __ItemSet, __ListOfIes, Container, Direction, Field, Ie, InProtocol, List, Message, Pdu,
    Protocol,
};
use crate::{Criticality, Decode, Error, Reader};

/// The IEs that `ie`, `ies` and `items` read: the octets of a message, or a decoded
/// message or transfer.
pub struct Source<'s, P: Protocol> {
    // The name in ASN.1, for the errors.
    message: &'static str,
    fields: Fields<'s, P>,
}

enum Fields<'s, P: Protocol> {
    // The octets of a message.
    Octets(&'s [u8]),
    // The IEs of a decoded message.
    Decoded(&'s [P::Field<'s>]),
    // Why the IEs cannot be read.
    Failed(Error),
}

impl<'s, P: Protocol> Source<'s, P> {
    /// The IEs of the octets of the message `message`.
    #[doc(hidden)]
    pub fn __of_octets(message: &'static str, octets: &'s [u8]) -> Self {
        let fields = Fields::Octets(octets);
        Self { message, fields }
    }

    /// The IEs of the decoded message `message`.
    #[doc(hidden)]
    pub fn __of_fields(message: &'static str, fields: &'s [P::Field<'s>]) -> Self {
        let fields = Fields::Decoded(fields);
        Self { message, fields }
    }

    /// No IE, but this error.
    #[doc(hidden)]
    pub fn __failed(message: &'static str, error: Error) -> Self {
        let fields = Fields::Failed(error);
        Self { message, fields }
    }

    /// The IEs of the message in `pdu`. An error for a private message.
    #[doc(hidden)]
    pub fn __of_pdu<X: Pdu<'s> + InProtocol<Protocol = P>>(pdu: &'s X) -> Source<'s, P> {
        let set = super::object_set::<P>(pdu.direction(), pdu.procedure_code());
        match set {
            Some(set) if set.ies.is_none() => {
                Self::__failed(set.name, Error::no_protocol_ies(set.name))
            }
            set => {
                let name = set.map_or("message", |set| set.name);
                let value = pdu.value();
                Self::__of_octets(name, value.as_slice())
            }
        }
    }

    /// Returns an iterator over every occurrence of the IE `T`.
    pub fn ies<T: Ie<Protocol = P>>(self) -> Ies<'s, T> {
        let message = self.message;
        Ies {
            walk: self.walk(),
            message,
            ie: PhantomData,
        }
    }

    /// Decodes the first IE `T`, or returns `None` if there is none.
    pub fn ie<T: Ie<Protocol = P>>(self) -> Option<Result<T::Value<'s>, Error>> {
        self.ies::<T>().next()
    }

    /// Returns an iterator over the items of the first list `L`. It is empty if there is
    /// none.
    pub fn items<L: List<Protocol = P>>(self) -> Items<'s, L::Item> {
        let message = self.message;
        let state = match self.ies_entries::<L>() {
            None => State::Done,
            Some(Err(error)) => State::Failed(Some(error)),
            Some(Ok(entry)) => match Walking::of(entry, message, L::__ITEMS) {
                Ok(walking) => State::Walking(walking),
                Err(error) => State::Failed(Some(error)),
            },
        };
        Items {
            state,
            ie: PhantomData,
        }
    }

    // The first IE `T`, not decoded.
    fn ies_entries<T: Ie<Protocol = P>>(self) -> Option<Result<__Entry<'s, P>, Error>> {
        let mut walk = self.walk();
        loop {
            match walk.next_of(T::ID)? {
                Ok(entry) if entry.id == T::ID => return Some(Ok(entry)),
                Ok(_) => {}
                Err(error) => return Some(Err(error)),
            }
        }
    }

    /// The IEs, in their order.
    #[doc(hidden)]
    #[inline]
    pub fn __walk(self) -> __Walk<'s, P> {
        self.walk()
    }

    #[inline]
    fn walk(self) -> __Walk<'s, P> {
        match self.fields {
            Fields::Octets(octets) => __Walk::of_octets(self.message, octets),
            Fields::Decoded(fields) => __Walk::Decoded {
                fields,
                position: 0,
            },
            Fields::Failed(error) => __Walk::Failed(Some(error)),
        }
    }
}

// The value of an IE, borrowed from the message.
#[derive(Clone, Copy)]
pub(super) enum Value<'s> {
    Whole(&'s [u8]),
    // The open type including all its length determinants.
    Fragmented(&'s [u8]),
}

impl<'s> Value<'s> {
    // Compare the replacement with the received value without joining fragments.
    pub(super) fn matches(&self, replacement: &[u8]) -> Result<bool, Error> {
        match self {
            Self::Whole(bytes) => Ok(*bytes == replacement),
            Self::Fragmented(wire) => {
                let mut left = Some(replacement);
                Reader::new(wire).visit_octets(|piece| {
                    left = left.and_then(|bytes| bytes.strip_prefix(piece));
                })?;
                Ok(left == Some(&[]))
            }
        }
    }

    // The octets of the value. Fragments are copied into one piece.
    pub(super) fn octets(&self) -> Result<Cow<'s, [u8]>, Error> {
        match self {
            Value::Whole(octets) => Ok(Cow::Borrowed(octets)),
            Value::Fragmented(encoded) => {
                let value = Reader::new(encoded).open_type()?;
                Ok(Cow::Owned(value.into_vec()))
            }
        }
    }
}

/// An IE of a container, not decoded.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct __Entry<'s, P: Protocol> {
    position: usize,
    id: u16,
    criticality: Criticality,
    value: Value<'s>,
    protocol: PhantomData<P>,
}

impl<'s, P: Protocol> __Entry<'s, P> {
    /// Returns the identifier.
    #[inline]
    pub fn id(&self) -> u16 {
        self.id
    }

    /// Decodes the value as the IE `T`, in the message `message`.
    #[inline]
    pub fn decode<T: Ie<Protocol = P>>(&self, message: &str) -> Result<T::Value<'s>, Error> {
        let read = match self.value {
            Value::Whole(octets) => crate::decode::<T::Value<'s>>(octets),
            Value::Fragmented(_) => self
                .value
                .octets()
                .and_then(|octets| gathered::<T>(&octets)),
        };
        match read {
            Ok(value) => Ok(value),
            Err(error) => Err(self.undecodable(error, message)),
        }
    }
}

// Decodes a value that came in fragments. It borrows nothing.
#[cold]
#[inline(never)]
fn gathered<'s, T: Ie>(octets: &[u8]) -> Result<T::Value<'s>, Error> {
    T::__owned(octets)
}

/// The IEs of a container, one after the other.
#[doc(hidden)]
pub enum __Walk<'s, P: Protocol> {
    // The octets of a message. The next IE starts at the octet `at`.
    Octets {
        octets: &'s [u8],
        at: usize,
        message: &'static str,
        left: usize,
        position: usize,
        extended: bool,
    },
    // The IEs of a decoded message.
    Decoded {
        fields: &'s [P::Field<'s>],
        position: usize,
    },
    // An error, which is returned once.
    Failed(Option<Error>),
}

// The criticality and the open type at the start of `octets`, and the octets after them,
// in the layout that most senders write. `None` for another layout or a fault: the codec
// reads these.
#[inline(always)]
fn criticality_and_value(octets: &[u8]) -> Option<(Criticality, &[u8], &[u8])> {
    let [criticality, rest @ ..] = octets else {
        return None;
    };
    // Its six low bits are padding.
    let criticality = match criticality {
        0x00 => Criticality::Reject,
        0x40 => Criticality::Ignore,
        0x80 => Criticality::Notify,
        _ => return None,
    };
    let (length, rest) = match rest {
        [length @ 0..=0x7f, rest @ ..] => (usize::from(*length), rest),
        [first @ 0x80..=0xbf, second, rest @ ..] => {
            let length = usize::from(first & 0x3f) << 8 | usize::from(*second);
            // A shorter length is written in one octet.
            (length >= 0x80).then_some((length, rest))?
        }
        _ => return None,
    };
    let (value, rest) = rest.split_at_checked(length)?;
    Some((criticality, value, rest))
}

// The IE at the start of `octets` in this layout, and the octets after it.
#[inline(always)]
pub(super) fn usual(octets: &[u8]) -> Option<(u16, Criticality, &[u8], &[u8])> {
    let (id, rest) = octets.split_first_chunk()?;
    let (criticality, value, rest) = criticality_and_value(rest)?;
    Some((u16::from_be_bytes(*id), criticality, value, rest))
}

/// Reads a PDU in this layout.
#[doc(hidden)]
#[inline(always)]
pub fn __usual_pdu(octets: &[u8]) -> Option<(Direction, u8, Criticality, &[u8])> {
    let [direction, procedure_code, rest @ ..] = octets else {
        return None;
    };
    // The index of the alternative after the extension bit of the CHOICE, then padding.
    let direction = match direction {
        0x00 => Direction::Initiating,
        0x20 => Direction::Successful,
        0x40 => Direction::Unsuccessful,
        _ => return None,
    };
    let (criticality, value, _) = criticality_and_value(rest)?;
    Some((direction, *procedure_code, criticality, value))
}

// The IE at the octet `at`, and the octet after it.
#[inline(always)]
pub(super) fn field(
    octets: &[u8],
    at: usize,
) -> Result<(u16, Criticality, Value<'_>, usize), Error> {
    match usual(&octets[at..]) {
        Some((id, criticality, value, rest)) => Ok((
            id,
            criticality,
            Value::Whole(value),
            octets.len() - rest.len(),
        )),
        None => unusual(octets, at),
    }
}

// The same for an IE in another layout, read by the codec.
#[cold]
#[inline(never)]
fn unusual(octets: &[u8], at: usize) -> Result<(u16, Criticality, Value<'_>, usize), Error> {
    let mut reader = Reader::new(&octets[at..]);
    let id = reader
        .unsigned(0, 65535, false)
        .map_err(crate::in_field("id"))? as u16;
    let criticality = Criticality::decode(&mut reader).map_err(crate::in_field("criticality"))?;
    let start = at + reader.position().div_ceil(8);
    let value = reader
        .octets_in_one_piece()
        .map_err(crate::in_field("value"))?;
    let next = at + reader.position() / 8;
    let value = match value {
        Some(value) => Value::Whole(value),
        None => Value::Fragmented(&octets[start..next]),
    };
    Ok((id, criticality, value, next))
}

impl<'s, P: Protocol> __Walk<'s, P> {
    // Reads the extension bit and the number of IEs (X.691 §11.9.4.1, §11.5.7.3).
    fn of_octets(message: &'static str, octets: &'s [u8]) -> Self {
        match head(octets) {
            Ok((extended, left)) => Self::Octets {
                octets,
                at: 3,
                message,
                left,
                position: 0,
                extended,
            },
            Err(error) => Self::Failed(Some(error.of_message(Some(message)))),
        }
    }

    // The next IE `id`, or the error, once.
    #[inline]
    fn next_of(&mut self, id: u16) -> Option<Result<__Entry<'s, P>, Error>> {
        match self {
            Self::Decoded { fields, position } => {
                let found = fields[*position..]
                    .iter()
                    .position(|field| field.id() == id);
                let Some(found) = found else {
                    *position = fields.len();
                    return None;
                };
                *position += found;
                self.next()
            }
            Self::Octets {
                octets,
                at,
                left,
                position,
                ..
            } => {
                let (mut here, mut count, mut index) = (*at, *left, *position);
                while count > 0 {
                    // The identifier of the IE at `here`, and the octet after it; the walk
                    // gives the error of one that does not read.
                    let Ok((found, _, _, next)) = field(octets, here) else {
                        break;
                    };
                    if found == id {
                        break;
                    }
                    here = next;
                    count -= 1;
                    index += 1;
                }
                (*at, *left, *position) = (here, count, index);
                self.next()
            }
            Self::Failed(_) => self.next(),
        }
    }

    // The next IE, or the error, once.
    #[inline(always)]
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Result<__Entry<'s, P>, Error>> {
        match self {
            Self::Decoded { fields, position } => {
                let field = fields.get(*position)?;
                let entry = __Entry {
                    position: *position,
                    id: field.id(),
                    criticality: field.criticality(),
                    value: Value::Whole(field.value().as_slice()),
                    protocol: PhantomData,
                };
                *position += 1;
                Some(Ok(entry))
            }
            Self::Failed(error) => error.take().map(Err),
            Self::Octets {
                octets,
                at,
                message,
                left,
                position,
                extended,
            } => {
                let message = *message;
                if *left == 0 {
                    // What a later release adds to the message, after the container.
                    let end = tail(octets, *at, *extended);
                    let end = end.map_err(|error| error.of_message(Some(message)));
                    *self = Self::Failed(end.err());
                    return self.next();
                }
                match field(octets, *at) {
                    Ok((id, criticality, value, next)) => {
                        let entry = __Entry {
                            position: *position,
                            id,
                            criticality,
                            value,
                            protocol: PhantomData,
                        };
                        *at = next;
                        *left -= 1;
                        *position += 1;
                        Some(Ok(entry))
                    }
                    Err(error) => {
                        let error = error.in_field("protocol_ies").of_message(Some(message));
                        *self = Self::Failed(Some(error));
                        self.next()
                    }
                }
            }
        }
    }
}

/// An iterator over every occurrence of the IE `T`.
///
/// `ies::<T>()` of a PDU or a message returns it.
///
/// # Errors
///
/// - `UndecodableIe` if a value cannot be decoded. The iterator continues.
/// - `Limit` if a value exceeds the decoder's range. The iterator continues.
/// - `WrongMessage`: the private message, which has no protocol IEs.
/// - `Decode`: the list of IEs cannot be read, for example because the octets end too
///   early. The iterator ends.
pub struct Ies<'s, T: Ie> {
    walk: __Walk<'s, T::Protocol>,
    message: &'static str,
    ie: PhantomData<T>,
}

impl<'s, T: Ie> Iterator for Ies<'s, T> {
    type Item = Result<T::Value<'s>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.walk.next_of(T::ID)? {
                Ok(entry) if entry.id == T::ID => return Some(entry.decode::<T>(self.message)),
                Ok(_) => {}
                Err(error) => return Some(Err(error)),
            }
        }
    }
}

/// An iterator over the items of a list, each of which is the IE `T`.
///
/// `items()` of a list and `items::<L>()` of a PDU or a message return it. The second
/// one does not allocate the list.
///
/// An item of another IE is skipped if its criticality is `ignore` or `notify`
/// (TS 36.413 clause 10.3.4.2). `check()` of a PDU reports it.
///
/// # Errors
///
/// - `UnexpectedIe`: an item of another IE has the criticality `reject`. The iterator
///   continues.
/// - `UndecodableIe` if an item cannot be decoded. The iterator continues.
/// - `Limit` if an item exceeds the decoder's range. The iterator continues.
/// - `UndecodableIe` for the IE of the list: the octets are not a list. The iterator
///   ends.
/// - `WrongMessage`: the private message, which has no protocol IEs.
/// - `Decode`: the list of IEs cannot be read, for example because the octets end too
///   early. The iterator ends.
pub struct Items<'s, T: Ie> {
    state: State<'s, T::Protocol>,
    ie: PhantomData<T>,
}

enum State<'s, P: Protocol> {
    Walking(Walking<'s, P>),
    // The name of the list in ASN.1, and its items.
    Decoded(
        &'static str,
        core::iter::Enumerate<core::slice::Iter<'s, P::Field<'s>>>,
    ),
    Failed(Option<Error>),
    Done,
}

// The octets of a list, the position of the next item and the number of items left.
struct Walking<'s, P: Protocol> {
    list: __Entry<'s, P>,
    // The name of the type in ASN.1.
    name: &'static str,
    octets: Cow<'s, [u8]>,
    message: &'static str,
    at: usize,
    left: usize,
    index: usize,
}

impl<'s, P: Protocol> Walking<'s, P> {
    fn of(
        list: __Entry<'s, P>,
        message: &'static str,
        set: &'static __ItemSet,
    ) -> Result<Self, Error> {
        let octets = match list.value.octets() {
            Ok(octets) => octets,
            Err(error) => return Err(list.undecodable(error, message)),
        };
        let mut reader = Reader::new(&octets);
        match reader.size(set.size.0, set.size.1) {
            Ok(left) => {
                // An item starts on an octet: its identifier is octet-aligned.
                let at = reader.position().div_ceil(8);
                Ok(Self {
                    list,
                    name: set.list,
                    octets,
                    message,
                    at,
                    left,
                    index: 0,
                })
            }
            Err(error) => Err(list.undecodable(error, message)),
        }
    }

    // Goes to the next item, and returns the index of the last one.
    fn advance(&mut self, used: usize) -> usize {
        self.at += used;
        self.left -= 1;
        self.index += 1;
        self.index - 1
    }
}

impl<'s, P: Protocol> __Entry<'s, P> {
    #[cold]
    fn undecodable(&self, error: Error, message: &str) -> Error {
        __undecodable_ie::<P>(error, message, self.id, self.criticality, self.position)
    }
}

impl<'s, T: Ie> Iterator for Items<'s, T> {
    type Item = Result<T::Value<'s>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // The next item: its value, decoded as the type of `T` when it is that IE, then
            // its identifier, its criticality and its position, with the list for an error.
            let (value, item, name, ie) = match &mut self.state {
                State::Done => return None,
                State::Failed(error) => return error.take().map(Err),
                State::Decoded(name, fields) => {
                    let (index, field) = fields.next()?;
                    let (id, criticality) = (field.id(), field.criticality());
                    let value = (id == T::ID).then(|| crate::decode(field.value().as_slice()));
                    (value, (id, criticality, index), *name, None)
                }
                State::Walking(walking) => {
                    if walking.left == 0 {
                        // Octets after the last item trail, and are not read (X.691
                        // §11.1.4).
                        self.state = State::Done;
                        return None;
                    }
                    // The single container is read as an IE of a message is.
                    let read = match &walking.octets {
                        Cow::Borrowed(octets) => {
                            let octets: &'s [u8] = octets;
                            field(octets, walking.at).map(|(id, criticality, value, next)| {
                                let value = (id == T::ID).then(|| match value {
                                    Value::Whole(value) => crate::decode(value),
                                    value => value.octets().and_then(|octets| T::__owned(&octets)),
                                });
                                (value, id, criticality, next)
                            })
                        }
                        Cow::Owned(octets) => {
                            field(octets, walking.at).map(|(id, criticality, value, next)| {
                                let value = (id == T::ID).then(|| {
                                    let octets = value.octets();
                                    octets.and_then(|octets| T::__owned(&octets))
                                });
                                (value, id, criticality, next)
                            })
                        }
                    };
                    match read {
                        Ok((value, id, criticality, next)) => {
                            let index = walking.advance(next - walking.at);
                            let ie = (walking.list.id, walking.list.position);
                            (value, (id, criticality, index), walking.name, Some(ie))
                        }
                        Err(error) => {
                            let error = walking.list.undecodable(error, walking.message);
                            self.state = State::Done;
                            return Some(Err(error));
                        }
                    }
                }
            };
            let error = match value {
                Some(Ok(value)) => return Some(Ok(value)),
                Some(Err(error)) => Some(error),
                None if item.1 == Criticality::Reject => None,
                // Another IE, which the receiver ignores.
                None => continue,
            };
            return Some(Err(item_error::<T::Protocol>(name, ie, item, error)));
        }
    }
}

/// Returns an iterator over the items of the first list `L` in `fields`, the IEs of
/// `message`.
#[doc(hidden)]
pub fn items_of_fields<'s, L: List>(
    message: &'static str,
    fields: &'s [<L::Protocol as Protocol>::Field<'s>],
) -> Items<'s, L::Item> {
    Source::__of_fields(message, fields).items::<L>()
}

/// Returns an iterator over the items of the list `L`.
#[doc(hidden)]
pub fn __items_of_list<'s, L: __ListOfIes, T: Ie>(
    fields: &'s [<T::Protocol as Protocol>::Field<'s>],
) -> Items<'s, T> {
    Items {
        state: State::Decoded(L::__ITEMS.list, fields.iter().enumerate()),
        ie: PhantomData,
    }
}

/// Reads the items of the list `L`.
#[doc(hidden)]
pub fn __read_items<'a, L: __ListOfIes, F: Field<'a>>(
    reader: &mut Reader<'a>,
) -> Result<Vec<F>, Error> {
    let set = L::__ITEMS;
    let count = reader.size(set.size.0, set.size.1)?;
    reader.holds(set, count);
    let mut list = reader.list(count);
    for _ in 0..count {
        // An item starts on an octet.
        reader.align();
        list.push(read_field(reader)?);
    }
    Ok(list)
}

#[inline(always)]
pub(super) fn read_field<'a, F: Field<'a>>(reader: &mut Reader<'a>) -> Result<F, Error> {
    match usual(reader.rest()) {
        Some((id, criticality, value, rest)) => {
            reader.go_to(rest);
            Ok(F::__new(id, criticality, value.into()))
        }
        None => F::decode(reader),
    }
}

/// Checks that the IEs are read from an `N`, or from a PDU that has one.
#[diagnostic::on_unimplemented(
    message = "the IEs are read from a `{Self}`, which is no `{N}`, nor a PDU that holds one",
    label = "a `{N}`, or a PDU that holds one, is expected here",
    note = "the name after the first argument of the macro is the type of the message or of \
            the transfer that the IEs are read from"
)]
#[doc(hidden)]
pub trait __Holds<N> {
    /// Returns the name of `N` in ASN.1, or an error if `self` has another message.
    fn __message(&self) -> Result<&'static str, Error>;
}

impl<'a, M: Container<'a>> __Holds<M> for M {
    #[inline]
    fn __message(&self) -> Result<&'static str, Error> {
        Ok(M::NAME)
    }
}

impl<'s, P: Protocol> Source<'s, P> {
    /// Calls `each` with every IE. Returns an error if the IEs cannot be read.
    #[doc(hidden)]
    #[inline]
    pub fn __each(self, mut each: impl FnMut(__Entry<'s, P>)) -> Result<(), Error> {
        let message = self.message;
        let octets = match self.fields {
            Fields::Octets(octets) => octets,
            Fields::Failed(error) => return Err(error),
            Fields::Decoded(fields) => {
                for (position, field) in fields.iter().enumerate() {
                    each(__Entry {
                        position,
                        id: field.id(),
                        criticality: field.criticality(),
                        value: Value::Whole(field.value().as_slice()),
                        protocol: PhantomData,
                    });
                }
                return Ok(());
            }
        };
        visit(octets, |position, id, criticality, value, _| {
            each(__Entry {
                position,
                id,
                criticality,
                value,
                protocol: PhantomData,
            });
        })
        .map(|_| ())
        .map_err(|error| error.of_message(Some(message)))
    }
}

// Walk the encoded IEs and validate any additions before returning the count
// and offset of the additions. Each range includes the complete IE envelope.
#[inline]
pub(super) fn visit<'a>(
    octets: &'a [u8],
    mut each: impl FnMut(usize, u16, Criticality, Value<'a>, core::ops::Range<usize>),
) -> Result<(usize, Option<usize>), Error> {
    let (extended, count) = head(octets)?;
    let mut at = 3;
    for position in 0..count {
        let (id, criticality, value, next) =
            field(octets, at).map_err(|error| error.in_field("protocol_ies"))?;
        each(position, id, criticality, value, at..next);
        at = next;
    }
    tail(octets, at, extended)?;
    Ok((count, extended.then_some(at)))
}

// The extension bit of a message and the number of its IEs (X.691 §11.9.4.1, §11.5.7.3).
#[inline]
fn head(octets: &[u8]) -> Result<(bool, usize), Error> {
    match octets {
        [] => Err(Error::new(crate::ErrorKind::Decode, "there are no octets")),
        [first, high, low, ..] => {
            let count = usize::from(u16::from_be_bytes([*high, *low]));
            Ok((first & 0x80 != 0, count))
        }
        // The codec says why the octets are no container.
        _ => {
            let mut reader = Reader::new(octets);
            let extended = reader.bit()?;
            let count = reader.size(0, 65535);
            Ok((
                extended,
                count.map_err(|error| error.in_field("protocol_ies"))?,
            ))
        }
    }
}

// Skips the extension additions after the IEs. Octets after them are ignored (X.691
// §11.1.4).
#[inline]
fn tail(octets: &[u8], at: usize, extended: bool) -> Result<(), Error> {
    if !extended {
        return Ok(());
    }
    let mut reader = Reader::new(octets);
    reader.octets(at)?;
    reader.skip_additions()
}

/// What `__extract_ies!` reads: a message, a transfer or a PDU.
#[doc(hidden)]
pub trait __Source<'s> {
    /// The protocol.
    type Protocol: Protocol;
    /// Returns the IEs of `self` as an `N`.
    fn __source<N>(&'s self) -> Result<Source<'s, Self::Protocol>, Error>
    where
        Self: __Holds<N>;
}

impl<'s, 'a: 's, M: Container<'a>> __Source<'s> for M {
    type Protocol = <M as InProtocol>::Protocol;

    #[inline]
    fn __source<N>(&'s self) -> Result<Source<'s, Self::Protocol>, Error>
    where
        Self: __Holds<N>,
    {
        let name = <Self as __Holds<N>>::__message(self)?;
        Ok(Source::__of_fields(name, self.__fields()))
    }
}

/// Returns the name of the message `M`, or an error of the kind `WrongMessage` if the
/// PDU has another message.
#[doc(hidden)]
pub fn __pdu_holds<'p, 'a, X: Pdu<'p>, M: Message<'a, Protocol = X::Protocol>>(
    pdu: &X,
) -> Result<&'static str, Error> {
    let (direction, code) = (pdu.direction(), pdu.procedure_code());
    if (direction, code) != (M::DIRECTION, M::PROCEDURE_CODE) {
        return Err(__wrong_message::<X::Protocol>(M::NAME, direction, code));
    }
    if !M::__OF_PROTOCOL_IES {
        return Err(Error::no_protocol_ies(M::NAME));
    }
    Ok(M::NAME)
}
