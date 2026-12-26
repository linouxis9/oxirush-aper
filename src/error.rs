//! The error type of this crate and of the protocol crates.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use crate::Criticality;

/// The kind of an [`Error`].
///
/// This crate returns `Decode`, `Limit`, `Encode` and `Argument`. The other kinds
/// come from the protocol crates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The octets are not a valid encoding of the type.
    Decode,
    /// The decoder cannot represent the value, for example an integer
    /// wider than 64 bits. This does not establish a wire error.
    Limit,
    /// The value cannot be encoded, for example because it is outside its
    /// constraint.
    Encode,
    /// The PDU holds another message than the expected one, or a message
    /// without IEs.
    WrongMessage,
    /// The message lacks a required IE.
    MissingIe,
    /// An IE of the message does not decode.
    UndecodableIe,
    /// A list has an IE of the criticality `reject` that is not one of its items.
    UnexpectedIe,
    /// An argument is invalid, such as an MCC of two digits.
    Argument,
    /// The protocol has no such message.
    UnknownMessage,
    /// The protocol has no such IE, or not in this place.
    UnknownIe,
    /// A path is malformed, too long, or selects nothing to edit.
    Path,
    /// A JSON value does not have the form of its ASN.1 type, or an edit is
    /// refused.
    Value,
}

/// The IE that an error is about. See [`Error::ie`].
///
/// It has what a Criticality Diagnostics IE needs (TS 38.413 clause 10.3, TS
/// 36.413 clause 10.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ErrorIe {
    /// The identifier of the IE.
    pub id: u16,
    /// The criticality: the received one, or that of the specification if the
    /// IE is missing.
    pub criticality: Criticality,
    /// The index of the IE in the message, or in the list that holds it. `None` if
    /// it is missing.
    pub position: Option<usize>,
    /// The list that holds the IE, or `None` for an IE of the message itself.
    pub list: Option<ErrorList>,
}

/// The list that holds the IE of an error. See [`ErrorIe::list`].
///
/// Each item of such a list is an IE in a single container, as the E-RABs of
/// S1AP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ErrorList {
    /// The name that ASN.1 gives the type of the list.
    pub name: &'static str,
    /// The IE of the message whose value is the list: its identifier and its
    /// index in the message. `None` if the list was read without its message.
    pub ie: Option<(u16, usize)>,
}

impl ErrorIe {
    /// Creates the description of an IE.
    #[doc(hidden)]
    pub fn new(id: u16, criticality: Criticality, position: Option<usize>) -> Self {
        Self {
            id,
            criticality,
            position,
            list: None,
        }
    }

    /// Adds the list that holds the IE.
    #[must_use]
    pub(crate) fn in_list(mut self, name: &'static str, ie: Option<(u16, usize)>) -> Self {
        self.list = Some(ErrorList { name, ie });
        self
    }
}

/// Adds the name of a field to an error: `map_err(in_field("x"))`.
///
/// Same as [`Error::in_field`], for generated code.
#[doc(hidden)]
#[inline]
pub fn in_field(name: &'static str) -> impl FnOnce(Error) -> Error {
    move |error| error.in_field(name)
}

/// The error of this crate and of the protocol crates.
///
/// Match on its [`kind`](Self::kind). The text says what is wrong. For a type of a
/// protocol crate, it also names the field:
///
/// ```
/// use oxirush_aper::{ErrorKind, Reader};
///
/// // A number of the constraint (0..65535) is two octets, and one is there
/// let error = Reader::new(&[0x12]).unsigned(0, 65535, false).unwrap_err();
/// assert_eq!(error.kind(), ErrorKind::Decode);
/// assert_eq!(
///     error.to_string(),
///     "the octets do not decode: the octets end before the value does"
/// );
/// ```
///
/// Two errors are equal if their kind and their text are equal.
#[derive(Clone)]
pub struct Error(Box<Inner>);

#[derive(Clone)]
struct Inner {
    kind: ErrorKind,
    // What is wrong, then the reason if there is one.
    what: String,
    why: Option<String>,
    // The innermost field first.
    fields: Vec<&'static str>,
    ie: Option<ErrorIe>,
    of_later_version: bool,
}

