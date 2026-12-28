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

//! Checks protocol data units (PDUs) against their object sets.
//!
//! A PDU's `check()` method returns a list of deviations.
//! For example, `oxirush_ngap::Deviation` is `Deviation<oxirush_ngap::Ngap>`.
//!
//! [`answer`] selects a candidate protocol cause. The receiver decides whether
//! to reply. [`criticality_diagnostics`] builds the diagnostic information element (IE).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;

use crate::{Criticality, Direction, Error, ErrorKind, Fault, Presence};

/// Supplies the protocol's error and cause types, diagnostic items and IE names.
///
/// Each generated protocol crate implements this trait.
pub trait Diagnostics {
    /// The `TypeOfError` of the protocol.
    type TypeOfError;
    /// The `CauseProtocol` of the protocol.
    type Cause;
    /// The item of the Criticality Diagnostics for one IE.
    type Item;
    /// The Criticality Diagnostics IE.
    type CriticalityDiagnostics;

    /// Returns the name of an IE in ASN.1, without `id-`.
    fn name(id: u16) -> Option<&'static str>;

    /// Returns `missing` or `not-understood`.
    fn type_of_error(missing: bool) -> Self::TypeOfError;

    /// Converts a cause to the type of the protocol.
    fn cause(cause: ProtocolCause) -> Self::Cause;

    /// Creates the item for the IE `id`.
    fn item(criticality: Criticality, id: u16, type_of_error: Self::TypeOfError) -> Self::Item;

    /// Creates the Criticality Diagnostics.
    ///
    /// `triggering` has the procedure code and the direction of the received message. It
    /// is `None` in a response of the same procedure.
    fn criticality_diagnostics(
        triggering: Option<(u8, Direction)>,
        criticality: Criticality,
        items: Option<Vec<Self::Item>>,
    ) -> Self::CriticalityDiagnostics;
}

/// A protocol cause for the deviations of a message (clause 10 of TS 38.413 and of
/// TS 36.413).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProtocolCause {
    /// The value of an IE does not decode.
    TransferSyntaxError,
    /// A mandatory IE is missing, or the receiver does not know an IE, a value or the
    /// procedure. Its criticality is `reject`.
    AbstractSyntaxErrorReject,
    /// The same for the criticality `notify`.
    AbstractSyntaxErrorIgnoreAndNotify,
    /// An IE is repeated or out of order.
    AbstractSyntaxErrorFalselyConstructedMessage,
}

