//! The functions behind the macros that build a PDU and an IE.

use alloc::format;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{__ListOfIes, Container, Field, Ie, Message, Pdu, Presence, Protocol};
use crate::{Criticality, Encode, Error, ErrorKind, Octets, Writer};

// Encodes a value as an IE.
pub(super) fn field<P: Protocol, T: Encode>(
    id: u16,
    criticality: Criticality,
    value: &T,
) -> Result<P::Field<'static>, Error> {
    let octets = crate::encode(value).map(Octets::owned)?;
    Ok(P::Field::__new(id, criticality, octets))
}

/// Encodes the items of the list `L`, with the criticality of its object set.
///
/// # Errors
///
/// `Encode`: an item does not encode. The error has its index.
#[doc(hidden)]
#[allow(clippy::type_complexity)]
pub fn __items_of<'a, L: __ListOfIes, T: Ie>(
    items: impl IntoIterator<Item = T::Value<'a>>,
) -> Result<Vec<<T::Protocol as Protocol>::Field<'static>>, Error> {
    let set = L::__ITEMS;
    let items = items.into_iter().enumerate();
    let items = items.map(|(index, item)| {
        field::<T::Protocol, _>(T::ID, set.criticality, &item).map_err(|error| {
            error.of(format!(
                "the item {index} of this {} does not encode",
                set.list
            ))
        })
    });
    items.collect()
}

/// Returns the criticality of the IE `id` in the object set of `M`.
///
/// Call it in a `const` block: an IE that the set does not have is then an error of the
/// compiler, with the text `why`.
#[doc(hidden)]
pub const fn __assigned<'a, M: Container<'a>>(id: u16, why: &str) -> Criticality {
    match super::assigned_in(M::__IES, id) {
        Some(criticality) => criticality,
        None => panic!("{}", why),
    }
}

/// Changes the value of the first IE `T`. Returns `false` if there is none.
#[doc(hidden)]
pub fn __set_ie<'a, T: Ie, F: Field<'a>>(
    fields: &mut [F],
    value: &T::Value<'_>,
) -> Result<bool, Error> {
    let Some(field) = fields.iter_mut().find(|field| field.id() == T::ID) else {
        return Ok(false);
    };
    let octets = crate::encode(value).map(Octets::owned)?;
    *field = F::__new(T::ID, field.criticality(), octets);
    Ok(true)
}

/// Changes the value of the IE `T`, or adds the IE after those that precede it in the
/// object set `set`. `name` is the name of the container in ASN.1.
#[doc(hidden)]
pub fn __put_ie<'a, T: Ie, F: Field<'a>>(
    name: &str,
    set: &[(u16, Criticality, Presence)],
    fields: &mut Vec<F>,
    value: &T::Value<'_>,
) -> Result<(), Error> {
    if __set_ie::<T, F>(fields, value)? {
        return Ok(());
    }
    let (before, assigned) = placement::<T>(set);
    let assigned = assigned.ok_or_else(|| unassigned::<T>(name))?;
    let at = fields
        .iter()
        .rposition(|field| before(field.id()))
        .map_or(0, |last| last + 1);
    let octets = crate::encode(value).map(Octets::owned)?;
    fields.insert(at, F::__new(T::ID, assigned, octets));
    Ok(())
}

// A new IE follows the last of the IEs that precede it in the object set.
pub(super) fn placement<T: Ie>(
    set: &[(u16, Criticality, Presence)],
) -> (impl Fn(u16) -> bool + '_, Option<Criticality>) {
    let place = set.iter().position(|(id, ..)| *id == T::ID);
    let earlier = &set[..place.unwrap_or(0)];
    let before = move |id| earlier.iter().any(|(known, ..)| *known == id);
    (before, place.map(|index| set[index].1))
}

#[cold]
pub(super) fn unassigned<T: Ie>(name: &str) -> Error {
    Error::new(ErrorKind::Argument, format!("{name} has no IE {}", T::NAME))
}

