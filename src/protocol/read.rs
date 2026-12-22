//! The readers of the IEs of a container: one pass over the octets of a message, or over
//! the IEs of a value that is decoded, which decodes the IEs that are asked for alone.

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::errors::{__undecodable_ie, __wrong_message, item_error};
use super::{
    __ItemSet, __ListOfIes, Container, Direction, Field, Ie, InProtocol, List, Message, Pdu,
    Protocol,
};
use crate::{Criticality, Decode, Error, Reader};

/// What a container's IEs are read from: the octets of the message of a PDU, which are
/// scanned as they are read, or the IEs of a message or of a transfer that is decoded.
/// `ies`, `ie` and `items` of a PDU and of a message make one.
pub struct Source<'s, P: Protocol> {
    /// The name that ASN.1 gives the message, which an error names.
    message: &'static str,
    fields: Fields<'s, P>,
}

/// Where the IEs of a source are.
enum Fields<'s, P: Protocol> {
    /// The octets of a message: its extension bit, the count of its IEs, then the IEs.
    Octets(&'s [u8]),
    /// The IEs of a value.
    Decoded(&'s [P::Field<'s>]),
    /// Why the IEs cannot be read.
    Failed(Error),
}

impl<'s, P: Protocol> Source<'s, P> {
    /// The IEs of the octets of a message, which ASN.1 names `message`: a SEQUENCE of a
    /// container of protocol IEs, and what a later release adds.
    #[doc(hidden)]
    pub fn __of_octets(message: &'static str, octets: &'s [u8]) -> Self {
        let fields = Fields::Octets(octets);
        Self { message, fields }
    }

    /// The IEs of a value that is decoded, which ASN.1 names `message`.
    #[doc(hidden)]
    pub fn __of_fields(message: &'static str, fields: &'s [P::Field<'s>]) -> Self {
        let fields = Fields::Decoded(fields);
        Self { message, fields }
    }

    /// No IE, for `error`.
    #[doc(hidden)]
    pub fn __failed(message: &'static str, error: Error) -> Self {
        let fields = Fields::Failed(error);
        Self { message, fields }
    }

    /// The IEs of the message of `pdu`: of a message that ASN.1 names `message` when the
    /// specification has one for it, and an error for a message that has no container of
    /// protocol IEs.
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

    /// Every occurrence of the IE `T`, in the order of the container, each decoded as its
    /// type.
    pub fn ies<T: Ie<Protocol = P>>(self) -> Ies<'s, T> {
        let message = self.message;
        Ies {
            walk: self.walk(),
            message,
            ie: PhantomData,
        }
    }

    /// The first occurrence of the IE `T`, decoded as its type; `None` when the container
    /// has none.
    pub fn ie<T: Ie<Protocol = P>>(self) -> Option<Result<T::Value<'s>, Error>> {
        self.ies::<T>().next()
    }

    /// The items of the first occurrence of the list `L`, each decoded as the IE of its
    /// single container: nothing when the container has no such list.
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

    /// The first occurrence of the IE `T`, as it is in the container.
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

    /// The IEs of the source, in their order.
    #[doc(hidden)]
    #[inline]
    pub fn __walk(self) -> __Walk<'s, P> {
        self.walk()
    }

    /// The IEs of the source, in their order.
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

/// The octets of the value of an IE, borrowed from what the IEs are read from: in one
/// piece, or in fragments, which a read of the IE from its first octet gathers.
#[derive(Clone, Copy)]
pub(super) enum Value<'s> {
    /// The octets of the value.
    Whole(&'s [u8]),
    /// The octets of the IE, from its first one, whose value came in fragments.
    Fragmented(&'s [u8]),
}

impl<'s> Value<'s> {
    /// The octets of the value: borrowed when they are in one piece, and gathered from
    /// their fragments otherwise, by the read that the walk made of the IE.
    pub(super) fn octets<P: Protocol>(&self) -> Result<Cow<'s, [u8]>, Error> {
        match self {
            Value::Whole(octets) => Ok(Cow::Borrowed(octets)),
            Value::Fragmented(field) => {
                let field = P::Field::decode(&mut Reader::new(field))?;
                Ok(Cow::Owned(field.value().to_vec()))
            }
        }
    }
}

