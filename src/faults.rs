/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! Encodings that a reader accepts although X.691 does not allow them.

use core::fmt;

/// An error in an encoding that the reader could still read.
///
/// X.691 allows one encoding for each value of the types in this crate. Some
/// encoders write others. See
/// [`decode_with_faults`](crate::decode_with_faults) and
/// [`Reader::noting`](crate::Reader::noting).
///
/// ```
/// use oxirush_aper::{Fault, Octets, Reader};
///
/// // An OCTET STRING of one octet, whose length is in two octets
/// let mut reader = Reader::noting(&[0x80, 0x01, 0xaa]);
/// reader.octet_string(0, oxirush_aper::UNBOUNDED, false)?;
/// let noted = reader.faults()[0];
/// assert_eq!(noted.fault, Fault::LengthInTwoOctets);
/// assert_eq!(noted.fault.clause(), "11.9.3.6");
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fault {
    /// A length up to 127 is in two octets instead of one.
    LengthInTwoOctets,
    /// A long value is split into smaller fragments than necessary.
    SmallFragment,
    /// A normally small number up to 63 has the form of a larger one.
    SmallNumberAsLarge,
    /// A normally small length up to 64 has the form of a larger one.
    SmallLengthAsLarge,
    /// The extension bit of a SEQUENCE is set, but no extension is present.
    NoAddition,
    /// An unknown extension is empty. It must have at least one octet.
    EmptyOpenType,
    /// Octets follow the value.
    TrailingOctets,
    /// A value inside its constraint is encoded as an extension.
    RootAsExtension,
    /// A number has more octets than it needs.
    LongNumber,
    /// Padding bits are not 0.
    Padding,
    /// An arc of an OBJECT IDENTIFIER has more octets than it needs.
    LongArc,
}

impl Fault {
    /// Returns the clause that the encoding breaks, such as `11.9.3.6`.
    ///
    /// [`standard`](Self::standard) returns the document of the clause.
    pub const fn clause(self) -> &'static str {
        match self {
            Self::LengthInTwoOctets => "11.9.3.6",
            Self::SmallFragment => "11.9.3.8.1",
            Self::SmallNumberAsLarge => "11.6.1",
            Self::SmallLengthAsLarge => "11.9.3.4",
            Self::NoAddition => "19.1",
            Self::EmptyOpenType => "11.1.4",
            Self::TrailingOctets => "11.1.4",
            Self::RootAsExtension => "13.1, 16.6, 17.3, 30.4",
            Self::LongNumber => "11.3.6, 11.4.6",
            Self::Padding => "11.1.4",
            Self::LongArc => "8.19.2",
        }
    }

    /// Returns the document of the clause: `X.691`, or `X.690` for
    /// [`LongArc`](Self::LongArc).
    pub const fn standard(self) -> &'static str {
        match self {
            Self::LongArc => "X.690",
            _ => "X.691",
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self {
            Self::LengthInTwoOctets => "a length of 127 or less is in two octets",
            Self::SmallFragment => "a fragment before another is not the largest",
            Self::SmallNumberAsLarge => "a number of 63 or less is in the form of a larger one",
            Self::SmallLengthAsLarge => {
                "the length of a bitmap of 64 bits or less is in the form of a longer one"
            }
            Self::NoAddition => "the extension bit is set, and no extension addition is present",
            Self::EmptyOpenType => "an extension addition has no octet",
            Self::TrailingOctets => "octets follow the value",
            Self::RootAsExtension => {
                "a value of the extension root is in the form of one outside it"
            }
            Self::LongNumber => "a whole number is in more octets than it needs",
            Self::Padding => "padding bits are not zero",
            Self::LongArc => {
                "an arc of an object identifier starts with an octet that holds nothing"
            }
        };
        write!(formatter, "{what} ({} §{})", self.standard(), self.clause())
    }
}

/// A [`Fault`] and its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Noted {
    /// The fault.
    pub fault: Fault,
    /// The position in bits from the start of the input.
    pub bit: usize,
}

impl fmt::Display for Noted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "at bit {}, {}", self.bit, self.fault)
    }
}

/// The faults of one value, in the order of the octets.
///
/// It dereferences to a slice of [`Noted`]. Only the first four faults are
/// kept, and [`count`](Self::count) returns the number of all faults.
///
/// ```
/// use oxirush_aper::{Fault, decode_with_faults};
///
/// // A BOOLEAN, and seven bits of padding of which the last is one
/// let (value, faults) = decode_with_faults::<bool>(&[0x81])?;
/// assert!(value);
/// assert_eq!(faults.len(), 1);
/// assert_eq!((faults[0].fault, faults[0].bit), (Fault::Padding, 1));
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Faults {
    // Unused entries hold a placeholder.
    first: [Noted; Self::KEPT],
    count: usize,
}

impl Faults {
    const KEPT: usize = 4;

    pub(crate) const fn new() -> Self {
        let unused = Noted {
            fault: Fault::LengthInTwoOctets,
            bit: 0,
        };
        Self {
            first: [unused; Self::KEPT],
            count: 0,
        }
    }

    pub(crate) fn push(&mut self, fault: Fault, bit: usize) {
        if let Some(place) = self.first.get_mut(self.count) {
            *place = Noted { fault, bit };
        }
        self.count = self.count.saturating_add(1);
    }

    // Adds the faults of a part that has octets of its own, all at `bit`.
    pub(crate) fn add_at(&mut self, faults: &Self, bit: usize) {
        for noted in faults.as_slice() {
            self.push(noted.fault, bit);
        }
        let not_kept = faults.count - faults.as_slice().len();
        self.count = self.count.saturating_add(not_kept);
    }

    /// Returns the number of faults, including those that are not kept.
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Returns the first four faults.
    pub fn as_slice(&self) -> &[Noted] {
        &self.first[..self.count.min(Self::KEPT)]
    }
}

impl Default for Faults {
    fn default() -> Self {
        Self::new()
    }
}

impl core::ops::Deref for Faults {
    type Target = [Noted];

    fn deref(&self) -> &[Noted] {
        self.as_slice()
    }
}

impl fmt::Debug for Faults {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(formatter)
    }
}