/// A difference between a PDU and its specification.
///
/// Positions start at zero. IE names omit the ASN.1 `id-` prefix.
/// To classify a nested problem, use [`inner`](Self::inner).
/// Format the original deviation to include the path.
///
/// Pass all deviations to [`answer`] to select a cause for the message.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Deviation<P: Diagnostics> {
    /// The PDU has another criticality than its procedure.
    PduCriticality {
        /// The criticality of the PDU.
        criticality: Criticality,
        /// The criticality of the procedure in the specification.
        assigned: Criticality,
    },
    /// The message has an IE that its type does not have.
    UnexpectedIe {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE, or `None` if the protocol has no such IE.
        name: Option<&'static str>,
        /// The position of the IE.
        position: usize,
        /// The criticality of the IE in the message.
        criticality: Criticality,
    },
    /// The IE is a CHOICE. Its only selected alternative is a single
    /// container whose identifier is not in this version of the object set.
    ///
    /// The receiver cannot interpret the enclosing IE even if it may
    /// ignore the child. `check()` reports the child too, as `InExtensions`:
    /// apply the received criticality of each separately
    /// (TS 38.413 §10.3.2 and §10.3.4.2).
    UnknownChoice {
        /// The identifier of the enclosing IE.
        id: u16,
        /// The name of the enclosing IE.
        name: &'static str,
        /// The position of the enclosing IE.
        position: usize,
        /// The received criticality of the enclosing IE.
        criticality: Criticality,
        /// The identifier of the unknown single-container IE.
        extension: u16,
    },
    /// An IE is there more than once.
    RepeatedIe {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The position of the repeated IE.
        position: usize,
        /// The position of the first one.
        first: usize,
    },
    /// An IE comes after one that it must precede.
    ///
    /// IEs that the type does not have, and repeated IEs, do not count for the order.
    OutOfOrder {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The position of the IE.
        position: usize,
        /// The identifier of the IE that must come later. If there are several, it is
        /// the last one in the order of the specification.
        after: u16,
        /// The name of that IE.
        after_name: &'static str,
    },
    /// An IE has another criticality than in the specification.
    IeCriticality {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The position of the IE.
        position: usize,
        /// The criticality of the IE in the message.
        criticality: Criticality,
        /// The criticality of the IE in the specification.
        assigned: Criticality,
    },
    /// The message does not have a mandatory IE.
    MissingIe {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The criticality of the IE in the specification.
        criticality: Criticality,
    },
    /// An IE has a value that a later version of its type defines. It is one of these:
    ///
    /// - A number or a size outside a constraint with an extension marker, such as an
    ///   empty name of the type `SIZE (1..150, ...)`. The value decodes.
    /// - An ENUMERATED or a CHOICE with an index that this version does not have. The
    ///   value does not decode: `is_of_later_version()` of the error is `true`.
    OutsideRoot {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The position of the IE.
        position: usize,
        /// The criticality of the IE in the message.
        criticality: Criticality,
        /// What is outside the root of the type.
        error: Error,
    },
    /// The value of an IE does not decode: its octets end too early, or it is outside a
    /// constraint.
    UndecodableIe {
        /// The identifier of the IE.
        id: u16,
        /// The name of the IE.
        name: &'static str,
        /// The position of the IE.
        position: usize,
        /// The criticality of the IE in the message.
        criticality: Criticality,
        /// Why the value does not decode.
        error: Error,
    },
    /// A value has another encoding than the one that ITU-T X.691 requires, such as
    /// padding bits that are not zero. The value decodes, and a receiver does not answer
    /// it.
    NotCanonical {
        /// The identifier, the name and the position of the IE that has the value.
        /// `None` if the fault is in the container around the values.
        ie: Option<(u16, &'static str, usize)>,
        /// The fault. It names the clause that it breaks.
        fault: Fault,
        /// The bit at which the fault is, in the value of the IE or in the octets of the
        /// message.
        bit: usize,
    },
    /// An item of a list deviates. Each item of such a list is an IE in a container of
    /// its own, such as an E-RAB of S1AP.
    InList {
        /// The name of the type of the list in ASN.1.
        list: &'static str,
        /// The identifier, the name and the position of the IE that contains the list.
        /// `None` if the list was read without its message.
        ie: Option<(u16, &'static str, usize)>,
        /// The deviation of the item. Its position is the index in the list.
        item: Box<Self>,
    },
    /// An extension of a value deviates. An extension is an IE in the `iE-Extensions` of
    /// a SEQUENCE or in the `choice-Extensions` of a CHOICE. Known extensions are decoded.
    InExtensions {
        /// The name of the extended type in ASN.1.
        extended: &'static str,
        /// The identifier, the name and the position of the IE that contains the
        /// extension.
        ie: (u16, &'static str, usize),
        /// The deviation of the extension. Its position is the index in the container of
        /// the extensions.
        extension: Box<Self>,
    },
    /// The message has extension additions after its IEs (X.691 §19.7 to §19.9).
    ///
    /// A later version of the message type can define them. A receiver skips them.
    /// Decoding the message and encoding it again loses them, but `set_protocol_ies` of
    /// a PDU keeps them.
    ExtensionAdditions {
        /// The bit of the message at which they start.
        bit: usize,
    },
    /// The specification has no message with this procedure code in this direction. The
    /// IEs of the message are not checked.
    UnknownProcedure {
        /// The procedure code.
        procedure_code: u8,
        /// The direction of the PDU.
        direction: Direction,
        /// The criticality of the PDU. The receiver acts on it (clause 10.3.4.1).
        criticality: Criticality,
    },
    // Never created: it holds the type parameter.
    #[doc(hidden)]
    __Protocol(core::convert::Infallible, core::marker::PhantomData<P>),
}

impl<P: Diagnostics> Deviation<P> {
    /// Returns the innermost deviation, unwrapping list and extension containers.
    ///
    /// Match this value to classify the error. Format the original deviation
    /// to include the path to the item.
    pub fn inner(&self) -> &Self {
        let mut current = self;
        loop {
            current = match current {
                Self::InList { item, .. } => item,
                Self::InExtensions { extension, .. } => extension,
                _ => return current,
            };
        }
    }

    /// Returns the IE identifier and criticality, if applicable.
    ///
    /// For a missing IE, this is the criticality of the specification. Otherwise, it is
    /// the one in the message.
    ///
    /// Returns `None` for repeated or misplaced IEs, encoding faults and
    /// deviations without an IE. The criticality cannot change how the
    /// receiver handles repeated or misplaced IEs.
    pub fn ie(&self) -> Option<(u16, Criticality)> {
        match self.inner() {
            Self::PduCriticality { .. } => None,
            Self::UnexpectedIe {
                id, criticality, ..
            }
            | Self::UnknownChoice {
                id, criticality, ..
            }
            | Self::IeCriticality {
                id, criticality, ..
            }
            | Self::MissingIe {
                id, criticality, ..
            }
            | Self::OutsideRoot {
                id, criticality, ..
            }
            | Self::UndecodableIe {
                id, criticality, ..
            } => Some((*id, *criticality)),
            Self::RepeatedIe { .. }
            | Self::OutOfOrder { .. }
            | Self::NotCanonical { .. }
            | Self::ExtensionAdditions { .. }
            | Self::UnknownProcedure { .. } => None,
            Self::InList { .. } | Self::InExtensions { .. } => unreachable!(),
            Self::__Protocol(never, _) => match *never {},
        }
    }

    /// Returns the type of error for the Criticality Diagnostics.
    ///
    /// - `missing` for a missing IE.
    /// - `not-understood` for an IE that is unknown, does not decode, or has a value of
    ///   a later version.
    /// - `None` for all other deviations.
    pub fn type_of_error(&self) -> Option<P::TypeOfError> {
        match self.inner() {
            Self::UnexpectedIe { .. }
            | Self::UnknownChoice { .. }
            | Self::UndecodableIe { .. }
            | Self::OutsideRoot { .. } => Some(P::type_of_error(false)),
            Self::MissingIe { .. } => Some(P::type_of_error(true)),
            _ => None,
        }
    }

    /// Returns the item of the Criticality Diagnostics for this deviation.
    ///
    /// Returns `None` if [`type_of_error`](Self::type_of_error) does, or if the
    /// criticality of the IE is `ignore`: a receiver does not report such an IE (clauses
    /// 10.3.4.2 and 10.3.5 of TS 38.413 and of TS 36.413).
    pub fn diagnostics_item(&self) -> Option<P::Item> {
        let (id, criticality) = self.ie()?;
        if criticality == Criticality::Ignore {
            return None;
        }
        let type_of_error = self.type_of_error()?;
        Some(P::item(criticality, id, type_of_error))
    }

    /// Returns the protocol cause for this deviation alone.
    ///
    /// | Deviation | Cause |
    /// |---|---|
    /// | The value does not decode | `transfer-syntax-error` |
    /// | Unknown or missing IE, value of a later version, unknown procedure | `abstract-syntax-error-reject` or `abstract-syntax-error-ignore-and-notify`, by the criticality |
    /// | Repeated or out of order | `abstract-syntax-error-falsely-constructed-message` |
    ///
    /// Returns `None` for the other deviations, and in the second row for the
    /// criticality `ignore`.
    ///
    /// [`rejects`](Self::rejects) tells you whether to stop processing.
    /// Use [`answer`] to select the cause for the whole message.
    pub fn cause(&self) -> Option<P::Cause> {
        self.protocol_cause().map(P::cause)
    }

    /// Returns whether this deviation prevents processing the message.
    ///
    /// This includes transfer syntax errors, repeated or out-of-order IEs,
    /// and abstract syntax errors with criticality `reject`.
    pub fn rejects(&self) -> bool {
        self.protocol_cause().is_some_and(ProtocolCause::rejects)
    }

    fn protocol_cause(&self) -> Option<ProtocolCause> {
        let by_criticality = |criticality: &Criticality| match criticality {
            Criticality::Reject => Some(ProtocolCause::AbstractSyntaxErrorReject),
            Criticality::Notify => Some(ProtocolCause::AbstractSyntaxErrorIgnoreAndNotify),
            Criticality::Ignore => None,
        };
        match self.inner() {
            Self::UndecodableIe { .. } => Some(ProtocolCause::TransferSyntaxError),
            Self::UnexpectedIe { criticality, .. }
            | Self::UnknownChoice { criticality, .. }
            | Self::MissingIe { criticality, .. }
            | Self::OutsideRoot { criticality, .. }
            | Self::UnknownProcedure { criticality, .. } => by_criticality(criticality),
            Self::RepeatedIe { .. } | Self::OutOfOrder { .. } => {
                Some(ProtocolCause::AbstractSyntaxErrorFalselyConstructedMessage)
            }
            Self::PduCriticality { .. }
            | Self::IeCriticality { .. }
            | Self::NotCanonical { .. }
            | Self::ExtensionAdditions { .. } => None,
            Self::InList { .. } | Self::InExtensions { .. } => unreachable!(),
            Self::__Protocol(never, _) => match *never {},
        }
    }

    // The deviation of an IE whose value does not decode.
    pub(crate) fn of_undecodable(
        (id, criticality, position): (u16, Criticality, usize),
        name: &'static str,
        error: Error,
    ) -> Self {
        match error.is_of_later_version() {
            true => Self::OutsideRoot {
                id,
                name,
                position,
                criticality,
                error,
            },
            false => Self::UndecodableIe {
                id,
                name,
                position,
                criticality,
                error,
            },
        }
    }

    /// Converts an IE error from a macro or a reader into a deviation.
    ///
    /// Handles missing, undecodable and unexpected IEs. Returns `None` for
    /// other errors, including local decoder limits.
    pub fn of(error: &Error) -> Option<Self> {
        let ie = error.ie()?;
        let (id, criticality) = (ie.id, ie.criticality);
        let named = |id| P::name(id).unwrap_or_default();
        let name = named(id);
        let deviation = match (error.kind(), ie.position) {
            (ErrorKind::MissingIe, None) => Self::MissingIe {
                id,
                name,
                criticality,
            },
            (ErrorKind::UndecodableIe, Some(position)) => {
                Self::of_undecodable((id, criticality, position), name, error.clone())
            }
            (ErrorKind::UnexpectedIe, Some(position)) => Self::UnexpectedIe {
                id,
                name: P::name(id),
                position,
                criticality,
            },
            _ => return None,
        };
        Some(match ie.list {
            Some(list) => Self::InList {
                list: list.name,
                ie: list.ie.map(|(id, position)| (id, named(id), position)),
                item: Box::new(deviation),
            },
            None => deviation,
        })
    }
}

impl<P: Diagnostics> fmt::Display for Deviation<P> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.told("message", formatter)
    }
}

