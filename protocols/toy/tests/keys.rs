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

//! `Debug` prints no octet of a key, a `SecurityKey`: it shows the length, as does
//! every value that holds one. The octets of an IE and of a message whose type holds a
//! key, itself or in a value of its own, are shown by their length too. A tree is the
//! data of a message, and has the key.

use oxirush_toy::toy::*;
use oxirush_toy::{Criticality, Error, build_toy, extract_toy_ies};

/// A key of which every octet is `5a`, and another of `a5`.
const KEY: [u8; 32] = [0x5a; 32];
const NEXT: [u8; 32] = [0xa5; 32];

/// What `Debug` printed has no four octets of the key in hexadecimal, in either case,
/// nor as numbers.
fn has_no_key(printed: &str) -> bool {
    let lower = printed.to_ascii_lowercase();
    !["5a5a5a5a", "a5a5a5a5", "90, 90, 90", "165, 165, 165"]
        .iter()
        .any(|key| lower.contains(key))
}

/// A SETUP REQUEST with the key.
fn setup() -> Result<TOYPDU<'static>, Error> {
    let area = AreaItem {
        tac: TAC::from([0, 0, 1]),
        broadcast_plmns: BroadcastPLMNs(vec![PLMNIdentity::from([0x02, 0xf8, 0x39])]),
        ie_extension: None,
    };
    build_toy!(
        SetupRequest,
        Areas(Areas(vec![area])),
        SecurityKey(SecurityKey::from(KEY)),
    )
}

#[test]
fn debug_of_a_key_and_of_what_holds_one_shows_its_length() {
    let key = SecurityKey::from(KEY);
    assert_eq!(format!("{key:?}"), "SecurityKey(256 bits)");
    let context = SecurityContext {
        next_hop_chaining_count: 1,
        next_hop_nh: SecurityKey::from(NEXT),
        ie_extensions: None,
    };
    let printed = format!("{context:?}");
    assert!(has_no_key(&printed), "{printed}");
    assert!(
        printed.contains("next_hop_nh: SecurityKey(256 bits)"),
        "{printed}"
    );
    // The key is the value that it was, and compares as such.
    assert_eq!(key, SecurityKey::from(KEY));
    assert_ne!(key, SecurityKey::from(NEXT));
}

#[test]
fn debug_of_a_message_with_a_key_shows_the_length_of_its_octets() -> Result<(), Error> {
    let octets = setup()?.encode()?;
    assert!(hex::encode(&octets).contains(&"5a".repeat(32)));
    let pdu = TOYPDU::decode(&octets)?;
    let printed = format!("{pdu:?}");
    assert!(has_no_key(&printed), "{printed}");
    assert!(
        printed.contains(&format!("value: {} octets", octets.len() - 4)),
        "{printed}"
    );
    // The IDs and criticalities are visible, but open values show only lengths.
    let ies = pdu.protocol_ies()?;
    let printed = format!("{ies:?}");
    assert!(has_no_key(&printed), "{printed}");
    assert!(!printed.contains("02f839"));
    assert!(
        printed.contains("id: ProtocolIEID(21), criticality: Reject, value: 32 octets"),
        "{printed}"
    );
    // Its message, and the key that is read from it
    let message: SetupRequest = pdu.decode_value()?;
    let printed = format!("{message:?}");
    assert!(has_no_key(&printed), "{printed}");
    extract_toy_ies!(message, SetupRequest,
        req key: SecurityKey = SecurityKey(key) => key,
    );
    assert_eq!(format!("{key:?}"), "SecurityKey(256 bits)");
    assert_eq!(key, SecurityKey::from(KEY));
    Ok(())
}

#[test]
fn debug_of_a_message_with_a_value_that_holds_a_key_shows_no_key() -> Result<(), Error> {
    // A SETUP RESPONSE with the next key
    let context = SecurityContext {
        next_hop_chaining_count: 1,
        next_hop_nh: SecurityKey::from(NEXT),
        ie_extensions: None,
    };
    let pdu = build_toy!(SetupResponse, SecurityContext(context),)?;
    assert!(hex::encode(pdu.encode()?).contains(&"a5".repeat(32)));
    let printed = format!("{pdu:?} {:?}", pdu.protocol_ies()?);
    assert!(has_no_key(&printed), "{printed}");
    assert!(
        printed.contains("id: ProtocolIEID(33), criticality: Reject, value: 33 octets"),
        "{printed}"
    );
    Ok(())
}

/// A single container or an extension of `id` with these octets.
fn field(id: u16, value: &[u8]) -> ProtocolIEField<'static> {
    ProtocolIEField {
        id: ProtocolIEID(id),
        criticality: Criticality::Reject,
        value: value.to_vec().into(),
    }
}

