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

//! How a PDU of an application protocol of 3GPP compares with what its ASN.1 assigns its
//! message: the criticality of its procedure, and the object set of the IEs of the
//! message. The bindings of each protocol tell their deviations with their own types,
//! which they give through [`Diagnostics`]: `oxirush_ngap::Deviation` is
//! `Deviation<oxirush_ngap::Ngap>`.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;

use crate::{Criticality, Direction, Error, ErrorKind, Fault, Presence};

/// What the bindings of a protocol give the deviations of their PDUs: their own types for
/// the type of an error and the protocol cause of an answer and the item of its
/// Criticality Diagnostics, and the names of their IEs.
pub trait Diagnostics {
    /// The `TypeOfError` of the Criticality Diagnostics of the protocol.
    type TypeOfError;
    /// The `CauseProtocol` of the protocol.
    type Cause;
    /// The item of the Criticality Diagnostics that tells of an IE.
    type Item;
    /// The Criticality Diagnostics IE of the protocol.
    type CriticalityDiagnostics;

    /// The name that ASN.1 gives the IE of an identifier, after `id-`.
    fn name(id: u16) -> Option<&'static str>;

    /// The type of error of an IE that the receiver does not comprehend, or of one that
    /// is missing.
    fn type_of_error(missing: bool) -> Self::TypeOfError;

    /// The protocol cause that is this one.
    fn cause(cause: ProtocolCause) -> Self::Cause;

    /// The item of the Criticality Diagnostics of the IE `id`, of a criticality and a
    /// type of error.
    fn item(criticality: Criticality, id: u16, type_of_error: Self::TypeOfError) -> Self::Item;

    /// The Criticality Diagnostics of a message of a criticality, with `items` for its
    /// IEs, or none, and with the procedure code and the direction of the message that
    /// `triggering` gives: an ERROR INDICATION has them, and a response of the procedure
    /// of the message has not.
    fn criticality_diagnostics(
        triggering: Option<(u8, Direction)>,
        criticality: Criticality,
        items: Option<Vec<Self::Item>>,
    ) -> Self::CriticalityDiagnostics;
}

/// The protocol causes that a receiver answers a message with for its deviations: those
/// that the clauses of the criticality of TS 38.413 and TS 36.413 give.
///
/// More causes may come with a later version: a `match` leaves the others to `_`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProtocolCause {
    /// An IE whose value does not decode.
    TransferSyntaxError,
    /// An IE of the criticality `reject` that the receiver does not comprehend or that
    /// is missing.
    AbstractSyntaxErrorReject,
    /// An IE of the criticality `notify` that the receiver does not comprehend or that
    /// is missing.
    AbstractSyntaxErrorIgnoreAndNotify,
    /// An IE that is there twice or in a wrong order.
    AbstractSyntaxErrorFalselyConstructedMessage,
}