impl Error {
    /// Creates an error.
    #[doc(hidden)]
    pub fn new(kind: ErrorKind, what: impl Into<String>) -> Self {
        Self(Box::new(Inner {
            kind,
            what: what.into(),
            why: None,
            fields: Vec::new(),
            ie: None,
            of_later_version: false,
        }))
    }

    /// Returns the kind of the error.
    pub fn kind(&self) -> ErrorKind {
        self.0.kind
    }

    /// Adds a reason, which the text has at its end.
    #[must_use]
    #[doc(hidden)]
    pub fn because(mut self, why: impl Into<String>) -> Self {
        self.0.why = Some(why.into());
        self
    }

    /// Replaces the first part of the text. The old text becomes the reason.
    #[must_use]
    #[doc(hidden)]
    pub fn of(mut self, what: impl Into<String>) -> Self {
        let was = core::mem::replace(&mut self.0.what, what.into());
        if self.0.why.is_none() {
            self.0.why = Some(was);
        }
        self
    }

    /// Changes the kind.
    #[must_use]
    #[doc(hidden)]
    pub fn with_kind(mut self, kind: ErrorKind) -> Self {
        self.0.kind = kind;
        self
    }

    /// Returns the IE that the error is about.
    ///
    /// Errors of the kinds `MissingIe`, `UndecodableIe` and `UnexpectedIe` have one
    /// if they come from a protocol crate.
    pub fn ie(&self) -> Option<ErrorIe> {
        self.0.ie
    }

    /// Returns whether the octets hold a value that a later version of the type defines.
    ///
    /// The value is an ENUMERATED or a CHOICE with an index after the extension marker that
    /// this version does not have. The octets are correct, but this version cannot decode
    /// them:
    ///
    /// ```
    /// use oxirush_aper::Reader;
    ///
    /// // An ENUMERATED of four values and an extension marker: the first value after it
    /// let error = Reader::new(&[0b1000_0000]).index(4, 0, true).unwrap_err();
    /// assert!(error.is_of_later_version());
    /// // No octet
    /// let error = Reader::new(&[]).index(4, 0, true).unwrap_err();
    /// assert!(!error.is_of_later_version());
    /// ```
    ///
    /// A receiver acts on such an IE by its criticality (TS 38.413 and TS 36.413,
    /// clause 10.3).
    pub fn is_of_later_version(&self) -> bool {
        self.0.of_later_version
    }

    /// Says that the octets hold a value of a later version.
    #[must_use]
    pub(crate) fn of_later_version(mut self) -> Self {
        self.0.of_later_version = true;
        self
    }

    /// Adds the IE that the error is about.
    #[must_use]
    #[doc(hidden)]
    pub fn about_ie(mut self, ie: ErrorIe) -> Self {
        self.0.ie = Some(ie);
        self
    }

    /// Changes the text.
    #[must_use]
    #[doc(hidden)]
    pub fn reworded(self, reword: impl FnOnce(&str) -> String) -> Self {
        let mut reworded = Self::new(self.0.kind, reword(&self.to_string()));
        reworded.0.ie = self.0.ie;
        reworded.0.of_later_version = self.0.of_later_version;
        reworded
    }

    /// Returns the reason, or the whole text if there is no separate reason.
    pub fn reason(&self) -> String {
        let mut reason = self.0.why.clone().unwrap_or_else(|| self.0.what.clone());
        self.write_fields(&mut reason);
        reason
    }

    /// Returns the names of the fields where decoding stopped, the outermost
    /// first.
    pub fn fields(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.fields.iter().rev().copied()
    }

    /// Adds the name of the field that failed.
    #[cold]
    #[must_use]
    #[doc(hidden)]
    pub fn in_field(mut self, name: &'static str) -> Self {
        self.0.fields.push(name);
        self
    }

    /// Says that a value of the ASN.1 type `name` does not decode.
    #[cold]
    #[must_use]
    #[doc(hidden)]
    pub fn decoding(mut self, name: &str) -> Self {
        let what = format!("these octets do not decode as {name}");
        let was = core::mem::replace(&mut self.0.what, what);
        if self.0.why.is_none() {
            self.0.why = Some(was);
        }
        self
    }

    /// Says that a value of the ASN.1 type `name` does not encode.
    #[cold]
    #[must_use]
    #[doc(hidden)]
    pub fn encoding(mut self, name: &str) -> Self {
        let what = format!("a value of {name} does not encode");
        let was = core::mem::replace(&mut self.0.what, what);
        if self.0.why.is_none() {
            self.0.why = Some(was);
        }
        self
    }