impl<P: Diagnostics> Deviation<P> {
    // `holder` is what has the IE: "message", "list" or "extension set".
    fn told(&self, holder: &str, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PduCriticality {
                criticality,
                assigned,
            } => write!(
                formatter,
                "the criticality of the PDU is {criticality}, and that of its procedure \
                 is {assigned}"
            ),
            Self::UnknownChoice {
                id,
                name,
                position,
                ..
            } => write!(
                formatter,
                "{name} (IE {id}), at position {position}, selects an unknown alternative"
            ),
            Self::UnexpectedIe {
                id, name, position, ..
            } => match name {
                Some(name) => write!(
                    formatter,
                    "{name} (IE {id}), at position {position}, is not an IE of the {holder}"
                ),
                None => write!(
                    formatter,
                    "IE {id}, at position {position}, is not an IE of the {holder}, nor of \
                     the protocol"
                ),
            },
            Self::RepeatedIe {
                id,
                name,
                position,
                first,
            } => write!(
                formatter,
                "{name} (IE {id}), at position {position}, is also at position {first}"
            ),
            Self::OutOfOrder {
                id,
                name,
                position,
                after,
                after_name,
            } => write!(
                formatter,
                "{name} (IE {id}), at position {position}, must come before {after_name} (IE \
                 {after})"
            ),
            Self::IeCriticality {
                id,
                name,
                position,
                criticality,
                assigned,
            } => write!(
                formatter,
                "the criticality of {name} (IE {id}), at position {position}, is \
                 {criticality}, and the {holder} assigns it {assigned}"
            ),
            Self::MissingIe { id, name, .. } => write!(
                formatter,
                "{name} (IE {id}) is mandatory, and the message does not have it"
            ),
            Self::UndecodableIe {
                id,
                name,
                position,
                error,
                ..
            } => write!(
                formatter,
                "{name} (IE {id}), at position {position}, does not decode: {}",
                error.reason()
            ),
            Self::OutsideRoot {
                id,
                name,
                position,
                error,
                ..
            } => write!(
                formatter,
                "{name} (IE {id}), at position {position}, has a value of a later version \
                 of its type: {}",
                error.reason()
            ),
            Self::NotCanonical {
                ie: Some((id, name, position)),
                fault,
                bit,
            } => write!(
                formatter,
                "the value of {name} (IE {id}), at position {position}, is not in the \
                 canonical form: at bit {bit}, {fault}"
            ),
            Self::NotCanonical {
                ie: None,
                fault,
                bit,
            } => write!(
                formatter,
                "the message is not in the canonical form: at bit {bit}, {fault}"
            ),
            Self::InList { list, ie, item } => {
                write!(formatter, "in the {list}")?;
                if let Some((id, name, position)) = ie {
                    if name != list {
                        write!(formatter, " of {name}")?;
                    }
                    write!(formatter, " (IE {id}), at position {position}")?;
                }
                formatter.write_str(": ")?;
                item.told("list", formatter)
            }
            Self::InExtensions {
                extended,
                ie: (id, name, position),
                extension,
            } => {
                write!(formatter, "in the extensions of {extended}")?;
                if name != extended {
                    write!(formatter, " of {name}")?;
                }
                write!(formatter, " (IE {id}), at position {position}: ")?;
                extension.told("extension set", formatter)
            }
            Self::ExtensionAdditions { bit } => write!(
                formatter,
                "extension additions of a later version of the type of the message follow \
                 its IEs, from bit {bit}: a receiver of this version skips them"
            ),
            Self::UnknownProcedure {
                procedure_code,
                direction,
                criticality,
            } => write!(
                formatter,
                "the {direction} of procedure {procedure_code} is no message of the \
                 specification, and the criticality of the PDU is {criticality}"
            ),
            Self::__Protocol(never, _) => match *never {},
        }
    }
}

