//! Reads aligned PER.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::error::check_bounds;
use crate::protocol::{__ItemSet, __Lists};
use crate::{
    BitString, Bits, Error, ErrorKind, Fault, Faults, ObjectIdentifier, Octets, UNBOUNDED,
};

// The items of one fragment unit (X.691 §11.9.3.8).
const SIXTEEN_K: usize = 16384;

// In octets. A count comes from the peer, so a list never reserves more than
// this for it.
const RESERVED: usize = 4096;

/// Reads the fields of an aligned PER encoding, one after the other.
///
/// Each method reads one field and moves past it. It skips padding by itself.
/// Values borrow from the input.
///
/// ```
/// use oxirush_aper::Reader;
///
/// // INTEGER (0..7), then INTEGER (0..65535), which is two octets after padding
/// let mut reader = Reader::new(&[0b1010_0000, 0x12, 0x34]);
/// assert_eq!(reader.unsigned(0, 7, false)?, 5);
/// assert_eq!(reader.unsigned(0, 65535, false)?, 0x1234);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
///
/// # Constraints
///
/// Most methods take the constraint of the ASN.1 type as arguments:
///
/// | Argument | Meaning |
/// |----------|---------|
/// | `lower`, `upper` | The smallest and largest value or size, inclusive. Use [`UNBOUNDED`] for a string without a limit |
/// | `extensible` | Whether the constraint ends with `, ...` |
///
/// # Errors
///
/// A method fails if the input ends too early, or if the value is outside its
/// constraint. Create the reader with [`noting`](Self::noting) to also find
/// encodings that are readable but not valid.
///
/// An argument that is not possible, such as a lower bound above the upper one, is
/// an error of the kind [`Argument`](crate::ErrorKind::Argument).
pub struct Reader<'a> {
    // The octets of which no bit is read yet.
    rest: &'a [u8],
    // The octet before `rest`, whose lowest `left` bits are not read yet, 7 at
    // most.
    octet: u8,
    left: usize,
    // Octets that `rest` had at the start.
    length: usize,
    // Octets after the ones that fit in a bit count. `finish` reports them.
    beyond: usize,
    // What the reader notes, or `None` for a reader that notes nothing.
    notes: Option<Notes<'a>>,
}

struct Notes<'a> {
    faults: Faults,
    // Whether a value was read that may be outside its extension root.
    later: bool,
    // Where the lists of IEs inside the value are, for a check of these IEs.
    lists: Option<&'a mut __Lists>,
}

// IEs inside a value, from the octet `at`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Held {
    pub(crate) of: Of,
    pub(crate) at: usize,
    // `at` is in this one of `__Lists::gathered`, or in the octets of the value.
    pub(crate) gathered: Option<usize>,
    // How many, or `None` for a container whose number of IEs is at `at`.
    pub(crate) count: Option<usize>,
}

// What the IEs inside a value are.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Of {
    // The items of a list of single containers.
    List(&'static __ItemSet),
    // The extensions of a type, by the name that ASN.1 gives it, and its extension set.
    Extended(&'static str, &'static ExtensionSet),
}

/// The IEs that a type may have as its extensions: the identifier, the name and the
/// criticality of each.
pub(crate) type ExtensionSet = [(u16, &'static str, crate::Criticality)];

// The octets may hold a key, so `Debug` shows how many there are.
impl fmt::Debug for Reader<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Reader")
            .field("position", &self.position())
            .field("octets", &self.length)
            .field("faults", self.faults())
            .finish()
    }
}

impl Clone for Reader<'_> {
    fn clone(&self) -> Self {
        let notes = self.notes.as_ref().map(|notes| Notes {
            faults: notes.faults,
            later: notes.later,
            // The clone does not note where the lists are.
            lists: None,
        });
        Self { notes, ..*self }
    }
}

impl<'a> Reader<'a> {
    /// Creates a reader at the start of `octets`.
    #[inline]
    pub fn new(octets: &'a [u8]) -> Self {
        // The position is in bits, so 32-bit systems read at most 512 MiB. No
        // slice of a 64-bit system reaches its limit.
        match usize::BITS {
            64 => Self::whole(octets, 0),
            _ => Self::taking(octets, usize::MAX / 8),
        }
    }

    #[inline]
    fn taking(octets: &'a [u8], most: usize) -> Self {
        match octets.split_at_checked(most) {
            Some((taken, beyond)) => Self::whole(taken, beyond.len()),
            None => Self::whole(octets, 0),
        }
    }

    #[inline]
    fn whole(octets: &'a [u8], beyond: usize) -> Self {
        Self {
            rest: octets,
            octet: 0,
            left: 0,
            length: octets.len(),
            beyond,
            notes: None,
        }
    }

    // A reader that records the faults, and adds to `lists` where the lists of IEs are.
    #[inline]
    pub(crate) fn noting_lists(octets: &'a [u8], lists: &'a mut __Lists) -> Self {
        let mut reader = Self::new(octets);
        reader.notes = Some(Notes {
            faults: Faults::new(),
            later: false,
            lists: Some(lists),
        });
        reader
    }

    // The `count` items of `list` are next.
    #[inline]
    pub(crate) fn holds(&mut self, list: &'static __ItemSet, count: usize) {
        if self.notes.is_some() {
            self.note_ies(Of::List(list), Some(count));
        }
    }

    #[cold]
    #[inline(never)]
    fn note_ies(&mut self, of: Of, count: Option<usize>) {
        // An IE starts on an octet, because its identifier is aligned. So does the number
        // of the IEs of a container.
        let at = self.position().div_ceil(8);
        let lists = self.notes.as_mut().and_then(|notes| notes.lists.as_mut());
        if let Some(lists) = lists {
            lists.held.push(Held {
                of,
                at,
                gathered: None,
                count,
            });
        }
    }

    // For the bindings: the extension container of the type `extended`, whose extension set
    // is `set`, is next.
    #[doc(hidden)]
    #[inline]
    pub fn extension_container(&mut self, extended: &'static str, set: &'static ExtensionSet) {
        if self.notes.is_some() {
            self.note_ies(Of::Extended(extended, set), None);
        }
    }

    // For the bindings: the one extension of the CHOICE `extended`, whose extension set is
    // `set`, is next.
    #[doc(hidden)]
    #[inline]
    pub fn choice_extension(&mut self, extended: &'static str, set: &'static ExtensionSet) {
        if self.notes.is_some() {
            self.note_ies(Of::Extended(extended, set), Some(1));
        }
    }