    #[cold]
    pub(crate) fn decode(why: impl Into<String>) -> Self {
        Self::new(ErrorKind::Decode, "the octets do not decode").because(why)
    }

    #[cold]
    pub(crate) fn encode(why: impl Into<String>) -> Self {
        Self::new(ErrorKind::Encode, "the value does not encode").because(why)
    }

    #[cold]
    pub(crate) fn ended() -> Self {
        Self::decode("the octets end before the value does")
    }

    #[cold]
    pub(crate) fn number_read_outside(value: i128, lower: i128, upper: i128) -> Self {
        Self::decode(outside(value, lower, Some(upper)))
    }

    #[cold]
    pub(crate) fn number_written_outside(value: i128, lower: i128, upper: Option<i128>) -> Self {
        Self::encode(outside(value, lower, upper))
    }

    #[cold]
    pub(crate) fn number_written_outside_root(
        value: i128,
        lower: i128,
        upper: Option<i128>,
    ) -> Self {
        let upper = highest(upper);
        Self::encode(format!(
            "{value} is outside the root of its constraint ({lower}..{upper}, ...)"
        ))
    }

    #[cold]
    pub(crate) fn size_written_outside_root(size: usize, lower: usize, upper: usize) -> Self {
        Self::encode(match lower == upper {
            true => {
                format!("a size of {size} is outside the root of its constraint ({lower}, ...)")
            }
            false => format!(
                "a size of {size} is outside the root of its constraint ({lower}..{upper}, ...)"
            ),
        })
    }

    #[cold]
    pub(crate) fn size_read_outside(size: usize, lower: usize, upper: Option<usize>) -> Self {
        Self::decode(size_outside(size, lower, upper))
    }

    #[cold]
    pub(crate) fn size_written_outside(size: usize, lower: usize, upper: Option<usize>) -> Self {
        Self::encode(size_outside(size, lower, upper))
    }

    #[cold]
    pub(crate) fn wrong_bounds(lower: impl fmt::Display, upper: impl fmt::Display) -> Self {
        let what = format!("the lower bound {lower} is above the upper bound {upper}");
        Self::new(ErrorKind::Argument, what)
    }

    #[cold]
    pub(crate) fn upper_of_size(upper: usize) -> Self {
        let what = format!("size() takes an upper bound below 65536, not {upper}: use length()");
        Self::new(ErrorKind::Argument, what)
    }

    #[cold]
    pub(crate) fn upper_of_bits(upper: usize) -> Self {
        let what = format!("Bits holds 64 bits at most, not {upper}: use bit_string()");
        Self::new(ErrorKind::Argument, what)
    }

    #[cold]
    pub(crate) fn count_of_bits(count: usize) -> Self {
        let what = format!("a u64 holds 64 bits, not {count}");
        Self::new(ErrorKind::Argument, what)
    }

    #[cold]
    pub(crate) fn empty_root() -> Self {
        Self::new(
            ErrorKind::Argument,
            "the root of a type has one value at least",
        )
    }

    #[cold]
    pub(crate) fn does_not_fit(bits: u32) -> Self {
        Self::decode(format!("the number does not fit in {bits} bits")).with_kind(ErrorKind::Limit)
    }

    fn write_fields(&self, text: &mut String) {
        if self.0.fields.is_empty() {
            return;
        }
        text.push_str(", in its field `");
        for (at, field) in self.fields().enumerate() {
            if at > 0 {
                text.push('.');
            }
            text.push_str(field);
        }
        text.push('`');
    }
}

/// Errors that protocol crates create.
impl Error {
    /// Creates the error for a PDU that holds another message than `expected`.
    ///
    /// `held` is the name of the actual message, if it is known.
    #[doc(hidden)]
    pub fn wrong_message(
        expected: &str,
        held: Option<&str>,
        direction: crate::Direction,
        code: u8,
    ) -> Self {
        let message = match held {
            Some(held) => format!(
                "the message of this PDU is {held}, not {expected}: kind() says which \
                 message a PDU holds"
            ),
            None => format!(
                "the message of this PDU is not {expected}: the specification has no \
                 {direction} of procedure {code}"
            ),
        };
        Self::new(ErrorKind::WrongMessage, message)
    }

