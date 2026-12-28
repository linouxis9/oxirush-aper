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

//! Aligned PER (ITU-T X.691), the binary encoding of NGAP and S1AP.
//!
//! [oxirush-ngap](https://docs.rs/oxirush-ngap) and
//! [oxirush-s1ap](https://docs.rs/oxirush-s1ap) are built on this crate. Use it
//! directly to write the codec of another ASN.1 type.
//!
//! ```rust
//! use oxirush_aper::{Reader, Writer};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut octets = Vec::new();
//!     let mut writer = Writer::new(&mut octets);
//!     // unsigned(value, lower bound, upper bound, has an extension marker)
//!     // INTEGER (0..7): three bits
//!     writer.unsigned(5, 0, 7, false)?;
//!     // INTEGER (0..255, ...): the extension bit, then one aligned octet
//!     writer.unsigned(200, 0, 255, true)?;
//!     // index(index, number of values, has an extension marker)
//!     // The fourth value of an ENUMERATED with six values and an extension marker
//!     writer.index(3, 6, true);
//!     // size(count, lower bound, upper bound)
//!     // The two items of a SEQUENCE (SIZE (1..256)) OF INTEGER (0..1)
//!     writer.size(2, 1, 256)?;
//!     writer.unsigned(1, 0, 1, false)?;
//!     writer.unsigned(0, 0, 1, false)?;
//!     assert_eq!(octets, [0xa0, 0xc8, 0x30, 0x01, 0x80]);
//!
//!     // The reader takes the same bounds. The second argument of `index` is the number
//!     // of values after the extension marker
//!     let mut reader = Reader::new(&octets);
//!     assert_eq!(reader.unsigned(0, 7, false)?, 5);
//!     assert_eq!(reader.unsigned(0, 255, true)?, 200);
//!     assert_eq!(reader.index(6, 0, true)?, 3);
//!     assert_eq!(reader.size(1, 256)?, 2);
//!     assert_eq!((reader.bit()?, reader.bit()?), (true, false));
//!
//!     // 8 does not fit in INTEGER (0..7)
//!     let error = Writer::new(&mut Vec::new()).unsigned(8, 0, 7, false).unwrap_err();
//!     let refused = "the value does not encode: 8 is outside its constraint (0..7)";
//!     assert_eq!(error.to_string(), refused);
//!     Ok(())
//! }
//! ```
//!
//! # Where to start
//!
//! - [`Decode`] and [`Encode`]: implement them for your own types.
//! - [`Reader`] and [`Writer`]: read and write the fields of a type.
//! - [`decode`], [`encode`] and [`encode_into`]: convert whole values.
//! - [`decode_with_faults`]: finds errors in the encoding of a peer.
//!
//! [`check`] and [`protocol`] are the shared part of oxirush-ngap and
//! oxirush-s1ap. You do not need them to write a codec.
//!
//! The [README](https://github.com/linouxis9/oxirush-aper#readme) has an
//! example of each task, and a table of the ASN.1 types with their methods.
//!
//! # The OxiRush family
//!
//! - [oxirush-utils](https://docs.rs/oxirush-utils): 3GPP identities and JSON trees.
//! - [oxirush-aper](https://docs.rs/oxirush-aper): the aligned PER codec of NGAP and S1AP.
//! - [oxirush-nas](https://docs.rs/oxirush-nas): the NAS messages of 5G and 4G.
//! - [oxirush-security](https://docs.rs/oxirush-security): NAS security, AKA and key derivation.
//! - [oxirush-ngap](https://docs.rs/oxirush-ngap): NGAP, between a gNB and an AMF.
//! - [oxirush-s1ap](https://docs.rs/oxirush-s1ap): S1AP, between an eNB and an MME.
//! - [oxirush-gtp-u](https://docs.rs/oxirush-gtp-u): GTP-U tunnels and a test UPF.
//! - [oxirush-pfcp](https://docs.rs/oxirush-pfcp): PFCP, between an SMF and a UPF.
//! - [oxirush-sctp](https://docs.rs/oxirush-sctp): SCTP sockets for NGAP and S1AP.