/// Creates the Criticality Diagnostics of an ERROR INDICATION.
///
/// The first three arguments are those of the received message. The IE has the
/// [item](Deviation::diagnostics_item) of each deviation, up to 256.
/// A reportable terminating IE keeps a slot even if it comes later.
/// See [`omitted_diagnostics_items`].
///
/// In a response of the same procedure, use [`criticality_diagnostics_for_response`].
pub fn criticality_diagnostics<P: Diagnostics>(
    procedure_code: u8,
    direction: Direction,
    criticality: Criticality,
    deviations: &[Deviation<P>],
) -> P::CriticalityDiagnostics {
    let items = items(deviations);
    P::criticality_diagnostics(Some((procedure_code, direction)), criticality, items)
}

/// Creates the Criticality Diagnostics of a response or a failure message.
///
/// It has no procedure code and no triggering message: only an ERROR INDICATION has them
/// (TS 38.413 §9.3.1.3, TS 36.413 §9.2.1.21).
///
/// `criticality` is that of the received message.
pub fn criticality_diagnostics_for_response<P: Diagnostics>(
    criticality: Criticality,
    deviations: &[Deviation<P>],
) -> P::CriticalityDiagnostics {
    P::criticality_diagnostics(None, criticality, items(deviations))
}

/// Selects a protocol cause and whether to stop processing the message.
///
/// Pass all deviations from `check()`. A transfer syntax error takes
/// precedence, followed by the first rejecting error, then the first
/// notification (TS 38.413 and TS 36.413 §10).
///
/// - An unknown IE with `ignore` has no cause. Process the other IEs.
/// - An unknown procedure with `ignore` also has no cause. Ignore the procedure.
/// - With `notify`, report the unknown IE or procedure. Ignore that IE or procedure.
/// - A transfer syntax error stops processing, regardless of the IE criticality.
///
/// The caller decides whether to reply. For example, a response with IEs
/// out of order requires local error handling. Never answer ERROR INDICATION
/// with another ERROR INDICATION (§10.5).
pub fn answer<P: Diagnostics>(deviations: &[Deviation<P>]) -> Option<(P::Cause, bool)> {
    let (_, cause) = selected(deviations)?;
    Some((P::cause(cause), cause.rejects()))
}

