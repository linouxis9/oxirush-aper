//! Octet strings that are borrowed or owned.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::fmt;
use core::ops::{Deref, DerefMut};

/// An OCTET STRING or the content of an open type, borrowed or owned.
///
/// Decoding can borrow the input. Call [`into_owned`](Self::into_owned) to keep
/// the octets after the input is dropped.
///
/// `Debug` shows only the length. Use [`as_slice`](Self::as_slice) for the bytes.
///
/// ```
/// use oxirush_aper::Octets;
///
/// // Borrowed, and owned
/// let received = [0x7e, 0x00, 0x41];
/// let borrowed = Octets::from(&received[..]);
/// let owned = Octets::from(vec![0x7e, 0x00, 0x41]);
/// assert_eq!(borrowed, owned);
///
/// // It reads as a slice
/// assert_eq!(borrowed.len(), 3);
/// assert_eq!(borrowed[0], 0x7e);
/// assert_eq!(borrowed, [0x7e, 0x00, 0x41]);
///
/// // Kept after `received` is gone
/// let kept: Octets<'static> = borrowed.into_owned();
/// assert_eq!(format!("{kept:?}"), "3 octets");
/// ```
#[derive(Clone, Default)]
pub struct Octets<'a>(Cow<'a, [u8]>);

/// [`Octets`] that borrow nothing, for a struct that keeps them.
pub type OwnedOctets = Octets<'static>;

impl<'a> Octets<'a> {
    /// An empty octet string.
    pub const EMPTY: Self = Self(Cow::Borrowed(&[]));

    /// Borrows a slice.
    pub const fn borrowed(octets: &'a [u8]) -> Self {
        Self(Cow::Borrowed(octets))
    }

    /// Takes ownership of a vector.
    pub const fn owned(octets: Vec<u8>) -> Octets<'static> {
        Octets(Cow::Owned(octets))
    }

    /// Returns the octets as a slice.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    /// Returns `true` if the octets are borrowed.
    pub fn is_borrowed(&self) -> bool {
        matches!(self.0, Cow::Borrowed(_))
    }

    /// Returns the borrowed slice, or `None` if the octets are owned.
    ///
    /// The slice can outlive this value.
    pub fn as_borrowed(&self) -> Option<&'a [u8]> {
        match self.0 {
            Cow::Borrowed(octets) => Some(octets),
            Cow::Owned(_) => None,
        }
    }

    /// Returns an owned copy, for a struct that keeps it.
    ///
    /// Octets that are already owned are moved, not copied.
    #[doc(alias("to_owned", "owned", "keep"))]
    pub fn into_owned(self) -> Octets<'static> {
        Octets(Cow::Owned(self.0.into_owned()))
    }

    /// Converts the octets into a vector. Borrowed octets are copied.
    pub fn into_vec(self) -> Vec<u8> {
        self.0.into_owned()
    }

    /// Returns the octets as a mutable slice. Borrowed octets are copied first.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.0.to_mut()
    }

    /// Appends an octet. Borrowed octets are copied first.
    pub fn push(&mut self, octet: u8) {
        self.0.to_mut().push(octet);
    }

    /// Appends a slice. An empty slice leaves borrowed octets borrowed.
    pub fn extend_from_slice(&mut self, more: &[u8]) {
        if !more.is_empty() {
            self.0.to_mut().extend_from_slice(more);
        }
    }

    /// Changes the length. New octets are set to `octet`.
    /// Borrowed octets stay borrowed unless the length increases.
    pub fn resize(&mut self, length: usize, octet: u8) {
        match length <= self.len() {
            true => self.truncate(length),
            false => self.0.to_mut().resize(length, octet),
        }
    }

    /// Shortens the octets to `length`. Does nothing if they are shorter
    /// already. Borrowed octets stay borrowed.
    pub fn truncate(&mut self, length: usize) {
        match &mut self.0 {
            Cow::Borrowed(octets) => *octets = &octets[..length.min(octets.len())],
            Cow::Owned(octets) => octets.truncate(length),
        }
    }

    /// Removes all octets.
    pub fn clear(&mut self) {
        self.truncate(0);
    }
}

impl Deref for Octets<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

/// Borrowed octets are copied first.
impl DerefMut for Octets<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.as_mut_slice()
    }
}

impl AsRef<[u8]> for Octets<'_> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl Borrow<[u8]> for Octets<'_> {
    fn borrow(&self) -> &[u8] {
        &self.0
    }
}

impl<'s> IntoIterator for &'s Octets<'_> {
    type Item = &'s u8;
    type IntoIter = core::slice::Iter<'s, u8>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// Collects owned octets.
impl FromIterator<u8> for Octets<'_> {
    fn from_iter<I: IntoIterator<Item = u8>>(octets: I) -> Self {
        Self(Cow::Owned(octets.into_iter().collect()))
    }
}

impl<'a> From<&'a [u8]> for Octets<'a> {
    fn from(octets: &'a [u8]) -> Self {
        Self(Cow::Borrowed(octets))
    }
}

impl<'a, const N: usize> From<&'a [u8; N]> for Octets<'a> {
    fn from(octets: &'a [u8; N]) -> Self {
        Self(Cow::Borrowed(octets))
    }
}

impl<'a> From<&'a Vec<u8>> for Octets<'a> {
    fn from(octets: &'a Vec<u8>) -> Self {
        Self(Cow::Borrowed(octets))
    }
}

impl From<Vec<u8>> for Octets<'_> {
    fn from(octets: Vec<u8>) -> Self {
        Self(Cow::Owned(octets))
    }
}

