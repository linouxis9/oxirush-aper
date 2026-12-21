//! Reads aligned PER.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{BitString, Bits, Error, Fault, Faults, ObjectIdentifier, Octets, UNBOUNDED};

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
/// | `lower`, `upper` | The smallest and largest value or size, inclusive. Use [`UNBOUNDED`] for a size without a limit |
/// | `extensible` | Whether the constraint ends with `, ...` |
///
/// # Errors
///
/// A method fails if the input ends too early, or if the value is outside its
/// constraint. Create the reader with [`noting`](Self::noting) to also find
/// encodings that are readable but not valid.
#[derive(Clone, Debug)]
pub struct Reader<'a> {
    octets: &'a [u8],
    // Octets after the ones that fit in a bit count. `finish` reports them.
    beyond: usize,
    // In bits.
    at: usize,
    // Only filled by a reader that `noting` created.
    faults: Faults,
    noting: bool,
}

impl<'a> Reader<'a> {
    /// Creates a reader at the start of `octets`.
    #[inline]
    pub fn new(octets: &'a [u8]) -> Self {
        // The position is in bits, so 32-bit systems read at most 512 MiB.
        Self::taking(octets, usize::MAX / 8)
    }

    #[inline]
    fn taking(octets: &'a [u8], most: usize) -> Self {
        let beyond = octets.len().saturating_sub(most);
        Self {
            octets: &octets[..octets.len() - beyond],
            beyond,
            at: 0,
            faults: Faults::new(),
            noting: false,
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
        reader.noting = true;
        reader
    }

    /// Returns the faults found so far.
    ///
    /// This is empty if the reader was not created with
    /// [`noting`](Self::noting).
    #[inline]
    pub fn faults(&self) -> &Faults {
        &self.faults
    }

    #[cold]
    #[inline(never)]
    fn note(&mut self, fault: Fault, bit: usize) {
        if self.noting {
            self.faults.push(fault, bit);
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
        let shift = self.at & 7;
        if self.noting
            && shift != 0
            && let Some(octet) = self.octets.get(self.at >> 3)
            && octet & (0xff >> shift) != 0
        {
            self.note(Fault::Padding, self.at);
        }
    }

    /// Returns the number of bits read.
    #[inline]
    pub fn position(&self) -> usize {
        self.at
    }

    /// Returns the number of bits left.
    #[inline]
    pub fn remaining(&self) -> usize {
        self.octets.len() * 8 - self.at
    }

    /// Returns the octets left, from the next octet boundary.
    #[inline]
    pub fn rest(&self) -> &'a [u8] {
        &self.octets[self.at.div_ceil(8)..]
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
        let end = self.octets.len() * 8;
        let after = match self.at {
            // A value without bits is encoded as one zero octet.
            0 if !self.octets.is_empty() => {
                if self.octets[0] != 0 {
                    self.note(Fault::Padding, 0);
                }
                8
            }
            at => {
                self.padding();
                at.next_multiple_of(8)
            }
        };
        if after < end || self.beyond > 0 {
            self.note(Fault::TrailingOctets, after);
        }
        (self.at, self.beyond) = (end, 0);
    }

    /// Reads one bit: a BOOLEAN, an extension bit, or the presence of an
    /// optional field.
    #[inline]
    pub fn bit(&mut self) -> Result<bool, Error> {
        let Some(octet) = self.octets.get(self.at >> 3) else {
            return Err(Error::ended());
        };
        let bit = octet & (0x80 >> (self.at & 7)) != 0;
        self.at += 1;
        Ok(bit)
    }

    /// Reads up to 64 bits as a number, the most significant bit first.
    #[inline]
    pub fn bits(&mut self, count: usize) -> Result<u64, Error> {
        debug_assert!(count <= 64);
        let (first, shift) = (self.at >> 3, self.at & 7);
        if count > self.remaining() {
            return Err(Error::ended());
        }
        self.at += count;
        // Fast path: the bits are in one octet.
        if shift + count <= 8 {
            let octet = self.octets.get(first).copied().unwrap_or(0);
            let (wide, mask) = (u16::from(octet), (1u16 << count) - 1);
            return Ok(u64::from(wide >> (8 - shift - count) & mask));
        }
        // Fast path: read eight octets at once.
        if let Some(word) = self.octets.get(first..first + 8)
            && shift + count <= 64
        {
            let word = u64::from_be_bytes([
                word[0], word[1], word[2], word[3], word[4], word[5], word[6], word[7],
            ]);
            return Ok((word << shift) >> (64 - count));
        }
        Ok(self.bits_near_the_end(first, shift, count))
    }

    // Near the end of the input, or if the bits span nine octets.
    fn bits_near_the_end(&self, first: usize, shift: usize, count: usize) -> u64 {
        let last = (first * 8 + shift + count).div_ceil(8);
        let held = &self.octets[first..last];
        let (whole, rest) = held.split_at(held.len().min(8));
        let mut word = [0; 8];
        word[..whole.len()].copy_from_slice(whole);
        let word = u64::from_be_bytes(word);
        match rest.first() {
            None => (word << shift) >> (64 - count),
            Some(ninth) => (word << shift | u64::from(*ninth) >> (8 - shift)) >> (64 - count),
        }
    }

    /// Skips the padding up to the next octet boundary.
    #[inline]
    pub fn align(&mut self) {
        self.padding();
        self.at = (self.at + 7) & !7;
    }

    /// Reads one aligned octet.
    #[inline]
    pub fn octet(&mut self) -> Result<u8, Error> {
        self.padding();
        let at = (self.at + 7) >> 3;
        let Some(octet) = self.octets.get(at) else {
            return Err(Error::ended());
        };
        self.at = (at + 1) << 3;
        Ok(*octet)
    }

    /// Reads `count` aligned octets.
    #[inline]
    pub fn octets(&mut self, count: usize) -> Result<&'a [u8], Error> {
        self.padding();
        let start = (self.at + 7) >> 3;
        let held = start
            .checked_add(count)
            .and_then(|end| self.octets.get(start..end));
        let Some(held) = held else {
            return Err(Error::ended());
        };
        self.at = (start + count) << 3;
        Ok(held)
    }

