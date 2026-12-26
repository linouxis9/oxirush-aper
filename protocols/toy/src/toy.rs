// Auto-generated from ASN.1 by the generator of oxirush-aper; do not edit.
#![allow(clippy::large_enum_variant)]

#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_common_data_types {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    pub use oxirush_aper::Criticality;
    pub use oxirush_aper::Presence;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    /// `PrivateIE-ID ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum PrivateIEID {
        local(u16),
        global(ObjectIdentifier),
    }
    impl From<u16> for PrivateIEID {
        fn from(value: u16) -> Self {
            Self::local(value)
        }
    }
    impl From<ObjectIdentifier> for PrivateIEID {
        fn from(value: ObjectIdentifier) -> Self {
            Self::global(value)
        }
    }
    impl AsnType for PrivateIEID {
        const NAME: &'static str = "PrivateIE-ID";
    }
    impl<'a> Decode<'a> for PrivateIEID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(2, 0, false)? {
                0 => Self::local(reader.unsigned(0, 65535, false)? as u16),
                _ => Self::global(reader.object_identifier()?),
            })
        }
    }
    impl Encode for PrivateIEID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::local(value) => {
                    writer.index(0, 2, false)?;
                    writer.unsigned(u64::from(*value), 0, 65535, false)?;
                }
                Self::global(value) => {
                    writer.index(1, 2, false)?;
                    writer.object_identifier(value);
                }
            }
            Ok(())
        }
    }
    /// `ProcedureCode ::= INTEGER (0..255)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct ProcedureCode(pub u8);
    impl From<ProcedureCode> for u8 {
        #[inline]
        fn from(value: ProcedureCode) -> Self {
            value.0
        }
    }
    impl From<u8> for ProcedureCode {
        fn from(value: u8) -> Self {
            Self(value)
        }
    }
    impl AsnType for ProcedureCode {
        const NAME: &'static str = "ProcedureCode";
    }
    impl<'a> Decode<'a> for ProcedureCode {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(0, 255, false)? as u8))
        }
    }
    impl Encode for ProcedureCode {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(u64::from(self.0), 0, 255, false)?;
            Ok(())
        }
    }
    /// `ProtocolExtensionID ::= INTEGER (0..65535)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct ProtocolExtensionID(pub u16);
    impl From<ProtocolExtensionID> for u16 {
        #[inline]
        fn from(value: ProtocolExtensionID) -> Self {
            value.0
        }
    }
    impl From<u16> for ProtocolExtensionID {
        fn from(value: u16) -> Self {
            Self(value)
        }
    }
    impl AsnType for ProtocolExtensionID {
        const NAME: &'static str = "ProtocolExtensionID";
    }
    impl<'a> Decode<'a> for ProtocolExtensionID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(0, 65535, false)? as u16))
        }
    }
    impl Encode for ProtocolExtensionID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(u64::from(self.0), 0, 65535, false)?;
            Ok(())
        }
    }
    /// `ProtocolIE-ID ::= INTEGER (0..65535)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct ProtocolIEID(pub u16);
    impl From<ProtocolIEID> for u16 {
        #[inline]
        fn from(value: ProtocolIEID) -> Self {
            value.0
        }
    }
    impl From<u16> for ProtocolIEID {
        fn from(value: u16) -> Self {
            Self(value)
        }
    }
    impl AsnType for ProtocolIEID {
        const NAME: &'static str = "ProtocolIE-ID";
    }
    impl<'a> Decode<'a> for ProtocolIEID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(0, 65535, false)? as u16))
        }
    }
    impl Encode for ProtocolIEID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(u64::from(self.0), 0, 65535, false)?;
            Ok(())
        }
    }
    /// `TriggeringMessage ::= ENUMERATED`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub enum TriggeringMessage {
        initiating_message = 0,
        successful_outcome = 1,
        unsuccessful_outcome = 2,
    }
    impl AsnType for TriggeringMessage {
        const NAME: &'static str = "TriggeringMessage";
    }
    impl TriggeringMessage {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 3] = [
            Self::initiating_message,
            Self::successful_outcome,
            Self::unsuccessful_outcome,
        ];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for TriggeringMessage {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(3, 0, false)? as usize])
        }
    }
    impl Encode for TriggeringMessage {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 3, false)
        }
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_constants {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    pub const ID_ALGORITHMS: ProtocolIEID = ProtocolIEID(27);
    pub const ID_AREAS: ProtocolIEID = ProtocolIEID(26);
    pub const ID_CAUSE: ProtocolIEID = ProtocolIEID(15);
    pub const ID_CONNECTION_ITEM: ProtocolIEID = ProtocolIEID(46);
    pub const ID_CONNECTION_LIST_RES_ACK: ProtocolIEID = ProtocolIEID(45);
    pub const ID_CONNECTIONS: ProtocolIEID = ProtocolIEID(43);
    pub const ID_CONTAINER: ProtocolIEID = ProtocolIEID(25);
    pub const ID_COUNTS: ProtocolIEID = ProtocolIEID(28);
    pub const ID_CRITICALITY_DIAGNOSTICS: ProtocolIEID = ProtocolIEID(16);
    pub const ID_ERROR_INDICATION: ProcedureCode = ProcedureCode(3);
    pub const ID_EXTENDED_CAUSE: ProtocolIEID = ProtocolIEID(41);
    pub const ID_EXTENSION_INDEX: ProtocolIEID = ProtocolIEID(40);
    pub const ID_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(34);
    pub const ID_ITEM: ProtocolIEID = ProtocolIEID(23);
    pub const ID_ITEMS: ProtocolIEID = ProtocolIEID(22);
    pub const ID_NAS_PDU: ProtocolIEID = ProtocolIEID(30);
    pub const ID_NODE_ID: ProtocolIEID = ProtocolIEID(32);
    pub const ID_NODE_NAME: ProtocolIEID = ProtocolIEID(20);
    pub const ID_NOTIFICATION: ProcedureCode = ProcedureCode(5);
    pub const ID_PRIVATE_MESSAGE: ProcedureCode = ProcedureCode(4);
    pub const ID_RELEASE: ProcedureCode = ProcedureCode(2);
    pub const ID_RESET: ProcedureCode = ProcedureCode(6);
    pub const ID_RESET_TYPE: ProtocolIEID = ProtocolIEID(44);
    pub const ID_SECURITY_CONTEXT: ProtocolIEID = ProtocolIEID(33);
    pub const ID_SECURITY_KEY: ProtocolIEID = ProtocolIEID(21);
    pub const ID_SETUP: ProcedureCode = ProcedureCode(1);
    pub const ID_SETUP_TRANSFER: ProtocolIEID = ProtocolIEID(35);
    pub const ID_TAGGED: ProtocolIEID = ProtocolIEID(42);
    pub const ID_TARGET: ProtocolIEID = ProtocolIEID(47);
    pub const ID_TRANSFER_KIND: ProtocolIEID = ProtocolIEID(31);
    pub const ID_TRANSFER_LIST: ProtocolIEID = ProtocolIEID(24);
    pub const ID_TUNNEL: ProtocolIEID = ProtocolIEID(29);
    pub const ID_UE_CORE_ID: ProtocolIEID = ProtocolIEID(10);
    pub const ID_UE_IDS: ProtocolIEID = ProtocolIEID(12);
    pub const ID_UE_RAN_ID: ProtocolIEID = ProtocolIEID(11);
    pub const MAX_PRIVATE_IES: u64 = 65535;
    pub const MAX_PROTOCOL_EXTENSIONS: u64 = 65535;
    pub const MAX_PROTOCOL_IES: u64 = 65535;
    pub const MAXNOOF_AREAS: u64 = 16;
    pub const MAXNOOF_CONNECTIONS: u64 = 65536;
    pub const MAXNOOF_ERRORS: u64 = 256;
    pub const MAXNOOF_ITEMS: u64 = 16;
    pub const MAXNOOF_TRANSFERS: u64 = 8;
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_containers {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    impl core::fmt::Debug for ProtocolIEField<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let holds_key = crate::registry::KEY_IES.contains(&self.id.0)
                || oxirush_aper::protocol::holds_ie_of_key::<crate::Toy>(&self.value);
            let mut shown = formatter.debug_struct("ProtocolIEField");
            shown.field("id", &self.id);
            shown.field("criticality", &self.criticality);
            match holds_key {
                true => shown.field("value", &format_args!("{} octets", self.value.len())),
                false => shown.field("value", &self.value),
            };
            shown.finish()
        }
    }
    /// `ProtocolIE-Field ::= SEQUENCE`.
    #[doc = " `ProtocolIE-Field`: an IE of a protocol IE container, and a `ProtocolIE-SingleContainer`."]
    #[doc = " The object set of a container does not show in its type: `value` is an open type."]
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct ProtocolIEField<'a> {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        pub value: Octets<'a>,
    }
    impl<'a> ProtocolIEField<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ProtocolIEField<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> ProtocolIEField<'static> {
            ProtocolIEField {
                id: self.id,
                criticality: self.criticality,
                value: self.value.into_owned(),
            }
        }
    }
    impl AsnType for ProtocolIEField<'_> {
        const NAME: &'static str = "ProtocolIE-Field";
    }
    impl<'a> Decode<'a> for ProtocolIEField<'a> {
        #[inline(always)]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let id = ProtocolIEID::decode(reader).map_err(in_field("id"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let value = reader.open_type().map_err(in_field("value"))?;
            Ok(Self {
                id,
                criticality,
                value,
            })
        }
    }
    impl Encode for ProtocolIEField<'_> {
        #[inline(always)]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.id.encode(writer).map_err(in_field("id"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.value);
            Ok(())
        }
    }
    /// `ProtocolIE-Container ::= SEQUENCE (SIZE (0..65535)) OF ProtocolIEField`.
    #[doc = " `ProtocolIE-Container`: the IEs of a message."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ProtocolIEContainer<'a>(pub Vec<ProtocolIEField<'a>>);
    impl<'a> From<ProtocolIEContainer<'a>> for Vec<ProtocolIEField<'a>> {
        #[inline]
        fn from(value: ProtocolIEContainer<'a>) -> Self {
            value.0
        }
    }
    impl<'a> ProtocolIEContainer<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ProtocolIEContainer<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ProtocolIEContainer<'static> {
            ProtocolIEContainer(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<ProtocolIEField<'a>>> for ProtocolIEContainer<'a> {
        fn from(value: Vec<ProtocolIEField<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for ProtocolIEContainer<'_> {
        const NAME: &'static str = "ProtocolIE-Container";
    }
    impl<'a> Decode<'a> for ProtocolIEContainer<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(0, 65535)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(ProtocolIEField::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for ProtocolIEContainer<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 0, 65535)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0
                .iter()
                .map(|item| item.value.len() + 8)
                .sum::<usize>()
                + 8
        }
    }
    impl core::fmt::Debug for ProtocolExtensionField<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let holds_key = crate::registry::KEY_IES.contains(&self.id.0)
                || oxirush_aper::protocol::holds_ie_of_key::<crate::Toy>(&self.extension_value);
            let mut shown = formatter.debug_struct("ProtocolExtensionField");
            shown.field("id", &self.id);
            shown.field("criticality", &self.criticality);
            match holds_key {
                true => shown.field(
                    "extension_value",
                    &format_args!("{} octets", self.extension_value.len()),
                ),
                false => shown.field("extension_value", &self.extension_value),
            };
            shown.finish()
        }
    }
    /// `ProtocolExtensionField ::= SEQUENCE`.
    #[doc = " `ProtocolExtensionField`: an IE of a protocol extension container."]
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct ProtocolExtensionField<'a> {
        pub id: ProtocolExtensionID,
        pub criticality: Criticality,
        pub extension_value: Octets<'a>,
    }
    impl<'a> ProtocolExtensionField<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ProtocolExtensionField<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> ProtocolExtensionField<'static> {
            ProtocolExtensionField {
                id: self.id,
                criticality: self.criticality,
                extension_value: self.extension_value.into_owned(),
            }
        }
    }
    impl AsnType for ProtocolExtensionField<'_> {
        const NAME: &'static str = "ProtocolExtensionField";
    }
    impl<'a> Decode<'a> for ProtocolExtensionField<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let id = ProtocolExtensionID::decode(reader).map_err(in_field("id"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let extension_value = reader.open_type().map_err(in_field("extension_value"))?;
            Ok(Self {
                id,
                criticality,
                extension_value,
            })
        }
    }
    impl Encode for ProtocolExtensionField<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.id.encode(writer).map_err(in_field("id"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.extension_value);
            Ok(())
        }
    }
    /// `ProtocolExtensionContainer ::= SEQUENCE (SIZE (1..65535)) OF ProtocolExtensionField`.
    #[doc = " `ProtocolExtensionContainer`: the `iE-Extensions` of a type."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ProtocolExtensionContainer<'a>(pub Vec<ProtocolExtensionField<'a>>);
    impl<'a> From<ProtocolExtensionContainer<'a>> for Vec<ProtocolExtensionField<'a>> {
        #[inline]
        fn from(value: ProtocolExtensionContainer<'a>) -> Self {
            value.0
        }
    }
    impl<'a> ProtocolExtensionContainer<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ProtocolExtensionContainer<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ProtocolExtensionContainer<'static> {
            ProtocolExtensionContainer(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<ProtocolExtensionField<'a>>> for ProtocolExtensionContainer<'a> {
        fn from(value: Vec<ProtocolExtensionField<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for ProtocolExtensionContainer<'_> {
        const NAME: &'static str = "ProtocolExtensionContainer";
    }
    impl<'a> Decode<'a> for ProtocolExtensionContainer<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 65535)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(ProtocolExtensionField::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for ProtocolExtensionContainer<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 65535)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0
                .iter()
                .map(|item| item.extension_value.len() + 8)
                .sum::<usize>()
                + 8
        }
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_ies {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    /// `Algorithms ::= BIT STRING (SIZE (16, ...))`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Algorithms<'a>(pub BitString<'a>);
    impl<'a> From<Algorithms<'a>> for BitString<'a> {
        #[inline]
        fn from(value: Algorithms<'a>) -> Self {
            value.0
        }
    }
    impl<'a> Algorithms<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Algorithms<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> Algorithms<'static> {
            Algorithms(self.0.into_owned())
        }
    }
    impl<'a> From<BitString<'a>> for Algorithms<'a> {
        fn from(value: BitString<'a>) -> Self {
            Self(value)
        }
    }
    impl AsnType for Algorithms<'_> {
        const NAME: &'static str = "Algorithms";
    }
    impl<'a> Decode<'a> for Algorithms<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.bit_string(16, 16, true)?))
        }
    }
    impl Encode for Algorithms<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bit_string(&self.0, 16, 16, true)?;
            Ok(())
        }
    }
    /// `AreaItem ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct AreaItem {
        pub tac: TAC,
        pub broadcast_plmns: BroadcastPLMNs,
        pub ie_extension: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for AreaItem {
        const NAME: &'static str = "AreaItem";
    }
    impl<'a> Decode<'a> for AreaItem {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let tac = TAC::decode(reader).map_err(in_field("tac"))?;
            let broadcast_plmns =
                BroadcastPLMNs::decode(reader).map_err(in_field("broadcast_plmns"))?;
            let ie_extension = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extension"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                tac,
                broadcast_plmns,
                ie_extension,
            })
        }
    }
    impl Encode for AreaItem {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extension.is_some()), 2)?;
            self.tac.encode(writer).map_err(in_field("tac"))?;
            self.broadcast_plmns
                .encode(writer)
                .map_err(in_field("broadcast_plmns"))?;
            if let Some(value) = &self.ie_extension {
                value.encode(writer).map_err(in_field("ie_extension"))?;
            }
            Ok(())
        }
    }
    /// `Areas ::= SEQUENCE (SIZE (1..16)) OF AreaItem`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Areas(pub Vec<AreaItem>);
    impl From<Areas> for Vec<AreaItem> {
        #[inline]
        fn from(value: Areas) -> Self {
            value.0
        }
    }
    impl From<Vec<AreaItem>> for Areas {
        fn from(value: Vec<AreaItem>) -> Self {
            Self(value)
        }
    }
    impl AsnType for Areas {
        const NAME: &'static str = "Areas";
    }
    impl<'a> Decode<'a> for Areas {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 16)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(AreaItem::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for Areas {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 16)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
    }
    /// `BroadcastPLMNs ::= SEQUENCE (SIZE (1..6)) OF PLMNIdentity`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct BroadcastPLMNs(pub Vec<PLMNIdentity>);
    impl From<BroadcastPLMNs> for Vec<PLMNIdentity> {
        #[inline]
        fn from(value: BroadcastPLMNs) -> Self {
            value.0
        }
    }
    impl From<Vec<PLMNIdentity>> for BroadcastPLMNs {
        fn from(value: Vec<PLMNIdentity>) -> Self {
            Self(value)
        }
    }
    impl AsnType for BroadcastPLMNs {
        const NAME: &'static str = "BroadcastPLMNs";
    }
    impl<'a> Decode<'a> for BroadcastPLMNs {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 6)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(PLMNIdentity::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for BroadcastPLMNs {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 6)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
    }
    /// `Cause ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum Cause {
        radioNetwork(CauseRadioNetwork),
        nas(CauseNas),
        protocol(CauseProtocol),
        misc(CauseMisc),
        choice_Extensions(ProtocolIEField<'static>),
    }
    impl From<CauseRadioNetwork> for Cause {
        fn from(value: CauseRadioNetwork) -> Self {
            Self::radioNetwork(value)
        }
    }
    impl From<CauseNas> for Cause {
        fn from(value: CauseNas) -> Self {
            Self::nas(value)
        }
    }
    impl From<CauseProtocol> for Cause {
        fn from(value: CauseProtocol) -> Self {
            Self::protocol(value)
        }
    }
    impl From<CauseMisc> for Cause {
        fn from(value: CauseMisc) -> Self {
            Self::misc(value)
        }
    }
    impl From<ProtocolIEField<'static>> for Cause {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::choice_Extensions(value)
        }
    }
    impl AsnType for Cause {
        const NAME: &'static str = "Cause";
    }
    impl<'a> Decode<'a> for Cause {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(5, 0, false)? {
                0 => Self::radioNetwork(CauseRadioNetwork::decode(reader)?),
                1 => Self::nas(CauseNas::decode(reader)?),
                2 => Self::protocol(CauseProtocol::decode(reader)?),
                3 => Self::misc(CauseMisc::decode(reader)?),
                _ => Self::choice_Extensions({
                    reader.choice_extension(
                        Self::NAME,
                        &[(41, "ExtendedCause", oxirush_aper::Criticality::Ignore)],
                    );
                    (ProtocolIEField::decode(reader)?).into_owned()
                }),
            })
        }
    }
    impl Encode for Cause {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::radioNetwork(value) => {
                    writer.index(0, 5, false)?;
                    value.encode(writer)?;
                }
                Self::nas(value) => {
                    writer.index(1, 5, false)?;
                    value.encode(writer)?;
                }
                Self::protocol(value) => {
                    writer.index(2, 5, false)?;
                    value.encode(writer)?;
                }
                Self::misc(value) => {
                    writer.index(3, 5, false)?;
                    value.encode(writer)?;
                }
                Self::choice_Extensions(value) => {
                    writer.index(4, 5, false)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    /// `CauseMisc ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum CauseMisc {
        control_processing_overload = 0,
        unspecified = 1,
    }
    impl AsnType for CauseMisc {
        const NAME: &'static str = "CauseMisc";
    }
    impl CauseMisc {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 2] = [Self::control_processing_overload, Self::unspecified];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for CauseMisc {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(2, 0, true)? as usize])
        }
    }
    impl Encode for CauseMisc {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 2, true)
        }
    }
    /// `CauseNas ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum CauseNas {
        normal_release = 0,
        deregister = 1,
        unspecified = 2,
    }
    impl AsnType for CauseNas {
        const NAME: &'static str = "CauseNas";
    }
    impl CauseNas {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 3] =
            [Self::normal_release, Self::deregister, Self::unspecified];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for CauseNas {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(3, 0, true)? as usize])
        }
    }
    impl Encode for CauseNas {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 3, true)
        }
    }
    /// `CauseProtocol ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum CauseProtocol {
        transfer_syntax_error = 0,
        abstract_syntax_error_reject = 1,
        abstract_syntax_error_ignore_and_notify = 2,
        message_not_compatible_with_receiver_state = 3,
        semantic_error = 4,
        abstract_syntax_error_falsely_constructed_message = 5,
        unspecified = 6,
    }
    impl AsnType for CauseProtocol {
        const NAME: &'static str = "CauseProtocol";
    }
    impl CauseProtocol {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 7] = [
            Self::transfer_syntax_error,
            Self::abstract_syntax_error_reject,
            Self::abstract_syntax_error_ignore_and_notify,
            Self::message_not_compatible_with_receiver_state,
            Self::semantic_error,
            Self::abstract_syntax_error_falsely_constructed_message,
            Self::unspecified,
        ];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for CauseProtocol {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(7, 0, true)? as usize])
        }
    }
    impl Encode for CauseProtocol {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 7, true)
        }
    }
    /// `CauseRadioNetwork ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum CauseRadioNetwork {
        unspecified = 0,
        user_inactivity = 1,
        release_due_to_ran_generated_reason = 2,
    }
    impl AsnType for CauseRadioNetwork {
        const NAME: &'static str = "CauseRadioNetwork";
    }
    impl CauseRadioNetwork {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 3] = [
            Self::unspecified,
            Self::user_inactivity,
            Self::release_due_to_ran_generated_reason,
        ];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for CauseRadioNetwork {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(3, 0, true)? as usize])
        }
    }
    impl Encode for CauseRadioNetwork {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 3, true)
        }
    }
    /// `CellIdentity ::= BIT STRING (SIZE (28))`.
    #[doc = " A number of 28 bits, the leftmost of its octets, in its readable form."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct CellIdentity(pub Bits);
    impl From<CellIdentity> for Bits {
        #[inline]
        fn from(value: CellIdentity) -> Self {
            value.0
        }
    }
    impl From<Bits> for CellIdentity {
        fn from(value: Bits) -> Self {
            Self(value)
        }
    }
    impl CellIdentity {
        /// The string of the 28 bits of `value`, the most significant first.
        ///
        /// # Errors
        ///
        /// An error of the kind `Argument` for a value that 28 bits do not hold.
        pub fn new(value: u64) -> Result<Self, Error> {
            Bits::new(value, 28).map(Self)
        }
    }
    impl AsnType for CellIdentity {
        const NAME: &'static str = "CellIdentity";
    }
    impl<'a> Decode<'a> for CellIdentity {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.bits_sized(28, 28)?))
        }
    }
    impl Encode for CellIdentity {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits_sized(self.0, 28, 28)?;
            Ok(())
        }
    }
    /// The octets, in hexadecimal.
    impl core::fmt::Display for Code {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0
                .iter()
                .try_for_each(|octet| write!(formatter, "{octet:02x}"))
        }
    }
    impl core::fmt::Debug for Code {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "Code({self})")
        }
    }
    /// `Code ::= OCTET STRING (SIZE (2))`.
    #[doc = " Two octets, which PER does not align."]
    #[derive(Clone, PartialEq, Eq, Hash, Copy)]
    pub struct Code(pub [u8; 2]);
    impl From<Code> for [u8; 2] {
        #[inline]
        fn from(value: Code) -> Self {
            value.0
        }
    }
    impl From<[u8; 2]> for Code {
        fn from(value: [u8; 2]) -> Self {
            Self(value)
        }
    }
    impl AsnType for Code {
        const NAME: &'static str = "Code";
    }
    impl<'a> Decode<'a> for Code {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_array::<2>()?))
        }
    }
    impl Encode for Code {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_array(&self.0);
            Ok(())
        }
    }
    /// `ConnectionItem ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ConnectionItem {
        pub ue_core_id: Option<UECoreID>,
        pub ue_ran_id: Option<UERANID>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for ConnectionItem {
        const NAME: &'static str = "ConnectionItem";
    }
    impl<'a> Decode<'a> for ConnectionItem {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(4)?;
            let ue_core_id = if present & 4 != 0 {
                Some(UECoreID::decode(reader).map_err(in_field("ue_core_id"))?)
            } else {
                None
            };
            let ue_ran_id = if present & 2 != 0 {
                Some(UERANID::decode(reader).map_err(in_field("ue_ran_id"))?)
            } else {
                None
            };
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 8 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                ue_core_id,
                ue_ran_id,
                ie_extensions,
            })
        }
    }
    impl Encode for ConnectionItem {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.ue_core_id.is_some()) << 2
                    | u64::from(self.ue_ran_id.is_some()) << 1
                    | u64::from(self.ie_extensions.is_some()),
                4,
            )?;
            if let Some(value) = &self.ue_core_id {
                value.encode(writer).map_err(in_field("ue_core_id"))?;
            }
            if let Some(value) = &self.ue_ran_id {
                value.encode(writer).map_err(in_field("ue_ran_id"))?;
            }
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `ConnectionListRes ::= SEQUENCE (SIZE (1..16)) OF ProtocolIEField`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ConnectionListRes<'a>(pub Vec<ProtocolIEField<'a>>);
    impl<'a> From<ConnectionListRes<'a>> for Vec<ProtocolIEField<'a>> {
        #[inline]
        fn from(value: ConnectionListRes<'a>) -> Self {
            value.0
        }
    }
    impl<'a> ConnectionListRes<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ConnectionListRes<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ConnectionListRes<'static> {
            ConnectionListRes(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<ProtocolIEField<'a>>> for ConnectionListRes<'a> {
        fn from(value: Vec<ProtocolIEField<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for ConnectionListRes<'_> {
        const NAME: &'static str = "ConnectionListRes";
    }
    impl<'a> Decode<'a> for ConnectionListRes<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(oxirush_aper::protocol::__read_items::<Self, _>(
                reader,
            )?))
        }
    }
    impl Encode for ConnectionListRes<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 16)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0
                .iter()
                .map(|item| item.value.len() + 8)
                .sum::<usize>()
                + 8
        }
    }
    /// `ConnectionListResAck ::= SEQUENCE (SIZE (1..16)) OF ProtocolIEField`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ConnectionListResAck<'a>(pub Vec<ProtocolIEField<'a>>);
    impl<'a> From<ConnectionListResAck<'a>> for Vec<ProtocolIEField<'a>> {
        #[inline]
        fn from(value: ConnectionListResAck<'a>) -> Self {
            value.0
        }
    }
    impl<'a> ConnectionListResAck<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ConnectionListResAck<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ConnectionListResAck<'static> {
            ConnectionListResAck(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<ProtocolIEField<'a>>> for ConnectionListResAck<'a> {
        fn from(value: Vec<ProtocolIEField<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for ConnectionListResAck<'_> {
        const NAME: &'static str = "ConnectionListResAck";
    }
    impl<'a> Decode<'a> for ConnectionListResAck<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(oxirush_aper::protocol::__read_items::<Self, _>(
                reader,
            )?))
        }
    }
    impl Encode for ConnectionListResAck<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 16)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0
                .iter()
                .map(|item| item.value.len() + 8)
                .sum::<usize>()
                + 8
        }
    }
    /// `Connections ::= SEQUENCE (SIZE (1..65536)) OF ConnectionItem`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Connections(pub Vec<ConnectionItem>);
    impl From<Connections> for Vec<ConnectionItem> {
        #[inline]
        fn from(value: Connections) -> Self {
            value.0
        }
    }
    impl From<Vec<ConnectionItem>> for Connections {
        fn from(value: Vec<ConnectionItem>) -> Self {
            Self(value)
        }
    }
    impl AsnType for Connections {
        const NAME: &'static str = "Connections";
    }
    impl<'a> Decode<'a> for Connections {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let mut list = Vec::new();
                let (mut count, mut more) = reader.length()?;
                loop {
                    let size = list.len().saturating_add(count);
                    if !more || size > 65536 {
                        Reader::check_size(size, 1, 65536)?;
                    }
                    for _ in 0..count {
                        list.push(ConnectionItem::decode(reader)?);
                    }
                    if !more {
                        break;
                    }
                    (count, more) = reader.length_after(count)?;
                }
                list
            }))
        }
    }
    impl Encode for Connections {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            Writer::check_size(self.0.len(), 1, 65536)?;
            let mut left = &self.0[..];
            loop {
                let (count, more) = writer.length(left.len());
                for item in &left[..count] {
                    item.encode(writer)?;
                }
                left = &left[count..];
                if !more {
                    break;
                }
            }
            Ok(())
        }
    }
    /// `Container ::= OCTET STRING`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Container<'a>(pub Octets<'a>);
    impl<'a> From<Container<'a>> for Octets<'a> {
        #[inline]
        fn from(value: Container<'a>) -> Self {
            value.0
        }
    }
    impl<'a> Container<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Container<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> Container<'static> {
            Container(self.0.into_owned())
        }
    }
    impl<'a> From<Octets<'a>> for Container<'a> {
        fn from(value: Octets<'a>) -> Self {
            Self(value)
        }
    }
    impl<'a> From<Vec<u8>> for Container<'a> {
        fn from(value: Vec<u8>) -> Self {
            Self(Octets::from(value))
        }
    }
    impl<'a> From<&'a [u8]> for Container<'a> {
        fn from(value: &'a [u8]) -> Self {
            Self(Octets::from(value))
        }
    }
    impl AsnType for Container<'_> {
        const NAME: &'static str = "Container";
    }
    impl<'a> Decode<'a> for Container<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_string(0, UNBOUNDED, false)?))
        }
    }
    impl Encode for Container<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_string(&self.0, 0, UNBOUNDED, false)?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0.len() + 8
        }
    }
    /// `ContainerBlob ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ContainerBlob<'a> {
        pub tac: TAC,
        pub node_name: Option<NodeName<'a>>,
        pub message: Option<Octets<'a>>,
        pub kinds: Option<Kinds>,
        pub mixed: Option<Mixed>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl<'a> ContainerBlob<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ContainerBlob<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ContainerBlob<'static> {
            ContainerBlob {
                tac: self.tac,
                node_name: self.node_name.map(|value| value.into_owned()),
                message: self.message.map(|value| value.into_owned()),
                kinds: self.kinds,
                mixed: self.mixed,
                ie_extensions: self.ie_extensions,
            }
        }
    }
    impl AsnType for ContainerBlob<'_> {
        const NAME: &'static str = "ContainerBlob";
    }
    impl<'a> Decode<'a> for ContainerBlob<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(6)?;
            let tac = TAC::decode(reader).map_err(in_field("tac"))?;
            let node_name = if present & 16 != 0 {
                Some(NodeName::decode(reader).map_err(in_field("node_name"))?)
            } else {
                None
            };
            let message = if present & 8 != 0 {
                Some(
                    reader
                        .octet_string(1, 9600, false)
                        .map_err(in_field("message"))?,
                )
            } else {
                None
            };
            let kinds = if present & 4 != 0 {
                Some(Kinds::decode(reader).map_err(in_field("kinds"))?)
            } else {
                None
            };
            let mixed = if present & 2 != 0 {
                Some(Mixed::decode(reader).map_err(in_field("mixed"))?)
            } else {
                None
            };
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 32 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                tac,
                node_name,
                message,
                kinds,
                mixed,
                ie_extensions,
            })
        }
    }
    impl Encode for ContainerBlob<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.node_name.is_some()) << 4
                    | u64::from(self.message.is_some()) << 3
                    | u64::from(self.kinds.is_some()) << 2
                    | u64::from(self.mixed.is_some()) << 1
                    | u64::from(self.ie_extensions.is_some()),
                6,
            )?;
            self.tac.encode(writer).map_err(in_field("tac"))?;
            if let Some(value) = &self.node_name {
                value.encode(writer).map_err(in_field("node_name"))?;
            }
            if let Some(value) = &self.message {
                writer
                    .octet_string(value, 1, 9600, false)
                    .map_err(in_field("message"))?;
            }
            if let Some(value) = &self.kinds {
                value.encode(writer).map_err(in_field("kinds"))?;
            }
            if let Some(value) = &self.mixed {
                value.encode(writer).map_err(in_field("mixed"))?;
            }
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `CoreID ::= UECoreID`.
    #[doc = " A type that is another, which is a number."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct CoreID(pub UECoreID);
    impl From<CoreID> for UECoreID {
        #[inline]
        fn from(value: CoreID) -> Self {
            value.0
        }
    }
    impl From<UECoreID> for CoreID {
        fn from(value: UECoreID) -> Self {
            Self(value)
        }
    }
    impl AsnType for CoreID {
        const NAME: &'static str = "CoreID";
    }
    impl<'a> Decode<'a> for CoreID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(UECoreID::decode(reader)?))
        }
    }
    impl Encode for CoreID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.0.encode(writer)?;
            Ok(())
        }
    }
    /// `Counts ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Counts {
        pub count_ul: u64,
        pub counts: Option<u8>,
        pub count_dl: u64,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for Counts {
        const NAME: &'static str = "Counts";
    }
    impl<'a> Decode<'a> for Counts {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(3)?;
            let count_ul = reader
                .unsigned(0, 18446744073709551615, false)
                .map_err(in_field("count_ul"))?;
            let counts = if present & 2 != 0 {
                Some(reader.unsigned(0, 255, false).map_err(in_field("counts"))? as u8)
            } else {
                None
            };
            let count_dl = reader
                .unsigned(0, 4000000000000, true)
                .map_err(in_field("count_dl"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 4 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                count_ul,
                counts,
                count_dl,
                ie_extensions,
            })
        }
    }
    impl Encode for Counts {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.counts.is_some()) << 1 | u64::from(self.ie_extensions.is_some()),
                3,
            )?;
            writer
                .unsigned(self.count_ul, 0, 18446744073709551615, false)
                .map_err(in_field("count_ul"))?;
            if let Some(value) = &self.counts {
                writer
                    .unsigned(u64::from(*value), 0, 255, false)
                    .map_err(in_field("counts"))?;
            }
            writer
                .unsigned(self.count_dl, 0, 4000000000000, true)
                .map_err(in_field("count_dl"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `CriticalityDiagnostics ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct CriticalityDiagnostics {
        pub procedure_code: Option<ProcedureCode>,
        pub triggering_message: Option<TriggeringMessage>,
        pub procedure_criticality: Option<Criticality>,
        pub ies_criticality_diagnostics: Option<CriticalityDiagnosticsIEList>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for CriticalityDiagnostics {
        const NAME: &'static str = "CriticalityDiagnostics";
    }
    impl<'a> Decode<'a> for CriticalityDiagnostics {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(6)?;
            let procedure_code = if present & 16 != 0 {
                Some(ProcedureCode::decode(reader).map_err(in_field("procedure_code"))?)
            } else {
                None
            };
            let triggering_message = if present & 8 != 0 {
                Some(TriggeringMessage::decode(reader).map_err(in_field("triggering_message"))?)
            } else {
                None
            };
            let procedure_criticality = if present & 4 != 0 {
                Some(Criticality::decode(reader).map_err(in_field("procedure_criticality"))?)
            } else {
                None
            };
            let ies_criticality_diagnostics = if present & 2 != 0 {
                Some(
                    CriticalityDiagnosticsIEList::decode(reader)
                        .map_err(in_field("ies_criticality_diagnostics"))?,
                )
            } else {
                None
            };
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 32 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                procedure_code,
                triggering_message,
                procedure_criticality,
                ies_criticality_diagnostics,
                ie_extensions,
            })
        }
    }
    impl Encode for CriticalityDiagnostics {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.procedure_code.is_some()) << 4
                    | u64::from(self.triggering_message.is_some()) << 3
                    | u64::from(self.procedure_criticality.is_some()) << 2
                    | u64::from(self.ies_criticality_diagnostics.is_some()) << 1
                    | u64::from(self.ie_extensions.is_some()),
                6,
            )?;
            if let Some(value) = &self.procedure_code {
                value.encode(writer).map_err(in_field("procedure_code"))?;
            }
            if let Some(value) = &self.triggering_message {
                value
                    .encode(writer)
                    .map_err(in_field("triggering_message"))?;
            }
            if let Some(value) = &self.procedure_criticality {
                value
                    .encode(writer)
                    .map_err(in_field("procedure_criticality"))?;
            }
            if let Some(value) = &self.ies_criticality_diagnostics {
                value
                    .encode(writer)
                    .map_err(in_field("ies_criticality_diagnostics"))?;
            }
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `CriticalityDiagnostics-IE-Item ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct CriticalityDiagnosticsIEItem {
        pub ie_criticality: Criticality,
        pub ie_id: ProtocolIEID,
        pub type_of_error: TypeOfError,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for CriticalityDiagnosticsIEItem {
        const NAME: &'static str = "CriticalityDiagnostics-IE-Item";
    }
    impl<'a> Decode<'a> for CriticalityDiagnosticsIEItem {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let ie_criticality = Criticality::decode(reader).map_err(in_field("ie_criticality"))?;
            let ie_id = ProtocolIEID::decode(reader).map_err(in_field("ie_id"))?;
            let type_of_error = TypeOfError::decode(reader).map_err(in_field("type_of_error"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                ie_criticality,
                ie_id,
                type_of_error,
                ie_extensions,
            })
        }
    }
    impl Encode for CriticalityDiagnosticsIEItem {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extensions.is_some()), 2)?;
            self.ie_criticality
                .encode(writer)
                .map_err(in_field("ie_criticality"))?;
            self.ie_id.encode(writer).map_err(in_field("ie_id"))?;
            self.type_of_error
                .encode(writer)
                .map_err(in_field("type_of_error"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `CriticalityDiagnostics-IE-List ::= SEQUENCE (SIZE (1..256)) OF CriticalityDiagnosticsIEItem`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct CriticalityDiagnosticsIEList(pub Vec<CriticalityDiagnosticsIEItem>);
    impl From<CriticalityDiagnosticsIEList> for Vec<CriticalityDiagnosticsIEItem> {
        #[inline]
        fn from(value: CriticalityDiagnosticsIEList) -> Self {
            value.0
        }
    }
    impl From<Vec<CriticalityDiagnosticsIEItem>> for CriticalityDiagnosticsIEList {
        fn from(value: Vec<CriticalityDiagnosticsIEItem>) -> Self {
            Self(value)
        }
    }
    impl AsnType for CriticalityDiagnosticsIEList {
        const NAME: &'static str = "CriticalityDiagnostics-IE-List";
    }
    impl<'a> Decode<'a> for CriticalityDiagnosticsIEList {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 256)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(CriticalityDiagnosticsIEItem::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for CriticalityDiagnosticsIEList {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 256)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
    }
    /// `ExtendedCause ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum ExtendedCause {
        congestion = 0,
        overload = 1,
    }
    impl AsnType for ExtendedCause {
        const NAME: &'static str = "ExtendedCause";
    }
    impl ExtendedCause {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 2] = [Self::congestion, Self::overload];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for ExtendedCause {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(2, 0, true)? as usize])
        }
    }
    impl Encode for ExtendedCause {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 2, true)
        }
    }
    /// `FailureTransfer ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct FailureTransfer {
        pub cause: Cause,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for FailureTransfer {
        const NAME: &'static str = "FailureTransfer";
    }
    impl<'a> Decode<'a> for FailureTransfer {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let cause = Cause::decode(reader).map_err(in_field("cause"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                cause,
                ie_extensions,
            })
        }
    }
    impl Encode for FailureTransfer {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extensions.is_some()), 2)?;
            self.cause.encode(writer).map_err(in_field("cause"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// The octets, in hexadecimal.
    impl core::fmt::Display for GTPTEID {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0
                .iter()
                .try_for_each(|octet| write!(formatter, "{octet:02x}"))
        }
    }
    impl core::fmt::Debug for GTPTEID {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "GTPTEID({self})")
        }
    }
    /// `GTP-TEID ::= OCTET STRING (SIZE (4))`.
    #[derive(Clone, PartialEq, Eq, Hash, Copy)]
    pub struct GTPTEID(pub [u8; 4]);
    impl From<GTPTEID> for [u8; 4] {
        #[inline]
        fn from(value: GTPTEID) -> Self {
            value.0
        }
    }
    impl From<[u8; 4]> for GTPTEID {
        fn from(value: [u8; 4]) -> Self {
            Self(value)
        }
    }
    impl AsnType for GTPTEID {
        const NAME: &'static str = "GTP-TEID";
    }
    impl<'a> Decode<'a> for GTPTEID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_array::<4>()?))
        }
    }
    impl Encode for GTPTEID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_array(&self.0);
            Ok(())
        }
    }
    /// `GTPTunnel ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct GTPTunnel<'a> {
        pub transport_layer_address: TransportLayerAddress<'a>,
        pub gtp_teid: GTPTEID,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl<'a> GTPTunnel<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `GTPTunnel<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> GTPTunnel<'static> {
            GTPTunnel {
                transport_layer_address: self.transport_layer_address.into_owned(),
                gtp_teid: self.gtp_teid,
                ie_extensions: self.ie_extensions,
            }
        }
    }
    impl AsnType for GTPTunnel<'_> {
        const NAME: &'static str = "GTPTunnel";
    }
    impl<'a> Decode<'a> for GTPTunnel<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let transport_layer_address = TransportLayerAddress::decode(reader)
                .map_err(in_field("transport_layer_address"))?;
            let gtp_teid = GTPTEID::decode(reader).map_err(in_field("gtp_teid"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                transport_layer_address,
                gtp_teid,
                ie_extensions,
            })
        }
    }
    impl Encode for GTPTunnel<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extensions.is_some()), 2)?;
            self.transport_layer_address
                .encode(writer)
                .map_err(in_field("transport_layer_address"))?;
            self.gtp_teid.encode(writer).map_err(in_field("gtp_teid"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `IMSI ::= OCTET STRING (SIZE (3..8))`.
    #[doc = " The digits of an identity, in TBCD."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct IMSI<'a>(pub Octets<'a>);
    impl<'a> From<IMSI<'a>> for Octets<'a> {
        #[inline]
        fn from(value: IMSI<'a>) -> Self {
            value.0
        }
    }
    impl<'a> IMSI<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `IMSI<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> IMSI<'static> {
            IMSI(self.0.into_owned())
        }
    }
    impl<'a> From<Octets<'a>> for IMSI<'a> {
        fn from(value: Octets<'a>) -> Self {
            Self(value)
        }
    }
    impl<'a> From<Vec<u8>> for IMSI<'a> {
        fn from(value: Vec<u8>) -> Self {
            Self(Octets::from(value))
        }
    }
    impl<'a> From<&'a [u8]> for IMSI<'a> {
        fn from(value: &'a [u8]) -> Self {
            Self(Octets::from(value))
        }
    }
    impl AsnType for IMSI<'_> {
        const NAME: &'static str = "IMSI";
    }
    impl<'a> Decode<'a> for IMSI<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_string(3, 8, false)?))
        }
    }
    impl Encode for IMSI<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_string(&self.0, 3, 8, false)?;
            Ok(())
        }
    }
    /// `IndexOfItem ::= INTEGER (1..8, ...)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct IndexOfItem(pub u64);
    impl From<IndexOfItem> for u64 {
        #[inline]
        fn from(value: IndexOfItem) -> Self {
            value.0
        }
    }
    impl From<u64> for IndexOfItem {
        fn from(value: u64) -> Self {
            Self(value)
        }
    }
    impl AsnType for IndexOfItem {
        const NAME: &'static str = "IndexOfItem";
    }
    impl<'a> Decode<'a> for IndexOfItem {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(1, 8, true)?))
        }
    }
    impl Encode for IndexOfItem {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(self.0, 1, 8, true)?;
            Ok(())
        }
    }
    /// `IndexOfTransfer ::= INTEGER (1..4, ...)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct IndexOfTransfer(pub u64);
    impl From<IndexOfTransfer> for u64 {
        #[inline]
        fn from(value: IndexOfTransfer) -> Self {
            value.0
        }
    }
    impl From<u64> for IndexOfTransfer {
        fn from(value: u64) -> Self {
            Self(value)
        }
    }
    impl AsnType for IndexOfTransfer {
        const NAME: &'static str = "IndexOfTransfer";
    }
    impl<'a> Decode<'a> for IndexOfTransfer {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(1, 4, true)?))
        }
    }
    impl Encode for IndexOfTransfer {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(self.0, 1, 4, true)?;
            Ok(())
        }
    }
    /// `Item ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Item {
        pub item_id: u8,
        pub cause: Option<Cause>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for Item {
        const NAME: &'static str = "Item";
    }
    impl<'a> Decode<'a> for Item {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(3)?;
            let item_id = reader
                .unsigned(0, 255, false)
                .map_err(in_field("item_id"))? as u8;
            let cause = if present & 2 != 0 {
                Some(Cause::decode(reader).map_err(in_field("cause"))?)
            } else {
                None
            };
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(
                        Self::NAME,
                        &[(40, "ExtensionIndex", oxirush_aper::Criticality::Ignore)],
                    );
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 4 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                item_id,
                cause,
                ie_extensions,
            })
        }
    }
    impl Encode for Item {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.cause.is_some()) << 1 | u64::from(self.ie_extensions.is_some()),
                3,
            )?;
            writer
                .unsigned(u64::from(self.item_id), 0, 255, false)
                .map_err(in_field("item_id"))?;
            if let Some(value) = &self.cause {
                value.encode(writer).map_err(in_field("cause"))?;
            }
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `Items ::= SEQUENCE (SIZE (1..16)) OF ProtocolIEField`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Items<'a>(pub Vec<ProtocolIEField<'a>>);
    impl<'a> From<Items<'a>> for Vec<ProtocolIEField<'a>> {
        #[inline]
        fn from(value: Items<'a>) -> Self {
            value.0
        }
    }
    impl<'a> Items<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Items<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> Items<'static> {
            Items(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<ProtocolIEField<'a>>> for Items<'a> {
        fn from(value: Vec<ProtocolIEField<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for Items<'_> {
        const NAME: &'static str = "Items";
    }
    impl<'a> Decode<'a> for Items<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(oxirush_aper::protocol::__read_items::<Self, _>(
                reader,
            )?))
        }
    }
    impl Encode for Items<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 16)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0
                .iter()
                .map(|item| item.value.len() + 8)
                .sum::<usize>()
                + 8
        }
    }
    /// `KindOfTransfer ::= TransferKind`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct KindOfTransfer(pub TransferKind);
    impl From<KindOfTransfer> for TransferKind {
        #[inline]
        fn from(value: KindOfTransfer) -> Self {
            value.0
        }
    }
    impl From<TransferKind> for KindOfTransfer {
        fn from(value: TransferKind) -> Self {
            Self(value)
        }
    }
    impl AsnType for KindOfTransfer {
        const NAME: &'static str = "KindOfTransfer";
    }
    impl<'a> Decode<'a> for KindOfTransfer {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(TransferKind::decode(reader)?))
        }
    }
    impl Encode for KindOfTransfer {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.0.encode(writer)?;
            Ok(())
        }
    }
    /// `Kinds ::= SEQUENCE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Kinds {
        pub first: TransferKind,
        pub second: KindOfTransfer,
    }
    impl AsnType for Kinds {
        const NAME: &'static str = "Kinds";
    }
    impl<'a> Decode<'a> for Kinds {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let first = TransferKind::decode(reader).map_err(in_field("first"))?;
            let second = KindOfTransfer::decode(reader).map_err(in_field("second"))?;
            Ok(Self { first, second })
        }
    }
    impl Encode for Kinds {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.first.encode(writer).map_err(in_field("first"))?;
            self.second.encode(writer).map_err(in_field("second"))?;
            Ok(())
        }
    }
    /// `Level ::= ENUMERATED`, with an extension marker.
    #[doc = " A value of an ENUMERATED and of a CHOICE that a later version adds."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum Level {
        low = 0,
        high = 1,
        top = 2,
    }
    impl AsnType for Level {
        const NAME: &'static str = "Level";
    }
    impl Level {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 3] = [Self::low, Self::high, Self::top];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for Level {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(2, 1, true)? as usize])
        }
    }
    impl Encode for Level {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 2, true)
        }
    }
    /// `Mixed ::= SEQUENCE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Mixed {
        pub kind: TransferKind,
        pub cause: CauseNas,
    }
    impl AsnType for Mixed {
        const NAME: &'static str = "Mixed";
    }
    impl<'a> Decode<'a> for Mixed {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let kind = TransferKind::decode(reader).map_err(in_field("kind"))?;
            let cause = CauseNas::decode(reader).map_err(in_field("cause"))?;
            Ok(Self { kind, cause })
        }
    }
    impl Encode for Mixed {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.kind.encode(writer).map_err(in_field("kind"))?;
            self.cause.encode(writer).map_err(in_field("cause"))?;
            Ok(())
        }
    }
    /// `Mode ::= CHOICE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum Mode {
        first(u8),
        second(()),
        third(bool),
    }
    impl From<u8> for Mode {
        fn from(value: u8) -> Self {
            Self::first(value)
        }
    }
    impl From<()> for Mode {
        fn from(value: ()) -> Self {
            Self::second(value)
        }
    }
    impl From<bool> for Mode {
        fn from(value: bool) -> Self {
            Self::third(value)
        }
    }
    impl AsnType for Mode {
        const NAME: &'static str = "Mode";
    }
    impl<'a> Decode<'a> for Mode {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(2, 1, true)? {
                0 => Self::first(reader.unsigned(0, 7, false)? as u8),
                1 => Self::second(()),
                _ => reader.addition(
                    |reader| Ok(Self::third(reader.bit()?)),
                    |reader| Ok(Self::third(reader.bit()?)),
                )?,
            })
        }
    }
    impl Encode for Mode {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::first(value) => {
                    writer.index(0, 2, true)?;
                    writer.unsigned(u64::from(*value), 0, 7, false)?;
                }
                Self::second(value) => {
                    writer.index(1, 2, true)?;
                }
                Self::third(value) => {
                    writer.index(2, 2, true)?;
                    let start = writer.begin_open_type();
                    writer.bit(*value);
                    writer.end_open_type(start);
                }
            }
            Ok(())
        }
    }
    /// `NAS-PDU ::= OCTET STRING`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct NASPDU<'a>(pub Octets<'a>);
    impl<'a> From<NASPDU<'a>> for Octets<'a> {
        #[inline]
        fn from(value: NASPDU<'a>) -> Self {
            value.0
        }
    }
    impl<'a> NASPDU<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `NASPDU<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> NASPDU<'static> {
            NASPDU(self.0.into_owned())
        }
    }
    impl<'a> From<Octets<'a>> for NASPDU<'a> {
        fn from(value: Octets<'a>) -> Self {
            Self(value)
        }
    }
    impl<'a> From<Vec<u8>> for NASPDU<'a> {
        fn from(value: Vec<u8>) -> Self {
            Self(Octets::from(value))
        }
    }
    impl<'a> From<&'a [u8]> for NASPDU<'a> {
        fn from(value: &'a [u8]) -> Self {
            Self(Octets::from(value))
        }
    }
    impl AsnType for NASPDU<'_> {
        const NAME: &'static str = "NAS-PDU";
    }
    impl<'a> Decode<'a> for NASPDU<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_string(0, UNBOUNDED, false)?))
        }
    }
    impl Encode for NASPDU<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_string(&self.0, 0, UNBOUNDED, false)?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.0.len() + 8
        }
    }
    /// `NodeID ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum NodeID {
        macro_NodeID(Bits),
        home_NodeID(Bits),
        unassigned(()),
        choice_extension(ProtocolIEField<'static>),
    }
    impl From<()> for NodeID {
        fn from(value: ()) -> Self {
            Self::unassigned(value)
        }
    }
    impl From<ProtocolIEField<'static>> for NodeID {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::choice_extension(value)
        }
    }
    impl AsnType for NodeID {
        const NAME: &'static str = "NodeID";
    }
    impl<'a> Decode<'a> for NodeID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(4, 0, false)? {
                0 => Self::macro_NodeID(reader.bits_sized(20, 20)?),
                1 => Self::home_NodeID(reader.bits_sized(28, 28)?),
                2 => Self::unassigned(()),
                _ => Self::choice_extension({
                    reader.choice_extension(Self::NAME, &[]);
                    (ProtocolIEField::decode(reader)?).into_owned()
                }),
            })
        }
    }
    impl Encode for NodeID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::macro_NodeID(value) => {
                    writer.index(0, 4, false)?;
                    writer.bits_sized(*value, 20, 20)?;
                }
                Self::home_NodeID(value) => {
                    writer.index(1, 4, false)?;
                    writer.bits_sized(*value, 28, 28)?;
                }
                Self::unassigned(value) => {
                    writer.index(2, 4, false)?;
                }
                Self::choice_extension(value) => {
                    writer.index(3, 4, false)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    /// `NodeName ::= PrintableString (SIZE (1..150, ...))`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct NodeName<'a>(pub Cow<'a, str>);
    impl<'a> From<NodeName<'a>> for Cow<'a, str> {
        #[inline]
        fn from(value: NodeName<'a>) -> Self {
            value.0
        }
    }
    impl<'a> NodeName<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `NodeName<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> NodeName<'static> {
            NodeName(Cow::Owned(self.0.into_owned()))
        }
    }
    impl<'a> From<Cow<'a, str>> for NodeName<'a> {
        fn from(value: Cow<'a, str>) -> Self {
            Self(value)
        }
    }
    impl<'a> From<&'a str> for NodeName<'a> {
        fn from(value: &'a str) -> Self {
            Self(Cow::Borrowed(value))
        }
    }
    impl<'a> From<alloc::string::String> for NodeName<'a> {
        fn from(value: alloc::string::String) -> Self {
            Self(Cow::Owned(value))
        }
    }
    impl AsnType for NodeName<'_> {
        const NAME: &'static str = "NodeName";
    }
    impl<'a> Decode<'a> for NodeName<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.printable_string(1, 150, true)?))
        }
    }
    impl Encode for NodeName<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.printable_string(&self.0, 1, 150, true)?;
            Ok(())
        }
    }
    /// The MCC and the MNC, as `208-93`. Octets that are no PLMN identity print in hexadecimal.
    impl core::fmt::Display for PLMNIdentity {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match oxirush_utils::identity::Plmn::from_ap_octets(self.0) {
                Ok(plmn) => write!(formatter, "{plmn}"),
                Err(_) => self
                    .0
                    .iter()
                    .try_for_each(|octet| write!(formatter, "{octet:02x}")),
            }
        }
    }
    /// The PLMN identity of a PLMN, in the order of the application protocols.
    impl From<oxirush_utils::identity::Plmn> for PLMNIdentity {
        fn from(plmn: oxirush_utils::identity::Plmn) -> Self {
            Self(plmn.to_ap_octets())
        }
    }
    /// The PLMN of a PLMN identity: an error for octets that are none.
    impl TryFrom<PLMNIdentity> for oxirush_utils::identity::Plmn {
        type Error = oxirush_utils::identity::Error;
        fn try_from(identity: PLMNIdentity) -> Result<Self, Self::Error> {
            Self::from_ap_octets(identity.0)
        }
    }
    impl core::fmt::Debug for PLMNIdentity {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "PLMNIdentity({self})")
        }
    }
    /// `PLMNIdentity ::= OCTET STRING (SIZE (3))`.
    #[derive(Clone, PartialEq, Eq, Hash, Copy)]
    pub struct PLMNIdentity(pub [u8; 3]);
    impl From<PLMNIdentity> for [u8; 3] {
        #[inline]
        fn from(value: PLMNIdentity) -> Self {
            value.0
        }
    }
    impl From<[u8; 3]> for PLMNIdentity {
        fn from(value: [u8; 3]) -> Self {
            Self(value)
        }
    }
    impl AsnType for PLMNIdentity {
        const NAME: &'static str = "PLMNIdentity";
    }
    impl<'a> Decode<'a> for PLMNIdentity {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_array::<3>()?))
        }
    }
    impl Encode for PLMNIdentity {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_array(&self.0);
            Ok(())
        }
    }
    /// The octets, in hexadecimal.
    impl core::fmt::Display for RAC {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0
                .iter()
                .try_for_each(|octet| write!(formatter, "{octet:02x}"))
        }
    }
    impl core::fmt::Debug for RAC {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "RAC({self})")
        }
    }
    /// `RAC ::= OCTET STRING (SIZE (1))`.
    #[doc = " A number of one octet, in its readable form."]
    #[derive(Clone, PartialEq, Eq, Hash, Copy)]
    pub struct RAC(pub [u8; 1]);
    impl From<RAC> for [u8; 1] {
        #[inline]
        fn from(value: RAC) -> Self {
            value.0
        }
    }
    impl From<[u8; 1]> for RAC {
        fn from(value: [u8; 1]) -> Self {
            Self(value)
        }
    }
    impl AsnType for RAC {
        const NAME: &'static str = "RAC";
    }
    impl<'a> Decode<'a> for RAC {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_array::<1>()?))
        }
    }
    impl Encode for RAC {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_array(&self.0);
            Ok(())
        }
    }
    /// `ResetAll ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum ResetAll {
        reset_all = 0,
    }
    impl AsnType for ResetAll {
        const NAME: &'static str = "ResetAll";
    }
    impl ResetAll {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 1] = [Self::reset_all];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for ResetAll {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(1, 0, true)? as usize])
        }
    }
    impl Encode for ResetAll {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 1, true)
        }
    }
    /// `ResetType ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum ResetType<'a> {
        all(ResetAll),
        partOfInterface(ConnectionListRes<'a>),
        choice_Extensions(ProtocolIEField<'static>),
    }
    impl<'a> ResetType<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ResetType<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ResetType<'static> {
            match self {
                Self::all(value) => ResetType::all(value),
                Self::partOfInterface(value) => ResetType::partOfInterface(value.into_owned()),
                Self::choice_Extensions(value) => ResetType::choice_Extensions(value),
            }
        }
    }
    impl<'a> From<ResetAll> for ResetType<'a> {
        fn from(value: ResetAll) -> Self {
            Self::all(value)
        }
    }
    impl<'a> From<ConnectionListRes<'a>> for ResetType<'a> {
        fn from(value: ConnectionListRes<'a>) -> Self {
            Self::partOfInterface(value)
        }
    }
    impl<'a> From<ProtocolIEField<'static>> for ResetType<'a> {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::choice_Extensions(value)
        }
    }
    impl AsnType for ResetType<'_> {
        const NAME: &'static str = "ResetType";
    }
    impl<'a> Decode<'a> for ResetType<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(3, 0, false)? {
                0 => Self::all(ResetAll::decode(reader)?),
                1 => Self::partOfInterface(ConnectionListRes::decode(reader)?),
                _ => Self::choice_Extensions({
                    reader.choice_extension(Self::NAME, &[]);
                    (ProtocolIEField::decode(reader)?).into_owned()
                }),
            })
        }
    }
    impl Encode for ResetType<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::all(value) => {
                    writer.index(0, 3, false)?;
                    value.encode(writer)?;
                }
                Self::partOfInterface(value) => {
                    writer.index(1, 3, false)?;
                    value.encode(writer)?;
                }
                Self::choice_Extensions(value) => {
                    writer.index(2, 3, false)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    /// `SecurityContext ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SecurityContext<'a> {
        pub next_hop_chaining_count: u8,
        pub next_hop_nh: SecurityKey<'a>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl<'a> SecurityContext<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SecurityContext<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> SecurityContext<'static> {
            SecurityContext {
                next_hop_chaining_count: self.next_hop_chaining_count,
                next_hop_nh: self.next_hop_nh.into_owned(),
                ie_extensions: self.ie_extensions,
            }
        }
    }
    impl AsnType for SecurityContext<'_> {
        const NAME: &'static str = "SecurityContext";
    }
    impl<'a> Decode<'a> for SecurityContext<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let next_hop_chaining_count = reader
                .unsigned(0, 7, false)
                .map_err(in_field("next_hop_chaining_count"))?
                as u8;
            let next_hop_nh = SecurityKey::decode(reader).map_err(in_field("next_hop_nh"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                next_hop_chaining_count,
                next_hop_nh,
                ie_extensions,
            })
        }
    }
    impl Encode for SecurityContext<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extensions.is_some()), 2)?;
            writer
                .unsigned(u64::from(self.next_hop_chaining_count), 0, 7, false)
                .map_err(in_field("next_hop_chaining_count"))?;
            self.next_hop_nh
                .encode(writer)
                .map_err(in_field("next_hop_nh"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    impl core::fmt::Debug for SecurityKey<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "SecurityKey({} bits)", self.0.len())
        }
    }
    /// `SecurityKey ::= BIT STRING (SIZE (256))`.
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct SecurityKey<'a>(pub BitString<'a>);
    impl<'a> From<SecurityKey<'a>> for BitString<'a> {
        #[inline]
        fn from(value: SecurityKey<'a>) -> Self {
            value.0
        }
    }
    impl<'a> SecurityKey<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SecurityKey<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> SecurityKey<'static> {
            SecurityKey(self.0.into_owned())
        }
    }
    impl<'a> From<BitString<'a>> for SecurityKey<'a> {
        fn from(value: BitString<'a>) -> Self {
            Self(value)
        }
    }
    impl<'a> From<[u8; 32]> for SecurityKey<'a> {
        fn from(value: [u8; 32]) -> Self {
            Self(BitString::from(value))
        }
    }
    impl AsnType for SecurityKey<'_> {
        const NAME: &'static str = "SecurityKey";
    }
    impl<'a> Decode<'a> for SecurityKey<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.bit_string(256, 256, false)?))
        }
    }
    impl Encode for SecurityKey<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bit_string(&self.0, 256, 256, false)?;
            Ok(())
        }
    }
    /// `SetupTransfer ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`Tunnel`](crate::ie::Tunnel) | [`Tunnel`] | mandatory | reject |
    /// | [`TransferKind`](crate::ie::TransferKind) | [`TransferKind`] | optional | reject |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SetupTransfer<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> SetupTransfer<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SetupTransfer<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> SetupTransfer<'static> {
            SetupTransfer {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for SetupTransfer<'_> {
        const NAME: &'static str = "SetupTransfer";
    }
    impl<'a> Decode<'a> for SetupTransfer<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for SetupTransfer<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// The octets, in hexadecimal.
    impl core::fmt::Display for TAC {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0
                .iter()
                .try_for_each(|octet| write!(formatter, "{octet:02x}"))
        }
    }
    impl core::fmt::Debug for TAC {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "TAC({self})")
        }
    }
    /// `TAC ::= OCTET STRING (SIZE (3))`.
    #[derive(Clone, PartialEq, Eq, Hash, Copy)]
    pub struct TAC(pub [u8; 3]);
    impl From<TAC> for [u8; 3] {
        #[inline]
        fn from(value: TAC) -> Self {
            value.0
        }
    }
    impl From<[u8; 3]> for TAC {
        fn from(value: [u8; 3]) -> Self {
            Self(value)
        }
    }
    impl AsnType for TAC {
        const NAME: &'static str = "TAC";
    }
    impl<'a> Decode<'a> for TAC {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.octet_array::<3>()?))
        }
    }
    impl Encode for TAC {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.octet_array(&self.0);
            Ok(())
        }
    }
    /// `Tagged ::= SEQUENCE`.
    #[doc = " Values that PER does not align, after a flag of one bit."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Tagged {
        pub flag: bool,
        pub rac: RAC,
        pub code: Code,
        pub cell: CellIdentity,
        pub level: Level,
        pub mode: Mode,
        pub octet: Bits,
        pub maybe: Option<Bits>,
        pub some: Bits,
    }
    impl AsnType for Tagged {
        const NAME: &'static str = "Tagged";
    }
    impl<'a> Decode<'a> for Tagged {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let flag = reader.bit().map_err(in_field("flag"))?;
            let rac = RAC::decode(reader).map_err(in_field("rac"))?;
            let code = Code::decode(reader).map_err(in_field("code"))?;
            let cell = CellIdentity::decode(reader).map_err(in_field("cell"))?;
            let level = Level::decode(reader).map_err(in_field("level"))?;
            let mode = Mode::decode(reader).map_err(in_field("mode"))?;
            let octet = reader.bits_sized(8, 8).map_err(in_field("octet"))?;
            let maybe = if present & 1 != 0 {
                Some(reader.bits_sized(8, 8).map_err(in_field("maybe"))?)
            } else {
                None
            };
            let some = reader.bits_sized(1, 16).map_err(in_field("some"))?;
            Ok(Self {
                flag,
                rac,
                code,
                cell,
                level,
                mode,
                octet,
                maybe,
                some,
            })
        }
    }
    impl Encode for Tagged {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.maybe.is_some()), 1)?;
            writer.bit(self.flag);
            self.rac.encode(writer).map_err(in_field("rac"))?;
            self.code.encode(writer).map_err(in_field("code"))?;
            self.cell.encode(writer).map_err(in_field("cell"))?;
            self.level.encode(writer).map_err(in_field("level"))?;
            self.mode.encode(writer).map_err(in_field("mode"))?;
            writer
                .bits_sized(self.octet, 8, 8)
                .map_err(in_field("octet"))?;
            if let Some(value) = &self.maybe {
                writer.bits_sized(*value, 8, 8).map_err(in_field("maybe"))?;
            }
            writer
                .bits_sized(self.some, 1, 16)
                .map_err(in_field("some"))?;
            Ok(())
        }
    }
    /// `Target ::= CHOICE`, with an extension marker.
    #[doc = " A CHOICE with types that a later version added, one of them a named single container."]
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum Target<'a> {
        node(NodeID),
        uE_ID_pair(UEIDPair),
        tunnel(Tunnel<'a>),
        target_Extension(ProtocolIEField<'static>),
    }
    impl<'a> Target<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Target<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> Target<'static> {
            match self {
                Self::node(value) => Target::node(value),
                Self::uE_ID_pair(value) => Target::uE_ID_pair(value),
                Self::tunnel(value) => Target::tunnel(value.into_owned()),
                Self::target_Extension(value) => Target::target_Extension(value),
            }
        }
    }
    impl<'a> From<NodeID> for Target<'a> {
        fn from(value: NodeID) -> Self {
            Self::node(value)
        }
    }
    impl<'a> From<UEIDPair> for Target<'a> {
        fn from(value: UEIDPair) -> Self {
            Self::uE_ID_pair(value)
        }
    }
    impl<'a> From<Tunnel<'a>> for Target<'a> {
        fn from(value: Tunnel<'a>) -> Self {
            Self::tunnel(value)
        }
    }
    impl<'a> From<ProtocolIEField<'static>> for Target<'a> {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::target_Extension(value)
        }
    }
    impl AsnType for Target<'_> {
        const NAME: &'static str = "Target";
    }
    impl<'a> Decode<'a> for Target<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(1, 3, true)? {
                0 => Self::node(NodeID::decode(reader)?),
                1 => reader.addition(
                    |reader| Ok(Self::uE_ID_pair(UEIDPair::decode(reader)?)),
                    |reader| Ok(Self::uE_ID_pair(UEIDPair::decode(reader)?)),
                )?,
                2 => reader.addition(
                    |reader| Ok(Self::tunnel(Tunnel::decode(reader)?)),
                    |reader| {
                        let value = Tunnel::decode(reader)?;
                        Ok(Self::tunnel(value.into_owned()))
                    },
                )?,
                _ => reader.addition(
                    |reader| {
                        Ok(Self::target_Extension({
                            reader.choice_extension(
                                Self::NAME,
                                &[(41, "ExtendedCause", oxirush_aper::Criticality::Ignore)],
                            );
                            (ProtocolIEField::decode(reader)?).into_owned()
                        }))
                    },
                    |reader| {
                        Ok(Self::target_Extension({
                            reader.choice_extension(
                                Self::NAME,
                                &[(41, "ExtendedCause", oxirush_aper::Criticality::Ignore)],
                            );
                            (ProtocolIEField::decode(reader)?).into_owned()
                        }))
                    },
                )?,
            })
        }
    }
    impl Encode for Target<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::node(value) => {
                    writer.index(0, 1, true)?;
                    value.encode(writer)?;
                }
                Self::uE_ID_pair(value) => {
                    writer.index(1, 1, true)?;
                    let start = writer.begin_open_type();
                    value.encode(writer)?;
                    writer.end_open_type(start);
                }
                Self::tunnel(value) => {
                    writer.index(2, 1, true)?;
                    let start = writer.begin_open_type();
                    value.encode(writer)?;
                    writer.end_open_type(start);
                }
                Self::target_Extension(value) => {
                    writer.index(3, 1, true)?;
                    let start = writer.begin_open_type();
                    value.encode(writer)?;
                    writer.end_open_type(start);
                }
            }
            Ok(())
        }
    }
    /// `TransferItem ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct TransferItem<'a> {
        pub transfer_id: u8,
        /// The octets of a [`SetupTransfer`].
        pub setup_transfer: Octets<'a>,
        /// The octets of a [`FailureTransfer`].
        pub failure_transfer: Option<Octets<'a>>,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl<'a> TransferItem<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `TransferItem<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> TransferItem<'static> {
            TransferItem {
                transfer_id: self.transfer_id,
                setup_transfer: self.setup_transfer.into_owned(),
                failure_transfer: self.failure_transfer.map(|value| value.into_owned()),
                ie_extensions: self.ie_extensions,
            }
        }
    }
    impl AsnType for TransferItem<'_> {
        const NAME: &'static str = "TransferItem";
    }
    impl<'a> Decode<'a> for TransferItem<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(3)?;
            let transfer_id = reader
                .unsigned(0, 255, false)
                .map_err(in_field("transfer_id"))? as u8;
            let setup_transfer = reader
                .octet_string(0, UNBOUNDED, false)
                .map_err(in_field("setup_transfer"))?;
            let failure_transfer = if present & 2 != 0 {
                Some(
                    reader
                        .octet_string(0, UNBOUNDED, false)
                        .map_err(in_field("failure_transfer"))?,
                )
            } else {
                None
            };
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(
                        Self::NAME,
                        &[(40, "ExtensionIndex", oxirush_aper::Criticality::Ignore)],
                    );
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 4 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                transfer_id,
                setup_transfer,
                failure_transfer,
                ie_extensions,
            })
        }
    }
    impl Encode for TransferItem<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(
                u64::from(self.failure_transfer.is_some()) << 1
                    | u64::from(self.ie_extensions.is_some()),
                3,
            )?;
            writer
                .unsigned(u64::from(self.transfer_id), 0, 255, false)
                .map_err(in_field("transfer_id"))?;
            writer
                .octet_string(&self.setup_transfer, 0, UNBOUNDED, false)
                .map_err(in_field("setup_transfer"))?;
            if let Some(value) = &self.failure_transfer {
                writer
                    .octet_string(value, 0, UNBOUNDED, false)
                    .map_err(in_field("failure_transfer"))?;
            }
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `TransferKind ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum TransferKind {
        ipv6 = 10,
        ipv4 = 5,
        ipv4v6 = 7,
    }
    impl AsnType for TransferKind {
        const NAME: &'static str = "TransferKind";
    }
    impl TransferKind {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 3] = [Self::ipv4, Self::ipv6, Self::ipv4v6];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            match self {
                Self::ipv4 => 0,
                Self::ipv6 => 1,
                Self::ipv4v6 => 2,
            }
        }
    }
    impl<'a> Decode<'a> for TransferKind {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(2, 1, true)? as usize])
        }
    }
    impl Encode for TransferKind {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 2, true)
        }
    }
    /// `TransferList ::= SEQUENCE (SIZE (1..8)) OF TransferItem`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct TransferList<'a>(pub Vec<TransferItem<'a>>);
    impl<'a> From<TransferList<'a>> for Vec<TransferItem<'a>> {
        #[inline]
        fn from(value: TransferList<'a>) -> Self {
            value.0
        }
    }
    impl<'a> TransferList<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `TransferList<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> TransferList<'static> {
            TransferList(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<TransferItem<'a>>> for TransferList<'a> {
        fn from(value: Vec<TransferItem<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for TransferList<'_> {
        const NAME: &'static str = "TransferList";
    }
    impl<'a> Decode<'a> for TransferList<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 8)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(TransferItem::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for TransferList<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 8)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
    }
    /// `TransportLayerAddress ::= BIT STRING (SIZE (1..160, ...))`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct TransportLayerAddress<'a>(pub BitString<'a>);
    impl<'a> From<TransportLayerAddress<'a>> for BitString<'a> {
        #[inline]
        fn from(value: TransportLayerAddress<'a>) -> Self {
            value.0
        }
    }
    impl<'a> TransportLayerAddress<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `TransportLayerAddress<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> TransportLayerAddress<'static> {
            TransportLayerAddress(self.0.into_owned())
        }
    }
    impl<'a> From<BitString<'a>> for TransportLayerAddress<'a> {
        fn from(value: BitString<'a>) -> Self {
            Self(value)
        }
    }
    oxirush_aper::__ip_address_conversions!(TransportLayerAddress);
    impl AsnType for TransportLayerAddress<'_> {
        const NAME: &'static str = "TransportLayerAddress";
    }
    impl<'a> Decode<'a> for TransportLayerAddress<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.bit_string(1, 160, true)?))
        }
    }
    impl Encode for TransportLayerAddress<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bit_string(&self.0, 1, 160, true)?;
            Ok(())
        }
    }
    /// `Tunnel ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum Tunnel<'a> {
        gTPTunnel(GTPTunnel<'a>),
        unassigned(()),
        choice_Extensions(ProtocolIEField<'static>),
    }
    impl<'a> Tunnel<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Tunnel<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> Tunnel<'static> {
            match self {
                Self::gTPTunnel(value) => Tunnel::gTPTunnel(value.into_owned()),
                Self::unassigned(value) => Tunnel::unassigned(value),
                Self::choice_Extensions(value) => Tunnel::choice_Extensions(value),
            }
        }
    }
    impl<'a> From<GTPTunnel<'a>> for Tunnel<'a> {
        fn from(value: GTPTunnel<'a>) -> Self {
            Self::gTPTunnel(value)
        }
    }
    impl<'a> From<()> for Tunnel<'a> {
        fn from(value: ()) -> Self {
            Self::unassigned(value)
        }
    }
    impl<'a> From<ProtocolIEField<'static>> for Tunnel<'a> {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::choice_Extensions(value)
        }
    }
    impl AsnType for Tunnel<'_> {
        const NAME: &'static str = "Tunnel";
    }
    impl<'a> Decode<'a> for Tunnel<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(3, 0, false)? {
                0 => Self::gTPTunnel(GTPTunnel::decode(reader)?),
                1 => Self::unassigned(()),
                _ => Self::choice_Extensions({
                    reader.choice_extension(Self::NAME, &[]);
                    (ProtocolIEField::decode(reader)?).into_owned()
                }),
            })
        }
    }
    impl Encode for Tunnel<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::gTPTunnel(value) => {
                    writer.index(0, 3, false)?;
                    value.encode(writer)?;
                }
                Self::unassigned(value) => {
                    writer.index(1, 3, false)?;
                }
                Self::choice_Extensions(value) => {
                    writer.index(2, 3, false)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    /// `TypeOfError ::= ENUMERATED`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    #[non_exhaustive]
    pub enum TypeOfError {
        not_understood = 0,
        missing = 1,
    }
    impl AsnType for TypeOfError {
        const NAME: &'static str = "TypeOfError";
    }
    impl TypeOfError {
        /// The values in the order of their indexes in PER.
        pub(crate) const VALUES: [Self; 2] = [Self::not_understood, Self::missing];
        /// The index of the value in PER.
        #[inline]
        fn index(&self) -> u64 {
            *self as u64
        }
    }
    impl<'a> Decode<'a> for TypeOfError {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self::VALUES[reader.index(2, 0, true)? as usize])
        }
    }
    impl Encode for TypeOfError {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.index(self.index(), 2, true)
        }
    }
    /// `UE-Core-ID ::= INTEGER (0..1099511627775)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct UECoreID(pub u64);
    impl From<UECoreID> for u64 {
        #[inline]
        fn from(value: UECoreID) -> Self {
            value.0
        }
    }
    impl From<u64> for UECoreID {
        fn from(value: u64) -> Self {
            Self(value)
        }
    }
    impl AsnType for UECoreID {
        const NAME: &'static str = "UE-Core-ID";
    }
    impl<'a> Decode<'a> for UECoreID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(0, 1099511627775, false)?))
        }
    }
    impl Encode for UECoreID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(self.0, 0, 1099511627775, false)?;
            Ok(())
        }
    }
    /// `UE-ID-pair ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct UEIDPair {
        pub ue_core_id: UECoreID,
        pub ue_ran_id: UERANID,
        pub ie_extensions: Option<ProtocolExtensionContainer<'static>>,
    }
    impl AsnType for UEIDPair {
        const NAME: &'static str = "UE-ID-pair";
    }
    impl<'a> Decode<'a> for UEIDPair {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(2)?;
            let ue_core_id = UECoreID::decode(reader).map_err(in_field("ue_core_id"))?;
            let ue_ran_id = UERANID::decode(reader).map_err(in_field("ue_ran_id"))?;
            let ie_extensions = if present & 1 != 0 {
                Some({
                    reader.extension_container(Self::NAME, &[]);
                    (ProtocolExtensionContainer::decode(reader)
                        .map_err(in_field("ie_extensions"))?)
                    .into_owned()
                })
            } else {
                None
            };
            if present & 2 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self {
                ue_core_id,
                ue_ran_id,
                ie_extensions,
            })
        }
    }
    impl Encode for UEIDPair {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(u64::from(self.ie_extensions.is_some()), 2)?;
            self.ue_core_id
                .encode(writer)
                .map_err(in_field("ue_core_id"))?;
            self.ue_ran_id
                .encode(writer)
                .map_err(in_field("ue_ran_id"))?;
            if let Some(value) = &self.ie_extensions {
                value.encode(writer).map_err(in_field("ie_extensions"))?;
            }
            Ok(())
        }
    }
    /// `UE-IDs ::= CHOICE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum UEIDs {
        uE_ID_pair(UEIDPair),
        uE_Core_ID(UECoreID),
        choice_Extensions(ProtocolIEField<'static>),
    }
    impl From<UEIDPair> for UEIDs {
        fn from(value: UEIDPair) -> Self {
            Self::uE_ID_pair(value)
        }
    }
    impl From<UECoreID> for UEIDs {
        fn from(value: UECoreID) -> Self {
            Self::uE_Core_ID(value)
        }
    }
    impl From<ProtocolIEField<'static>> for UEIDs {
        fn from(value: ProtocolIEField<'static>) -> Self {
            Self::choice_Extensions(value)
        }
    }
    impl AsnType for UEIDs {
        const NAME: &'static str = "UE-IDs";
    }
    impl<'a> Decode<'a> for UEIDs {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(3, 0, false)? {
                0 => Self::uE_ID_pair(UEIDPair::decode(reader)?),
                1 => Self::uE_Core_ID(UECoreID::decode(reader)?),
                _ => Self::choice_Extensions({
                    reader.choice_extension(Self::NAME, &[]);
                    (ProtocolIEField::decode(reader)?).into_owned()
                }),
            })
        }
    }
    impl Encode for UEIDs {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::uE_ID_pair(value) => {
                    writer.index(0, 3, false)?;
                    value.encode(writer)?;
                }
                Self::uE_Core_ID(value) => {
                    writer.index(1, 3, false)?;
                    value.encode(writer)?;
                }
                Self::choice_Extensions(value) => {
                    writer.index(2, 3, false)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    /// `UE-RAN-ID ::= INTEGER (0..4294967295)`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
    pub struct UERANID(pub u32);
    impl From<UERANID> for u32 {
        #[inline]
        fn from(value: UERANID) -> Self {
            value.0
        }
    }
    impl From<u32> for UERANID {
        fn from(value: u32) -> Self {
            Self(value)
        }
    }
    impl AsnType for UERANID {
        const NAME: &'static str = "UE-RAN-ID";
    }
    impl<'a> Decode<'a> for UERANID {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self(reader.unsigned(0, 4294967295, false)? as u32))
        }
    }
    impl Encode for UERANID {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.unsigned(u64::from(self.0), 0, 4294967295, false)?;
            Ok(())
        }
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_pdu_contents {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    /// `ErrorIndication ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`UE_Core_ID`](crate::ie::UE_Core_ID) | [`UECoreID`] | optional | ignore |
    /// | [`UE_RAN_ID`](crate::ie::UE_RAN_ID) | [`UERANID`] | optional | ignore |
    /// | [`Cause`](crate::ie::Cause) | [`Cause`] | optional | ignore |
    /// | [`CriticalityDiagnostics`](crate::ie::CriticalityDiagnostics) | [`CriticalityDiagnostics`] | optional | ignore |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ErrorIndication<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> ErrorIndication<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ErrorIndication<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ErrorIndication<'static> {
            ErrorIndication {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for ErrorIndication<'_> {
        const NAME: &'static str = "ErrorIndication";
    }
    impl<'a> Decode<'a> for ErrorIndication<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for ErrorIndication<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `Notification ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`UE_IDs`](crate::ie::UE_IDs) | [`UEIDs`] | mandatory | reject |
    /// | [`Cause`](crate::ie::Cause) | [`Cause`] | optional | ignore |
    /// | [`Tagged`](crate::ie::Tagged) | [`Tagged`] | optional | ignore |
    /// | [`Connections`](crate::ie::Connections) | [`Connections`] | optional | ignore |
    /// | [`Target`](crate::ie::Target) | [`Target`] | optional | reject |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Notification<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> Notification<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `Notification<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> Notification<'static> {
            Notification {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for Notification<'_> {
        const NAME: &'static str = "Notification";
    }
    impl<'a> Decode<'a> for Notification<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for Notification<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `SEQUENCE ::= SEQUENCE`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct AnonymousPrivateMessagePrivateIEs<'a> {
        pub id: PrivateIEID,
        pub criticality: Criticality,
        pub value: Octets<'a>,
    }
    impl<'a> AnonymousPrivateMessagePrivateIEs<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `AnonymousPrivateMessagePrivateIEs<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> AnonymousPrivateMessagePrivateIEs<'static> {
            AnonymousPrivateMessagePrivateIEs {
                id: self.id,
                criticality: self.criticality,
                value: self.value.into_owned(),
            }
        }
    }
    impl AsnType for AnonymousPrivateMessagePrivateIEs<'_> {
        const NAME: &'static str = "SEQUENCE";
    }
    impl<'a> Decode<'a> for AnonymousPrivateMessagePrivateIEs<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let id = PrivateIEID::decode(reader).map_err(in_field("id"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let value = reader.open_type().map_err(in_field("value"))?;
            Ok(Self {
                id,
                criticality,
                value,
            })
        }
    }
    impl Encode for AnonymousPrivateMessagePrivateIEs<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.id.encode(writer).map_err(in_field("id"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.value);
            Ok(())
        }
    }
    /// `PrivateMessagePrivateIEs ::= SEQUENCE (SIZE (1..65535)) OF AnonymousPrivateMessagePrivateIEs`.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct PrivateMessagePrivateIEs<'a>(pub Vec<AnonymousPrivateMessagePrivateIEs<'a>>);
    impl<'a> From<PrivateMessagePrivateIEs<'a>> for Vec<AnonymousPrivateMessagePrivateIEs<'a>> {
        #[inline]
        fn from(value: PrivateMessagePrivateIEs<'a>) -> Self {
            value.0
        }
    }
    impl<'a> PrivateMessagePrivateIEs<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `PrivateMessagePrivateIEs<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> PrivateMessagePrivateIEs<'static> {
            PrivateMessagePrivateIEs(self.0.into_iter().map(|item| item.into_owned()).collect())
        }
    }
    impl<'a> From<Vec<AnonymousPrivateMessagePrivateIEs<'a>>> for PrivateMessagePrivateIEs<'a> {
        fn from(value: Vec<AnonymousPrivateMessagePrivateIEs<'a>>) -> Self {
            Self(value)
        }
    }
    impl AsnType for PrivateMessagePrivateIEs<'_> {
        const NAME: &'static str = "PrivateMessagePrivateIEs";
    }
    impl<'a> Decode<'a> for PrivateMessagePrivateIEs<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(Self({
                let count = reader.size(1, 65535)?;
                let mut list = reader.list(count);
                for _ in 0..count {
                    list.push(AnonymousPrivateMessagePrivateIEs::decode(reader)?);
                }
                list
            }))
        }
    }
    impl Encode for PrivateMessagePrivateIEs<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.size(self.0.len(), 1, 65535)?;
            for item in self.0.iter() {
                item.encode(writer)?;
            }
            Ok(())
        }
    }
    /// `PrivateMessage ::= SEQUENCE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct PrivateMessage<'a> {
        pub private_ies: PrivateMessagePrivateIEs<'a>,
    }
    impl<'a> PrivateMessage<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `PrivateMessage<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> PrivateMessage<'static> {
            PrivateMessage {
                private_ies: self.private_ies.into_owned(),
            }
        }
    }
    impl AsnType for PrivateMessage<'_> {
        const NAME: &'static str = "PrivateMessage";
    }
    impl<'a> Decode<'a> for PrivateMessage<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let private_ies =
                PrivateMessagePrivateIEs::decode(reader).map_err(in_field("private_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { private_ies })
        }
    }
    impl Encode for PrivateMessage<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.private_ies
                .encode(writer)
                .map_err(in_field("private_ies"))?;
            Ok(())
        }
    }
    /// `ReleaseRequest ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`UE_Core_ID`](crate::ie::UE_Core_ID) | [`UECoreID`] | mandatory | reject |
    /// | [`UE_RAN_ID`](crate::ie::UE_RAN_ID) | [`UERANID`] | mandatory | reject |
    /// | [`Cause`](crate::ie::Cause) | [`Cause`] | mandatory | ignore |
    /// | [`NAS_PDU`](crate::ie::NAS_PDU) | [`NASPDU`] | optional | reject |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ReleaseRequest<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> ReleaseRequest<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ReleaseRequest<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ReleaseRequest<'static> {
            ReleaseRequest {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for ReleaseRequest<'_> {
        const NAME: &'static str = "ReleaseRequest";
    }
    impl<'a> Decode<'a> for ReleaseRequest<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for ReleaseRequest<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `ResetRequest ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`Cause`](crate::ie::Cause) | [`Cause`] | mandatory | ignore |
    /// | [`ResetType`](crate::ie::ResetType) | [`ResetType`] | mandatory | reject |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ResetRequest<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> ResetRequest<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ResetRequest<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ResetRequest<'static> {
            ResetRequest {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for ResetRequest<'_> {
        const NAME: &'static str = "ResetRequest";
    }
    impl<'a> Decode<'a> for ResetRequest<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for ResetRequest<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `ResetResponse ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`ConnectionListResAck`](crate::ie::ConnectionListResAck) | [`ConnectionListResAck`] | optional | ignore |
    /// | [`CriticalityDiagnostics`](crate::ie::CriticalityDiagnostics) | [`CriticalityDiagnostics`] | optional | ignore |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ResetResponse<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> ResetResponse<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `ResetResponse<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> ResetResponse<'static> {
            ResetResponse {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for ResetResponse<'_> {
        const NAME: &'static str = "ResetResponse";
    }
    impl<'a> Decode<'a> for ResetResponse<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for ResetResponse<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `SetupFailure ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`Cause`](crate::ie::Cause) | [`Cause`] | mandatory | ignore |
    /// | [`FailureTransfer`](crate::ie::FailureTransfer) | [`FailureTransfer`], in octets | optional | ignore |
    /// | [`CriticalityDiagnostics`](crate::ie::CriticalityDiagnostics) | [`CriticalityDiagnostics`] | optional | ignore |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SetupFailure<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> SetupFailure<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SetupFailure<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> SetupFailure<'static> {
            SetupFailure {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for SetupFailure<'_> {
        const NAME: &'static str = "SetupFailure";
    }
    impl<'a> Decode<'a> for SetupFailure<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for SetupFailure<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `SetupRequest ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`Areas`](crate::ie::Areas) | [`Areas`] | mandatory | reject |
    /// | [`NodeName`](crate::ie::NodeName) | [`NodeName`] | optional | ignore |
    /// | [`NodeID`](crate::ie::NodeID) | [`NodeID`] | optional | reject |
    /// | [`Items`](crate::ie::Items) | [`Items`] | optional | reject |
    /// | [`TransferList`](crate::ie::TransferList) | [`TransferList`] | optional | reject |
    /// | [`Container`](crate::ie::Container) | [`Container`] | optional | ignore |
    /// | [`SecurityKey`](crate::ie::SecurityKey) | [`SecurityKey`] | optional | reject |
    /// | [`Algorithms`](crate::ie::Algorithms) | [`Algorithms`] | optional | reject |
    /// | [`Counts`](crate::ie::Counts) | [`Counts`] | optional | ignore |
    /// | [`Tunnel`](crate::ie::Tunnel) | [`Tunnel`] | optional | ignore |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SetupRequest<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> SetupRequest<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SetupRequest<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> SetupRequest<'static> {
            SetupRequest {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for SetupRequest<'_> {
        const NAME: &'static str = "SetupRequest";
    }
    impl<'a> Decode<'a> for SetupRequest<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for SetupRequest<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
    /// `SetupResponse ::= SEQUENCE`, with an extension marker.
    ///
    /// | IE | Type | Presence | Criticality |
    /// | --- | --- | --- | --- |
    /// | [`NodeName`](crate::ie::NodeName) | [`NodeName`] | optional | ignore |
    /// | [`SecurityContext`](crate::ie::SecurityContext) | [`SecurityContext`] | conditional | reject |
    /// | [`SetupTransfer`](crate::ie::SetupTransfer) | [`SetupTransfer`], in octets | optional | ignore |
    /// | [`CriticalityDiagnostics`](crate::ie::CriticalityDiagnostics) | [`CriticalityDiagnostics`] | optional | ignore |
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SetupResponse<'a> {
        pub protocol_ies: ProtocolIEContainer<'a>,
    }
    impl<'a> SetupResponse<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SetupResponse<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        pub fn into_owned(self) -> SetupResponse<'static> {
            SetupResponse {
                protocol_ies: self.protocol_ies.into_owned(),
            }
        }
    }
    impl AsnType for SetupResponse<'_> {
        const NAME: &'static str = "SetupResponse";
    }
    impl<'a> Decode<'a> for SetupResponse<'a> {
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let present = reader.bits(1)?;
            let protocol_ies =
                ProtocolIEContainer::decode(reader).map_err(in_field("protocol_ies"))?;
            if present & 1 != 0 {
                reader.skip_additions()?;
            }
            Ok(Self { protocol_ies })
        }
    }
    impl Encode for SetupResponse<'_> {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.bits(0, 1)?;
            self.protocol_ies
                .encode(writer)
                .map_err(in_field("protocol_ies"))?;
            Ok(())
        }
        #[inline]
        fn room(&self) -> usize {
            self.protocol_ies.room()
        }
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]
pub mod toy_pdu_descriptions {
    use super::*;
    use alloc::borrow::Cow;
    use alloc::vec::Vec;
    use oxirush_aper::{
        AsnType, BitString, Bits, Decode, Encode, Error, ObjectIdentifier, Octets, Reader,
        UNBOUNDED, Writer, in_field,
    };
    impl core::fmt::Debug for InitiatingMessage<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let holds_key = oxirush_aper::protocol::holds_key::<crate::Toy>(
                oxirush_aper::Direction::Initiating,
                self.procedure_code.0,
            ) || oxirush_aper::protocol::holds_ie_of_key::<crate::Toy>(&self.value);
            let mut shown = formatter.debug_struct("InitiatingMessage");
            shown.field("procedure_code", &self.procedure_code);
            shown.field("criticality", &self.criticality);
            match holds_key {
                true => shown.field("value", &format_args!("{} octets", self.value.len())),
                false => shown.field("value", &self.value),
            };
            shown.finish()
        }
    }
    /// `InitiatingMessage ::= SEQUENCE`.
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct InitiatingMessage<'a> {
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Octets<'a>,
    }
    impl<'a> InitiatingMessage<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `InitiatingMessage<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> InitiatingMessage<'static> {
            InitiatingMessage {
                procedure_code: self.procedure_code,
                criticality: self.criticality,
                value: self.value.into_owned(),
            }
        }
    }
    impl AsnType for InitiatingMessage<'_> {
        const NAME: &'static str = "InitiatingMessage";
    }
    impl<'a> Decode<'a> for InitiatingMessage<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let procedure_code =
                ProcedureCode::decode(reader).map_err(in_field("procedure_code"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let value = reader.open_type().map_err(in_field("value"))?;
            Ok(Self {
                procedure_code,
                criticality,
                value,
            })
        }
    }
    impl Encode for InitiatingMessage<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.procedure_code
                .encode(writer)
                .map_err(in_field("procedure_code"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.value);
            Ok(())
        }
    }
    impl core::fmt::Debug for SuccessfulOutcome<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let holds_key = oxirush_aper::protocol::holds_key::<crate::Toy>(
                oxirush_aper::Direction::Successful,
                self.procedure_code.0,
            ) || oxirush_aper::protocol::holds_ie_of_key::<crate::Toy>(&self.value);
            let mut shown = formatter.debug_struct("SuccessfulOutcome");
            shown.field("procedure_code", &self.procedure_code);
            shown.field("criticality", &self.criticality);
            match holds_key {
                true => shown.field("value", &format_args!("{} octets", self.value.len())),
                false => shown.field("value", &self.value),
            };
            shown.finish()
        }
    }
    /// `SuccessfulOutcome ::= SEQUENCE`.
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct SuccessfulOutcome<'a> {
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Octets<'a>,
    }
    impl<'a> SuccessfulOutcome<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `SuccessfulOutcome<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> SuccessfulOutcome<'static> {
            SuccessfulOutcome {
                procedure_code: self.procedure_code,
                criticality: self.criticality,
                value: self.value.into_owned(),
            }
        }
    }
    impl AsnType for SuccessfulOutcome<'_> {
        const NAME: &'static str = "SuccessfulOutcome";
    }
    impl<'a> Decode<'a> for SuccessfulOutcome<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let procedure_code =
                ProcedureCode::decode(reader).map_err(in_field("procedure_code"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let value = reader.open_type().map_err(in_field("value"))?;
            Ok(Self {
                procedure_code,
                criticality,
                value,
            })
        }
    }
    impl Encode for SuccessfulOutcome<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.procedure_code
                .encode(writer)
                .map_err(in_field("procedure_code"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.value);
            Ok(())
        }
    }
    /// `TOY-PDU ::= CHOICE`, with an extension marker.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum TOYPDU<'a> {
        initiatingMessage(InitiatingMessage<'a>),
        successfulOutcome(SuccessfulOutcome<'a>),
        unsuccessfulOutcome(UnsuccessfulOutcome<'a>),
    }
    impl<'a> TOYPDU<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `TOYPDU<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> TOYPDU<'static> {
            match self {
                Self::initiatingMessage(value) => TOYPDU::initiatingMessage(value.into_owned()),
                Self::successfulOutcome(value) => TOYPDU::successfulOutcome(value.into_owned()),
                Self::unsuccessfulOutcome(value) => TOYPDU::unsuccessfulOutcome(value.into_owned()),
            }
        }
    }
    impl<'a> From<InitiatingMessage<'a>> for TOYPDU<'a> {
        fn from(value: InitiatingMessage<'a>) -> Self {
            Self::initiatingMessage(value)
        }
    }
    impl<'a> From<SuccessfulOutcome<'a>> for TOYPDU<'a> {
        fn from(value: SuccessfulOutcome<'a>) -> Self {
            Self::successfulOutcome(value)
        }
    }
    impl<'a> From<UnsuccessfulOutcome<'a>> for TOYPDU<'a> {
        fn from(value: UnsuccessfulOutcome<'a>) -> Self {
            Self::unsuccessfulOutcome(value)
        }
    }
    impl AsnType for TOYPDU<'_> {
        const NAME: &'static str = "TOY-PDU";
    }
    impl<'a> Decode<'a> for TOYPDU<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            Ok(match reader.index(3, 0, true)? {
                0 => Self::initiatingMessage(InitiatingMessage::decode(reader)?),
                1 => Self::successfulOutcome(SuccessfulOutcome::decode(reader)?),
                _ => Self::unsuccessfulOutcome(UnsuccessfulOutcome::decode(reader)?),
            })
        }
    }
    impl Encode for TOYPDU<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            match self {
                Self::initiatingMessage(value) => {
                    writer.index(0, 3, true)?;
                    value.encode(writer)?;
                }
                Self::successfulOutcome(value) => {
                    writer.index(1, 3, true)?;
                    value.encode(writer)?;
                }
                Self::unsuccessfulOutcome(value) => {
                    writer.index(2, 3, true)?;
                    value.encode(writer)?;
                }
            }
            Ok(())
        }
    }
    impl core::fmt::Debug for UnsuccessfulOutcome<'_> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let holds_key = oxirush_aper::protocol::holds_key::<crate::Toy>(
                oxirush_aper::Direction::Unsuccessful,
                self.procedure_code.0,
            ) || oxirush_aper::protocol::holds_ie_of_key::<crate::Toy>(&self.value);
            let mut shown = formatter.debug_struct("UnsuccessfulOutcome");
            shown.field("procedure_code", &self.procedure_code);
            shown.field("criticality", &self.criticality);
            match holds_key {
                true => shown.field("value", &format_args!("{} octets", self.value.len())),
                false => shown.field("value", &self.value),
            };
            shown.finish()
        }
    }
    /// `UnsuccessfulOutcome ::= SEQUENCE`.
    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct UnsuccessfulOutcome<'a> {
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Octets<'a>,
    }
    impl<'a> UnsuccessfulOutcome<'a> {
        /// The same value, which borrows nothing and is kept as long as it is needed: a `UnsuccessfulOutcome<'static>`, which is the type to write in a struct. What the value borrowed from the octets that it was decoded from is copied.
        #[doc(alias("to_owned", "owned", "keep"))]
        #[inline]
        pub fn into_owned(self) -> UnsuccessfulOutcome<'static> {
            UnsuccessfulOutcome {
                procedure_code: self.procedure_code,
                criticality: self.criticality,
                value: self.value.into_owned(),
            }
        }
    }
    impl AsnType for UnsuccessfulOutcome<'_> {
        const NAME: &'static str = "UnsuccessfulOutcome";
    }
    impl<'a> Decode<'a> for UnsuccessfulOutcome<'a> {
        #[inline]
        fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
            let procedure_code =
                ProcedureCode::decode(reader).map_err(in_field("procedure_code"))?;
            let criticality = Criticality::decode(reader).map_err(in_field("criticality"))?;
            let value = reader.open_type().map_err(in_field("value"))?;
            Ok(Self {
                procedure_code,
                criticality,
                value,
            })
        }
    }
    impl Encode for UnsuccessfulOutcome<'_> {
        #[inline]
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            self.procedure_code
                .encode(writer)
                .map_err(in_field("procedure_code"))?;
            self.criticality
                .encode(writer)
                .map_err(in_field("criticality"))?;
            writer.open_type(&self.value);
            Ok(())
        }
    }
}

// The names of the modules at the root.
pub use crate::registry::ToyPduKind;
pub use toy_common_data_types::*;
pub use toy_constants::*;
pub use toy_containers::*;
pub use toy_ies::*;
pub use toy_pdu_contents::*;
pub use toy_pdu_descriptions::*;