impl From<Box<[u8]>> for Octets<'_> {
    fn from(octets: Box<[u8]>) -> Self {
        Self(Cow::Owned(octets.into_vec()))
    }
}

impl<const N: usize> From<[u8; N]> for Octets<'_> {
    fn from(octets: [u8; N]) -> Self {
        Self(Cow::Owned(octets.to_vec()))
    }
}

impl<'a> From<Cow<'a, [u8]>> for Octets<'a> {
    fn from(octets: Cow<'a, [u8]>) -> Self {
        Self(octets)
    }
}

impl<'a> From<Octets<'a>> for Vec<u8> {
    fn from(octets: Octets<'a>) -> Self {
        octets.into_vec()
    }
}

impl PartialEq for Octets<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Octets<'_> {}

impl PartialOrd for Octets<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Octets<'_> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

impl core::hash::Hash for Octets<'_> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

impl PartialEq<[u8]> for Octets<'_> {
    fn eq(&self, other: &[u8]) -> bool {
        self.as_slice() == other
    }
}

impl PartialEq<&[u8]> for Octets<'_> {
    fn eq(&self, other: &&[u8]) -> bool {
        self.as_slice() == *other
    }
}

impl PartialEq<Vec<u8>> for Octets<'_> {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<const N: usize> PartialEq<[u8; N]> for Octets<'_> {
    fn eq(&self, other: &[u8; N]) -> bool {
        self.as_slice() == other
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for Octets<'_> {
    fn eq(&self, other: &&[u8; N]) -> bool {
        self.as_slice() == *other
    }
}

impl PartialEq<Octets<'_>> for &[u8] {
    fn eq(&self, other: &Octets<'_>) -> bool {
        *self == other.as_slice()
    }
}

impl<const N: usize> PartialEq<Octets<'_>> for [u8; N] {
    fn eq(&self, other: &Octets<'_>) -> bool {
        self == other.as_slice()
    }
}

impl PartialEq<Octets<'_>> for [u8] {
    fn eq(&self, other: &Octets<'_>) -> bool {
        self == other.as_slice()
    }
}

impl PartialEq<Octets<'_>> for Vec<u8> {
    fn eq(&self, other: &Octets<'_>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

/// An OCTET STRING without a size constraint.
impl crate::AsnType for Octets<'_> {
    const NAME: &'static str = "OCTET STRING";
}

impl<'a> crate::Decode<'a> for Octets<'a> {
    fn decode(reader: &mut crate::Reader<'a>) -> Result<Self, crate::Error> {
        reader.octet_string(0, crate::UNBOUNDED, false)
    }
}

impl crate::Encode for Octets<'_> {
    fn encode(&self, writer: &mut crate::Writer<'_>) -> Result<(), crate::Error> {
        writer.octet_string(self, 0, crate::UNBOUNDED, false)
    }

    #[inline]
    fn room(&self) -> usize {
        self.len() + 8
    }
}

#[cfg(feature = "tree")]
impl crate::json::Tree for Octets<'_> {
    const NAME: &'static str = "OCTET STRING";

    fn to_tree(&self) -> crate::json::Value {
        crate::json::octets(self)
    }

    fn from_tree(
        value: &crate::json::Value,
        reading: &mut crate::json::Reading,
    ) -> Result<Self, crate::json::Refused> {
        crate::json::read_octets(reading, value)
    }
}

/// Shows the length of the value. Open types may contain keys.
impl fmt::Debug for Octets<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} octets", self.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::vec;

    #[test]
    fn octets_are_borrowed_or_owned_and_compare_by_what_they_hold() {
        let received = vec![1u8, 2, 3];
        let borrowed = Octets::from(&received);
        assert!(borrowed.is_borrowed());
        let owned = Octets::from(vec![1u8, 2, 3]);
        assert!(!owned.is_borrowed());
        assert_eq!(borrowed, owned);
        assert_eq!(borrowed, [1, 2, 3]);
        assert_eq!(borrowed, vec![1, 2, 3]);
        assert_eq!(borrowed, &[1u8, 2, 3][..]);
        assert_eq!(received, borrowed);
        let (less, more) = (Octets::from([1u8, 2]), Octets::from([1u8, 3]));
        assert!(less < more);
        assert_eq!(Octets::EMPTY.len(), 0);
        assert_eq!(Octets::default(), Octets::EMPTY);

        let kept: Octets<'static> = borrowed.clone().into_owned();
        assert!(!kept.is_borrowed());
        assert_eq!(kept.clone().into_vec(), [1, 2, 3]);
        assert_eq!(Vec::from(kept), [1, 2, 3]);

        let mut changed = borrowed;
        changed.push(4);
        assert_eq!(changed, [1, 2, 3, 4]);
        assert_eq!(format!("{changed:?}"), "4 octets");
    }

    #[test]
    fn a_change_copies_borrowed_octets_only_if_it_must() {
        let received = [1u8, 2, 3];
        let mut octets = Octets::from(&received);
        octets.extend_from_slice(&[]);
        octets.resize(3, 0);
        octets.truncate(5);
        octets.truncate(2);
        assert!(octets.is_borrowed());
        assert_eq!(octets, &[1, 2]);
        octets.resize(4, 9);
        octets.extend_from_slice(&[7]);
        octets[0] = 8;
        assert!(!octets.is_borrowed());
        assert_eq!(octets, [8, 2, 9, 9, 7]);
        assert_eq!((&octets).into_iter().copied().collect::<Octets>(), octets);
        octets.clear();
        assert!(octets.is_empty());
        assert_eq!(received, [1, 2, 3]);
    }
}