/// A message that is being written.
///
/// Each IE is written into the octets of the message at once, without a buffer of its
/// own.
#[doc(hidden)]
pub struct __Message<P: Protocol> {
    octets: Vec<u8>,
    count: usize,
    // The error of the first IE that did not encode.
    error: Option<Error>,
    protocol: PhantomData<P>,
}

impl<P: Protocol> __Message<P> {
    /// Starts a message with its extension bit and room for the number of its IEs (X.691
    /// §19.1, §20.6, §11.5.7.3).
    #[doc(hidden)]
    #[allow(clippy::new_without_default)]
    #[inline]
    pub fn new() -> Self {
        // Room for a message of the usual size, so that its octets seldom move as the IEs
        // are written.
        let mut octets = Vec::with_capacity(256);
        octets.extend_from_slice(&[0, 0, 0]);
        Self {
            octets,
            count: 0,
            error: None,
            protocol: PhantomData,
        }
    }

    /// Writes an IE.
    #[doc(hidden)]
    #[inline]
    pub fn ie<T: Encode>(&mut self, id: u16, criticality: Criticality, value: &T) {
        if self.error.is_some() {
            return;
        }
        let start = self.octets.len();
        let mut writer = Writer::new(&mut self.octets);
        writer.octets(&id.to_be_bytes());
        let written = criticality.encode(&mut writer);
        let value_start = writer.begin_open_type();
        match written.and_then(|()| value.encode(&mut writer)) {
            Ok(()) => {
                writer.end_open_type(value_start);
                self.count += 1;
            }
            Err(error) => {
                self.octets.truncate(start);
                self.error = Some(error.encoding(T::NAME));
            }
        }
    }

    /// Returns what the macro builds of `M`: the PDU of a message, or an octet string that
    /// contains a transfer.
    #[doc(hidden)]
    pub fn built<'a, M: Container<'a, Protocol = P>>(self) -> Result<M::__Built, Error> {
        self.octets().map(M::__built)
    }

    /// Returns the PDU of the message `M`.
    #[doc(hidden)]
    pub fn pdu<'a, M: Message<'a, Protocol = P>>(
        self,
        criticality: Criticality,
    ) -> Result<P::Pdu<'static>, Error> {
        let octets = self.octets()?;
        Ok(__pdu_of::<M>(criticality, octets))
    }

    /// Returns the octets, or the error of the first IE that did not encode.
    #[inline]
    fn octets(mut self) -> Result<Octets<'static>, Error> {
        if let Some(error) = self.error {
            return Err(error);
        }
        // A container has 65535 IEs at most.
        let Ok(count) = u16::try_from(self.count) else {
            return Err(too_many_ies(self.count));
        };
        self.octets[1..3].copy_from_slice(&count.to_be_bytes());
        Ok(Octets::owned(self.octets))
    }
}

#[cold]
fn too_many_ies(count: usize) -> Error {
    Error::new(ErrorKind::Encode, "the value does not encode")
        .because(format!(
            "a size of {count} is outside its constraint (0..65535)"
        ))
        .of_protocol_ies(count)
}

/// Returns the PDU of the message `M`, whose encoding is `octets`.
#[doc(hidden)]
#[inline]
pub fn __pdu_of<'a, M: Message<'a>>(
    criticality: Criticality,
    octets: Octets<'static>,
) -> <M::Protocol as Protocol>::Pdu<'static> {
    Pdu::__of(M::DIRECTION, M::PROCEDURE_CODE, criticality, octets)
}

/// Does not compile if `M` is a private message, which has no protocol IEs.
#[doc(hidden)]
#[inline]
pub fn __message_of_protocol_ies<'a, M: Container<'a>>() {
    const {
        assert!(
            M::__OF_PROTOCOL_IES,
            "the message has private IEs, and no container of protocol IEs"
        )
    };
}