/// One IE of a container, as it is there: what the macro that extracts IEs keeps of the
/// first occurrence of each that a field asks for, before it decodes it.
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
    /// The identifier of the IE.
    #[inline]
    pub fn id(&self) -> u16 {
        self.id
    }

    /// The value of the IE, decoded as the type of `T`, in a message that ASN.1 names
    /// `message`: an error of the kind `UndecodableIe` when it does not decode.
    #[inline]
    pub fn decode<T: Ie<Protocol = P>>(&self, message: &str) -> Result<T::Value<'s>, Error> {
        let read = match self.value {
            Value::Whole(octets) => crate::decode::<T::Value<'s>>(octets),
            Value::Fragmented(_) => self
                .value
                .octets::<P>()
                .and_then(|octets| gathered::<T>(&octets)),
        };
        match read {
            Ok(value) => Ok(value),
            Err(error) => Err(self.undecodable(error, message)),
        }
    }
}

/// The value of the IE `T` that octets gathered from fragments hold, which borrows nothing
/// from them: seldom, and apart from the usual path.
#[cold]
#[inline(never)]
fn gathered<'s, T: Ie>(octets: &[u8]) -> Result<T::Value<'s>, Error> {
    T::__owned(octets)
}

/// The IEs of a container, one after the other: what the macro that extracts IEs walks.
#[doc(hidden)]
pub enum __Walk<'s, P: Protocol> {
    /// The octets of a message, as they are read: the IEs start on an octet, `at`.
    Octets {
        octets: &'s [u8],
        at: usize,
        message: &'static str,
        left: usize,
        position: usize,
        extended: bool,
    },
    /// The IEs of a value.
    Decoded {
        fields: &'s [P::Field<'s>],
        position: usize,
    },
    /// An error, which is given once.
    Failed(Option<Error>),
}

/// The criticality and the open type that `octets` start with, in the layout that a sender
/// mostly writes, and the octets after them: the criticality in the first octet, and the
/// octets of the type after their length in one octet or in two. `None` for another layout,
/// and for one that a reader notes a fault of. The codec reads those, and it reads the same
/// from this layout, which the tests hold them to.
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

/// The IE at the start of `octets`, in the layout of [`criticality_and_value`] after its
/// identifier in two octets, and the octets after it.
#[inline(always)]
pub(super) fn usual(octets: &[u8]) -> Option<(u16, Criticality, &[u8], &[u8])> {
    let (id, rest) = octets.split_first_chunk()?;
    let (criticality, value, rest) = criticality_and_value(rest)?;
    Some((u16::from_be_bytes(*id), criticality, value, rest))
}

/// The PDU that `octets` are, in the layout of [`criticality_and_value`] after its
/// direction and its procedure code in an octet each.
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

/// The next IE of the octets of a container, which starts on the octet `at`: its
/// identifier, its criticality, its value and the octet after it.
#[inline(always)]
pub(super) fn field<'s, P: Protocol>(
    octets: &'s [u8],
    at: usize,
) -> Result<(u16, Criticality, Value<'s>, usize), Error> {
    match usual(&octets[at..]) {
        Some((id, criticality, value, rest)) => Ok((
            id,
            criticality,
            Value::Whole(value),
            octets.len() - rest.len(),
        )),
        None => unusual::<P>(octets, at),
    }
}

/// The IE that starts on the octet `at` of the octets of a container, in another layout than
/// the one of [`usual`], as the codec of the IE reads it.
#[cold]
#[inline(never)]
fn unusual<'s, P: Protocol>(
    octets: &'s [u8],
    at: usize,
) -> Result<(u16, Criticality, Value<'s>, usize), Error> {
    let mut reader = Reader::new(&octets[at..]);
    let field = P::Field::decode(&mut reader)?;
    // An open type ends on an octet.
    let next = at + reader.position() / 8;
    let value = match field.value().as_borrowed() {
        Some(value) => Value::Whole(value),
        None => Value::Fragmented(&octets[at..next]),
    };
    Ok((field.id(), field.criticality(), value, next))
}