/// One way in which a PDU is not as the specification has a sender construct it: what
/// `check()` of a PDU reports.
///
/// The check compares the criticality of the PDU with the one that the specification
/// assigns to its procedure, and the IEs of its message with the object set that the
/// ASN.1 gives the message: which IEs the message has, in which order, with which
/// criticality, and whether the value of each decodes as its type. It also says what
/// of the message and of these values is written in another form than the one that
/// ITU-T X.691 gives it. An IE is told by its identifier, by the name that ASN.1 gives
/// it after `id-` and by its position in the message, which starts at 0, and `Display`
/// says each deviation in a sentence.
///
/// [`ie`](Self::ie), [`type_of_error`](Self::type_of_error),
/// [`diagnostics_item`](Self::diagnostics_item), [`cause`](Self::cause) and
/// [`rejects`](Self::rejects) say what the receiver of the message answers, as clause 10
/// of the specification has it, and [`answer`] what it answers for all of them.
///
/// More variants may come with a later version: leave the others to `_`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Deviation<P: Diagnostics> {
    /// The criticality of the PDU is not the one that the specification assigns to its
    /// procedure.
    PduCriticality {
        /// The criticality that the PDU has.
        criticality: Criticality,
        /// The criticality of the procedure.
        assigned: Criticality,
    },
    /// An IE that the message cannot have: the object set of the message does not have
    /// its identifier.
    UnexpectedIe {
        /// The identifier of the IE.
        id: u16,
        /// Its name; `None` for an identifier that no object set of the protocol has.
        name: Option<&'static str>,
        /// Its position in the message.
        position: usize,
        /// The criticality that the IE has.
        criticality: Criticality,
    },
    /// An IE that the message has already: an IE is in a message once.
    RepeatedIe {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// The position of this one.
        position: usize,
        /// The position of the first one.
        first: usize,
    },
    /// An IE that comes after one that the object set has after it. The IEs that the
    /// object set does not have are left out of the order, and so is an IE that is
    /// repeated, after its first.
    OutOfOrder {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// Its position in the message.
        position: usize,
        /// The identifier of an IE before it in the message that the object set has
        /// after it: the one that the object set has last.
        after: u16,
        /// The name of that IE.
        after_name: &'static str,
    },
    /// An IE whose criticality is not the one that the object set assigns it.
    IeCriticality {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// Its position in the message.
        position: usize,
        /// The criticality that the IE has.
        criticality: Criticality,
        /// The criticality that the object set assigns it.
        assigned: Criticality,
    },
    /// An IE whose presence is mandatory, and that the message does not have.
    MissingIe {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// The criticality that the object set assigns it.
        criticality: Criticality,
    },
    /// An IE whose value is one of a later version of its type. A sender of this version of
    /// the specification does not send it, and a receiver of this version does not
    /// comprehend it. It is one of these:
    ///
    /// - a number or a size outside the root of a constraint that has an extension marker, as
    ///   a name of no character where the type has `SIZE (1..150, ...)`. This value decodes.
    /// - an ENUMERATED or a CHOICE with an index after the extension marker that this version
    ///   does not have. This value does not decode ([`Error::is_of_later_version`]).
    OutsideRoot {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// Its position in the message.
        position: usize,
        /// The criticality that the IE has.
        criticality: Criticality,
        /// What is outside its root: the error of an encoding that refuses the value, or of
        /// the decoding that stops at it.
        error: Error,
    },
    /// An IE of the message whose value does not decode as its type: its octets end
    /// before the value does, go on after it, or hold a value outside a constraint.
    UndecodableIe {
        /// The identifier of the IE.
        id: u16,
        /// Its name.
        name: &'static str,
        /// Its position in the message.
        position: usize,
        /// The criticality that the IE has.
        criticality: Criticality,
        /// Why its value does not decode: the error that the macro which extracts
        /// the IE returns.
        error: Error,
    },
    /// An encoding that ITU-T X.691 gives one form for, in another: a value that is
    /// whole, which a sender by the clause writes otherwise, as a length of 127 or less
    /// in two octets or padding bits that are not zero. It is read, and a receiver
    /// answers nothing for it: a tool that tests a peer says that the encoder of the
    /// peer is not canonical.
    NotCanonical {
        /// The IE in whose value it is, as its identifier, its name and its position
        /// in the message. `None` for what is around the values: the container of the
        /// message, and the identifier, the criticality and the length of each IE.
        ie: Option<(u16, &'static str, usize)>,
        /// What is in another form, which has the clause that gives its form.
        fault: Fault,
        /// The bit at which it is: of the value of the IE, or of the octets of the
        /// message.
        bit: usize,
    },
    /// What an item of a list of single containers deviates in: an IE that is not in the
    /// container of the message, but in the value of one of its IEs, as an E-RAB of S1AP.
    /// The receiver acts on the criticality that the item has.
    InList {
        /// The name that ASN.1 gives the type of the list.
        list: &'static str,
        /// The IE whose value is the list, or has it in it, as its identifier, its name and
        /// its position. `None` for a list that was read alone, by its `items`.
        ie: Option<(u16, &'static str, usize)>,
        /// What the item deviates in. Its position is the one in the list, which starts at
        /// 0.
        item: Box<Self>,
    },
    /// What an extension of a value deviates in. The extension is an IE in the `iE-Extensions`
    /// of a SEQUENCE, or the `choice-Extensions` of a CHOICE. The receiver acts on the
    /// criticality that the extension has.
    InExtensions {
        /// The name that ASN.1 gives the type that is extended.
        extended: &'static str,
        /// The IE whose value has the extension in it, as its identifier, its name and its
        /// position.
        ie: (u16, &'static str, usize),
        /// What the extension deviates in. Its position is the one among the extensions of
        /// the type, which starts at 0.
        extension: Box<Self>,
    },
    /// Extension additions after the IEs of the message, which its extension bit says
    /// follow its container (X.691 §19.7 to §19.9): what a later version of the type of
    /// the message adds to it, where a release of the specification adds IEs to the
    /// container instead. A receiver of this version skips them and answers nothing for
    /// them. The codec of the type, which has no place for them, writes the message
    /// without them; `set_protocol_ies` of a PDU keeps them after the IEs that it writes.
    ExtensionAdditions {
        /// The bit of the octets of the message at which they start, after its container.
        bit: usize,
    },
    /// A procedure that this version of the specification does not have in the
    /// direction of the PDU, as one that a later version adds: the receiver does not
    /// comprehend its procedure code, and acts on the criticality of the PDU (clause
    /// 10.3.4.1 of TS 38.413 and of TS 36.413). Its message is not compared with any
    /// object set.
    UnknownProcedure {
        /// The procedure code.
        procedure_code: u8,
        /// The direction of the PDU.
        direction: Direction,
        /// The criticality of the PDU.
        criticality: Criticality,
    },
    /// Never made: the protocol whose types the answers to a deviation are, as
    /// [`diagnostics_item`](Self::diagnostics_item) gives them.
    #[doc(hidden)]
    __Protocol(core::convert::Infallible, core::marker::PhantomData<P>),
}

impl<P: Diagnostics> Deviation<P> {
    /// The IE that the deviation is about, as its identifier and the criticality that
    /// the receiver acts on: the one that the IE has, when it is in the message, and
    /// the one that the object set assigns it, when it is missing. `None` for the
    /// criticality of the PDU, and for an IE that is there twice or in a wrong order:
    /// the receiver rejects the procedure for it, whatever its criticality.
    pub fn ie(&self) -> Option<(u16, Criticality)> {
        match self {
            Self::PduCriticality { .. } => None,
            Self::UnexpectedIe {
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
            Self::InList { item, .. } => item.ie(),
            Self::InExtensions { extension, .. } => extension.ie(),
            Self::__Protocol(never, _) => match *never {},
        }
    }

    /// How the Criticality Diagnostics of an answer say what is wrong with the IE:
    /// `not_understood` for an IE that the message cannot have, for one whose value
    /// does not decode and for one whose value is of a later version of its type, and
    /// `missing` for one that is. `None` for a deviation that is no fault of one IE
    /// which a receiver reports so.
    pub fn type_of_error(&self) -> Option<P::TypeOfError> {
        match self {
            Self::UnexpectedIe { .. } | Self::UndecodableIe { .. } | Self::OutsideRoot { .. } => {
                Some(P::type_of_error(false))
            }
            Self::MissingIe { .. } => Some(P::type_of_error(true)),
            Self::InList { item, .. } => item.type_of_error(),
            Self::InExtensions { extension, .. } => extension.type_of_error(),
            _ => None,
        }
    }

    /// The item of the Criticality Diagnostics IE that tells of this deviation: the
    /// criticality of [`ie`](Self::ie), its identifier and
    /// [`type_of_error`](Self::type_of_error). `None` where there is no type of error,
    /// and for an IE of the criticality `ignore`.
    ///
    /// A receiver reports the IEs that it does not comprehend and those that are
    /// missing when their criticality is `reject` or `notify`, and ignores the others
    /// (clauses 10.3.4.2 and 10.3.5 of TS 38.413 and of TS 36.413): the criticality of an
    /// item is never `ignore` (TS 38.413 clause 9.3.1.3, TS 36.413 clause 9.2.1.21).
    pub fn diagnostics_item(&self) -> Option<P::Item> {
        let (id, criticality) = self.ie()?;
        if criticality == Criticality::Ignore {
            return None;
        }
        let type_of_error = self.type_of_error()?;
        Some(P::item(criticality, id, type_of_error))
    }

    /// The protocol cause that the specification has a receiver answer the message
    /// with, for this deviation alone:
    ///
    /// - `transfer_syntax_error` for an IE whose octets are no value of its type;
    /// - `abstract_syntax_error_reject` and `abstract_syntax_error_ignore_and_notify`
    ///   for an IE that the message cannot have and for one whose value is of a later
    ///   version of its type, by the criticality that it has, and for an IE that is
    ///   missing, by the criticality that the object set assigns it;
    /// - `abstract_syntax_error_falsely_constructed_message` for an IE that is there
    ///   twice or in a wrong order;
    /// - `abstract_syntax_error_reject` and `abstract_syntax_error_ignore_and_notify`
    ///   for a procedure that the receiver does not comprehend, by the criticality of
    ///   the PDU: it rejects the procedure, or ignores it and notifies the sender, with
    ///   the Error Indication procedure (clause 10.3.4.1).
    ///
    /// `None` where the receiver goes on: for an IE of the criticality `ignore` that
    /// it does not comprehend or that is missing, for a procedure of that criticality,
    /// which it ignores, for a criticality that is not the assigned one, for an
    /// encoding that is not the canonical one, and for extension additions, which it
    /// skips.
    ///
    /// A deviation of an ERROR INDICATION is answered by none: clause 10.5 of both
    /// specifications has its receiver handle it locally, and send no ERROR INDICATION
    /// back. The cause is then what the receiver notes.
    pub fn cause(&self) -> Option<P::Cause> {
        self.protocol_cause().map(P::cause)
    }

    /// Whether the receiver of the message rejects it for this deviation, and executes
    /// none of it: for an IE of the criticality `reject` that it does not comprehend,
    /// whose value does not decode or that is missing (clauses 10.3.2, 10.3.4.2 and 10.3.5
    /// of TS 38.413 and of TS 36.413), for an IE that is there twice or in a wrong order,
    /// whatever its criticality (clause 10.3.6), and for a procedure of the criticality
    /// `reject` that it does not comprehend (clause 10.3.4.1). [`answer`] says what it
    /// answers for all the deviations of a message.
    pub fn rejects(&self) -> bool {
        self.acted_on() == Some(Criticality::Reject)
    }

    /// The criticality by which the receiver acts on the deviation: that of its IE, as
    /// the message has it or, for a missing one, as the object set assigns it, that of
    /// the PDU for a procedure that it does not comprehend, and `reject` for an IE twice
    /// or in a wrong order. `None` where it answers nothing for it, as
    /// [`cause`](Self::cause) says.
    fn acted_on(&self) -> Option<Criticality> {
        self.protocol_cause()?;
        Some(match self {
            Self::UnknownProcedure { criticality, .. } => *criticality,
            _ => self
                .ie()
                .map_or(Criticality::Reject, |(_, criticality)| criticality),
        })
    }

    /// The protocol cause of [`cause`](Self::cause), as this crate names it.
    fn protocol_cause(&self) -> Option<ProtocolCause> {
        let by_criticality = |criticality: &Criticality| match criticality {
            Criticality::Reject => Some(ProtocolCause::AbstractSyntaxErrorReject),
            Criticality::Notify => Some(ProtocolCause::AbstractSyntaxErrorIgnoreAndNotify),
            Criticality::Ignore => None,
        };
        match self {
            Self::UndecodableIe { .. } => Some(ProtocolCause::TransferSyntaxError),
            Self::UnexpectedIe { criticality, .. }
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
            Self::InList { item, .. } => item.protocol_cause(),
            Self::InExtensions { extension, .. } => extension.protocol_cause(),
            Self::__Protocol(never, _) => match *never {},
        }
    }

    /// The deviation of an IE whose value does not decode because of `error`. The IE has an
    /// identifier, a criticality and a position.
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

    /// The deviation that an error of the macros and of the readers tells of, or `None` for
    /// an error that is about no IE.
    ///
    /// The error is of an IE that is missing, of one that does not decode or of one that its
    /// list does not have. The deviation of an item of a list is `InList`.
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
    /// The deviation in a sentence, for an IE in `holder`: the message, or a list.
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
                "{name} (IE {id}), at position {position}, is in the message already, at \
                 position {first}"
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

/// The Criticality Diagnostics IE of an ERROR INDICATION with which a receiver answers a
/// message of a procedure code, of a direction and of a criticality, for `deviations`:
/// the procedure code, the triggering message and the procedure criticality, which
/// clause 10.3.4.1 has for a procedure that the receiver does not comprehend, and the
/// item of each deviation that has one ([`Deviation::diagnostics_item`]), which clauses
/// 10.3.4.2 and 10.3.5 have for an IE, 256 of them at most (`maxnoofErrors`). No list
/// where no deviation has an item.
pub fn criticality_diagnostics<P: Diagnostics>(
    procedure_code: u8,
    direction: Direction,
    criticality: Criticality,
    deviations: &[Deviation<P>],
) -> P::CriticalityDiagnostics {
    let items = items(deviations);
    P::criticality_diagnostics(Some((procedure_code, direction)), criticality, items)
}

/// The Criticality Diagnostics IE of the response, of the procedure of the message, with
/// which a receiver answers a message of a criticality for `deviations`: the procedure
/// criticality and the item of each deviation that has one, without the procedure code
/// and the triggering message, which TS 38.413 clause 9.3.1.3 and TS 36.413 clause
/// 9.2.1.21 keep for an ERROR INDICATION.
pub fn criticality_diagnostics_for_response<P: Diagnostics>(
    criticality: Criticality,
    deviations: &[Deviation<P>],
) -> P::CriticalityDiagnostics {
    P::criticality_diagnostics(None, criticality, items(deviations))
}

/// What the receiver of a message answers for `deviations`, those that `check()` found in
/// it, as clause 10.3 of TS 38.413 and of TS 36.413 has it act on each: the protocol
/// cause, and whether it rejects the message and executes none of it
/// ([`Deviation::rejects`]). The cause is that of the first deviation that rejects the
/// message, even after one of the criticality `notify` (clause 10.5), or of the first
/// that the receiver reports when none does: an IE of the criticality `notify` that it
/// does not comprehend or that is missing, or a procedure of that criticality, which it
/// ignores and reports. `None` where it acts on none of them: an IE or a procedure of
/// the criticality `ignore`, also an IE whose value does not decode, which it treats by
/// its criticality as one that it does not comprehend (clause 10.3.2), and what it
/// answers nothing for, as [`Deviation::cause`] says.
///
/// The answer to an ERROR INDICATION is none (clause 10.5): the cause is then what its
/// receiver notes.
pub fn answer<P: Diagnostics>(deviations: &[Deviation<P>]) -> Option<(P::Cause, bool)> {
    if let Some(rejecting) = deviations.iter().find(|deviation| deviation.rejects()) {
        return Some((rejecting.cause()?, true));
    }
    let reported = deviations
        .iter()
        .find(|deviation| deviation.acted_on() == Some(Criticality::Notify))?;
    Some((reported.cause()?, false))
}

/// The items of the Criticality Diagnostics for `deviations`: 256 at most, and none for
/// deviations that have none.
fn items<P: Diagnostics>(deviations: &[Deviation<P>]) -> Option<Vec<P::Item>> {
    /// How many items the IE has at most: `maxnoofErrors` of both specifications.
    const MOST: usize = 256;
    let items: Vec<P::Item> = deviations
        .iter()
        .filter_map(Deviation::diagnostics_item)
        .take(MOST)
        .collect();
    (!items.is_empty()).then_some(items)
}

/// The IEs of a message as they are read, against the object set of the message, each as
/// its identifier, the criticality that the set assigns it and its presence. It adds to
/// `found` how the IEs deviate from the set, in the order of the message, then the
/// mandatory IEs that are missing, in the order of the set. A set has 128 IEs at most.
pub(crate) struct Compared<'c, P: Diagnostics> {
    set: &'c [(u16, Criticality, Presence)],
    pub(crate) found: &'c mut Vec<Deviation<P>>,
    /// The position in the message at which it has each IE of the set first, `NONE`
    /// before it has the IE. A message has 65535 IEs at most.
    first: [u16; LARGEST_SET],
    /// After the IE that the set has last among those that the message had so far.
    after: usize,
    /// How many IEs the message had so far.
    count: usize,
    /// The last IE.
    id: u16,
    criticality: Criticality,
}

/// How many IEs an object set has at most, so that their positions need no allocation: the
/// largest of NGAP and of S1AP has 66. `check` and `check_transfer` compile for no protocol
/// with a larger one.
pub(crate) const LARGEST_SET: usize = 128;

/// No position of an IE.
const NONE: u16 = u16::MAX;

impl<'c, P: Diagnostics> Compared<'c, P> {
    /// A message without an IE yet, against `set`.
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

    /// The next IE of the message. `false` for an IE that the set does not have.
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

    /// An IE that the set has before the last one, or not at all.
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

    /// Whether the last IE has the criticality that the set assigns it.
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

    /// The end of the message: the mandatory IEs that it does not have.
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