#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod bits;
pub mod check;
// For the tests of the protocol crates.
#[cfg(feature = "__checks")]
#[doc(hidden)]
pub mod checks;
mod containing;
mod error;
mod faults;
// For the protocol crates only. It changes with them, so they pin the exact
// version of this crate.
#[cfg(feature = "tree")]
#[doc(hidden)]
pub mod json;
mod octets;
mod oid;
#[cfg(feature = "tree")]
#[doc(hidden)]
pub mod paths;
pub mod protocol;
mod reader;
#[cfg(test)]
mod tests;
mod writer;

use alloc::vec::Vec;

/// Compiles and runs the examples of the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

pub use bits::{BitString, Bits};
pub use containing::{__Contained, Containing};
pub use error::{Error, ErrorIe, ErrorKind, ErrorList, in_field};
pub use faults::{Fault, Faults, Noted};
pub use octets::{Octets, OwnedOctets};
pub use oid::ObjectIdentifier;
pub use protocol::{Criticality, Direction, ObjectSet, Presence};
pub use reader::{Additions, Reader};
pub use writer::Writer;

/// The upper bound of a size without a limit, as in `SIZE (1..MAX)`.
///
/// ```
/// use oxirush_aper::{Reader, UNBOUNDED, Writer};
///
/// // OCTET STRING (SIZE (1..MAX)): the length of the octets, then the octets
/// let mut octets = Vec::new();
/// Writer::new(&mut octets).octet_string(&[0xca, 0xfe], 1, UNBOUNDED, false)?;
/// assert_eq!(octets, [0x02, 0xca, 0xfe]);
/// assert_eq!(Reader::new(&octets).octet_string(1, UNBOUNDED, false)?, [0xca, 0xfe]);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
pub const UNBOUNDED: usize = usize::MAX;

/// An ASN.1 type. See the example of [`Decode`].
pub trait AsnType {
    /// The name of the type in ASN.1, such as `AMF-UE-NGAP-ID`. Errors contain
    /// it.
    const NAME: &'static str;
}

/// A type that can be decoded from aligned PER.
///
/// The lifetime `'a` is that of the octets, which a value may borrow.
///
/// # Examples
///
/// ```
/// use oxirush_aper::{AsnType, Decode, Encode, Error, Reader, Writer};
///
/// // AMF-UE-NGAP-ID ::= INTEGER (0..1099511627775)
/// #[derive(Debug, PartialEq)]
/// struct AmfUeNgapId(u64);
///
/// impl AsnType for AmfUeNgapId {
///     const NAME: &'static str = "AMF-UE-NGAP-ID";
/// }
///
/// impl Decode<'_> for AmfUeNgapId {
///     fn decode(reader: &mut Reader<'_>) -> Result<Self, Error> {
///         Ok(Self(reader.unsigned(0, 1_099_511_627_775, false)?))
///     }
/// }
///
/// impl Encode for AmfUeNgapId {
///     fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
///         writer.unsigned(self.0, 0, 1_099_511_627_775, false)
///     }
/// }
///
/// // The length of the number in three bits, then its octet, aligned
/// let octets = oxirush_aper::encode(&AmfUeNgapId(42))?;
/// assert_eq!(octets, [0x00, 0x2a]);
/// assert_eq!(oxirush_aper::decode::<AmfUeNgapId>(&octets)?, AmfUeNgapId(42));
/// # Ok::<(), Error>(())
/// ```
pub trait Decode<'a>: AsnType + Sized {
    /// Decodes a value and moves the reader past it.
    ///
    /// # Errors
    ///
    /// The octets do not hold a value of this type.
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error>;
}

/// A type that can be encoded in aligned PER. See the example of [`Decode`].
pub trait Encode: AsnType {
    /// Encodes the value.
    ///
    /// # Errors
    ///
    /// The value is outside a constraint of its type.
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error>;