    /// Creates a reader that also records encoding faults. See [`Fault`].
    ///
    /// It reads the same values as a reader from [`new`](Self::new).
    ///
    /// ```
    /// use oxirush_aper::{Fault, Reader, UNBOUNDED};
    ///
    /// // An OCTET STRING of one octet, whose length is in two octets
    /// let mut reader = Reader::noting(&[0x80, 0x01, 0xaa]);
    /// assert_eq!(reader.octet_string(0, UNBOUNDED, false)?, [0xaa]);
    /// assert_eq!(reader.faults()[0].fault, Fault::LengthInTwoOctets);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn noting(octets: &'a [u8]) -> Self {
        let mut reader = Self::new(octets);
        reader.notes = Some(Notes {
            faults: Faults::new(),
            later: false,
            lists: None,
        });
        reader
    }

    /// Returns the faults found so far.
    ///
    /// This is empty if the reader was not created with
    /// [`noting`](Self::noting).
    #[inline]
    pub fn faults(&self) -> &Faults {
        const NONE: &Faults = &Faults::new();
        self.notes.as_ref().map_or(NONE, |notes| &notes.faults)
    }

    // Whether a value was read that may be outside its extension root, for a reader that
    // notes it.
    pub(crate) fn later(&self) -> bool {
        self.notes.as_ref().is_some_and(|notes| notes.later)
    }

    #[inline]
    fn note_later(&mut self) {
        if let Some(notes) = &mut self.notes {
            notes.later = true;
        }
    }

    #[cold]
    #[inline(never)]
    fn note(&mut self, fault: Fault, bit: usize) {
        if let Some(notes) = &mut self.notes {
            notes.faults.push(fault, bit);
        }
    }

    // A value inside the root must not use the extension form (X.691 §13.1,
    // §16.6, §17.3, §30.4).
    #[inline]
    fn note_root(&mut self, in_root: bool, bit: usize) {
        if in_root {
            self.note(Fault::RootAsExtension, bit);
        }
    }

    // Padding must be zero (X.691 §11.1.4). This does not skip it.
    #[inline]
    fn padding(&mut self) {
        if self.left > 0 && self.notes.is_some() && self.octet & ((1 << self.left) - 1) != 0 {
            self.note(Fault::Padding, self.position());
        }
    }

    /// Returns the number of bits read.
    #[inline]
    pub fn position(&self) -> usize {
        (self.length - self.rest.len()) * 8 - self.left
    }

    /// Returns the number of bits left.
    #[inline]
    pub fn remaining(&self) -> usize {
        self.rest.len() * 8 + self.left
    }

    /// Returns the octets left, from the next octet boundary.
    #[inline]
    pub fn rest(&self) -> &'a [u8] {
        self.rest
    }

    // Moves an aligned reader to `rest`, the end of its octets that the caller has not read.
    #[inline]
    pub(crate) fn go_to(&mut self, rest: &'a [u8]) {
        debug_assert!(self.left == 0 && rest.len() <= self.rest.len());
        self.rest = rest;
    }

    /// Ends the value and moves the reader to the end of the input.
    ///
    /// A reader that records faults then reports non-zero padding and any
    /// octets after the value. To use those octets, call [`rest`](Self::rest)
    /// first.
    ///
    /// ```
    /// use oxirush_aper::{Fault, Reader};
    ///
    /// // A BOOLEAN, then an octet that is none of it
    /// let mut reader = Reader::noting(&[0x80, 0x05]);
    /// assert!(reader.bit()?);
    /// assert_eq!(reader.rest(), [0x05]);
    /// reader.finish();
    /// assert_eq!(reader.faults()[0].fault, Fault::TrailingOctets);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn finish(&mut self) {
        self.end(0);
    }

    // Ends the value that started at the bit `start`.
    #[inline]
    fn end(&mut self, start: usize) {
        // A value without bits is encoded as one zero octet.
        if self.position() == start
            && let Some((octet, rest)) = self.rest.split_first()
        {
            if *octet != 0 {
                self.note(Fault::Padding, start);
            }
            self.rest = rest;
        }
        self.align();
        if !self.rest.is_empty() || self.beyond > 0 {
            self.note(Fault::TrailingOctets, self.position());
        }
        (self.rest, self.beyond) = (&[], 0);
    }

    /// Reads one bit: a BOOLEAN, an extension bit, or the presence of an
    /// optional field.
    #[inline]
    pub fn bit(&mut self) -> Result<bool, Error> {
        if self.left == 0 {
            let Some((octet, rest)) = self.rest.split_first() else {
                return Err(Error::ended());
            };
            (self.rest, self.octet, self.left) = (rest, *octet, 8);
        }
        self.left -= 1;
        Ok(self.octet >> self.left & 1 != 0)
    }

    /// Reads up to 64 bits as a number, the most significant bit first.
    #[inline]
    pub fn bits(&mut self, count: usize) -> Result<u64, Error> {
        if count > 64 {
            return Err(Error::count_of_bits(count));
        }
        self.word(count)
    }

    // With a constant `count`, only the cases that it can have are left.
    #[inline(always)]
    fn word(&mut self, count: usize) -> Result<u64, Error> {
        debug_assert!(count <= 64);
        // The mask tells the compiler that `left` is 7 at most.
        let left = self.left & 7;
        if count <= left {
            self.left = left - count;
            let bits = self.octet >> self.left & ((1 << count) - 1);
            return Ok(bits.into());
        }
        // Bits of this octet and of the next one, or of the next one alone.
        let after = count - left;
        if after <= 8
            && let Some((octet, rest)) = self.rest.split_first()
        {
            let first = u64::from(self.octet) & ((1 << left) - 1);
            (self.rest, self.octet, self.left) = (rest, *octet, 8 - after);
            return Ok(first << after | u64::from(*octet) >> self.left);
        }
        // The same for two octets, without the loop of the general function
        if (9..=16).contains(&after)
            && let Some((octets, rest)) = self.rest.split_first_chunk::<2>()
        {
            let first = u64::from(self.octet) & ((1 << left) - 1);
            (self.rest, self.octet, self.left) = (rest, octets[1], 16 - after);
            return Ok(first << after | u64::from(u16::from_be_bytes(*octets)) >> self.left);
        }
        self.bits_of_octets(count)
    }

    // Bits of more octets, or past the end.
    fn bits_of_octets(&mut self, count: usize) -> Result<u64, Error> {
        let after = count - self.left;
        let octets = after.div_ceil(8);
        let Some((held, rest)) = self.rest.split_at_checked(octets) else {
            return Err(Error::ended());
        };
        // `word` calls this for more bits than are left: there is an octet at least
        let Some((last, others)) = held.split_last() else {
            return Ok(0);
        };
        let first = u64::from(self.octet) & ((1 << self.left) - 1);
        let word = others
            .iter()
            .fold(first, |word, octet| word << 8 | u64::from(*octet));
        self.rest = rest;
        self.octet = *last;
        self.left = octets * 8 - after;
        // The last octet separately: with it, `word` may have more than 64 bits.
        Ok(word << (8 - self.left) | u64::from(*last) >> self.left)
    }

    /// Skips the padding up to the next octet boundary.
    #[inline]
    pub fn align(&mut self) {
        self.padding();
        self.left = 0;
    }

    /// Reads one aligned octet.
    #[inline]
    pub fn octet(&mut self) -> Result<u8, Error> {
        self.padding();
        let Some((octet, rest)) = self.rest.split_first() else {
            return Err(Error::ended());
        };
        (self.rest, self.left) = (rest, 0);
        Ok(*octet)
    }

    /// Reads `count` aligned octets.
    #[inline]
    pub fn octets(&mut self, count: usize) -> Result<&'a [u8], Error> {
        self.padding();
        let Some((held, rest)) = self.rest.split_at_checked(count) else {
            return Err(Error::ended());
        };
        (self.rest, self.left) = (rest, 0);
        Ok(held)
    }

    // Unused bits of the last octet are cleared.
    fn aligned_bits(&mut self, count: usize) -> Result<Octets<'a>, Error> {
        let length = count.div_ceil(8);
        let held = self.octets(length)?;
        let Some(last) = held.last() else {
            return Ok(Octets::borrowed(held));
        };
        let unused = length * 8 - count;
        (self.octet, self.left) = (*last, unused);
        if last.trailing_zeros() as usize >= unused {
            return Ok(Octets::borrowed(held));
        }
        // The unused bits belong to the next field, or are non-zero padding.
        let mut owned = held.to_vec();
        owned[length - 1] &= 0xff << unused;
        Ok(Octets::owned(owned))
    }

    /// Reads an INTEGER without negative values.
    ///
    /// `upper` is a bound, `u64::MAX` too. For an INTEGER without an upper bound,
    /// use [`unsigned_from`](Self::unsigned_from).
    ///
    /// # Errors
    ///
    /// - The number is outside its constraint.
    /// - The constraint is extensible, and the number is negative or needs more
    ///   than 64 bits. [`Error::is_of_later_version`] is then `true`.
    #[inline(always)]
    pub fn unsigned(&mut self, lower: u64, upper: u64, extensible: bool) -> Result<u64, Error> {
        check_bounds(lower, upper)?;
        if extensible && self.bit()? {
            return self.unsigned_extension(lower, upper);
        }
        let span = upper.wrapping_sub(lower);
        let offset = self.offset(span)?;
        if offset > span {
            return Err(outside(lower.into(), upper.into(), offset));
        }
        Ok(lower + offset)
    }

    /// Reads an INTEGER that may be negative.
    ///
    /// `lower` and `upper` are bounds, `i64::MIN` and `i64::MAX` too. For an
    /// INTEGER without one of them, use [`signed_from`](Self::signed_from) or
    /// [`signed_unbounded`](Self::signed_unbounded).
    ///
    /// # Errors
    ///
    /// Same as [`unsigned`](Self::unsigned), for the range of an `i64`.
    #[inline(always)]
    pub fn signed(&mut self, lower: i64, upper: i64, extensible: bool) -> Result<i64, Error> {
        check_bounds(lower, upper)?;
        if extensible && self.bit()? {
            return self.signed_extension(lower, upper);
        }
        let span = (upper as u64).wrapping_sub(lower as u64);
        let offset = self.offset(span)?;
        if offset > span {
            return Err(outside(lower.into(), upper.into(), offset));
        }
        Ok((lower as u64).wrapping_add(offset) as i64)
    }

    /// Reads an INTEGER with a lower bound only, such as `INTEGER (0..MAX)`.
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// // INTEGER (1..MAX): a length, then the distance from 1
    /// assert_eq!(Reader::new(&[0x01, 0x04]).unsigned_from(1, false)?, 5);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The number does not fit in a `u64`.
    pub fn unsigned_from(&mut self, lower: u64, extensible: bool) -> Result<u64, Error> {
        if extensible && self.bit()? {
            return self.unsigned_extension(lower, u64::MAX);
        }
        let number = i128::from(lower) + self.whole_number(false)?;
        u64::try_from(number).map_err(|_| Error::does_not_fit(64))
    }

    /// Reads an INTEGER with a negative lower bound only, such as
    /// `INTEGER (-1..MAX)`.
    ///
    /// # Errors
    ///
    /// The number does not fit in an `i64`.
    pub fn signed_from(&mut self, lower: i64, extensible: bool) -> Result<i64, Error> {
        if extensible && self.bit()? {
            return self.signed_extension(lower, i64::MAX);
        }
        let number = i128::from(lower) + self.whole_number(false)?;
        i64::try_from(number).map_err(|_| Error::does_not_fit(64))
    }

    /// Reads an INTEGER without a lower bound, such as `INTEGER`.
    ///
    /// The encoding of `INTEGER (MIN..10)` is the same. Its upper bound is not
    /// checked.
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// assert_eq!(Reader::new(&[0x02, 0xff, 0x7f]).signed_unbounded()?, -129);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The number does not fit in an `i64`.
    pub fn signed_unbounded(&mut self) -> Result<i64, Error> {
        let number = self.whole_number(true)?;
        i64::try_from(number).map_err(|_| Error::does_not_fit(64))
    }

    // Notes that a value uses an extension of its type, for `check`, and returns
    // the place of its extension bit, which was read.
    fn extension(&mut self) -> usize {
        self.note_later();
        self.position() - 1
    }

    #[cold]
    fn unsigned_extension(&mut self, lower: u64, upper: u64) -> Result<u64, Error> {
        let start = self.extension();
        let number = self.whole_number(true).map_err(later_number)?;
        if number < 0 {
            return Err(Error::decode(alloc::format!("{number} is negative")).of_later_version());
        }
        let number = u64::try_from(number).map_err(|_| later_number(Error::does_not_fit(64)))?;
        self.note_root((lower..=upper).contains(&number), start);
        Ok(number)
    }

    #[cold]
    fn signed_extension(&mut self, lower: i64, upper: i64) -> Result<i64, Error> {
        let start = self.extension();
        let number = self.whole_number(true).map_err(later_number)?;
        let number = i64::try_from(number).map_err(|_| later_number(Error::does_not_fit(64)))?;
        self.note_root((lower..=upper).contains(&number), start);
        Ok(number)
    }

    // The distance from the lower bound (X.691 §11.5). The result may be above
    // `span`. The bounds are constants nearly everywhere, so that one of the
    // cases is left of the function where it is inlined.
    #[inline(always)]
    fn offset(&mut self, span: u64) -> Result<u64, Error> {
        match span {
            0 => Ok(0),
            1..=254 => self.bits(64 - span.leading_zeros() as usize),
            255 => self.octet().map(u64::from),
            256..=65535 => {
                let octets = self.octets(2)?;
                Ok(u64::from(u16::from_be_bytes([octets[0], octets[1]])))
            }
            _ => {
                let most = (64 - span.leading_zeros() as usize).div_ceil(8);
                let length_bits = usize::BITS as usize - (most - 1).leading_zeros() as usize;
                self.offset_with_length(length_bits, most)
            }
        }
    }

    // The indefinite length case (X.691 §11.5.7.4).
    fn offset_with_length(&mut self, length_bits: usize, most: usize) -> Result<u64, Error> {
        let length = self.word(length_bits)? as usize + 1;
        if length > most {
            return Err(Error::size_read_outside(length, 1, Some(most)));
        }
        let octets = self.octets(length)?;
        if length > 1 && octets[0] == 0 {
            self.note(Fault::LongNumber, self.position() - length * 8);
        }
        Ok(number(octets))
    }

    // A length and a number (X.691 §11.7, §11.8). Extra leading octets are
    // accepted up to the size of a 64-bit number, plus one for a sign.
    fn whole_number(&mut self, signed: bool) -> Result<i128, Error> {
        let Some(octets) = self.octets_in_one_piece()? else {
            // Even the first fragment exceeds the range of a 64-bit integer.
            return Err(Error::does_not_fit(64));
        };
        if octets.is_empty() {
            return Err(Error::decode("a whole number has no octet"));
        }
        if octets.len() > if signed { 9 } else { 8 } {
            return Err(Error::does_not_fit(64));
        }
        if let [first, second, ..] = octets {
            let extends = match signed {
                true => (*first == 0 && *second < 0x80) || (*first == 0xff && *second >= 0x80),
                false => *first == 0,
            };
            if extends {
                self.note(Fault::LongNumber, self.position() - octets.len() * 8);
            }
        }
        let negative = signed && octets[0] & 0x80 != 0;
        let start: i128 = if negative { -1 } else { 0 };
        let number = octets.iter();
        Ok(number.fold(start, |number, octet| number << 8 | i128::from(*octet)))
    }

    /// Reads a normally small number (X.691 §11.6), such as the index of an
    /// extension.
    pub fn small(&mut self) -> Result<u64, Error> {
        if !self.bit()? {
            return self.bits(6);
        }
        let start = self.position() - 1;
        let number = self.whole_number(false)?;
        let number = u64::try_from(number).map_err(|_| Error::does_not_fit(64))?;
        // Numbers up to 63 must use six bits (§11.6.1).
        if number <= 63 {
            self.note(Fault::SmallNumberAsLarge, start);
        }
        Ok(number)
    }

    /// Reads a length without an upper bound (X.691 §11.9.3.5).
    ///
    /// Returns the number of items that follow, and `true` if another length
    /// comes after them. Long values are split into fragments of up to 65,536
    /// items this way.
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// // 5, then 130 in two octets, then a fragment of 16384
    /// let mut reader = Reader::new(&[0x05, 0x80, 0x82, 0xc1]);
    /// assert_eq!(reader.length()?, (5, false));
    /// assert_eq!(reader.length()?, (130, false));
    /// assert_eq!(reader.length()?, (16384, true));
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn length(&mut self) -> Result<(usize, bool), Error> {
        let first = self.octet()?;
        match first {
            0..=0x7f => Ok((usize::from(first), false)),
            0x80..=0xbf => {
                let second = self.octet()?;
                let length = usize::from(first & 0x3f) << 8 | usize::from(second);
                if length < 0x80 {
                    self.note(Fault::LengthInTwoOctets, self.position() - 16);
                }
                Ok((length, false))
            }
            0xc1..=0xc4 => Ok((usize::from(first & 0x3f) * SIXTEEN_K, true)),
            _ => Err(Error::decode(
                "invalid length: expected a fragment of 1 to 4 times 16384 items",
            )),
        }
    }

    /// Reads the length after a fragment of `fragment` items.
    ///
    /// Same as [`length`](Self::length), but it also records a
    /// [`Fault::SmallFragment`].
    ///
    /// ```
    /// use oxirush_aper::{Fault, Reader};
    ///
    /// // 32768 items in two fragments of 16384, where one fragment holds them
    /// let mut reader = Reader::noting(&[0xc1, 0xc1, 0x00]);
    /// let (first, _) = reader.length()?;
    /// let (second, _) = reader.length_after(first)?;
    /// assert_eq!(reader.length_after(second)?, (0, false));
    /// assert_eq!(reader.faults()[0].fault, Fault::SmallFragment);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn length_after(&mut self, fragment: usize) -> Result<(usize, bool), Error> {
        let (count, more) = self.length()?;
        if more && fragment < 4 * SIXTEEN_K {
            self.note(Fault::SmallFragment, self.position() - 8);
        }
        Ok((count, more))
    }

    /// Reads the size of a string or a list whose `upper` is below 65,536.
    ///
    /// If the constraint has an extension marker, read the extension bit first.
    /// For a list without an upper bound, use [`length`](Self::length).
    ///
    /// # Errors
    ///
    /// The size is outside its constraint.
    #[inline(always)]
    pub fn size(&mut self, lower: usize, upper: usize) -> Result<usize, Error> {
        check_bounds(lower, upper)?;
        if upper >= 65536 {
            return Err(Error::upper_of_size(upper));
        }
        let span = upper.wrapping_sub(lower) as u64;
        let offset = self.offset(span)?;
        if offset > span {
            return Err(Error::size_read_outside(
                lower.saturating_add(offset as usize),
                lower,
                Some(upper),
            ));
        }
        Ok(lower + offset as usize)
    }

    /// Checks a size against its constraint.
    ///
    /// Use it for a list that you read in fragments.
    ///
    /// # Errors
    ///
    /// The size is outside its constraint.
    pub fn check_size(size: usize, lower: usize, upper: usize) -> Result<(), Error> {
        check_size(size, lower, upper)
    }

    // X.691 §19.7 and §11.9.3.4. An empty bitmap, or one without a set bit, is
    // a fault.
    fn addition_bitmap(&mut self) -> Result<BitString<'a>, Error> {
        let start = self.position();
        let bitmap = if self.bit()? {
            let bitmap = self.bit_string_in_fragments()?;
            if (1..=64).contains(&bitmap.len()) {
                self.note(Fault::SmallLengthAsLarge, start);
            }
            bitmap
        } else {
            let count = self.bits(6)? as usize + 1;
            self.bit_field(count)?
        };
        if self.notes.is_some()
            && (0..bitmap.len()).all(|addition| bitmap.get(addition) != Some(true))
        {
            self.note(Fault::NoAddition, start);
        }
        Ok(bitmap)
    }

    /// Reads the index of an ENUMERATED value.
    ///
    /// For a CHOICE, use [`choice_index`](Self::choice_index).
    ///
    /// `root` is the number of values before the `...`, and `additions` the
    /// number after it. The first addition has the index `root`.
    ///
    /// # Errors
    ///
    /// The type has no value with this index. A later version of the type may
    /// have added it.
    #[inline(always)]
    pub fn index(&mut self, root: u64, additions: u64, extensible: bool) -> Result<u64, Error> {
        if root == 0 {
            return Err(Error::empty_root());
        }
        if extensible && self.bit()? {
            return self.addition_index(root, additions);
        }
        let index = self.offset(root - 1)?;
        if index < root {
            return Ok(index);
        }
        Err(no_index(index, ""))
    }

    #[cold]
    fn addition_index(&mut self, root: u64, additions: u64) -> Result<u64, Error> {
        self.note_later();
        let index = self.small().map_err(later_number)?;
        if index < additions {
            return root
                .checked_add(index)
                .ok_or_else(|| Error::does_not_fit(64));
        }
        Err(no_index(index, " after its extension marker").of_later_version())
    }

    /// Reads the index of a CHOICE alternative.
    ///
    /// The arguments and indexes are those of [`index`](Self::index).
    /// Read a known addition as an [open type](Self::open_type).
    ///
    /// # Errors
    ///
    /// A spare root index or a truncated open type is a decoding error.
    /// For an unknown addition, this checks the open type's length before
    /// returning [`Error::is_of_later_version`].
    #[inline]
    pub fn choice_index(
        &mut self,
        root: u64,
        additions: u64,
        extensible: bool,
    ) -> Result<u64, Error> {
        let result = self.index(root, additions, extensible);
        if matches!(&result, Err(error) if error.is_of_later_version()) {
            self.skip_open_type()?;
        }
        result
    }

    /// Skips the extensions of a SEQUENCE.
    ///
    /// Call it after an extension bit that is set, if your type knows no
    /// extensions.
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// // Two additions that this reader does not know, the second present, then the
    /// // octet of what follows the SEQUENCE
    /// let mut reader = Reader::new(&[0b0000_0010, 0b1000_0000, 0x01, 0xaa, 0x07]);
    /// reader.skip_additions()?;
    /// assert_eq!(reader.unsigned(0, 255, false)?, 7);
    ///
    /// // A bitmap of two additions of which none is present is read, and noted
    /// let mut reader = Reader::noting(&[0b0000_0010, 0b0000_0000]);
    /// reader.skip_additions()?;
    /// assert_eq!(reader.faults()[0].fault, oxirush_aper::Fault::NoAddition);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The input ends too early.
    pub fn skip_additions(&mut self) -> Result<(), Error> {
        let additions = self.additions()?;
        additions.skip_rest(self)
    }

    /// Reads which extensions of a SEQUENCE are present.
    ///
    /// Call it after an extension bit that is set. Each extension that is
    /// present follows as an [open type](Self::open_type), in order.
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// // Two additions, of which the second is present: an open type of one octet
    /// let mut reader = Reader::new(&[0b0000_0010, 0b1000_0000, 0x01, 0xaa]);
    /// let mut additions = reader.additions()?;
    /// assert!(!additions.present());
    /// assert!(additions.present());
    /// assert_eq!(reader.open_type()?, [0xaa]);
    /// additions.skip_rest(&mut reader)?;
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The input ends too early.
    pub fn additions(&mut self) -> Result<Additions<'a>, Error> {
        self.note_later();
        let bitmap = self.addition_bitmap()?;
        Ok(Additions { bitmap, next: 0 })
    }

    /// Reads an OCTET STRING of exactly `N` octets.
    #[inline]
    pub fn octet_array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let mut array = [0; N];
        if N >= 65536 {
            // Fixed lengths of 64K and above have length determinants (X.691 §17.8).
            let mut used = 0;
            self.visit_octets(|part| {
                let end = used + part.len();
                if let Some(place) = array.get_mut(used..end) {
                    place.copy_from_slice(part);
                }
                used = end;
            })?;
            check_size(used, N, N)?;
        } else if N > 2 {
            array.copy_from_slice(self.octets(N)?);
        } else {
            let short = self.bits(N * 8)?.to_be_bytes();
            array.copy_from_slice(&short[8 - N..]);
        }
        Ok(array)
    }

    /// Reads an OCTET STRING.
    ///
    /// The octets are borrowed, except for `SIZE (1)`, `SIZE (2)` and a string
    /// that comes in fragments (16,384 octets or more).
    #[inline(always)]
    pub fn octet_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<Octets<'a>, Error> {
        check_bounds(lower, upper)?;
        if extensible && self.bit()? {
            return self.octets_extension(lower, upper);
        }
        if upper >= 65536 {
            let octets = self.octets_in_fragments()?;
            return check_size(octets.len(), lower, upper).map(|()| octets);
        }
        if lower == upper {
            // Up to two octets are not aligned.
            return match lower {
                0 => Ok(Octets::EMPTY),
                1..=2 => {
                    let short = self.bits(lower * 8)?.to_be_bytes();
                    Ok(Octets::owned(short[8 - lower..].to_vec()))
                }
                _ => self.octets(lower).map(Octets::borrowed),
            };
        }
        match self.size(lower, upper)? {
            // An empty string has no padding.
            0 => Ok(Octets::EMPTY),
            size => self.octets(size).map(Octets::borrowed),
        }
    }

    #[cold]
    fn octets_extension(&mut self, lower: usize, upper: usize) -> Result<Octets<'a>, Error> {
        let start = self.extension();
        let octets = self.octets_in_fragments()?;
        self.note_root((lower..=upper).contains(&octets.len()), start);
        Ok(octets)
    }

    /// Reads an open type: a value with its length in front.
    ///
    /// Returns the octets of the value. They are borrowed if the value is
    /// shorter than 16,384 octets. To keep the lifetime of the input, decode
    /// from [`Octets::as_borrowed`]:
    ///
    /// ```
    /// use oxirush_aper::{Error, Octets, Reader};
    ///
    /// // The OCTET STRING (SIZE (0..255)) that an open type holds
    /// fn held(input: &[u8]) -> Result<Octets<'_>, Error> {
    ///     let open = Reader::new(input).open_type()?;
    ///     match open.as_borrowed() {
    ///         // In one piece: the string is a part of `input`
    ///         Some(octets) => Reader::new(octets).octet_string(0, 255, false),
    ///         // Gathered from fragments: the string is copied out of them
    ///         None => Ok(Reader::new(&open).octet_string(0, 255, false)?.into_owned()),
    ///     }
    /// }
    ///
    /// let string = held(&[0x03, 0x02, 0xab, 0xcd])?;
    /// assert_eq!(string.as_slice(), [0xab, 0xcd]);
    /// assert!(string.is_borrowed());
    /// # Ok::<(), Error>(())
    /// ```
    #[inline]
    pub fn open_type(&mut self) -> Result<Octets<'a>, Error> {
        self.octets_in_fragments()
    }

    #[inline]
    fn octets_in_fragments(&mut self) -> Result<Octets<'a>, Error> {
        self.read_octets(|_, _| ())
    }

    #[inline]
    fn read_octets(
        &mut self,
        mut inspect: impl FnMut(&mut Self, &[u8]),
    ) -> Result<Octets<'a>, Error> {
        let (count, more) = self.length()?;
        let first = self.octets(count)?;
        inspect(self, first);
        if !more {
            return Ok(Octets::borrowed(first));
        }
        self.more_fragments(first, inspect).map(Octets::owned)
    }

    #[cold]
    fn more_fragments(
        &mut self,
        first: &[u8],
        mut inspect: impl FnMut(&mut Self, &[u8]),
    ) -> Result<Vec<u8>, Error> {
        // Validate the second fragment before reserving room for both.
        let (mut fragment, mut more) = self.length_after(first.len())?;
        let second = self.octets(fragment)?;
        inspect(self, second);
        let mut gathered = Vec::with_capacity(first.len() + second.len());
        gathered.extend_from_slice(first);
        gathered.extend_from_slice(second);
        while more {
            (fragment, more) = self.length_after(fragment)?;
            let chunk = self.octets(fragment)?;
            inspect(self, chunk);
            gathered.extend_from_slice(chunk);
        }
        Ok(gathered)
    }

    // For the bindings: an extension addition of a CHOICE, in its open type (X.691 §23.8).
    // `read` reads it from this reader, so the positions and the notes are those of the
    // whole value. `gather` reads an addition in fragments, from a copy of its octets.
    #[doc(hidden)]
    pub fn addition<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, Error>,
        gather: impl FnOnce(&mut Reader<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let start = self.position().next_multiple_of(8);
        let octets = self.open_type()?;
        if octets.is_empty() {
            self.note(Fault::EmptyOpenType, start);
        }
        let Some(octets) = octets.as_borrowed() else {
            return self.gathered(start, octets.into_vec(), gather);
        };
        // Until the addition ends, its end is the end of the reader.
        let (length, beyond, rest) = (self.length, self.beyond, self.rest);
        self.length -= rest.len();
        (self.beyond, self.rest) = (0, octets);
        let first = self.position();
        let value = read(self);
        self.end(first);
        (self.length, self.beyond, self.rest) = (length, beyond, rest);
        value
    }

    // An addition in fragments, which starts at the bit `start`. Its faults are noted
    // there, and the lists of IEs with the octets that they are in.
    #[cold]
    fn gathered<T>(
        &mut self,
        start: usize,
        octets: Vec<u8>,
        read: impl FnOnce(&mut Reader<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut reader = Reader::new(&octets);
        let Some(notes) = &mut self.notes else {
            return read(&mut reader);
        };
        let held = notes.lists.as_ref().map_or(0, |lists| lists.held.len());
        reader.notes = Some(Notes {
            faults: Faults::new(),
            later: false,
            lists: notes.lists.as_deref_mut(),
        });
        let value = read(&mut reader)?;
        reader.finish();
        let (faults, later) = (*reader.faults(), reader.later());
        notes.later |= later;
        notes.faults.add_at(&faults, start);
        if let Some(lists) = &mut notes.lists {
            lists.gathered(held, octets);
        }
        Ok(value)
    }

    fn skip_open_type(&mut self) -> Result<(), Error> {
        let start = self.position().next_multiple_of(8);
        if self.octets_in_one_piece()? == Some(&[]) {
            self.note(Fault::EmptyOpenType, start);
        }
        Ok(())
    }

    // Validate all fragments. A value in one piece can be borrowed.
    pub(crate) fn octets_in_one_piece(&mut self) -> Result<Option<&'a [u8]>, Error> {
        let mut value = None;
        let mut fragmented = false;
        self.visit_octets(|part| {
            fragmented |= value.is_some();
            value = Some(part);
        })?;
        Ok(if fragmented { None } else { value })
    }

    // Visit each fragment of a length-prefixed octet string, including the final one.
    #[inline]
    pub(crate) fn visit_octets(&mut self, mut each: impl FnMut(&'a [u8])) -> Result<(), Error> {
        let (mut count, mut more) = self.length()?;
        loop {
            each(self.octets(count)?);
            if !more {
                return Ok(());
            }
            (count, more) = self.length_after(count)?;
        }
    }

    /// Reads a BIT STRING of up to 64 bits.
    #[inline]
    pub fn bits_sized(&mut self, lower: usize, upper: usize) -> Result<Bits, Error> {
        if upper > 64 {
            return Err(Error::upper_of_bits(upper));
        }
        let size = self.size(lower, upper)?;
        if size == 0 {
            return Ok(Bits::EMPTY);
        }
        if lower == upper && size <= 16 {
            return Ok(Bits::of(self.word(size)?, size));
        }
        self.align();
        let octets = self.octets(size.div_ceil(8))?;
        let unused = octets.len() * 8 - size;
        (self.octet, self.left) = (octets[octets.len() - 1], unused);
        Ok(Bits::of(number(octets) >> unused, size))
    }

    /// Reads a BIT STRING.
    ///
    /// A long string is borrowed if it is aligned and in one piece. Up to 64
    /// bits never allocate.
    #[inline]
    pub fn bit_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<BitString<'a>, Error> {
        check_bounds(lower, upper)?;
        if extensible && self.bit()? {
            let start = self.extension();
            let bits = self.bit_string_in_fragments()?;
            self.note_root((lower..=upper).contains(&bits.len()), start);
            return Ok(bits);
        }
        if upper >= 65536 {
            let bits = self.bit_string_in_fragments()?;
            return check_size(bits.len(), lower, upper).map(|()| bits);
        }
        let size = self.size(lower, upper)?;
        if size == 0 {
            return Ok(BitString::default());
        }
        if lower == upper && size <= 16 {
            return self.bit_field(size);
        }
        let octets = self.aligned_bits(size)?;
        Ok(BitString::of(octets, size))
    }

    fn bit_field(&mut self, count: usize) -> Result<BitString<'a>, Error> {
        if count <= 64 {
            return Ok(BitString::from(Bits::of(self.bits(count)?, count)));
        }
        let mut octets = Vec::with_capacity(count.div_ceil(8).min(self.remaining() / 8 + 1));
        let mut left = count;
        while left > 0 {
            let part = left.min(8);
            octets.push((self.bits(part)? << (8 - part)) as u8);
            left -= part;
        }
        Ok(BitString::of(Octets::owned(octets), count))
    }

    fn bit_string_in_fragments(&mut self) -> Result<BitString<'a>, Error> {
        let (count, more) = self.length()?;
        if !more {
            let octets = self.aligned_bits(count)?;
            return Ok(BitString::of(octets, count));
        }
        let mut gathered = self.octets(count / 8)?.to_vec();
        let mut bits = count;
        let mut fragment = count;
        loop {
            let (count, more) = self.length_after(fragment)?;
            bits += count;
            if more {
                gathered.extend_from_slice(self.octets(count / 8)?);
                fragment = count;
            } else {
                gathered.extend_from_slice(&self.aligned_bits(count)?);
                return Ok(BitString::of(Octets::owned(gathered), bits));
            }
        }
    }

    /// Reads a PrintableString.
    ///
    /// # Errors
    ///
    /// The string has a character that the type does not allow, or its size is
    /// outside the constraint.
    pub fn printable_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<Cow<'a, str>, Error> {
        self.known_multiplier(lower, upper, extensible, Alphabet::Printable)
    }

    /// Reads a VisibleString.
    ///
    /// # Errors
    ///
    /// Same as [`printable_string`](Self::printable_string).
    pub fn visible_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<Cow<'a, str>, Error> {
        self.known_multiplier(lower, upper, extensible, Alphabet::Visible)
    }

    /// Reads a UTF8String with bounds in characters.
    ///
    /// The encoded length counts octets. An extensible constraint has no
    /// extension bit for this type (X.691 §10.3.7).
    ///
    /// # Errors
    ///
    /// The octets are invalid UTF-8 or the size violates a fixed constraint.
    pub fn utf8_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<Cow<'a, str>, Error> {
        check_bounds(lower, upper)?;
        let octets = self.octets_in_fragments()?;
        let value = text(octets, |_| true, "UTF8String")?;
        if !extensible {
            check_size(value.chars().count(), lower, upper)?;
        } else if self.notes.is_some() && !(lower..=upper).contains(&value.chars().count()) {
            self.note_later();
        }
        Ok(value)
    }

    fn known_multiplier(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
        alphabet: Alphabet,
    ) -> Result<Cow<'a, str>, Error> {
        check_bounds(lower, upper)?;
        let within = |octets: &[u8]| alphabet.first_outside(octets).is_none();
        // Outside the root, the string has no size constraint.
        if extensible && self.bit()? {
            let octets = self.octets_extension(lower, upper)?;
            return text(octets, within, alphabet.name());
        }
        if upper >= 65536 {
            let octets = self.octets_in_fragments()?;
            check_size(octets.len(), lower, upper)?;
            return text(octets, within, alphabet.name());
        }
        let size = self.size(lower, upper)?;
        // Short strings are not aligned (X.691 §30.5.6, §30.5.7).
        let aligned = if lower == upper {
            upper * 8 > 16
        } else {
            upper * 8 >= 16
        };
        let octets = match (size, aligned) {
            (0, _) => Octets::EMPTY,
            (_, true) => Octets::borrowed(self.octets(size)?),
            (_, false) => {
                let short = self.bits(size * 8)?.to_be_bytes();
                Octets::owned(short[8 - size..].to_vec())
            }
        };
        text(octets, within, alphabet.name())
    }

    /// Reads an OBJECT IDENTIFIER.
    pub fn object_identifier(&mut self) -> Result<ObjectIdentifier, Error> {
        let octets = if self.notes.is_none() {
            self.octets_in_fragments()?
        } else {
            // An arc may span fragments. The bit position includes the length
            // determinants of earlier fragments, never the lengths that follow.
            let mut first = true;
            self.read_octets(|reader, part| {
                let start = reader.position() - part.len() * 8;
                for (at, octet) in part.iter().enumerate() {
                    if first && *octet == 0x80 {
                        reader.note(Fault::LongArc, start + at * 8);
                    }
                    first = octet & 0x80 == 0;
                }
            })?
        };
        ObjectIdentifier::from_contents(&octets)
    }

    /// Creates an empty list for `count` elements.
    ///
    /// It reserves at most 4 KiB, because the count comes from the peer.
    #[inline]
    pub fn list<T>(&self, count: usize) -> Vec<T> {
        let most = RESERVED / size_of::<T>().max(1);
        Vec::with_capacity(count.min(most).min(self.remaining() + 1))
    }
}