    /// Creates the error for a message that has no IEs.
    #[doc(hidden)]
    pub fn no_protocol_ies(name: &str) -> Self {
        let what =
            format!("the message of this PDU is {name}, which has no container of protocol IEs");
        Self::new(ErrorKind::WrongMessage, what)
    }

    /// Creates the error for a direction and procedure code that the protocol
    /// lacks.
    #[doc(hidden)]
    pub fn no_message_of(direction: crate::Direction, code: u8) -> Self {
        let what = format!(
            "the specification has no {direction} of procedure {code}, and so no object set \
             for its IEs"
        );
        Self::new(ErrorKind::UnknownMessage, what)
    }

    /// Says that a message does not decode. `name` is `None` if it is unknown.
    #[must_use]
    #[doc(hidden)]
    pub fn of_message(self, name: Option<&str>) -> Self {
        const UNNAMED: &str =
            "the message of this PDU does not decode as a container of protocol IEs";
        self.of(match name {
            Some(name) => format!("the {name} of this PDU does not decode"),
            None => UNNAMED.to_string(),
        })
    }

    /// Says that `count` IEs do not encode.
    #[must_use]
    #[doc(hidden)]
    pub fn of_protocol_ies(self, count: usize) -> Self {
        self.of(format!(
            "these {count} protocol IEs do not encode as a message"
        ))
    }

    /// Creates the error for a message that lacks an IE.
    ///
    /// ```
    /// use oxirush_aper::{Error, ErrorKind};
    ///
    /// let error = Error::missing_ie("NGSetupRequest", "SupportedTAList", "areas");
    /// assert_eq!(error.kind(), ErrorKind::MissingIe);
    /// assert_eq!(
    ///     error.to_string(),
    ///     "this NGSetupRequest has no SupportedTAList, which the field `areas` requires"
    /// );
    /// ```
    #[doc(hidden)]
    pub fn missing_ie(message: &str, ie: &str, field: &str) -> Self {
        let what = format!("this {message} has no {ie}, which the field `{field}` requires");
        Self::new(ErrorKind::MissingIe, what)
    }

    /// Says that an IE does not decode.
    ///
    /// ```
    /// use oxirush_aper::{ErrorKind, Reader};
    ///
    /// // An ENUMERATED of four values and an extension marker, read from no octet
    /// let codec = Reader::new(&[]).index(4, 0, true).unwrap_err();
    /// let error = codec.undecodable_ie("NGSetupRequest", "DefaultPagingDRX");
    /// assert_eq!(error.kind(), ErrorKind::UndecodableIe);
    /// assert_eq!(
    ///     error.to_string(),
    ///     "the DefaultPagingDRX of this NGSetupRequest does not decode: the octets end before \
    ///      the value does"
    /// );
    /// ```
    #[must_use]
    #[doc(hidden)]
    pub fn undecodable_ie(self, message: &str, ie: &str) -> Self {
        let error = self.of(format!("the {ie} of this {message} does not decode"));
        match error.kind() {
            ErrorKind::Limit => error,
            _ => error.with_kind(ErrorKind::UndecodableIe),
        }
    }

    /// Creates the error for a list that has an IE which is not its item.
    pub(crate) fn unexpected_ie(list: &str, ie: &str) -> Self {
        let what = format!(
            "this {list} has the {ie}, which is not one of its items and has the criticality \
             reject"
        );
        Self::new(ErrorKind::UnexpectedIe, what)
    }

    /// Says that a JSON value is outside a constraint of the ASN.1 type `name`.
    #[must_use]
    #[doc(hidden)]
    pub fn outside_its_type(self, name: &str) -> Self {
        self.of(format!("expected a value of {name}"))
            .with_kind(ErrorKind::Value)
    }
}

// The bounds are constants nearly everywhere, and the check then costs nothing.
#[inline(always)]
pub(crate) fn check_bounds<T: PartialOrd + fmt::Display>(lower: T, upper: T) -> Result<(), Error> {
    if lower > upper {
        return Err(Error::wrong_bounds(lower, upper));
    }
    Ok(())
}

fn outside(value: i128, lower: i128, upper: Option<i128>) -> String {
    let upper = highest(upper);
    format!("{value} is outside its constraint ({lower}..{upper})")
}