    /// Returns the number of octets to reserve for the encoding.
    ///
    /// [`encode`](crate::encode()) allocates this much at the start. It is only a
    /// hint. Implement it for a type that holds long octet strings, so that the
    /// vector does not grow while the value is written.
    #[inline]
    fn room(&self) -> usize {
        64
    }
}

/// NULL. It takes no bits.
impl AsnType for () {
    const NAME: &'static str = "NULL";
}

impl<'a> Decode<'a> for () {
    fn decode(_: &mut Reader<'a>) -> Result<Self, Error> {
        Ok(())
    }
}

impl Encode for () {
    fn encode(&self, _: &mut Writer<'_>) -> Result<(), Error> {
        Ok(())
    }
}

/// BOOLEAN. It takes one bit.
impl AsnType for bool {
    const NAME: &'static str = "BOOLEAN";
}

impl<'a> Decode<'a> for bool {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        reader.bit()
    }
}

impl Encode for bool {
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        writer.bit(*self);
        Ok(())
    }
}

/// Decodes a value from its complete encoding.
///
/// Contiguous strings can borrow from the input. The reader assembles
/// fragmented strings in owned storage.
///
/// Bytes after the value are ignored. Use [`decode_with_faults`] to detect them.
///
/// ```
/// use oxirush_aper::Octets;
///
/// // An OCTET STRING without a constraint, whose octets stay in the input
/// let input = [0x02, 0xca, 0xfe];
/// let octets: Octets = oxirush_aper::decode(&input)?;
/// assert_eq!(octets.as_borrowed(), Some(&input[1..]));
///
/// // Octets that end early, and an octet after the value
/// assert!(oxirush_aper::decode::<Octets>(&input[..2]).is_err());
/// assert_eq!(oxirush_aper::decode::<Octets>(&[0x01, 0xca, 0xfe])?, [0xca]);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
///
/// # Errors
///
/// - [`ErrorKind::Decode`]: the octets cannot be decoded as this type.
/// - [`ErrorKind::Limit`]: the value exceeds the range supported by the decoder.
pub fn decode<'a, T: Decode<'a>>(octets: &'a [u8]) -> Result<T, Error> {
    if octets.is_empty() {
        return Err(Error::decode("there are no octets").decoding(T::NAME));
    }
    T::decode(&mut Reader::new(octets)).map_err(|error| error.decoding(T::NAME))
}

/// Decodes a value and reports what is wrong with its encoding.
///
/// Returns the value and up to four [`Faults`], such as a short length
/// encoded in two octets. [`Faults::count`] includes faults beyond the first four.
///
/// Decode open types separately to check their contents.
///
/// ```
/// use oxirush_aper::{Fault, Octets, decode_with_faults};
///
/// // An OCTET STRING of one octet, with its length in two octets
/// let (octets, faults) = decode_with_faults::<Octets>(&[0x80, 0x01, 0xaa])?;
/// assert_eq!(octets, [0xaa]);
/// assert_eq!(faults[0].fault, Fault::LengthInTwoOctets);
/// assert_eq!(faults[0].to_string(), "at bit 0, a length of 127 or less is in two octets (X.691 §11.9.3.6)");
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
///
/// # Errors
///
/// Same as [`decode`].
pub fn decode_with_faults<'a, T: Decode<'a>>(octets: &'a [u8]) -> Result<(T, Faults), Error> {
    decode_noting(octets, Reader::noting(octets)).map(|(value, faults, _)| (value, faults))
}

// `reader` is at the start of `octets` and notes faults. The last value says whether a part
// of the value may be outside its extension root.
fn decode_noting<'a, T: Decode<'a>>(
    octets: &'a [u8],
    mut reader: Reader<'a>,
) -> Result<(T, Faults, bool), Error> {
    if octets.is_empty() {
        return Err(Error::decode("there are no octets").decoding(T::NAME));
    }
    let value = match T::decode(&mut reader) {
        Ok(value) => value,
        Err(error) => return Err(error.decoding(T::NAME)),
    };
    reader.finish();
    Ok((value, *reader.faults(), reader.later()))
}