/// The extensions of a SEQUENCE. See [`Reader::additions`].
#[derive(Clone, Debug)]
pub struct Additions<'a> {
    bitmap: BitString<'a>,
    next: usize,
}

impl Additions<'_> {
    /// Returns `true` if the next extension is present.
    ///
    /// The first call is for the first extension.
    pub fn present(&mut self) -> bool {
        let present = self.bitmap.get(self.next).unwrap_or(false);
        self.next += 1;
        present
    }

    /// Skips the extensions that you did not ask for with
    /// [`present`](Self::present).
    ///
    /// # Errors
    ///
    /// The input ends too early.
    pub fn skip_rest(self, reader: &mut Reader<'_>) -> Result<(), Error> {
        for position in self.next..self.bitmap.len() {
            if self.bitmap.get(position) == Some(true) {
                reader.skip_open_type()?;
            }
        }
        Ok(())
    }
}

// Strings with eight bits a character.
#[derive(Clone, Copy)]
pub(crate) enum Alphabet {
    Printable,
    Visible,
}

impl Alphabet {
    // The place of the first octet that is no character of the alphabet.
    pub(crate) fn first_outside(self, octets: &[u8]) -> Option<usize> {
        octets.iter().position(|code| match self {
            Self::Printable => !PRINTABLE[usize::from(*code)],
            Self::Visible => !(0x20..=0x7e).contains(code),
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Printable => "PrintableString",
            Self::Visible => "VisibleString",
        }
    }
}

// The error for an extension of an INTEGER, or an index after the extension marker. Any
// number is valid there (X.691 §13.1, §14.3, §23.8): one that does not fit in 64 bits is a
// value of a later version.
fn later_number(error: Error) -> Error {
    match error.kind() {
        ErrorKind::Limit => error.with_kind(ErrorKind::Decode).of_later_version(),
        _ => error,
    }
}

// The characters of a PrintableString (ITU-T X.680 §41.4).
static PRINTABLE: [bool; 256] = {
    let mut table = [false; 256];
    let mut code = 0;
    while code < 256 {
        table[code] = matches!(code as u8, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b' '
            | b'\'' | b'(' | b')' | b'+' | b',' | b'-' | b'.' | b'/' | b':' | b'=' | b'?');
        code += 1;
    }
    table
};

// Eight octets at most, the highest first.
#[inline]
fn number(mut octets: &[u8]) -> u64 {
    // Not a `fold`, which the compiler unrolls for a number of octets that is
    // never there.
    let mut number = 0;
    while let [octet, rest @ ..] = octets {
        number = number << 8 | u64::from(*octet);
        octets = rest;
    }
    number
}

fn text<'a>(
    octets: Octets<'a>,
    valid: impl Fn(&[u8]) -> bool,
    name: &str,
) -> Result<Cow<'a, str>, Error> {
    let not_text = || Error::decode(alloc::format!("a character string is no {name}"));
    if !valid(&octets) {
        return Err(not_text());
    }
    match octets.as_borrowed() {
        Some(borrowed) => match core::str::from_utf8(borrowed) {
            Ok(text) => Ok(Cow::Borrowed(text)),
            Err(_) => Err(not_text()),
        },
        None => match String::from_utf8(octets.into_vec()) {
            Ok(text) => Ok(Cow::Owned(text)),
            Err(_) => Err(not_text()),
        },
    }
}