impl ProtocolCause {
    fn rejects(self) -> bool {
        self != Self::AbstractSyntaxErrorIgnoreAndNotify
    }
}

fn selected<P: Diagnostics>(deviations: &[Deviation<P>]) -> Option<(usize, ProtocolCause)> {
    deviations
        .iter()
        .enumerate()
        .filter_map(|(index, deviation)| Some((index, deviation.protocol_cause()?)))
        .min_by_key(|(_, cause)| match cause {
            ProtocolCause::TransferSyntaxError => 0,
            ProtocolCause::AbstractSyntaxErrorReject
            | ProtocolCause::AbstractSyntaxErrorFalselyConstructedMessage => 1,
            ProtocolCause::AbstractSyntaxErrorIgnoreAndNotify => 2,
        })
}

// maxnoofErrors in both protocols.
const MAX_ERRORS: usize = 256;

/// Returns how many reportable items exceed the limit of [`criticality_diagnostics`].
///
/// IEs with criticality `ignore` and deviations without an item do not count.
pub fn omitted_diagnostics_items<P: Diagnostics>(deviations: &[Deviation<P>]) -> usize {
    deviations
        .iter()
        .filter_map(Deviation::diagnostics_item)
        .count()
        .saturating_sub(MAX_ERRORS)
}