    // Unused bits of the last octet are cleared.
    fn aligned_bits(&mut self, count: usize) -> Result<Octets<'a>, Error> {
        self.padding();
        let start = (self.at + 7) >> 3;
        let length = count.div_ceil(8);
        let held = start
            .checked_add(length)
            .and_then(|end| self.octets.get(start..end));
        let Some(held) = held else {
            return Err(Error::ended());
        };
        self.at = (start << 3) + count;
        let unused = length * 8 - count;
        match held.last() {
            // The unused bits belong to the next field, or are non-zero
            // padding.
            Some(last) if (last.trailing_zeros() as usize) < unused => {
                let mut owned = held.to_vec();
                owned[length - 1] &= 0xff << unused;
                Ok(Octets::owned(owned))
            }
            _ => Ok(Octets::borrowed(held)),
        }
    }

    /// Reads an INTEGER without negative values.
    ///
    /// # Errors
    ///
    /// - The number is outside its constraint.
    /// - The constraint is extensible, and the number is negative or needs more
    ///   than 64 bits.
    #[inline]
    pub fn unsigned(&mut self, lower: u64, upper: u64, extensible: bool) -> Result<u64, Error> {
        let start = self.at;
        if extensible && self.bit()? {
            let number = self.whole_number(true)?;
            let in_root =
                u64::try_from(number).is_ok_and(|number| (lower..=upper).contains(&number));
            self.note_root(in_root, start);
            return u64::try_from(number).map_err(|_| Error::does_not_fit(64));
        }
        debug_assert!(lower <= upper);
        let span = upper.wrapping_sub(lower);
        let offset = self.offset(span)?;
        if offset > span {
            let value = i128::from(lower) + i128::from(offset);
            return Err(Error::number_read_outside(
                value,
                lower.into(),
                upper.into(),
            ));
        }
        Ok(lower + offset)
    }

    /// Reads an INTEGER that may be negative.
    ///
    /// # Errors
    ///
    /// Same as [`unsigned`](Self::unsigned), for the range of an `i64`.
    #[inline]
    pub fn signed(&mut self, lower: i64, upper: i64, extensible: bool) -> Result<i64, Error> {
        let start = self.at;
        if extensible && self.bit()? {
            let number = self.whole_number(true)?;
            self.note_root(
                (i128::from(lower)..=i128::from(upper)).contains(&number),
                start,
            );
            return i64::try_from(number).map_err(|_| Error::does_not_fit(64));
        }
        debug_assert!(lower <= upper);
        let span = (upper as u64).wrapping_sub(lower as u64);
        let offset = self.offset(span)?;
        if offset > span {
            let value = i128::from(lower) + i128::from(offset);
            return Err(Error::number_read_outside(
                value,
                lower.into(),
                upper.into(),
            ));
        }
        Ok((lower as u64).wrapping_add(offset) as i64)
    }

    // The distance from the lower bound (X.691 §11.5). The result may be above
    // `span`.
    #[inline]
    fn offset(&mut self, span: u64) -> Result<u64, Error> {
        match span {
            0 => Ok(0),
            1..=254 => self.bits(64 - span.leading_zeros() as usize),
            255 => self.octet().map(u64::from),
            256..=65535 => {
                let octets = self.octets(2)?;
                Ok(u64::from(u16::from_be_bytes([octets[0], octets[1]])))
            }
            _ => self.offset_with_length(span),
        }
    }

    // The indefinite length case (X.691 §11.5.7.4).
    fn offset_with_length(&mut self, span: u64) -> Result<u64, Error> {
        let most = (64 - span.leading_zeros() as usize).div_ceil(8);
        let length_bits = usize::BITS as usize - (most - 1).leading_zeros() as usize;
        let length = self.bits(length_bits)? as usize + 1;
        let octets = self.octets(length)?;
        if length > 1 && octets[0] == 0 {
            self.note(Fault::LongNumber, self.at - length * 8);
        }
        Ok(octets
            .iter()
            .fold(0, |number, octet| number << 8 | u64::from(*octet)))
    }

    // A length and a number (X.691 §11.3.6, §11.4.6). Extra leading octets are
    // accepted up to the size of a 64-bit number, plus one for a sign.
    fn whole_number(&mut self, signed: bool) -> Result<i128, Error> {
        let octets = self.open_type()?;
        if octets.is_empty() {
            return Err(Error::decode("a whole number has no octet"));
        }
        if octets.len() > if signed { 9 } else { 8 } {
            return Err(Error::does_not_fit(64));
        }
        if let [first, second, ..] = &octets[..] {
            let extends = match signed {
                true => (*first == 0 && *second < 0x80) || (*first == 0xff && *second >= 0x80),
                false => *first == 0,
            };
            if extends {
                self.note(Fault::LongNumber, self.at - octets.len() * 8);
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
        let start = self.at - 1;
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
                    self.note(Fault::LengthInTwoOctets, self.at - 16);
                }
                Ok((length, false))
            }
            0xc1..=0xc4 => Ok((usize::from(first & 0x3f) * SIXTEEN_K, true)),
            _ => Err(Error::decode(
                "a fragment has one to four times 16384 items",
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
            self.note(Fault::SmallFragment, self.at - 8);
        }
        Ok((count, more))
    }

    /// Reads the size of a string or a list whose `upper` is below 65,536.
    ///
    /// # Errors
    ///
    /// The size is outside its constraint.
    #[inline]
    pub fn size(&mut self, lower: usize, upper: usize) -> Result<usize, Error> {
        debug_assert!(lower <= upper && upper < 65536);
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
        let start = self.at;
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
        if self.noting && (0..bitmap.len()).all(|addition| bitmap.get(addition) != Some(true)) {
            self.note(Fault::NoAddition, start);
        }
        Ok(bitmap)
    }

    /// Reads the index of an ENUMERATED value or a CHOICE alternative.
    ///
    /// `root` is the number of values before the `...`, and `additions` the
    /// number after it. The first addition has the index `root`. The content of
    /// a CHOICE addition follows as an [open type](Self::open_type).
    ///
    /// # Errors
    ///
    /// The type has no value with this index. A later version of the type may
    /// have added it.
    #[inline]
    pub fn index(&mut self, root: u64, additions: u64, extensible: bool) -> Result<u64, Error> {
        debug_assert!(root > 0);
        if extensible && self.bit()? {
            let index = self.small()?;
            if index < additions {
                return Ok(root + index);
            }
            return Err(Error::decode(alloc::format!(
                "the type has no index {index} after its extension marker"
            )));
        }
        let index = self.offset(root - 1)?;
        if index < root {
            return Ok(index);
        }
        Err(Error::decode(alloc::format!(
            "the type has no index {index}"
        )))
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
        let bitmap = self.addition_bitmap()?;
        Ok(Additions { bitmap, next: 0 })
    }

    /// Reads an OCTET STRING of exactly `N` octets.
    #[inline]
    pub fn octet_array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let mut array = [0; N];
        if N > 2 {
            array.copy_from_slice(self.octets(N)?);
        } else {
            for octet in &mut array {
                *octet = self.bits(8)? as u8;
            }
        }
        Ok(array)
    }

    /// Reads an OCTET STRING.
    ///
    /// The octets are borrowed, except for a string of 16,384 octets or more
    /// without an upper bound below 65,536. Such a string arrives in fragments
    /// and is copied.
    #[inline]
    pub fn octet_string(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
    ) -> Result<Octets<'a>, Error> {
        let start = self.at;
        if extensible && self.bit()? {
            let octets = self.octets_in_fragments()?;
            self.note_root((lower..=upper).contains(&octets.len()), start);
            return Ok(octets);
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
    /// assert_eq!(format!("{string:?}"), "abcd");
    /// assert!(string.is_borrowed());
    /// # Ok::<(), Error>(())
    /// ```
    #[inline]
    pub fn open_type(&mut self) -> Result<Octets<'a>, Error> {
        self.octets_in_fragments()
    }

    #[inline]
    fn octets_in_fragments(&mut self) -> Result<Octets<'a>, Error> {
        let (count, more) = self.length()?;
        let first = self.octets(count)?;
        if !more {
            return Ok(Octets::borrowed(first));
        }
        self.more_fragments(first).map(Octets::owned)
    }

    #[cold]
    fn more_fragments(&mut self, first: &[u8]) -> Result<Vec<u8>, Error> {
        let mut gathered = first.to_vec();
        let mut fragment = first.len();
        loop {
            let (count, more) = self.length_after(fragment)?;
            gathered.extend_from_slice(self.octets(count)?);
            if !more {
                return Ok(gathered);
            }
            fragment = count;
        }
    }

    fn skip_open_type(&mut self) -> Result<(), Error> {
        let start = self.at.next_multiple_of(8);
        let mut octets = 0;
        let (mut count, mut more) = self.length()?;
        loop {
            self.octets(count)?;
            octets += count;
            if !more {
                break;
            }
            (count, more) = self.length_after(count)?;
        }
        if octets == 0 {
            self.note(Fault::EmptyOpenType, start);
        }
        Ok(())
    }

    /// Reads a BIT STRING of up to 64 bits.
    #[inline]
    pub fn bits_sized(&mut self, lower: usize, upper: usize) -> Result<Bits, Error> {
        debug_assert!(lower <= upper && upper <= 64);
        let size = self.size(lower, upper)?;
        if size == 0 {
            return Ok(Bits::EMPTY);
        }
        if lower != upper || size > 16 {
            self.align();
        }
        Ok(Bits::low(self.bits(size)?, size))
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
        let start = self.at;
        if extensible && self.bit()? {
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
            return Ok(BitString::from(Bits::low(self.bits(count)?, count)));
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

    /// Reads a UTF8String.
    ///
    /// It takes no size, because PER does not encode the size constraint of a
    /// UTF8String.
    pub fn utf8_string(&mut self) -> Result<Cow<'a, str>, Error> {
        let octets = self.octets_in_fragments()?;
        text(
            octets,
            |text| core::str::from_utf8(text).is_ok(),
            "UTF8String",
        )
    }

    fn known_multiplier(
        &mut self,
        lower: usize,
        upper: usize,
        extensible: bool,
        alphabet: Alphabet,
    ) -> Result<Cow<'a, str>, Error> {
        let within = |octets: &[u8]| octets.iter().all(|octet| alphabet.has(*octet));
        // Outside the root, the string has no size constraint.
        let start = self.at;
        if extensible && self.bit()? {
            let octets = self.octets_in_fragments()?;
            self.note_root((lower..=upper).contains(&octets.len()), start);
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
        let octets = self.octets_in_fragments()?;
        if self.noting {
            // Finds arcs with a useless first octet.
            let start = self.at - octets.len() * 8;
            let mut first = true;
            for (at, octet) in octets.iter().enumerate() {
                if first && *octet == 0x80 {
                    self.note(Fault::LongArc, start + at * 8);
                }
                first = octet & 0x80 == 0;
            }
        }
        ObjectIdentifier::from_contents(&octets)
    }

    /// Creates an empty list for `count` elements.
    ///
    /// It reserves at most 4 KiB, because the count comes from the peer.
    #[inline]
    pub fn list<T>(&self, count: usize) -> Vec<T> {
        let most = RESERVED / size_of::<T>().max(1);
        Vec::with_capacity(count.min(most.max(1)).min(self.remaining() + 1))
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
    // ITU-T X.680 §41.4.
    pub(crate) fn has(self, code: u8) -> bool {
        match self {
            Self::Printable => code.is_ascii_alphanumeric() || b" '()+,-./:=?".contains(&code),
            Self::Visible => (0x20..=0x7e).contains(&code),
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Printable => "PrintableString",
            Self::Visible => "VisibleString",
        }
    }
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

fn check_size(size: usize, lower: usize, upper: usize) -> Result<(), Error> {
    if (lower..=upper).contains(&size) {
        return Ok(());
    }
    let upper = (upper != UNBOUNDED).then_some(upper);
    Err(Error::size_read_outside(size, lower, upper))
}

#[cfg(test)]
mod tests {
    use super::Reader;

    /// Octets after the most that a reader takes (512 MiB on 32 bits) follow
    /// the value too.
    #[test]
    fn the_octets_after_those_that_a_reader_takes_follow_the_value() {
        let octets = [0x05, 0x00, 0x00];
        let mut reader = Reader::taking(&octets, 1);
        reader.noting = true;
        assert_eq!(reader.unsigned(0, 255, false).unwrap(), 5);
        assert!(reader.unsigned(0, 255, false).is_err());
        reader.finish();
        let noted = reader
            .faults()
            .first()
            .map(|noted| (noted.fault, noted.bit));
        assert_eq!(noted, Some((crate::Fault::TrailingOctets, 8)));
        let mut reader = Reader::taking(&octets[..1], 1);
        reader.noting = true;
        assert_eq!(reader.unsigned(0, 255, false).unwrap(), 5);
        reader.finish();
        assert!(reader.faults().is_empty());
    }
}
