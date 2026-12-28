//! Writes aligned PER.

use alloc::vec::Vec;
use core::fmt;

use crate::error::check_bounds;
use crate::reader::Alphabet;
use crate::{BitString, Bits, Error, ObjectIdentifier, UNBOUNDED};

// The items of one fragment unit (X.691 §11.9.3.8).
const SIXTEEN_K: usize = 16384;

/// Writes the fields of an aligned PER encoding, one after the other.
///
/// Each method appends one field to a vector. It writes padding by itself. The
/// arguments `lower`, `upper` and `extensible` are the constraint of the ASN.1
/// type, as for a [`Reader`](crate::Reader#constraints).
///
/// ```
/// use oxirush_aper::Writer;
///
/// // INTEGER (0..7), then INTEGER (0..65535), which is two octets after padding
/// let mut octets = Vec::new();
/// let mut writer = Writer::new(&mut octets);
/// writer.unsigned(5, 0, 7, false)?;
/// writer.unsigned(0x1234, 0, 65535, false)?;
/// assert_eq!(octets, [0b1010_0000, 0x12, 0x34]);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
///
/// # Errors
///
/// A method fails if the value is outside its constraint. A value outside an
/// extensible constraint is accepted, unless you created the writer with
/// [`strict`](Self::strict).
///
/// An argument that is not possible, such as a lower bound above the upper one, is
/// an error of the kind [`Argument`](crate::ErrorKind::Argument).
pub struct Writer<'a> {
    octets: &'a mut Vec<u8>,
    // Unused bits of the last octet.
    free: usize,
    // Refuses values outside the root.
    strict: bool,
}

// The octets may hold a key, so `Debug` shows how many there are.
impl fmt::Debug for Writer<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Writer")
            .field("octets", &self.octets.len())
            .field("free", &self.free)
            .field("strict", &self.strict)
            .finish()
    }
}

impl<'a> Writer<'a> {
    /// Creates a writer that appends to `octets`.
    #[inline]
    pub fn new(octets: &'a mut Vec<u8>) -> Self {
        Self {
            octets,
            free: 0,
            strict: false,
        }
    }

    /// Creates a writer that refuses extension values.
    ///
    /// ```
    /// use oxirush_aper::{ErrorKind, Writer};
    ///
    /// // INTEGER (0..255, ...): 256 is a value of a later version of the type
    /// let (mut any, mut none) = (Vec::new(), Vec::new());
    /// assert!(Writer::new(&mut any).unsigned(256, 0, 255, true).is_ok());
    /// let error = Writer::strict(&mut none).unsigned(256, 0, 255, true).unwrap_err();
    /// assert_eq!(error.kind(), ErrorKind::Encode);
    /// assert_eq!(
    ///     error.to_string(),
    ///     "the value does not encode: 256 is outside the root of its constraint (0..255, ...)"
    /// );
    /// ```
    #[inline]
    pub fn strict(octets: &'a mut Vec<u8>) -> Self {
        Self {
            octets,
            free: 0,
            strict: true,
        }
    }

    /// Returns the length of the vector, including what it held before.
    #[inline]
    pub fn len(&self) -> usize {
        self.octets.len()
    }

