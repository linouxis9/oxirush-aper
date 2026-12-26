//! Object identifiers.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::{Error, ErrorKind};

/// An OBJECT IDENTIFIER.
///
/// ```
/// use oxirush_aper::ObjectIdentifier;
///
/// let identifier = ObjectIdentifier::new(vec![0, 4, 0, 1989, 0])?;
/// assert_eq!(identifier.arcs(), [0, 4, 0, 1989, 0]);
/// assert_eq!(identifier.to_string(), "0.4.0.1989.0");
///
/// // The first arc is 0, 1 or 2, and the second is below 40 under 0 and 1
/// assert!(ObjectIdentifier::new(vec![3, 1]).is_err());
/// assert!(ObjectIdentifier::new(vec![1, 40]).is_err());
/// # Ok::<(), oxirush_aper::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectIdentifier(Vec<u32>);

impl ObjectIdentifier {
    /// Creates an object identifier from its arcs.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::Argument`](crate::ErrorKind::Argument):
    ///
    /// - There are fewer than two arcs.
    /// - The first arc is above 2.
    /// - The first arc is 0 or 1, and the second is above 39.
    pub fn new(arcs: Vec<u32>) -> Result<Self, Error> {
        let argument = |what: String| Error::new(ErrorKind::Argument, what);
        match arcs[..] {
            [] | [_] => Err(argument(format!(
                "an object identifier has two arcs at least, not {}",
                arcs.len()
            ))),
            [first, ..] if first > 2 => Err(argument(format!(
                "the first arc of an object identifier is 0, 1 or 2, not {first}"
            ))),
            [first, second, ..] if first < 2 && second >= 40 => Err(argument(format!(
                "the second arc of an object identifier is below 40 under {first}, not {second}"
            ))),
            _ => Ok(Self(arcs)),
        }
    }

    /// Returns the arcs.
    pub fn arcs(&self) -> &[u32] {
        &self.0
    }

    // The contents octets of ITU-T X.690 §8.19.
    pub(crate) fn to_contents(&self) -> Vec<u8> {
        let mut contents = Vec::with_capacity(self.0.len() + 2);
        let first = u64::from(self.0[0]) * 40 + u64::from(self.0[1]);
        let rest = self.0[2..].iter().map(|arc| u64::from(*arc));
        for number in core::iter::once(first).chain(rest) {
            let septets = (64 - number.leading_zeros() as usize).div_ceil(7).max(1);
            for septet in (0..septets).rev() {
                let more = if septet > 0 { 0x80 } else { 0x00 };
                contents.push((number >> (septet * 7)) as u8 & 0x7f | more);
            }
        }
        contents
    }

    pub(crate) fn from_contents(contents: &[u8]) -> Result<Self, Error> {
        if contents.last().is_none_or(|last| last & 0x80 != 0) {
            return Err(Error::decode(
                "the octets of an object identifier end before its last arc does",
            ));
        }
        // The first octets hold two arcs, and every other arc has one octet at
        // least.
        let mut arcs = Vec::with_capacity(contents.len() + 1);
        let mut number: u64 = 0;
        for octet in contents {
            number = number << 7 | u64::from(octet & 0x7f);
            // The first subidentifier combines arcs 0 and 1 (X.690 §8.19).
            let maximum = u64::from(u32::MAX) + if arcs.is_empty() { 80 } else { 0 };
            if number > maximum {
                return Err(Error::new(
                    ErrorKind::Limit,
                    "object identifier arc exceeds 32 bits",
                ));
            }
            if octet & 0x80 == 0 {
                match arcs.is_empty() {
                    true => {
                        let first = (number / 40).min(2);
                        arcs.push(first as u32);
                        arcs.push((number - first * 40) as u32);
                    }
                    false => arcs.push(number as u32),
                }
                number = 0;
            }
        }
        Ok(Self(arcs))
    }
}

/// Writes the arcs with dots between them, such as `0.4.0.1989.0`.
impl fmt::Display for ObjectIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, arc) in self.0.iter().enumerate() {
            if at > 0 {
                formatter.write_str(".")?;
            }
            write!(formatter, "{arc}")?;
        }
        Ok(())
    }
}

/// Parses decimal arcs with dots between them.
impl core::str::FromStr for ObjectIdentifier {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let arcs: Result<Vec<u32>, _> = text.split('.').map(str::parse).collect();
        match arcs {
            Ok(arcs) => Self::new(arcs),
            Err(_) => Err(Error::new(
                ErrorKind::Argument,
                format!(
                    "{text:?} is no object identifier: its arcs are written in decimal, with a \
                     full stop between them"
                ),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec;

    #[test]
    fn an_object_identifier_is_its_arcs_and_the_contents_octets_of_ber() {
        // The example of X.690 §8.19.5.
        let example = ObjectIdentifier::new(vec![2, 100, 3]).unwrap();
        assert_eq!(example.to_contents(), [0x81, 0x34, 0x03]);
        assert_eq!(
            ObjectIdentifier::from_contents(&[0x81, 0x34, 0x03]).unwrap(),
            example
        );
        assert_eq!(example.to_string(), "2.100.3");
        assert_eq!("2.100.3".parse::<ObjectIdentifier>().unwrap(), example);

        for arcs in [
            vec![0, 0],
            vec![0, 39],
            vec![1, 39, 0],
            vec![2, 0],
            vec![2, u32::MAX],
            vec![2, 999, u32::MAX, 0, 127, 128, 16383, 16384],
            vec![0, 4, 0, 1989, 0],
        ] {
            let identifier = ObjectIdentifier::new(arcs.clone()).unwrap();
            let contents = identifier.to_contents();
            let read = ObjectIdentifier::from_contents(&contents).unwrap();
            assert_eq!(read.arcs(), arcs);
        }

        for arcs in [vec![], vec![1], vec![3, 0], vec![0, 40], vec![1, 40]] {
            let error = ObjectIdentifier::new(arcs).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Argument);
        }
        assert!("1.2.x".parse::<ObjectIdentifier>().is_err());
        assert!("".parse::<ObjectIdentifier>().is_err());

        let padded = ObjectIdentifier::from_contents(&[0x2a, 0x80, 0x01]).unwrap();
        assert_eq!(padded.arcs(), [1, 2, 1]);
        let large = ObjectIdentifier::from_contents(&[0x2a, 0x90, 0x80, 0x80, 0x80, 0x00]);
        assert_eq!(large.unwrap_err().kind(), ErrorKind::Limit);
        for contents in [
            &[][..],
            &[0x81],
            // A wide arc is also incomplete. Truncation is a wire error.
            &[0x2a, 0x90, 0x80, 0x80, 0x80, 0x80],
        ] {
            let error = ObjectIdentifier::from_contents(contents).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Decode, "{contents:02x?}");
        }
    }
}
