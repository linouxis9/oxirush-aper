//! What the macros that build a PDU and an IE call: the octets of a message, written IE by
//! IE, and the criticality that an object set assigns.

use alloc::format;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{__ListOfIes, Container, Field, Ie, Message, Pdu, Presence, Protocol};
use crate::{Criticality, Encode, Error, ErrorKind, Octets, Writer};

/// One entry of the IEs of a container, which is the identifier of an IE, its criticality
/// and its value in an open type, or why the value does not encode.
pub(super) fn field<P: Protocol, T: Encode>(
    id: u16,
    criticality: Criticality,
    value: &T,
) -> Result<P::Field<'static>, Error> {
    let octets = crate::encode(value).map(Octets::owned)?;
    Ok(P::Field::__new(id, criticality, octets))
}

/// The entries of the list of single containers `L` for `items`, each an IE `T` with the
/// criticality that the list assigns it.
///
/// # Errors
///
/// An error of the kind `Encode`, which says which item does not encode.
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

/// Returns the criticality that the object set of `M` assigns to the IE `id`.
///
/// It is for a `const` block: an IE that the set does not have is an error of the compiler,
/// with the text `why`.
#[doc(hidden)]
pub const fn __assigned<'a, M: Container<'a>>(id: u16, why: &str) -> Criticality {
    match super::assigned_in(M::__IES, id) {
        Some(criticality) => criticality,
        None => panic!("{}", why),
    }
}

/// For `set_ie` of a message and of a transfer: the value of the first occurrence of the
/// IE `T` among `fields` is `value`, in an open type; `false` when there is none.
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

/// For `put_ie` of a message, of a transfer and of a PDU: `value` is the value of the IE `T`
/// among `fields`, the IEs of a container that ASN.1 names `name` and whose object set is
/// `set`. An IE that is not there is added after those that the set has before it.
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
    let Some(place) = set.iter().position(|(id, ..)| *id == T::ID) else {
        let why = format!("{name} has no IE {}", T::NAME);
        return Err(Error::new(ErrorKind::Argument, why));
    };
    let before = |field: &F| set[..place].iter().any(|(id, ..)| *id == field.id());
    let at = fields.iter().rposition(before).map_or(0, |last| last + 1);
    let octets = crate::encode(value).map(Octets::owned)?;
    fields.insert(at, F::__new(T::ID, set[place].1, octets));
    Ok(())
}

/// For the macro that builds a PDU: the message that is being written, a container of
/// protocol IEs. Each IE is written into the octets of the message, with its value in its
/// open type, so that a PDU is built without octets for each IE.
#[doc(hidden)]
pub struct __Message<P: Protocol> {
    octets: Vec<u8>,
    count: usize,
    /// Why the first IE that did not encode did not.
    error: Option<Error>,
    protocol: PhantomData<P>,
}

impl<P: Protocol> __Message<P> {
    /// A message without an IE yet: its extension bit, and the place of the count of its
    /// IEs, which is two octets (X.691 (02/2021) §19.1, §20.6, §11.5.7.3).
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

    /// One more IE: its identifier, its criticality, and its value in an open type.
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

    /// The PDU of the message `M` of these IEs, with the direction and the procedure code
    /// of that message, or the first error of an IE that did not encode.
    #[doc(hidden)]
    pub fn pdu<'a, M: Message<'a, Protocol = P>>(
        mut self,
        criticality: Criticality,
    ) -> Result<P::Pdu<'static>, Error> {
        if let Some(error) = self.error {
            return Err(error);
        }
        // A container has 65535 IEs at most.
        let Ok(count) = u16::try_from(self.count) else {
            let size = Error::new(ErrorKind::Encode, "the value does not encode").because(format!(
                "a size of {} is outside its constraint (0..65535)",
                self.count
            ));
            return Err(size.of_protocol_ies(self.count));
        };
        self.octets[1..3].copy_from_slice(&count.to_be_bytes());
        let value = Octets::owned(self.octets);
        Ok(<P::Pdu<'static> as Pdu<'static>>::__of(
            M::DIRECTION,
            M::PROCEDURE_CODE,
            criticality,
            value,
        ))
    }
}

/// For the macro that builds one IE: `M` is a message, or a transfer, and a container of
/// protocol IEs.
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
