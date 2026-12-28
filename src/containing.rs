//! Octet strings that contain a value of a known type.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use core::ops::Deref;

use crate::{AsnType, Decode, Encode, Error, Octets, Reader, UNBOUNDED, Writer};

/// The encoding of an `X`, for a field that ASN.1 writes as `OCTET STRING (CONTAINING X)`.
///
/// It holds the octets. [`of`](Self::of) encodes an `X`, and [`decode`](Self::decode)
/// decodes it. Decoding the message around it does not look into the octets.
///
/// Octets that are already encoded convert with `into()`, and are not checked. It reads as
/// [`Octets`].
///
/// ```
/// use oxirush_aper::{Containing, Criticality, Error};
///
/// // ENUMERATED {reject, ignore, notify}: two bits
/// let field = Containing::of(&Criticality::Notify)?;
/// assert_eq!(*field, [0x80]);
/// assert_eq!(field.decode()?, Criticality::Notify);
///
/// // Octets from another node, passed on as they are
/// let field: Containing<Criticality> = vec![0x40].into();
/// assert_eq!(field.decode()?, Criticality::Ignore);
/// # Ok::<(), Error>(())
/// ```
pub struct Containing<'a, X> {
    octets: Octets<'a>,
    // An `X` can be made from the octets, and none is held: a `Containing` is `Send`
    // whatever `X` is, and its lifetime can be shortened.
    contained: PhantomData<fn() -> X>,
}

impl<'a, X> Containing<'a, X> {
    /// Encodes `value`.
    ///
    /// If `value` borrows, so does the result. Call [`into_owned`](Self::into_owned) to keep
    /// it, which copies nothing.
    ///
    /// # Errors
    ///
    /// `Encode`: the value does not encode.
    pub fn of(value: &X) -> Result<Self, Error>
    where
        X: Encode,
    {
        crate::encode(value).map(Self::from)
    }

    /// Decodes the value. It can borrow from this field.
    ///
    /// Octets after the value are ignored, as [`decode`](crate::decode()) does.
    ///
    /// # Errors
    ///
    /// `Decode`: the octets do not hold an `X`.
    pub fn decode(&'a self) -> Result<X, Error>
    where
        X: Decode<'a>,
    {
        crate::decode(&self.octets)
    }

    /// Returns an owned copy, for a struct that keeps it.
    ///
    /// Octets that are already owned are moved, not copied.
    #[doc(alias("to_owned", "owned", "keep"))]
    #[inline]
    pub fn into_owned(self) -> Containing<'static, X::Owned>
    where
        X: __Contained,
    {
        self.octets.into_owned().into()
    }
}

/// A type that an octet string contains, for [`Containing::into_owned`].
#[doc(hidden)]
pub trait __Contained {
    /// The type with the lifetime `'static`.
    type Owned;
}

impl<'a, X> Deref for Containing<'a, X> {
    type Target = Octets<'a>;

    #[inline]
    fn deref(&self) -> &Octets<'a> {
        &self.octets
    }
}

impl<X> AsRef<[u8]> for Containing<'_, X> {
    fn as_ref(&self) -> &[u8] {
        &self.octets
    }
}

impl<'a, X> From<Octets<'a>> for Containing<'a, X> {
    #[inline]
    fn from(octets: Octets<'a>) -> Self {
        Self {
            octets,
            contained: PhantomData,
        }
    }
}

// The types that convert to `Octets`
macro_rules! from_octets {
    ($($octets:ty $([$size:ident])?),* $(,)?) => {$(
        impl<'a, X $(, const $size: usize)?> From<$octets> for Containing<'a, X> {
            fn from(octets: $octets) -> Self {
                Octets::from(octets).into()
            }
        }
    )*};
}

from_octets! {
    Vec<u8>,
    Box<[u8]>,
    Cow<'a, [u8]>,
    [u8; N] [N],
    &'a [u8],
    &'a Vec<u8>,
    &'a [u8; N] [N],
}

impl<'a, X> From<Containing<'a, X>> for Octets<'a> {
    fn from(field: Containing<'a, X>) -> Self {
        field.octets
    }
}

impl<X> Clone for Containing<'_, X> {
    fn clone(&self) -> Self {
        self.octets.clone().into()
    }
}

impl<X> PartialEq for Containing<'_, X> {
    fn eq(&self, other: &Self) -> bool {
        self.octets == other.octets
    }
}

impl<X> Eq for Containing<'_, X> {}

impl<X> Hash for Containing<'_, X> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.octets.hash(state);
    }
}

/// Shows the length, as [`Octets`] do. The value may contain a key.
impl<X> fmt::Debug for Containing<'_, X> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.octets.fmt(formatter)
    }
}

impl<X> AsnType for Containing<'_, X> {
    const NAME: &'static str = "OCTET STRING";
}

impl<'a, X> Decode<'a> for Containing<'a, X> {
    #[inline]
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        reader.octet_string(0, UNBOUNDED, false).map(Self::from)
    }
}

impl<X> Encode for Containing<'_, X> {
    #[inline]
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        self.octets.encode(writer)
    }

    #[inline]
    fn room(&self) -> usize {
        self.octets.room()
    }
}