fn highest(upper: Option<i128>) -> String {
    upper.map_or_else(|| "MAX".into(), |upper| format!("{upper}"))
}

fn size_outside(size: usize, lower: usize, upper: Option<usize>) -> String {
    match upper {
        Some(upper) if upper == lower => {
            format!("a size of {size} is outside its constraint ({lower})")
        }
        Some(upper) => format!("a size of {size} is outside its constraint ({lower}..{upper})"),
        None => format!("a size of {size} is outside its constraint ({lower}..MAX)"),
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = self.0.what.to_string();
        if let Some(why) = &self.0.why {
            text.push_str(": ");
            text.push_str(why);
        }
        self.write_fields(&mut text);
        formatter.write_str(&text)
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut error = formatter.debug_struct("Error");
        error.field("kind", &self.0.kind);
        error.field("message", &self.to_string());
        error.finish()
    }
}

impl core::error::Error for Error {}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        self.0.kind == other.0.kind && self.to_string() == other.to_string()
    }
}

impl Eq for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_is_cloned_sent_and_compared_by_its_kind_and_its_message() {
        fn sent<T: Clone + Send + Sync + core::error::Error + 'static>() {}
        sent::<Error>();
        let error = Error::new(ErrorKind::Argument, "an MCC has three digits");
        assert_eq!(error.kind(), ErrorKind::Argument);
        assert_eq!(error.to_string(), "an MCC has three digits");
        assert_eq!(error, error.clone());
        assert_ne!(
            error,
            Error::new(ErrorKind::Value, "an MCC has three digits")
        );
        assert_ne!(error, Error::new(ErrorKind::Argument, "an MNC has two"));
        let shown = format!("{error:?}");
        assert_eq!(
            shown,
            "Error { kind: Argument, message: \"an MCC has three digits\" }"
        );
        // One pointer. A `u64` is aligned on 4 octets on 32-bit x86.
        assert_eq!(size_of::<Error>(), size_of::<usize>());
        let beside = size_of::<u64>() + size_of::<usize>();
        assert_eq!(
            size_of::<Result<u64, Error>>(),
            beside.next_multiple_of(align_of::<u64>())
        );
    }

    #[test]
    fn a_decoding_error_names_its_type_and_the_field_where_it_stopped() {
        let error = Error::ended().in_field("id").in_field("protocol_ies");
        assert_eq!(error.kind(), ErrorKind::Decode);
        assert_eq!(
            error.to_string(),
            "the octets do not decode: the octets end before the value does, in its field \
             `protocol_ies.id`"
        );
        let named = error.clone().decoding("NGAP-PDU");
        assert_eq!(
            named.to_string(),
            "these octets do not decode as NGAP-PDU: the octets end before the value does, in \
             its field `protocol_ies.id`"
        );
        assert_eq!(named.fields().collect::<Vec<_>>(), ["protocol_ies", "id"]);
        let told = named.of("the Cause of this message does not decode");
        assert_eq!(
            told.to_string(),
            "the Cause of this message does not decode: the octets end before the value does, \
             in its field `protocol_ies.id`"
        );
        assert_eq!(
            told.reason(),
            "the octets end before the value does, in its field `protocol_ies.id`"
        );
        let of_a_kind = told.with_kind(ErrorKind::UndecodableIe);
        assert_eq!(of_a_kind.kind(), ErrorKind::UndecodableIe);
    }

    #[test]
    fn a_constraint_is_told_as_asn1_writes_it() {
        assert_eq!(
            Error::number_read_outside(4096, 0, 4095).reason(),
            "4096 is outside its constraint (0..4095)"
        );
        assert_eq!(
            Error::number_written_outside(-9, -8, Some(7)).to_string(),
            "the value does not encode: -9 is outside its constraint (-8..7)"
        );
        assert_eq!(
            Error::size_read_outside(4, 3, Some(3)).reason(),
            "a size of 4 is outside its constraint (3)"
        );
        assert_eq!(
            Error::size_written_outside(0, 1, Some(150)).reason(),
            "a size of 0 is outside its constraint (1..150)"
        );
        assert_eq!(
            Error::size_read_outside(0, 1, None).reason(),
            "a size of 0 is outside its constraint (1..MAX)"
        );
    }
}