impl<'s, P: Protocol> __Walk<'s, P> {
    /// The IEs of the octets of a message: its extension bit, then its container, whose
    /// count comes first, in the two octets after the first (X.691 §11.9.4.1, §11.5.7.3).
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

    /// The next IE of the identifier `id`, or why the IEs cannot be read, which is given
    /// once: the IEs of other identifiers are passed over in one loop.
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
                    let Ok((found, _, _, next)) = field::<P>(octets, here) else {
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

    /// The next IE, or why the IEs cannot be read, which is given once.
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
                match field::<P>(octets, *at) {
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

/// Every occurrence of the IE `T` in a container, in its order, each decoded as the type
/// of `T`: `ies::<T>()` of a PDU or of a message.
///
/// The octets of the message of a PDU are read as the iterator goes: an IE of another
/// identifier is passed over, and its value is not decoded. An error ends it: the value of
/// an occurrence that does not decode is an error of the kind `UndecodableIe`, after which
/// the next occurrence is read, and octets that are no container of protocol IEs an error
/// of the kind `Decode`, which is the last item.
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

/// An iterator over the items of a list of single containers, each decoded as the IE `T`.
///
/// `items()` of the type of a list and `items::<L>()` of a PDU or of a message create it.
/// The second reads the octets of the list and does not build the list.
///
/// An item of another IE is skipped when its criticality is `ignore` or `notify`, as clause
/// 10.3.4.2 of TS 36.413 says. `check()` of a PDU reports it.
///
/// # Errors
///
/// - `UnexpectedIe` for an item of another IE whose criticality is `reject`. The iterator
///   goes on after it.
/// - `UndecodableIe` for an item that does not decode. The iterator goes on after it.
/// - `UndecodableIe`, with the IE of the list, for octets that are no list. The iterator
///   ends after it.
pub struct Items<'s, T: Ie> {
    state: State<'s, T::Protocol>,
    ie: PhantomData<T>,
}

/// Where the items of a list are.
enum State<'s, P: Protocol> {
    /// The octets of the list.
    Walking(Walking<'s, P>),
    /// The IEs of a list that is decoded, and the name that ASN.1 gives its type.
    Decoded(
        &'static str,
        core::iter::Enumerate<core::slice::Iter<'s, P::Field<'s>>>,
    ),
    Failed(Option<Error>),
    Done,
}

/// A list of single containers, as it is read: the octets of the list IE, which the
/// errors name, where the next item is, and how many are left.
struct Walking<'s, P: Protocol> {
    list: __Entry<'s, P>,
    /// The name that ASN.1 gives the type of the list.
    name: &'static str,
    octets: Cow<'s, [u8]>,
    message: &'static str,
    at: usize,
    left: usize,
    index: usize,
}

impl<'s, P: Protocol> Walking<'s, P> {
    /// The list of the IE `list`, whose items and size are in `set`: its count is read.
    fn of(
        list: __Entry<'s, P>,
        message: &'static str,
        set: &'static __ItemSet,
    ) -> Result<Self, Error> {
        let octets = match list.value.octets::<P>() {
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

    /// The item after the one that was read, of `used` octets.
    fn advance(&mut self, used: usize) -> usize {
        self.at += used;
        self.left -= 1;
        self.index += 1;
        self.index - 1
    }
}

impl<'s, P: Protocol> __Entry<'s, P> {
    /// `error` is why the value of this IE does not decode.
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
                            field::<T::Protocol>(octets, walking.at).map(
                                |(id, criticality, value, next)| {
                                    let value = (id == T::ID).then(|| match value {
                                        Value::Whole(value) => crate::decode(value),
                                        value => value
                                            .octets::<T::Protocol>()
                                            .and_then(|octets| T::__owned(&octets)),
                                    });
                                    (value, id, criticality, next)
                                },
                            )
                        }
                        Cow::Owned(octets) => field::<T::Protocol>(octets, walking.at).map(
                            |(id, criticality, value, next)| {
                                let value = (id == T::ID).then(|| {
                                    let octets = value.octets::<T::Protocol>();
                                    octets.and_then(|octets| T::__owned(&octets))
                                });
                                (value, id, criticality, next)
                            },
                        ),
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

/// The items of the first occurrence of the list `L` among `fields`, the IEs of a value
/// that ASN.1 names `message`.
#[doc(hidden)]
pub fn items_of_fields<'s, L: List>(
    message: &'static str,
    fields: &'s [<L::Protocol as Protocol>::Field<'s>],
) -> Items<'s, L::Item> {
    Source::__of_fields(message, fields).items::<L>()
}