    /// Returns `true` if the vector is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.octets.is_empty()
    }

    /// Writes one bit: a BOOLEAN, an extension bit, or the presence of an
    /// optional field.
    #[inline]
    pub fn bit(&mut self, bit: bool) {
        if self.free == 0 {
            self.octets.push(0);
            self.free = 8;
        }
        self.free -= 1;
        if let Some(last) = self.octets.last_mut() {
            *last |= u8::from(bit) << self.free;
        }
    }

    /// Writes the lowest `count` bits of `value`, the most significant first.
    ///
    /// # Errors
    ///
    /// `count` is above 64.
    #[inline]
    pub fn bits(&mut self, value: u64, count: usize) -> Result<(), Error> {
        if count > 64 {
            return Err(Error::count_of_bits(count));
        }
        self.word(value, count);
        Ok(())
    }

    // The same for a `count` that is 64 at most.
    #[inline]
    fn word(&mut self, value: u64, count: usize) {
        debug_assert!(count <= 64);
        if count == 0 {
            return;
        }
        // The first bit to write is the highest one, with zeros after the last.
        let mut word = value << (64 - count);
        let mut left = count;
        if self.free > 0 {
            if let Some(last) = self.octets.last_mut() {
                *last |= (word >> (64 - self.free)) as u8;
            }
            if left <= self.free {
                self.free -= left;
                return;
            }
            word <<= self.free;
            left -= self.free;
        }
        self.leading_octets(word, left.div_ceil(8));
        self.free = left.wrapping_neg() & 7;
    }

    // Appends the first `count` octets of `word`. One store of a fixed size is
    // less than a copy of a variable one.
    #[inline]
    fn leading_octets(&mut self, word: u64, count: usize) {
        let end = self.octets.len() + count;
        self.octets.extend_from_slice(&word.to_be_bytes());
        self.octets.truncate(end);
    }

    /// Writes zero bits up to the next octet boundary.
    #[inline]
    pub fn align(&mut self) {
        self.free = 0;
    }

    /// Writes one aligned octet.
    #[inline]
    pub fn octet(&mut self, octet: u8) {
        self.free = 0;
        self.octets.push(octet);
    }

    /// Writes aligned octets.
    #[inline]
    pub fn octets(&mut self, octets: &[u8]) {
        self.free = 0;
        self.octets.extend_from_slice(octets);
    }

    #[inline]
    fn aligned_bits(&mut self, octets: &[u8], count: usize) {
        self.octets.extend_from_slice(octets);
        self.free = octets.len() * 8 - count;
    }

    /// Writes an INTEGER without negative values.
    ///
    /// `upper` is a bound, `u64::MAX` too. For an INTEGER without an upper bound,
    /// use [`unsigned_from`](Self::unsigned_from).
    ///
    /// # Errors
    ///
    /// `value` is outside its constraint. See [the errors of a
    /// writer](Self#errors).
    #[inline(always)]
    pub fn unsigned(
        &mut self,
        value: u64,
        lower: u64,
        upper: u64,
        extensible: bool,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        let outside = value < lower || value > upper;
        self.root(outside, extensible, || {
            (value.into(), lower.into(), Some(upper.into()))
        })?;
        match outside {
            false => self.offset(value - lower, upper - lower),
            true => self.whole_number(value.into(), true),
        }
        Ok(())
    }

    /// Writes an INTEGER that may be negative.
    ///
    /// `lower` and `upper` are bounds, `i64::MIN` and `i64::MAX` too. For an
    /// INTEGER without one of them, use [`signed_from`](Self::signed_from) or
    /// [`signed_unbounded`](Self::signed_unbounded).
    ///
    /// # Errors
    ///
    /// Same as [`unsigned`](Self::unsigned).
    #[inline(always)]
    pub fn signed(
        &mut self,
        value: i64,
        lower: i64,
        upper: i64,
        extensible: bool,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        let outside = value < lower || value > upper;
        self.root(outside, extensible, || {
            (value.into(), lower.into(), Some(upper.into()))
        })?;
        match outside {
            false => {
                let offset = (value as u64).wrapping_sub(lower as u64);
                self.offset(offset, (upper as u64).wrapping_sub(lower as u64));
            }
            true => self.whole_number(value.into(), true),
        }
        Ok(())
    }

    /// Writes an INTEGER with a lower bound only, such as `INTEGER (0..MAX)`.
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// // INTEGER (1..MAX): a length, then the distance from 1
    /// let mut octets = Vec::new();
    /// Writer::new(&mut octets).unsigned_from(5, 1, false)?;
    /// assert_eq!(octets, [0x01, 0x04]);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `value` is below `lower`. See [the errors of a writer](Self#errors).
    pub fn unsigned_from(&mut self, value: u64, lower: u64, extensible: bool) -> Result<(), Error> {
        self.number_from(value.into(), lower.into(), extensible)
    }

    /// Writes an INTEGER with a negative lower bound only, such as
    /// `INTEGER (-1..MAX)`.
    ///
    /// # Errors
    ///
    /// Same as [`unsigned_from`](Self::unsigned_from).
    pub fn signed_from(&mut self, value: i64, lower: i64, extensible: bool) -> Result<(), Error> {
        self.number_from(value.into(), lower.into(), extensible)
    }

    /// Writes an INTEGER without a lower bound, such as `INTEGER`.
    ///
    /// The encoding of `INTEGER (MIN..10)` is the same. Its upper bound is not
    /// checked.
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// let mut octets = Vec::new();
    /// Writer::new(&mut octets).signed_unbounded(-129);
    /// assert_eq!(octets, [0x02, 0xff, 0x7f]);
    /// ```
    pub fn signed_unbounded(&mut self, value: i64) {
        self.whole_number(value.into(), true);
    }

    fn number_from(&mut self, value: i128, lower: i128, extensible: bool) -> Result<(), Error> {
        let outside = value < lower;
        self.root(outside, extensible, || (value, lower, None))?;
        match outside {
            false => self.whole_number(value - lower, false),
            true => self.whole_number(value, true),
        }
        Ok(())
    }

    #[inline]
    fn root(
        &mut self,
        outside: bool,
        extensible: bool,
        bounds: impl FnOnce() -> (i128, i128, Option<i128>),
    ) -> Result<(), Error> {
        if outside && !extensible {
            let (value, lower, upper) = bounds();
            return Err(Error::number_written_outside(value, lower, upper));
        }
        if outside && self.strict {
            let (value, lower, upper) = bounds();
            return Err(Error::number_written_outside_root(value, lower, upper));
        }
        if extensible {
            self.bit(outside);
        }
        Ok(())
    }

    // X.691 §11.5.
    #[inline(always)]
    fn offset(&mut self, offset: u64, span: u64) {
        match span {
            0 => {}
            1..=254 => self.word(offset, 64 - span.leading_zeros() as usize),
            255 => self.octet(offset as u8),
            256..=65535 => self.octets(&(offset as u16).to_be_bytes()),
            _ => {
                let most = (64 - span.leading_zeros() as usize).div_ceil(8);
                let length_bits = usize::BITS as usize - (most - 1).leading_zeros() as usize;
                self.offset_with_length(offset, length_bits);
            }
        }
    }

    // The indefinite length case (X.691 §11.5.7.4).
    fn offset_with_length(&mut self, offset: u64, length_bits: usize) {
        let length = (64 - (offset | 1).leading_zeros() as usize).div_ceil(8);
        self.word(length as u64 - 1, length_bits);
        self.leading_octets(offset << (64 - 8 * length), length);
        self.free = 0;
    }

    // A length and the fewest octets that hold the number.
    fn whole_number(&mut self, value: i128, signed: bool) {
        let magnitude = if value < 0 { !value } else { value };
        let bits = 128 - magnitude.leading_zeros() as usize + usize::from(signed);
        let length = bits.div_ceil(8).max(1);
        self.octet(length as u8);
        self.octets(&value.to_be_bytes()[16 - length..]);
    }

    /// Writes a normally small number (X.691 §11.6), such as the index of an
    /// extension.
    pub fn small(&mut self, value: u64) {
        if value < 64 {
            self.bit(false);
            self.word(value, 6);
        } else {
            self.bit(true);
            self.whole_number(value.into(), false);
        }
    }

    /// Writes a length without an upper bound (X.691 §11.9.3.5).
    ///
    /// `left` is the number of items that you still have to write. The result
    /// is the number to write now, and `true` if you must call this again for
    /// the rest. Lists of 16,384 items or more are split this way.
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// // 40000 items: fragments of 32768 and of 7232
    /// let mut octets = Vec::new();
    /// let mut writer = Writer::new(&mut octets);
    /// assert_eq!(writer.length(40000), (32768, true));
    /// assert_eq!(writer.length(40000 - 32768), (7232, false));
    /// assert_eq!(octets, [0xc2, 0x9c, 0x40]);
    ///
    /// // SEQUENCE OF INTEGER (0..255), of any length
    /// let items = [7; 300];
    /// let (mut octets, mut left) = (Vec::new(), &items[..]);
    /// let mut writer = Writer::new(&mut octets);
    /// loop {
    ///     let (now, more) = writer.length(left.len());
    ///     for item in &left[..now] {
    ///         writer.unsigned(*item, 0, 255, false)?;
    ///     }
    ///     left = &left[now..];
    ///     if !more {
    ///         break;
    ///     }
    /// }
    /// assert_eq!(octets[..4], [0x81, 0x2c, 7, 7]);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn length(&mut self, left: usize) -> (usize, bool) {
        match left {
            0..=0x7f => {
                self.octet(left as u8);
                (left, false)
            }
            0x80..=0x3fff => {
                self.octets(&(left as u16 | 0x8000).to_be_bytes());
                (left, false)
            }
            _ => {
                let blocks = (left / SIXTEEN_K).min(4);
                self.octet(0xc0 | blocks as u8);
                (blocks * SIXTEEN_K, true)
            }
        }
    }

    /// Writes the size of a string or a list whose `upper` is below 65,536.
    ///
    /// If the constraint has an extension marker, write the extension bit first.
    /// For a list without an upper bound, use [`length`](Self::length).
    ///
    /// ```
    /// use oxirush_aper::{Reader, Writer};
    ///
    /// // SEQUENCE (SIZE (1..16)) OF: a count of three, in four bits
    /// let mut octets = Vec::new();
    /// Writer::new(&mut octets).size(3, 1, 16)?;
    /// assert_eq!(octets, [0x20]);
    /// assert_eq!(Reader::new(&octets).size(1, 16)?, 3);
    ///
    /// // A count outside the constraint
    /// assert!(Writer::new(&mut Vec::new()).size(17, 1, 16).is_err());
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `size` is outside its constraint.
    #[inline(always)]
    pub fn size(&mut self, size: usize, lower: usize, upper: usize) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        if upper >= 65536 {
            return Err(Error::upper_of_size(upper));
        }
        if size < lower || size > upper {
            return Err(Error::size_written_outside(size, lower, Some(upper)));
        }
        self.offset((size - lower) as u64, (upper - lower) as u64);
        Ok(())
    }

    /// Checks a size against its constraint.
    ///
    /// Use it for a list that you write in fragments.
    ///
    /// # Errors
    ///
    /// `size` is outside its constraint.
    pub fn check_size(size: usize, lower: usize, upper: usize) -> Result<(), Error> {
        check_size(size, lower, upper)
    }

    /// Writes the index of an ENUMERATED value or a CHOICE alternative.
    ///
    /// `root` is the number of values before the `...`. The first value after
    /// it has the index `root`. Write the content of a CHOICE addition as an
    /// [open type](Self::open_type).
    ///
    /// ```
    /// use oxirush_aper::{Reader, Writer};
    ///
    /// // ENUMERATED { a, b, c, ... }: the extension bit, then c in two bits
    /// let mut octets = Vec::new();
    /// Writer::new(&mut octets).index(2, 3, true)?;
    /// assert_eq!(octets, [0x40]);
    /// assert_eq!(Reader::new(&octets).index(3, 0, true)?, 2);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The type has no value with this index: `index` is not below `root`, and
    /// `extensible` is `false`.
    #[inline(always)]
    pub fn index(&mut self, index: u64, root: u64, extensible: bool) -> Result<(), Error> {
        if root == 0 {
            return Err(Error::empty_root());
        }
        let addition = index >= root;
        if addition && !extensible {
            return Err(no_index(index));
        }
        if extensible {
            self.bit(addition);
        }
        match addition {
            false => self.offset(index, root - 1),
            true => self.small(index - root),
        }
        Ok(())
    }

    /// Writes which extensions of a SEQUENCE are present.
    ///
    /// Write an extension bit of 1 first. Then write each extension that is
    /// present as an [open type](Self::open_type), in order.
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// // Two additions, of which the second is present, in an open type of one octet
    /// let mut octets = Vec::new();
    /// let mut writer = Writer::new(&mut octets);
    /// writer.additions(&[false, true])?;
    /// writer.open_type(&[0xaa]);
    /// assert_eq!(octets, [0b0000_0010, 0b1000_0000, 0x01, 0xaa]);
    ///
    /// // With none present, the extension bit is not set and no bitmap is written
    /// assert!(Writer::new(&mut Vec::new()).additions(&[false, false]).is_err());
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// No extension is present. Write an extension bit of 0 instead.
    pub fn additions(&mut self, present: &[bool]) -> Result<(), Error> {
        let none = || Error::encode("a SEQUENCE has no addition to write");
        match present.len() {
            count @ 0..=64 => {
                let bitmap = present
                    .iter()
                    .fold(0, |map, bit| map << 1 | u64::from(*bit));
                if bitmap == 0 {
                    return Err(none());
                }
                // A bit of 0 for the short form, then the length in six bits.
                self.word(count as u64 - 1, 7);
                self.word(bitmap, count);
            }
            _ if !present.contains(&true) => return Err(none()),
            _ => {
                self.bit(true);
                let mut left = present;
                loop {
                    let (count, more) = self.length(left.len());
                    self.align();
                    left[..count].iter().for_each(|bit| self.bit(*bit));
                    left = &left[count..];
                    if !more {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    // The first `count` bits of up to two octets, which are not aligned.
    #[inline(always)]
    fn short(&mut self, octets: &[u8], count: usize) {
        let word = octets
            .iter()
            .fold(0, |word, octet| word << 8 | u64::from(*octet));
        self.word(word >> (octets.len() * 8 - count), count);
    }

    /// Writes an OCTET STRING of exactly `N` octets, 65,535 at most. A longer one is an
    /// [`octet_string`](Self::octet_string).
    #[inline]
    pub fn octet_array<const N: usize>(&mut self, octets: &[u8; N]) {
        const { assert!(N < 65536, "use octet_string()") }
        match N {
            0..=2 => self.short(octets, N * 8),
            _ => self.octets(octets),
        }
    }

    /// Writes an OCTET STRING.
    ///
    /// # Errors
    ///
    /// The size is outside its constraint. See [the errors of a
    /// writer](Self#errors).
    #[inline]
    pub fn octet_string(
        &mut self,
        octets: &[u8],
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        if extensible && self.outside_root(octets.len(), lower, upper)? {
            self.octets_in_fragments(octets);
            return Ok(());
        }
        if upper >= 65536 {
            check_size(octets.len(), lower, upper)?;
            self.octets_in_fragments(octets);
            return Ok(());
        }
        self.size(octets.len(), lower, upper)?;
        if lower == upper && upper <= 2 {
            self.short(octets, upper * 8);
        } else if !octets.is_empty() {
            // An empty string has no padding.
            self.octets(octets);
        }
        Ok(())
    }

    // Writes the extension bit and returns whether the size is outside the
    // root.
    #[inline(always)]
    fn outside_root(&mut self, size: usize, lower: usize, upper: usize) -> Result<bool, Error> {
        let outside = size < lower || size > upper;
        if outside && self.strict {
            return Err(Error::size_written_outside_root(size, lower, upper));
        }
        self.bit(outside);
        Ok(outside)
    }

    /// Writes an open type: the encoding of a value, with its length in front.
    ///
    /// `octets` must be a complete encoding, as [`encode`](crate::encode)
    /// returns it. This is not checked.
    #[inline]
    pub fn open_type(&mut self, octets: &[u8]) {
        self.octets_in_fragments(octets);
    }

    /// Starts an open type, whose value you write next.
    ///
    /// Pass the result to [`end_open_type`](Self::end_open_type) after the
    /// value. This avoids a separate vector for the value.
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// // An open type that holds an INTEGER (0..65535)
    /// let mut octets = Vec::new();
    /// let mut writer = Writer::new(&mut octets);
    /// let start = writer.begin_open_type();
    /// writer.unsigned(7, 0, 65535, false)?;
    /// writer.end_open_type(start);
    /// assert_eq!(octets, [0x02, 0x00, 0x07]);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn begin_open_type(&mut self) -> usize {
        self.octet(0);
        self.octets.len()
    }

    /// Ends an open type and fills in its length.
    ///
    /// Use the position returned by [`begin_open_type`](Self::begin_open_type)
    /// on this writer. Close nested open types from the inside out.
    /// Each position can be used once.
    ///
    /// # Panics
    ///
    /// Panics if `start` is zero or beyond the current buffer.
    /// Other invalid positions may overwrite earlier bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// let mut octets = Vec::new();
    /// let mut writer = Writer::new(&mut octets);
    /// let outer = writer.begin_open_type();
    /// let inner = writer.begin_open_type();
    /// writer.unsigned(7, 0, 255, false)?;
    /// writer.end_open_type(inner);
    /// writer.end_open_type(outer);
    /// assert_eq!(octets, [2, 1, 7]);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    ///
    /// ```
    /// use oxirush_aper::Writer;
    ///
    /// // An open type of 130 octets: from 128, its length takes two octets
    /// let mut octets = Vec::new();
    /// let mut writer = Writer::new(&mut octets);
    /// let start = writer.begin_open_type();
    /// for value in 0..130 {
    ///     writer.unsigned(value, 0, 255, false)?;
    /// }
    /// writer.end_open_type(start);
    /// assert_eq!(octets[..4], [0x80, 0x82, 0x00, 0x01]);
    /// assert_eq!(octets.len(), 132);
    /// # Ok::<(), oxirush_aper::Error>(())
    /// ```
    #[inline]
    pub fn end_open_type(&mut self, start: usize) {
        self.free = 0;
        // A value without bits is encoded as one zero octet (X.691 §11.1.4).
        if self.octets.len() == start {
            self.octets.push(0);
        }
        let length = self.octets.len() - start;
        match length {
            0..=0x7f => self.octets[start - 1] = length as u8,
            _ => self.long_open_type(start, length),
        }
    }

    // Makes room for a longer length than the one octet that was reserved.
    #[cold]
    fn long_open_type(&mut self, start: usize, length: usize) {
        if length < SIXTEEN_K {
            self.octets[start - 1] = 0x80 | (length >> 8) as u8;
            self.octets.insert(start, length as u8);
        } else {
            // The first fragment stays where it is.
            let blocks = (length / SIXTEEN_K).min(4);
            let rest = self.octets.split_off(start + blocks * SIXTEEN_K);
            self.octets[start - 1] = 0xc0 | blocks as u8;
            self.octets_in_fragments(&rest);
        }
    }

    #[inline]
    fn octets_in_fragments(&mut self, octets: &[u8]) {
        if octets.len() < SIXTEEN_K {
            // Room for both at once: a long string then moves the vector once.
            self.octets.reserve(octets.len() + 2);
            self.length(octets.len());
            self.octets(octets);
        } else {
            self.several_fragments(octets);
        }
    }

    #[cold]
    fn several_fragments(&mut self, octets: &[u8]) {
        let mut left = octets;
        loop {
            let (count, more) = self.length(left.len());
            self.octets(&left[..count]);
            left = &left[count..];
            if !more {
                break;
            }
        }
    }

    /// Writes a BIT STRING of up to 64 bits.
    ///
    /// # Errors
    ///
    /// The size is outside its constraint.
    #[inline]
    pub fn bits_sized(&mut self, bits: Bits, lower: usize, upper: usize) -> Result<(), Error> {
        if upper > 64 {
            return Err(Error::upper_of_bits(upper));
        }
        let size = bits.len();
        self.size(size, lower, upper)?;
        if size == 0 {
            return Ok(());
        }
        if lower != upper || size > 16 {
            self.align();
        }
        self.word(bits.value(), size);
        Ok(())
    }

    /// Writes a BIT STRING.
    ///
    /// # Errors
    ///
    /// The size is outside its constraint. See [the errors of a
    /// writer](Self#errors).
    #[inline]
    pub fn bit_string(
        &mut self,
        bits: &BitString<'_>,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        let size = bits.len();
        if extensible && self.outside_root(size, lower, upper)? {
            self.bit_string_in_fragments(bits);
            return Ok(());
        }
        if upper >= 65536 {
            check_size(size, lower, upper)?;
            self.bit_string_in_fragments(bits);
            return Ok(());
        }
        self.size(size, lower, upper)?;
        if size == 0 {
            return Ok(());
        }
        if lower == upper && size <= 16 {
            self.short(bits.as_octets(), size);
        } else {
            self.aligned_bits(bits.as_octets(), size);
        }
        Ok(())
    }

    fn bit_string_in_fragments(&mut self, bits: &BitString<'_>) {
        let mut octets = bits.as_octets();
        let mut left = bits.len();
        loop {
            let (count, more) = self.length(left);
            let whole = count.div_ceil(8);
            self.aligned_bits(&octets[..whole], count);
            octets = &octets[whole..];
            left -= count;
            if !more {
                break;
            }
        }
    }

    /// Writes a PrintableString.
    ///
    /// # Errors
    ///
    /// - `text` has a character that the type does not allow.
    /// - The size is outside its constraint. See [the errors of a
    ///   writer](Self#errors).
    pub fn printable_string(
        &mut self,
        text: &str,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<(), Error> {
        self.known_multiplier(text, lower, upper, extensible, Alphabet::Printable)
    }

    /// Writes a VisibleString.
    ///
    /// # Errors
    ///
    /// Same as [`printable_string`](Self::printable_string).
    pub fn visible_string(
        &mut self,
        text: &str,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<(), Error> {
        self.known_multiplier(text, lower, upper, extensible, Alphabet::Visible)
    }

    /// Writes a UTF8String with bounds in characters.
    ///
    /// The encoded length counts octets. An extensible constraint has no
    /// extension bit for this type (X.691 §10.3.7).
    ///
    /// # Errors
    ///
    /// The size violates a fixed constraint or lies outside the root for a
    /// [strict writer](Self::strict).
    pub fn utf8_string(
        &mut self,
        text: &str,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        if !extensible {
            check_size(text.chars().count(), lower, upper)?;
        } else if self.strict {
            let count = text.chars().count();
            if !(lower..=upper).contains(&count) {
                return Err(Error::size_written_outside_root(count, lower, upper));
            }
        }
        self.octets_in_fragments(text.as_bytes());
        Ok(())
    }

    fn known_multiplier(
        &mut self,
        text: &str,
        lower: usize,
        upper: usize,
        extensible: bool,
        alphabet: Alphabet,
    ) -> Result<(), Error> {
        check_bounds(lower, upper)?;
        let octets = text.as_bytes();
        if let Some(at) = alphabet.first_outside(octets) {
            return Err(no_character(text, at, alphabet));
        }
        let size = octets.len();
        // Outside the root, the string has no size constraint.
        let (lower, upper) = match extensible && self.outside_root(size, lower, upper)? {
            true => (0, UNBOUNDED),
            false => (lower, upper),
        };
        if upper >= 65536 {
            check_size(size, lower, upper)?;
            self.octets_in_fragments(octets);
            return Ok(());
        }
        self.size(size, lower, upper)?;
        // Short strings are not aligned (X.691 §30.5.6, §30.5.7).
        let aligned = if lower == upper {
            upper * 8 > 16
        } else {
            upper * 8 >= 16
        };
        match (size, aligned) {
            (0, _) => {}
            (_, true) => self.octets(octets),
            (_, false) => self.short(octets, size * 8),
        }
        Ok(())
    }

    /// Writes an OBJECT IDENTIFIER.
    pub fn object_identifier(&mut self, identifier: &ObjectIdentifier) {
        let contents = identifier.to_contents();
        self.octets_in_fragments(&contents);
    }
}

#[inline]
fn check_size(size: usize, lower: usize, upper: usize) -> Result<(), Error> {
    if (lower..=upper).contains(&size) {
        return Ok(());
    }
    check_bounds(lower, upper)?;
    let upper = (upper != UNBOUNDED).then_some(upper);
    Err(Error::size_written_outside(size, lower, upper))
}

#[cold]
fn no_index(index: u64) -> Error {
    Error::encode(alloc::format!("the type has no index {index}"))
}

// `at` is the first octet that is no character of the alphabet. The octets before
// it are ASCII, so a character starts there.
#[cold]
fn no_character(text: &str, at: usize, alphabet: Alphabet) -> Error {
    let other = text[at..].chars().next().unwrap_or_default();
    Error::encode(alloc::format!(
        "expected the characters of a {}, found {other:?}",
        alphabet.name()
    ))
}