/// Decodes a value and rejects an encoding that X.691 does not allow.
///
/// ```
/// use oxirush_aper::{Octets, decode, decode_strict};
///
/// // An OCTET STRING of one octet, whose length is in two octets
/// let input = [0x80, 0x01, 0xaa];
/// assert!(decode::<Octets>(&input).is_ok());
/// assert!(decode_strict::<Octets>(&input).is_err());
/// ```
///
/// # Errors
///
/// The errors of [`decode`], or [`ErrorKind::Decode`] if [`decode_with_faults`]
/// would report a fault.
pub fn decode_strict<'a, T: Decode<'a>>(octets: &'a [u8]) -> Result<T, Error> {
    let (value, faults) = decode_with_faults(octets)?;
    match faults.first() {
        None => Ok(value),
        Some(noted) => Err(Error::decode(alloc::format!("{noted}")).decoding(T::NAME)),
    }
}

/// Encodes a value.
///
/// # Errors
///
/// [`ErrorKind::Encode`]: a part of the value is outside its constraint. The error
/// names the type.
///
/// ```
/// use oxirush_aper::Octets;
///
/// // An OCTET STRING without a constraint: its length, then its octets
/// let octets = Octets::from(&[0xca, 0xfe][..]);
/// assert_eq!(oxirush_aper::encode(&octets)?, [0x02, 0xca, 0xfe]);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
pub fn encode<T: Encode>(value: &T) -> Result<Vec<u8>, Error> {
    let mut octets = Vec::with_capacity(value.room());
    encode_into(value, &mut octets)?;
    Ok(octets)
}

/// Encodes a value using the current root constraints of its type.
///
/// For `INTEGER (0..255, ...)`, [`encode`] also accepts extension values.
/// This function accepts only 0 to 255. A UTF8String size counts characters.
///
/// Encode an IE value with this function before placing it in an open type.
/// The writer does not inspect bytes inside an open type.
///
/// # Errors
///
/// [`ErrorKind::Encode`]: a part of the value is outside its constraint. The error
/// names the type.
pub fn encode_strict<T: Encode>(value: &T) -> Result<Vec<u8>, Error> {
    let mut octets = Vec::with_capacity(value.room());
    match value.encode(&mut Writer::strict(&mut octets)) {
        Ok(()) => {
            if octets.is_empty() {
                octets.push(0);
            }
            Ok(octets)
        }
        Err(error) => Err(error.encoding(T::NAME)),
    }
}

/// Encodes a value and appends it to `octets`.
///
/// If this fails, `octets` is unchanged.
///
/// To send many messages, use one vector for all of them. It keeps its memory
/// when you clear it, so later messages allocate nothing:
///
/// ```
/// use oxirush_aper::{Error, encode_into};
///
/// fn send(octets: &[u8]) {
///     // Write to the socket here
/// #   assert!(!octets.is_empty());
/// }
///
/// let mut octets = Vec::new();
/// for flag in [true, false, true] {
///     octets.clear();
///     encode_into(&flag, &mut octets)?;
///     send(&octets);
/// }
/// # Ok::<(), Error>(())
/// ```
///
/// The octets are added after those that the vector has:
///
/// ```
/// // A BOOLEAN, one bit in an octet, then a NULL, no bit, which is one zero octet
/// let mut octets = vec![0xff];
/// oxirush_aper::encode_into(&true, &mut octets)?;
/// oxirush_aper::encode_into(&(), &mut octets)?;
/// assert_eq!(octets, [0xff, 0x80, 0x00]);
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
///
/// # Errors
///
/// Same as [`encode`].
pub fn encode_into<T: Encode>(value: &T, octets: &mut Vec<u8>) -> Result<(), Error> {
    let start = octets.len();
    match value.encode(&mut Writer::new(octets)) {
        Ok(()) => {
            if octets.len() == start {
                octets.push(0);
            }
            Ok(())
        }
        Err(error) => {
            octets.truncate(start);
            Err(error.encoding(T::NAME))
        }
    }
}