fn items<P: Diagnostics>(deviations: &[Deviation<P>]) -> Option<Vec<P::Item>> {
    let mut items = Vec::new();
    for (index, deviation) in deviations.iter().enumerate() {
        let Some(item) = deviation.diagnostics_item() else {
            continue;
        };
        items.push(item);
        if items.len() == MAX_ERRORS {
            // Reserve the last slot for the terminating IE if it would be lost.
            if let Some((at, cause)) = selected(deviations)
                && at > index
                && cause.rejects()
                && let Some(item) = deviations[at].diagnostics_item()
            {
                items[MAX_ERRORS - 1] = item;
            }
            break;
        }
    }
    (!items.is_empty()).then_some(items)
}

// Compares the IEs of a message, as they are read, with the object set of the message.
// Adds the deviations to `found` in the order of the message, then the missing IEs in
// the order of the set.
pub(crate) struct Compared<'c, P: Diagnostics> {
    set: &'c [(u16, Criticality, Presence)],
    pub(crate) found: &'c mut Vec<Deviation<P>>,
    // The first position of each IE of the set, or `NONE`.
    first: [u16; LARGEST_SET],
    // The index in the set after the last IE that was found.
    after: usize,
    // The number of IEs so far.
    count: usize,
    // The last IE.
    id: u16,
    criticality: Criticality,
}