/// A peer may send a key where the specification has none: as an item of a list, and as an
/// extension of an item, in a message whose object set has no key.
#[test]
fn debug_shows_no_key_inside_the_value_of_another_ie() -> Result<(), Error> {
    for id in [21, 33] {
        let extension = ProtocolExtensionField {
            id: ProtocolExtensionID(id),
            criticality: Criticality::Ignore,
            extension_value: KEY.to_vec().into(),
        };
        let extended = Item {
            item_id: 7,
            cause: None,
            ie_extensions: Some(ProtocolExtensionContainer(vec![extension])),
        };
        for item in [field(id, &KEY), field(23, &oxirush_toy::encode(&extended)?)] {
            let items = oxirush_toy::encode(&Items(vec![item]))?;
            let message = ReleaseRequest {
                protocol_ies: ProtocolIEContainer(vec![field(22, &items)]),
            };
            let pdu = TOYPDU::of_message(&message, Criticality::Reject)?;
            assert!(hex::encode(pdu.encode()?).contains(&"5a".repeat(32)));
            let printed = format!("{pdu:?} {message:?}");
            assert!(has_no_key(&printed), "{printed}");
        }
    }
    Ok(())
}

/// A reader and a writer are of the octets of any value.
#[test]
fn debug_of_a_reader_and_of_a_writer_shows_no_octet() {
    let mut octets = KEY.to_vec();
    let reader = oxirush_toy::aper::Reader::noting(&octets);
    let printed = format!("{reader:?}");
    assert!(has_no_key(&printed), "{printed}");
    let printed = format!("{:?}", oxirush_toy::aper::Writer::new(&mut octets));
    assert!(has_no_key(&printed), "{printed}");
}

#[test]
fn debug_shows_only_lengths_for_open_values_even_in_a_message_without_keys() -> Result<(), Error> {
    // A RELEASE REQUEST: its object set has no IE that holds a key
    let pdu = build_toy!(
        ReleaseRequest,
        UE_Core_ID(1u64),
        UE_RAN_ID(7u32),
        Cause(Cause::nas(CauseNas::normal_release)),
        NAS_PDU(vec![0x7e, 0x00, 0x5d]),
    )?;
    let printed = format!("{pdu:?}");
    assert!(!printed.contains("7e005d"));
    let fields = pdu.protocol_ies()?;
    let printed = format!("{fields:?}");
    assert!(!printed.contains("7e005d"));
    assert!(printed.contains("value: 4 octets"));
    assert_eq!(fields.0[3].value.as_slice(), [3, 0x7e, 0, 0x5d]);
    Ok(())
}

#[cfg(feature = "inspect")]
#[test]
fn a_tree_has_the_key() -> Result<(), Error> {
    let written = setup()?.to_tree().to_string().to_ascii_lowercase();
    assert!(written.contains(&"5a".repeat(32)), "{written}");
    Ok(())
}

/// What is written in the place of a key is not shown in a refusal, which still says
/// why.
#[cfg(feature = "inspect")]
#[test]
fn a_refusal_of_a_key_shows_nothing_of_what_is_written() {
    use oxirush_toy::tree;

    let key = "5a".repeat(32);
    let wrong = |value: tree::Value| {
        let tree = tree!({"message": "SetupRequest", "ies": [{"SecurityKey": value}]});
        TOYPDU::from_tree(&tree).unwrap_err().to_string()
    };
    for (written, why) in [
        (
            tree!({"key": key.clone()}),
            "expected a bit string of 256 bits in hexadecimal, found an object",
        ),
        (
            tree!(format!("{key}5")),
            "expected octets of two hexadecimal digits each, found a string of 65 characters",
        ),
        (
            tree!(key[..62].to_string()),
            "expected 32 octets for 256 bits, found 31",
        ),
    ] {
        let error = wrong(written);
        assert!(has_no_key(&error), "{error}");
        assert!(error.contains(why), "{error}");
    }
}

/// The octets of another message, or of a container, can have a key in them.
#[cfg(feature = "inspect")]
#[test]
fn a_refusal_of_octets_shows_nothing_of_what_is_written() {
    use oxirush_toy::tree;

    let octets = tree::Value::from(format!("{}zz", "5a".repeat(32)));
    for ie in [
        tree!({"NAS-PDU": &octets}),
        tree!({"NAS-PDU": {"octets": &octets}}),
        tree!({"Container": &octets, "criticality": "ignore"}),
        tree!({"Cause": {"octets": &octets}}),
        tree!({"60000": {"octets": &octets}, "criticality": "ignore"}),
    ] {
        let tree = tree!({"message": "ReleaseRequest", "ies": [ie.clone()]});
        let error = TOYPDU::from_tree(&tree).unwrap_err().to_string();
        assert!(has_no_key(&error), "{ie}: {error}");
        assert!(error.contains("of 66 characters"), "{ie}: {error}");
    }
}

#[test]
fn malformed_headers_and_private_fields_do_not_expose_open_values() {
    // The bytes resemble a nested IE with a spare criticality.
    let bytes = [0, 21, 0xc0, 4, 0x42, 0x42, 0x42, 0x42];
    let ie = field(123, &bytes);
    let private = AnonymousPrivateMessagePrivateIEs {
        id: PrivateIEID::local(123),
        criticality: Criticality::Ignore,
        value: bytes.to_vec().into(),
    };
    let message = InitiatingMessage {
        procedure_code: ProcedureCode(2),
        criticality: Criticality::Ignore,
        value: bytes.to_vec().into(),
    };
    for shown in [
        format!("{ie:?}"),
        format!("{private:#?}"),
        format!("{message:?}"),
        format!("{:?}", message.value),
    ] {
        assert!(!shown.contains("42424242"));
        assert!(!shown.contains("66, 66, 66, 66"));
        assert!(shown.contains("8 octets"));
    }
    assert_eq!(message.value.as_slice(), bytes);
}