#[cold]
fn no_index(index: u64, place: &str) -> Error {
    Error::decode(alloc::format!("the type has no index {index}{place}"))
}

#[cold]
fn outside(lower: i128, upper: i128, offset: u64) -> Error {
    Error::number_read_outside(lower + i128::from(offset), lower, upper)
}

#[inline]
fn check_size(size: usize, lower: usize, upper: usize) -> Result<(), Error> {
    if (lower..=upper).contains(&size) {
        return Ok(());
    }
    check_bounds(lower, upper)?;
    let upper = (upper != UNBOUNDED).then_some(upper);
    Err(Error::size_read_outside(size, lower, upper))
}

#[cfg(test)]
mod tests {
    use super::Reader;
    use crate::Fault;

    /// `reader`, which notes faults too.
    fn noting(reader: Reader<'_>) -> Reader<'_> {
        Reader {
            notes: Reader::noting(&[]).notes,
            ..reader
        }
    }

    /// Octets after the most that a reader takes (512 MiB on 32 bits) follow
    /// the value too.
    #[test]
    fn the_octets_after_those_that_a_reader_takes_follow_the_value() {
        let octets = [0x05, 0x00, 0x00];
        let mut reader = noting(Reader::taking(&octets, 1));
        assert_eq!(reader.unsigned(0, 255, false).unwrap(), 5);
        assert!(reader.unsigned(0, 255, false).is_err());
        reader.finish();
        let noted = reader
            .faults()
            .first()
            .map(|noted| (noted.fault, noted.bit));
        assert_eq!(noted, Some((Fault::TrailingOctets, 8)));
        let mut reader = noting(Reader::taking(&octets[..1], 1));
        assert_eq!(reader.unsigned(0, 255, false).unwrap(), 5);
        reader.finish();
        assert!(reader.faults().is_empty());
    }

    /// The reader goes on after an addition, whatever `read` does.
    #[test]
    fn an_addition_ends_where_its_open_type_ends() {
        let bits = |reader: &mut Reader<'_>, count| reader.bits(count);
        // Two octets, of which three bits are read, then one octet
        let mut reader = Reader::noting(&[0x02, 0xa0, 0x00, 0x05]);
        let read = reader.addition(|reader| bits(reader, 3), |reader| bits(reader, 3));
        assert_eq!(read.unwrap(), 5);
        let noted = reader.faults()[0];
        assert_eq!((noted.fault, noted.bit), (Fault::TrailingOctets, 16));
        assert_eq!(reader.position(), 24);
        assert_eq!(reader.bits(8).unwrap(), 5);
        // One octet, which is too few
        let mut reader = Reader::new(&[0x01, 0xa0, 0x05]);
        let read = reader.addition(|reader| bits(reader, 9), |reader| bits(reader, 9));
        assert!(read.is_err());
        assert_eq!(reader.bits(8).unwrap(), 5);
        // None, for a value without bits
        let mut reader = Reader::noting(&[0x00, 0x05]);
        reader.addition(|_| Ok(()), |_| Ok(())).unwrap();
        assert_eq!(reader.faults()[0].fault, Fault::EmptyOpenType);
        assert_eq!(reader.bits(8).unwrap(), 5);
    }
}