// The largest object set of NGAP and S1AP has 66 IEs. A protocol with a set of more than
// 128 does not compile.
pub(crate) const LARGEST_SET: usize = 128;

const NONE: u16 = u16::MAX;

impl<'c, P: Diagnostics> Compared<'c, P> {
    pub(crate) fn new(
        set: &'c [(u16, Criticality, Presence)],
        found: &'c mut Vec<Deviation<P>>,
    ) -> Self {
        Self {
            set,
            found,
            first: [NONE; LARGEST_SET],
            after: 0,
            count: 0,
            id: 0,
            criticality: Criticality::Reject,
        }
    }

    // Takes the next IE. Returns `false` if the set does not have it.
    #[inline(always)]
    pub(crate) fn ie(&mut self, id: u16, criticality: Criticality) -> bool {
        let position = self.count;
        (self.count, self.id, self.criticality) = (position + 1, id, criticality);
        // A message mostly has its IEs in the order of the set.
        let mut after = self.set[self.after..].iter();
        let Some(ahead) = after.position(|(known, ..)| *known == id) else {
            return self.not_ahead(position);
        };
        let index = self.after + ahead;
        self.first[index] = position as u16;
        self.after = index + 1;
        self.assigned(position, index);
        true
    }

    #[cold]
    #[inline(never)]
    fn not_ahead(&mut self, position: usize) -> bool {
        let (id, criticality) = (self.id, self.criticality);
        let before = &self.set[..self.after];
        let Some(index) = before.iter().position(|(known, ..)| *known == id) else {
            self.found.push(Deviation::UnexpectedIe {
                id,
                name: P::name(id),
                position,
                criticality,
            });
            return false;
        };
        let name = P::name(id).unwrap_or_default();
        match self.first[index] {
            NONE => {
                self.first[index] = position as u16;
                let (after, ..) = self.set[self.after - 1];
                self.found.push(Deviation::OutOfOrder {
                    id,
                    name,
                    position,
                    after,
                    after_name: P::name(after).unwrap_or_default(),
                });
            }
            first => self.found.push(Deviation::RepeatedIe {
                id,
                name,
                position,
                first: first.into(),
            }),
        }
        self.assigned(position, index);
        true
    }

    // Compares the criticality of the last IE with that of the set.
    #[inline(always)]
    fn assigned(&mut self, position: usize, index: usize) {
        let (_, assigned, _) = self.set[index];
        if self.criticality != assigned {
            self.found.push(Deviation::IeCriticality {
                id: self.id,
                name: P::name(self.id).unwrap_or_default(),
                position,
                criticality: self.criticality,
                assigned,
            });
        }
    }

    // Adds the missing mandatory IEs.
    #[inline(always)]
    pub(crate) fn end(self) {
        for ((id, criticality, presence), first) in self.set.iter().zip(&self.first) {
            if *presence == Presence::Mandatory && *first == NONE {
                self.found.push(Deviation::MissingIe {
                    id: *id,
                    name: P::name(*id).unwrap_or_default(),
                    criticality: *criticality,
                });
            }
        }
    }
}
