// Auto-generated from ASN.1 by the generator of oxirush-aper; do not edit.
pub(crate) use crate::registry::{
    IE_NAMES, IE_TYPES, ITEM_CRITICALITIES, MESSAGES, ie, ie_contents,
};
pub(crate) const PROTOCOL: &str = "TOY";
pub(crate) const ROOT: &str = "toy";
oxirush_aper::__transfers! {
    "failureTransfer" crate::toy::FailureTransfer;
    "setupTransfer" crate::toy::SetupTransfer;
}
oxirush_aper::__carried! {
    25 "ContainerBlob" crate::toy::ContainerBlob;
}
oxirush_aper::__extension_sets! {
    "AreaItem" [];
    "ConnectionItem" [];
    "ContainerBlob" [];
    "Counts" [];
    "CriticalityDiagnostics" [];
    "CriticalityDiagnosticsIEItem" [];
    "FailureTransfer" [];
    "GTPTunnel" [];
    "Item" [40 ignore optional, 48 ignore optional];
    "SecurityContext" [];
    "TransferItem" [40 ignore optional];
    "UEIDPair" [];
}
/// Each IE by the letters and the digits of its name, in lower case, as an index of `IE_NAMES`.
#[rustfmt::skip]
pub(crate) static IE_HASH: oxirush_aper::inspect::Hashed = oxirush_aper::inspect::Hashed {
    keys: &["uecoreid", "ueranid", "ueids", "cause", "criticalitydiagnostics", "nodename", "securitykey", "items", "item", "transferlist", "container", "areas", "algorithms", "counts", "tunnel", "naspdu", "transferkind", "nodeid", "securitycontext", "failuretransfer", "setuptransfer", "extensionindex", "extendedcause", "tagged", "connections", "resettype", "connectionlistresack", "connectionitem", "target", "nodenameutf8"],
    displacements: &[29, 0, 17, 2, 4, 15, 69, 1],
    slots: &[4, 16, 24, 11, 28, 1, 65535, 10, 17, 18, 13, 21, 23, 19, 6, 22, 5, 3, 65535, 20, 2, 29, 0, 8, 15, 65535, 9, 65535, 14, 12, 65535, 26, 7, 27, 25, 65535],
};
use oxirush_aper::UNBOUNDED;
#[allow(unused_imports)]
use oxirush_aper::inspect::Form;
#[allow(unused_imports)]
use oxirush_aper::inspect::schema::{Field as F, Kind as K, Member as M, Text, Type as T};
/// The types of the protocol, in the order of the names that ASN.1 gives them, which the walker of the trees reads: a type is named by its row.
#[rustfmt::skip]
pub(crate) static SCHEMA: &[T] = &[
/* 0 */ T { name: "Algorithms", rust: "Algorithms", kind: K::Alias { field: F::BitString(16, 16, true), form: None, secret: false } },
/* 1 */ T { name: "AreaItem", rust: "AreaItem", kind: K::Sequence { names: &["tAC", "broadcastPLMNs", "iE-Extension"], members: &[M { field: "tac", ty: F::Named(71), optional: false }, M { field: "broadcast_plmns", ty: F::Named(3), optional: false }, M { field: "ie_extension", ty: F::Named(51), optional: true }], extensible: true } },
/* 2 */ T { name: "Areas", rust: "Areas", kind: K::Alias { field: F::List(&F::Named(1), 1, 16), form: None, secret: false } },
/* 3 */ T { name: "BroadcastPLMNs", rust: "BroadcastPLMNs", kind: K::Alias { field: F::List(&F::Named(45), 1, 6), form: None, secret: false } },
/* 4 */ T { name: "Cause", rust: "Cause", kind: K::Choice { names: &["radioNetwork", "nas", "protocol", "misc", "choice-Extensions"], alternatives: &[F::Named(8), F::Named(6), F::Named(7), F::Named(5), F::Named(55)], root: 5, extensible: false } },
/* 5 */ T { name: "CauseMisc", rust: "CauseMisc", kind: K::Enumerated { names: &["control-processing-overload", "unspecified"], root: 2, extensible: true } },
/* 6 */ T { name: "CauseNas", rust: "CauseNas", kind: K::Enumerated { names: &["normal-release", "deregister", "unspecified"], root: 3, extensible: true } },
/* 7 */ T { name: "CauseProtocol", rust: "CauseProtocol", kind: K::Enumerated { names: &["transfer-syntax-error", "abstract-syntax-error-reject", "abstract-syntax-error-ignore-and-notify", "message-not-compatible-with-receiver-state", "semantic-error", "abstract-syntax-error-falsely-constructed-message", "unspecified"], root: 7, extensible: true } },
/* 8 */ T { name: "CauseRadioNetwork", rust: "CauseRadioNetwork", kind: K::Enumerated { names: &["unspecified", "user-inactivity", "release-due-to-ran-generated-reason"], root: 3, extensible: true } },
/* 9 */ T { name: "CellIdentity", rust: "CellIdentity", kind: K::Alias { field: F::Bits(28, 28), form: Some(Form::Number(28)), secret: false } },
/* 10 */ T { name: "Code", rust: "Code", kind: K::Alias { field: F::OctetArray(2), form: None, secret: false } },
/* 11 */ T { name: "ConnectionItem", rust: "ConnectionItem", kind: K::Sequence { names: &["uE-Core-ID", "uE-RAN-ID", "iE-Extensions"], members: &[M { field: "ue_core_id", ty: F::Named(82), optional: true }, M { field: "ue_ran_id", ty: F::Named(85), optional: true }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 12 */ T { name: "ConnectionListRes", rust: "ConnectionListRes", kind: K::Alias { field: F::List(&F::Named(55), 1, 16), form: None, secret: false } },
/* 13 */ T { name: "ConnectionListResAck", rust: "ConnectionListResAck", kind: K::Alias { field: F::List(&F::Named(55), 1, 16), form: None, secret: false } },
/* 14 */ T { name: "Connections", rust: "Connections", kind: K::Alias { field: F::List(&F::Named(11), 1, 65536), form: None, secret: false } },
/* 15 */ T { name: "Container", rust: "Container", kind: K::Alias { field: F::Octets(0, UNBOUNDED, false), form: None, secret: false } },
/* 16 */ T { name: "ContainerBlob", rust: "ContainerBlob", kind: K::Sequence { names: &["tAC", "nodeName", "message", "kinds", "mixed", "iE-Extensions"], members: &[M { field: "tac", ty: F::Named(71), optional: false }, M { field: "node_name", ty: F::Named(41), optional: true }, M { field: "message", ty: F::Octets(1, 9600, false), optional: true }, M { field: "kinds", ty: F::Named(35), optional: true }, M { field: "mixed", ty: F::Named(37), optional: true }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 17 */ T { name: "CoreID", rust: "CoreID", kind: K::Alias { field: F::Named(82), form: None, secret: false } },
/* 18 */ T { name: "Counts", rust: "Counts", kind: K::Sequence { names: &["countUL", "counts", "countDL", "iE-Extensions"], members: &[M { field: "count_ul", ty: F::Unsigned(0, 18446744073709551615, false), optional: false }, M { field: "counts", ty: F::Unsigned(0, 255, false), optional: true }, M { field: "count_dl", ty: F::Unsigned(0, 4000000000000, true), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 19 */ T { name: "Criticality", rust: "Criticality", kind: K::Enumerated { names: &["reject", "ignore", "notify"], root: 3, extensible: false } },
/* 20 */ T { name: "CriticalityDiagnostics", rust: "CriticalityDiagnostics", kind: K::Sequence { names: &["procedureCode", "triggeringMessage", "procedureCriticality", "iEsCriticalityDiagnostics", "iE-Extensions"], members: &[M { field: "procedure_code", ty: F::Named(50), optional: true }, M { field: "triggering_message", ty: F::Named(79), optional: true }, M { field: "procedure_criticality", ty: F::Named(19), optional: true }, M { field: "ies_criticality_diagnostics", ty: F::Named(22), optional: true }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 21 */ T { name: "CriticalityDiagnostics-IE-Item", rust: "CriticalityDiagnosticsIEItem", kind: K::Sequence { names: &["iECriticality", "iE-ID", "typeOfError", "iE-Extensions"], members: &[M { field: "ie_criticality", ty: F::Named(19), optional: false }, M { field: "ie_id", ty: F::Named(56), optional: false }, M { field: "type_of_error", ty: F::Named(81), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 22 */ T { name: "CriticalityDiagnostics-IE-List", rust: "CriticalityDiagnosticsIEList", kind: K::Alias { field: F::List(&F::Named(21), 1, 256), form: None, secret: false } },
/* 23 */ T { name: "ErrorIndication", rust: "ErrorIndication", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 24 */ T { name: "ExtendedCause", rust: "ExtendedCause", kind: K::Enumerated { names: &["congestion", "overload"], root: 2, extensible: true } },
/* 25 */ T { name: "FailureTransfer", rust: "FailureTransfer", kind: K::Sequence { names: &["cause", "iE-Extensions"], members: &[M { field: "cause", ty: F::Named(4), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 26 */ T { name: "GTP-TEID", rust: "GTPTEID", kind: K::Alias { field: F::OctetArray(4), form: Some(Form::Number(32)), secret: false } },
/* 27 */ T { name: "GTPTunnel", rust: "GTPTunnel", kind: K::Sequence { names: &["transportLayerAddress", "gTP-TEID", "iE-Extensions"], members: &[M { field: "transport_layer_address", ty: F::Named(78), optional: false }, M { field: "gtp_teid", ty: F::Named(26), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 28 */ T { name: "IMSI", rust: "IMSI", kind: K::Alias { field: F::Octets(3, 8, false), form: Some(Form::Digits), secret: false } },
/* 29 */ T { name: "IndexOfItem", rust: "IndexOfItem", kind: K::Alias { field: F::Unsigned(1, 8, true), form: None, secret: false } },
/* 30 */ T { name: "IndexOfTransfer", rust: "IndexOfTransfer", kind: K::Alias { field: F::Unsigned(1, 4, true), form: None, secret: false } },
/* 31 */ T { name: "InitiatingMessage", rust: "InitiatingMessage", kind: K::Sequence { names: &["procedureCode", "criticality", "value"], members: &[M { field: "procedure_code", ty: F::Named(50), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "value", ty: F::Open, optional: false }], extensible: false } },
/* 32 */ T { name: "Item", rust: "Item", kind: K::Sequence { names: &["item-ID", "cause", "iE-Extensions"], members: &[M { field: "item_id", ty: F::Unsigned(0, 255, false), optional: false }, M { field: "cause", ty: F::Named(4), optional: true }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 33 */ T { name: "Items", rust: "Items", kind: K::Alias { field: F::List(&F::Named(55), 1, 16), form: None, secret: false } },
/* 34 */ T { name: "KindOfTransfer", rust: "KindOfTransfer", kind: K::Alias { field: F::Named(76), form: None, secret: false } },
/* 35 */ T { name: "Kinds", rust: "Kinds", kind: K::Sequence { names: &["first", "second"], members: &[M { field: "first", ty: F::Named(76), optional: false }, M { field: "second", ty: F::Named(34), optional: false }], extensible: false } },
/* 36 */ T { name: "Level", rust: "Level", kind: K::Enumerated { names: &["low", "high", "top"], root: 2, extensible: true } },
/* 37 */ T { name: "Mixed", rust: "Mixed", kind: K::Sequence { names: &["kind", "cause"], members: &[M { field: "kind", ty: F::Named(76), optional: false }, M { field: "cause", ty: F::Named(6), optional: false }], extensible: false } },
/* 38 */ T { name: "Mode", rust: "Mode", kind: K::Choice { names: &["first", "second", "third"], alternatives: &[F::Unsigned(0, 7, false), F::Null, F::Boolean], root: 2, extensible: true } },
/* 39 */ T { name: "NAS-PDU", rust: "NASPDU", kind: K::Alias { field: F::Octets(0, UNBOUNDED, false), form: None, secret: false } },
/* 40 */ T { name: "NodeID", rust: "NodeID", kind: K::Choice { names: &["macro-NodeID", "home-NodeID", "unassigned", "choice-extension"], alternatives: &[F::Bits(20, 20), F::Bits(28, 28), F::Null, F::Named(55)], root: 4, extensible: false } },
/* 41 */ T { name: "NodeName", rust: "NodeName", kind: K::Alias { field: F::Text(Text::Printable, 1, 150, true), form: None, secret: false } },
/* 42 */ T { name: "NodeNameUtf8", rust: "NodeNameUtf8", kind: K::Alias { field: F::Text(Text::Utf8, 1, 150, true), form: None, secret: false } },
/* 43 */ T { name: "Notification", rust: "Notification", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 44 */ T { name: "OCTET STRING", rust: "Octets", kind: K::Alias { field: F::Octets(0, UNBOUNDED, false), form: None, secret: false } },
/* 45 */ T { name: "PLMNIdentity", rust: "PLMNIdentity", kind: K::Alias { field: F::OctetArray(3), form: Some(Form::Plmn), secret: false } },
/* 46 */ T { name: "Presence", rust: "Presence", kind: K::Enumerated { names: &["optional", "conditional", "mandatory"], root: 3, extensible: false } },
/* 47 */ T { name: "PrivateIE-ID", rust: "PrivateIEID", kind: K::Choice { names: &["local", "global"], alternatives: &[F::Unsigned(0, 65535, false), F::ObjectIdentifier], root: 2, extensible: false } },
/* 48 */ T { name: "PrivateMessage", rust: "PrivateMessage", kind: K::Sequence { names: &["privateIEs"], members: &[M { field: "private_ies", ty: F::Named(49), optional: false }], extensible: true } },
/* 49 */ T { name: "PrivateMessagePrivateIEs", rust: "PrivateMessagePrivateIEs", kind: K::Alias { field: F::List(&F::Named(63), 1, 65535), form: None, secret: false } },
/* 50 */ T { name: "ProcedureCode", rust: "ProcedureCode", kind: K::Alias { field: F::Unsigned(0, 255, false), form: None, secret: false } },
/* 51 */ T { name: "ProtocolExtensionContainer", rust: "ProtocolExtensionContainer", kind: K::Alias { field: F::List(&F::Named(52), 1, 65535), form: None, secret: false } },
/* 52 */ T { name: "ProtocolExtensionField", rust: "ProtocolExtensionField", kind: K::Sequence { names: &["id", "criticality", "extensionValue"], members: &[M { field: "id", ty: F::Named(53), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "extension_value", ty: F::Open, optional: false }], extensible: false } },
/* 53 */ T { name: "ProtocolExtensionID", rust: "ProtocolExtensionID", kind: K::Alias { field: F::Unsigned(0, 65535, false), form: None, secret: false } },
/* 54 */ T { name: "ProtocolIE-Container", rust: "ProtocolIEContainer", kind: K::Alias { field: F::List(&F::Named(55), 0, 65535), form: None, secret: false } },
/* 55 */ T { name: "ProtocolIE-Field", rust: "ProtocolIEField", kind: K::Sequence { names: &["id", "criticality", "value"], members: &[M { field: "id", ty: F::Named(56), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "value", ty: F::Open, optional: false }], extensible: false } },
/* 56 */ T { name: "ProtocolIE-ID", rust: "ProtocolIEID", kind: K::Alias { field: F::Unsigned(0, 65535, false), form: None, secret: false } },
/* 57 */ T { name: "RAC", rust: "RAC", kind: K::Alias { field: F::OctetArray(1), form: Some(Form::Number(8)), secret: false } },
/* 58 */ T { name: "ReleaseRequest", rust: "ReleaseRequest", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 59 */ T { name: "ResetAll", rust: "ResetAll", kind: K::Enumerated { names: &["reset-all"], root: 1, extensible: true } },
/* 60 */ T { name: "ResetRequest", rust: "ResetRequest", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 61 */ T { name: "ResetResponse", rust: "ResetResponse", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 62 */ T { name: "ResetType", rust: "ResetType", kind: K::Choice { names: &["all", "partOfInterface", "choice-Extensions"], alternatives: &[F::Named(59), F::Named(12), F::Named(55)], root: 3, extensible: false } },
/* 63 */ T { name: "SEQUENCE", rust: "AnonymousPrivateMessagePrivateIEs", kind: K::Sequence { names: &["id", "criticality", "value"], members: &[M { field: "id", ty: F::Named(47), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "value", ty: F::Open, optional: false }], extensible: false } },
/* 64 */ T { name: "SecurityContext", rust: "SecurityContext", kind: K::Sequence { names: &["nextHopChainingCount", "nextHopNH", "iE-Extensions"], members: &[M { field: "next_hop_chaining_count", ty: F::Unsigned(0, 7, false), optional: false }, M { field: "next_hop_nh", ty: F::Named(65), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 65 */ T { name: "SecurityKey", rust: "SecurityKey", kind: K::Alias { field: F::BitString(256, 256, false), form: None, secret: true } },
/* 66 */ T { name: "SetupFailure", rust: "SetupFailure", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 67 */ T { name: "SetupRequest", rust: "SetupRequest", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 68 */ T { name: "SetupResponse", rust: "SetupResponse", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 69 */ T { name: "SetupTransfer", rust: "SetupTransfer", kind: K::Sequence { names: &["protocolIEs"], members: &[M { field: "protocol_ies", ty: F::Named(54), optional: false }], extensible: true } },
/* 70 */ T { name: "SuccessfulOutcome", rust: "SuccessfulOutcome", kind: K::Sequence { names: &["procedureCode", "criticality", "value"], members: &[M { field: "procedure_code", ty: F::Named(50), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "value", ty: F::Open, optional: false }], extensible: false } },
/* 71 */ T { name: "TAC", rust: "TAC", kind: K::Alias { field: F::OctetArray(3), form: Some(Form::Number(24)), secret: false } },
/* 72 */ T { name: "TOY-PDU", rust: "TOYPDU", kind: K::Choice { names: &["initiatingMessage", "successfulOutcome", "unsuccessfulOutcome"], alternatives: &[F::Named(31), F::Named(70), F::Named(86)], root: 3, extensible: true } },
/* 73 */ T { name: "Tagged", rust: "Tagged", kind: K::Sequence { names: &["flag", "rac", "code", "cell", "level", "mode", "octet", "maybe", "some"], members: &[M { field: "flag", ty: F::Boolean, optional: false }, M { field: "rac", ty: F::Named(57), optional: false }, M { field: "code", ty: F::Named(10), optional: false }, M { field: "cell", ty: F::Named(9), optional: false }, M { field: "level", ty: F::Named(36), optional: false }, M { field: "mode", ty: F::Named(38), optional: false }, M { field: "octet", ty: F::Bits(8, 8), optional: false }, M { field: "maybe", ty: F::Bits(8, 8), optional: true }, M { field: "some", ty: F::Bits(1, 16), optional: false }], extensible: false } },
/* 74 */ T { name: "Target", rust: "Target", kind: K::Choice { names: &["node", "uE-ID-pair", "tunnel", "target-Extension"], alternatives: &[F::Named(40), F::Named(83), F::Named(80), F::Named(55)], root: 1, extensible: true } },
/* 75 */ T { name: "TransferItem", rust: "TransferItem", kind: K::Sequence { names: &["transfer-ID", "setupTransfer", "failureTransfer", "iE-Extensions"], members: &[M { field: "transfer_id", ty: F::Unsigned(0, 255, false), optional: false }, M { field: "setup_transfer", ty: F::Octets(0, UNBOUNDED, false), optional: false }, M { field: "failure_transfer", ty: F::Octets(0, UNBOUNDED, false), optional: true }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 76 */ T { name: "TransferKind", rust: "TransferKind", kind: K::Enumerated { names: &["ipv4", "ipv6", "ipv4v6"], root: 2, extensible: true } },
/* 77 */ T { name: "TransferList", rust: "TransferList", kind: K::Alias { field: F::List(&F::Named(75), 1, 8), form: None, secret: false } },
/* 78 */ T { name: "TransportLayerAddress", rust: "TransportLayerAddress", kind: K::Alias { field: F::BitString(1, 160, true), form: Some(Form::Address), secret: false } },
/* 79 */ T { name: "TriggeringMessage", rust: "TriggeringMessage", kind: K::Enumerated { names: &["initiating-message", "successful-outcome", "unsuccessful-outcome"], root: 3, extensible: false } },
/* 80 */ T { name: "Tunnel", rust: "Tunnel", kind: K::Choice { names: &["gTPTunnel", "unassigned", "choice-Extensions"], alternatives: &[F::Named(27), F::Null, F::Named(55)], root: 3, extensible: false } },
/* 81 */ T { name: "TypeOfError", rust: "TypeOfError", kind: K::Enumerated { names: &["not-understood", "missing"], root: 2, extensible: true } },
/* 82 */ T { name: "UE-Core-ID", rust: "UECoreID", kind: K::Alias { field: F::Unsigned(0, 1099511627775, false), form: None, secret: false } },
/* 83 */ T { name: "UE-ID-pair", rust: "UEIDPair", kind: K::Sequence { names: &["uE-Core-ID", "uE-RAN-ID", "iE-Extensions"], members: &[M { field: "ue_core_id", ty: F::Named(82), optional: false }, M { field: "ue_ran_id", ty: F::Named(85), optional: false }, M { field: "ie_extensions", ty: F::Named(51), optional: true }], extensible: true } },
/* 84 */ T { name: "UE-IDs", rust: "UEIDs", kind: K::Choice { names: &["uE-ID-pair", "uE-Core-ID", "choice-Extensions"], alternatives: &[F::Named(83), F::Named(82), F::Named(55)], root: 3, extensible: false } },
/* 85 */ T { name: "UE-RAN-ID", rust: "UERANID", kind: K::Alias { field: F::Unsigned(0, 4294967295, false), form: None, secret: false } },
/* 86 */ T { name: "UnsuccessfulOutcome", rust: "UnsuccessfulOutcome", kind: K::Sequence { names: &["procedureCode", "criticality", "value"], members: &[M { field: "procedure_code", ty: F::Named(50), optional: false }, M { field: "criticality", ty: F::Named(19), optional: false }, M { field: "value", ty: F::Open, optional: false }], extensible: false } },
];
/// Each type of `SCHEMA` by its name in the bindings, as its row.
#[rustfmt::skip]
pub(crate) static TYPE_HASH: oxirush_aper::inspect::Hashed = oxirush_aper::inspect::Hashed {
    keys: &["Algorithms", "AreaItem", "Areas", "BroadcastPLMNs", "Cause", "CauseMisc", "CauseNas", "CauseProtocol", "CauseRadioNetwork", "CellIdentity", "Code", "ConnectionItem", "ConnectionListRes", "ConnectionListResAck", "Connections", "Container", "ContainerBlob", "CoreID", "Counts", "Criticality", "CriticalityDiagnostics", "CriticalityDiagnosticsIEItem", "CriticalityDiagnosticsIEList", "ErrorIndication", "ExtendedCause", "FailureTransfer", "GTPTEID", "GTPTunnel", "IMSI", "IndexOfItem", "IndexOfTransfer", "InitiatingMessage", "Item", "Items", "KindOfTransfer", "Kinds", "Level", "Mixed", "Mode", "NASPDU", "NodeID", "NodeName", "NodeNameUtf8", "Notification", "Octets", "PLMNIdentity", "Presence", "PrivateIEID", "PrivateMessage", "PrivateMessagePrivateIEs", "ProcedureCode", "ProtocolExtensionContainer", "ProtocolExtensionField", "ProtocolExtensionID", "ProtocolIEContainer", "ProtocolIEField", "ProtocolIEID", "RAC", "ReleaseRequest", "ResetAll", "ResetRequest", "ResetResponse", "ResetType", "AnonymousPrivateMessagePrivateIEs", "SecurityContext", "SecurityKey", "SetupFailure", "SetupRequest", "SetupResponse", "SetupTransfer", "SuccessfulOutcome", "TAC", "TOYPDU", "Tagged", "Target", "TransferItem", "TransferKind", "TransferList", "TransportLayerAddress", "TriggeringMessage", "Tunnel", "TypeOfError", "UECoreID", "UEIDPair", "UEIDs", "UERANID", "UnsuccessfulOutcome"],
    displacements: &[9, 0, 1, 3, 0, 6, 2, 0, 7, 18, 23, 35, 0, 14, 3, 0, 4, 7, 22, 13, 1, 59],
    slots: &[35, 71, 65535, 2, 19, 3, 65, 0, 82, 29, 86, 25, 7, 17, 11, 53, 65535, 63, 65535, 34, 65535, 37, 27, 83, 28, 31, 76, 8, 65535, 49, 36, 75, 46, 40, 54, 52, 4, 65535, 38, 81, 70, 1, 65535, 39, 5, 65535, 59, 65535, 60, 65535, 65535, 55, 10, 67, 44, 69, 15, 65535, 51, 74, 65535, 72, 58, 16, 45, 50, 6, 65535, 65535, 61, 57, 14, 65535, 85, 64, 43, 77, 66, 42, 80, 12, 33, 24, 30, 62, 56, 73, 78, 20, 48, 13, 18, 65535, 41, 32, 84, 68, 23, 47, 79, 22, 21, 9, 26],
};