/// The items of the list `L`, whose entries are `fields`, each an IE `T`.
#[doc(hidden)]
pub fn __items_of_list<'s, L: __ListOfIes, T: Ie>(
    fields: &'s [<T::Protocol as Protocol>::Field<'s>],
) -> Items<'s, T> {
    Items {
        state: State::Decoded(L::__ITEMS.list, fields.iter().enumerate()),
        ie: PhantomData,
    }
}

/// For the bindings: the entries of the list of single containers `L`.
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

/// The IE that starts at the octet where `reader` is.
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

/// For the macro that extracts IEs: that the IEs are read from a `N`, or from a PDU that
/// holds one, and the name that ASN.1 gives `N`.
#[diagnostic::on_unimplemented(
    message = "the IEs are read from a `{Self}`, which is no `{N}`, nor a PDU that holds one",
    label = "a `{N}`, or a PDU that holds one, is expected here",
    note = "the name after the first argument of the macro is the type of the message or of \
            the transfer that the IEs are read from"
)]
#[doc(hidden)]
pub trait __Holds<N> {
    /// The name that ASN.1 gives `N`, or why `self` does not hold one.
    fn __message(&self) -> Result<&'static str, Error>;
}

impl<'a, M: Container<'a>> __Holds<M> for M {
    #[inline]
    fn __message(&self) -> Result<&'static str, Error> {
        Ok(M::NAME)
    }
}

impl<'s, P: Protocol> Source<'s, P> {
    /// For the macro that extracts IEs: each IE, given to `each`, then what follows them,
    /// which is no container of protocol IEs; an error when the IEs cannot be read, as the
    /// codec of the message would say.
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
        let (extended, count) = head(octets).map_err(|error| error.of_message(Some(message)))?;
        let mut at = 3;
        for position in 0..count {
            let (id, criticality, value, next) = match field::<P>(octets, at) {
                Ok(field) => field,
                Err(error) => {
                    return Err(error.in_field("protocol_ies").of_message(Some(message)));
                }
            };
            at = next;
            each(__Entry {
                position,
                id,
                criticality,
                value,
                protocol: PhantomData,
            });
        }
        tail(octets, at, extended).map_err(|error| error.of_message(Some(message)))
    }
}

/// The extension bit of the octets of a message, and the count of the IEs of its
/// container, in the two octets after the first (X.691 §11.9.4.1, §11.5.7.3).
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

/// What a later release adds to the message after its container, which ends on the octet
/// `at`, when its extension bit says so. Octets after it trail, and are not read (X.691
/// §11.1.4).
#[inline]
fn tail(octets: &[u8], at: usize, extended: bool) -> Result<(), Error> {
    if !extended {
        return Ok(());
    }
    let mut reader = Reader::new(octets);
    reader.octets(at)?;
    reader.skip_additions()
}

/// For the macro that extracts IEs: what the IEs are read from, a message or a transfer,
/// or a PDU, which the registry of a protocol implements this for.
#[doc(hidden)]
pub trait __Source<'s> {
    /// The protocol.
    type Protocol: Protocol;
    /// The IEs of `self` as a `N`.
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

/// For the registry of a protocol: that a PDU holds the message `M`, and the name that
/// ASN.1 gives it; an error of the kind `WrongMessage` for another message.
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
