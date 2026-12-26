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

//! The lists of single containers, whose items are each an IE of their own: made of their
//! items, read, and compared by `check()` with what the ASN.1 assigns the items.
//!
//! `ConnectionItem` has the criticality `reject` in a RESET REQUEST, whose list is an
//! alternative of the CHOICE of its ResetType, and `ignore` in a RESET RESPONSE, as the
//! `UE-associatedLogicalS1-ConnectionItem` of S1AP has.

use oxirush_toy::toy::*;
use oxirush_toy::{Criticality, Deviation, Error, ErrorKind, Fault, Ie, Octets, build_toy, ie};

/// The identifiers of the IEs of these tests.
const ITEM: u16 = 23;
const RESET_TYPE: u16 = 44;
const RESPONSE_LIST: u16 = 45;
const CONNECTION: u16 = 46;

fn item(id: u8) -> Item {
    Item {
        item_id: id,
        cause: None,
        ie_extensions: None,
    }
}

fn connection(id: u32) -> ConnectionItem {
    ConnectionItem {
        ue_core_id: None,
        ue_ran_id: Some(UERANID(id)),
        ie_extensions: None,
    }
}

/// A single container of these octets.
fn single(id: u16, criticality: Criticality, value: &[u8]) -> ProtocolIEField<'static> {
    ProtocolIEField {
        id: ProtocolIEID(id),
        criticality,
        value: Octets::owned(value.to_vec()),
    }
}

/// A SETUP REQUEST of its Areas and of these Items.
fn setup(items: Items<'_>) -> Result<TOYPDU<'static>, Error> {
    let area = AreaItem {
        tac: TAC([0, 0, 1]),
        broadcast_plmns: BroadcastPLMNs(vec![PLMNIdentity([0x02, 0xf8, 0x39])]),
        ie_extension: None,
    };
    build_toy!(SetupRequest, Areas(Areas(vec![area])), Items(items),)
}

/// A RESET REQUEST of these connections.
fn reset(connections: ConnectionListRes<'_>) -> Result<TOYPDU<'static>, Error> {
    build_toy!(
        ResetRequest,
        Cause(Cause::misc(CauseMisc::unspecified)),
        ResetType(ResetType::partOfInterface(connections)),
    )
}

/// What `check()` of the PDU reports, which is the same after its octets are decoded. Here all
/// of it is of the values of IEs: `check_structure()` decodes none, and reports nothing.
fn checked(pdu: &TOYPDU<'_>) -> Vec<Deviation> {
    let deviations = pdu.check().unwrap();
    let octets = pdu.encode().unwrap();
    assert_eq!(
        TOYPDU::decode(&octets).unwrap().check().unwrap(),
        deviations
    );
    assert_eq!(pdu.check_structure().unwrap(), []);
    deviations
}

#[test]
fn a_list_gives_its_items_their_identifier_and_the_criticality_of_the_list() -> Result<(), Error> {
    let items = Items::from_items([item(1), item(2)])?;
    let entries: Vec<_> = items.0.iter().map(|ie| (ie.id.0, ie.criticality)).collect();
    assert_eq!(entries, [(ITEM, Criticality::Reject); 2]);
    assert_eq!(
        items.items().collect::<Result<Vec<_>, _>>()?,
        [item(1), item(2)]
    );
    let pdu = setup(items)?;
    assert_eq!(checked(&pdu), []);
    let read: Vec<_> = pdu.items::<ie::Items>().collect::<Result<_, _>>()?;
    assert_eq!(read, [item(1), item(2)]);

    // The same IE has another criticality in each of its two lists.
    let request = ConnectionListRes::from_items([connection(7)])?;
    let entry = &request.0[0];
    assert_eq!(
        (entry.id.0, entry.criticality),
        (CONNECTION, Criticality::Reject)
    );
    let response = ConnectionListResAck::from_items([connection(7)])?;
    let entry = &response.0[0];
    assert_eq!(
        (entry.id.0, entry.criticality),
        (CONNECTION, Criticality::Ignore)
    );
    assert_eq!(checked(&reset(request)?), []);
    let response = build_toy!(ResetResponse, ConnectionListResAck(response),)?;
    assert_eq!(checked(&response), []);
    Ok(())
}

#[test]
fn an_item_that_does_not_encode_is_named_with_its_place() {
    // An UE-Core-ID of more than 40 bits.
    let wrong = ConnectionItem {
        ue_core_id: Some(UECoreID(1 << 40)),
        ..connection(7)
    };
    let error = ConnectionListRes::from_items([connection(1), wrong]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Encode);
    assert_eq!(
        error.to_string(),
        "the item 1 of this ConnectionListRes does not encode: 1099511627776 is outside its \
         constraint (0..1099511627775), in its field `ue_core_id`"
    );
}

#[test]
fn check_reports_an_item_of_another_criticality() -> Result<(), Error> {
    let first = ie::Item::field(Criticality::Reject, item(1))?;
    let second = ie::Item::field(Criticality::Ignore, item(2))?;
    let pdu = setup(Items(vec![first, second]))?;
    let deviations = checked(&pdu);
    let wrong = Deviation::IeCriticality {
        id: ITEM,
        name: "Item",
        position: 1,
        criticality: Criticality::Ignore,
        assigned: Criticality::Reject,
    };
    assert_eq!(
        deviations,
        [Deviation::InList {
            list: "Items",
            ie: Some((22, "Items", 1)),
            item: Box::new(wrong),
        }]
    );
    assert_eq!(
        deviations[0].to_string(),
        "in the Items (IE 22), at position 1: the criticality of Item (IE 23), at \
         position 1, is ignore, and the list assigns it reject"
    );
    // A receiver reads the item and answers nothing for it.
    assert_eq!(
        (deviations[0].cause(), deviations[0].rejects()),
        (None, false)
    );
    assert_eq!(pdu.items::<ie::Items>().filter(Result::is_ok).count(), 2);
    Ok(())
}

/// The list of a RESET REQUEST is the value of no IE: it is an alternative of ResetType.
#[test]
fn check_looks_at_a_list_inside_the_value_of_an_ie() -> Result<(), Error> {
    let entry = ie::ConnectionItem::field(Criticality::Ignore, connection(7))?;
    let pdu = reset(ConnectionListRes(vec![entry]))?;
    let deviations = checked(&pdu);
    let [Deviation::InList { list, ie, item }] = &deviations[..] else {
        panic!("{deviations:?}");
    };
    assert_eq!(*list, "ConnectionListRes");
    assert_eq!(*ie, Some((RESET_TYPE, "ResetType", 1)));
    assert!(matches!(**item, Deviation::IeCriticality { .. }));
    // And the criticality of the request is wrong in the response.
    let entry = ie::ConnectionItem::field(Criticality::Reject, connection(7))?;
    let list = ConnectionListResAck(vec![entry]);
    let pdu = build_toy!(ResetResponse, ConnectionListResAck(list),)?;
    let deviations = checked(&pdu);
    assert_eq!(
        deviations[0].to_string(),
        "in the ConnectionListResAck (IE 45), at position 0: the \
         criticality of ConnectionItem (IE 46), at position 0, is reject, and the list \
         assigns it ignore"
    );
    Ok(())
}

/// A single container of an IE that the list does not have: `check()` reports it, and the
/// readers do what clause 10.3.4.2 has a receiver do by the criticality that it has.
#[test]
fn an_item_of_another_ie_is_an_error_when_it_came_as_reject() -> Result<(), Error> {
    for criticality in Criticality::ALL {
        let good = ie::Item::field(Criticality::Reject, item(1))?;
        let other = single(60_000, criticality, &[0x00]);
        let last = ie::Item::field(Criticality::Reject, item(3))?;
        let items = Items(vec![good, other, last]);
        let of_the_type: Vec<_> = items.items().collect();
        let pdu = setup(items.clone())?;
        let read: Vec<_> = pdu.items::<ie::Items>().collect();
        assert_eq!(read, of_the_type);
        let message: SetupRequest = pdu.decode_value()?;
        let of_the_message: Vec<_> = message.items::<ie::Items>().collect();
        assert_eq!(read, of_the_message);

        let deviations = checked(&pdu);
        assert_eq!(
            deviations[0].to_string(),
            "in the Items (IE 22), at position 1: IE 60000, at position 1, is not an \
             IE of the list, nor of the protocol"
        );
        assert_eq!(deviations.len(), 1);
        assert_eq!(deviations[0].ie(), Some((60_000, criticality)));
        assert_eq!(
            deviations[0].type_of_error(),
            Some(TypeOfError::not_understood)
        );
        assert_eq!(deviations[0].rejects(), criticality == Criticality::Reject);
        let reported = criticality != Criticality::Ignore;
        assert_eq!(deviations[0].diagnostics_item().is_some(), reported);
        assert_eq!(deviations[0].cause().is_some(), reported);

        if criticality != Criticality::Reject {
            assert_eq!(read, [Ok(item(1)), Ok(item(3))]);
            continue;
        }
        // The walk goes on after the error, which is told as `check()` tells it.
        assert_eq!((&read[0], &read[2]), (&Ok(item(1)), &Ok(item(3))));
        assert_eq!(read.len(), 3);
        let error = read[1].clone().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::UnexpectedIe);
        assert_eq!(
            error.to_string(),
            "this Items has the IE 60000, which is not one of its items and has the \
             criticality reject"
        );
        assert_eq!(Deviation::of(&error), Some(deviations[0].clone()));
        // A list that is read alone does not know its IE.
        let alone = items.items().nth(1).unwrap().unwrap_err();
        let Some(Deviation::InList { ie: None, item, .. }) = Deviation::of(&alone) else {
            panic!("{alone}");
        };
        assert!(matches!(*item, Deviation::UnexpectedIe { position: 1, .. }));
        assert_eq!(
            Deviation::of(&alone).unwrap().to_string(),
            "in the Items: IE 60000, at position 1, is not an IE of the list, nor of the \
             protocol"
        );
    }
    Ok(())
}

/// The value of each item is checked as the value of an IE of the message is.
#[test]
fn check_decodes_the_items_of_a_list() -> Result<(), Error> {
    // No octet of the item, then an item whose padding has a bit that is one.
    let ended = single(ITEM, Criticality::Reject, &[]);
    let mut octets = oxirush_toy::encode(&item(2))?;
    assert_eq!(octets, [0x00, 0x02]);
    octets[0] |= 1;
    let padded = single(ITEM, Criticality::Reject, &octets);
    let pdu = setup(Items(vec![ended, padded]))?;
    let deviations = checked(&pdu);
    let [
        Deviation::InList { item: ended, .. },
        Deviation::InList { item: padded, .. },
    ] = &deviations[..]
    else {
        panic!("{deviations:?}");
    };
    let error = pdu.items::<ie::Items>().next().unwrap().unwrap_err();
    assert_eq!(Deviation::of(&error).as_ref(), Some(&deviations[0]));
    assert!(matches!(
        **ended,
        Deviation::UndecodableIe { position: 0, .. }
    ));
    assert_eq!(
        deviations[0].cause(),
        Some(CauseProtocol::transfer_syntax_error)
    );
    let Deviation::NotCanonical { ie, fault, .. } = &**padded else {
        panic!("{padded:?}");
    };
    assert_eq!((*ie, *fault), (Some((ITEM, "Item", 1)), Fault::Padding));
    Ok(())
}

/// A RESET REQUEST that a fuzzer made: its list has an item with no octets and an item of
/// another IE, and octets follow the list.
#[test]
fn check_structure_reports_nothing_of_a_list() -> Result<(), Error> {
    let fuzzed = include_str!("fixtures/fuzzed.tsv");
    let name = "fuzzing-of-0.5.0/crash-884158d4\t";
    let hex = fuzzed.lines().find_map(|line| line.strip_prefix(name));
    let hex = hex.unwrap().as_bytes().chunks(2);
    let octets: Vec<u8> = hex
        .map(|octet| u8::from_str_radix(std::str::from_utf8(octet).unwrap(), 16).unwrap())
        .collect();
    let deviations = checked(&TOYPDU::decode(&octets)?);
    let [
        Deviation::NotCanonical { fault, .. },
        Deviation::InList { item: empty, .. },
        Deviation::InList { item: other, .. },
    ] = &deviations[..]
    else {
        panic!("{deviations:?}");
    };
    assert_eq!(*fault, Fault::TrailingOctets);
    assert!(matches!(**empty, Deviation::UndecodableIe { .. }));
    assert!(matches!(**other, Deviation::UnexpectedIe { id: 0, .. }));
    Ok(())
}

/// The answer to a message is made of the deviations of its lists as of the others.
#[test]
fn the_answer_to_a_message_has_the_items_of_its_lists() -> Result<(), Error> {
    let other = single(60_000, Criticality::Notify, &[]);
    let last = single(CONNECTION, Criticality::Reject, &[]);
    let pdu = reset(ConnectionListRes(vec![other, last]))?;
    let deviations = checked(&pdu);
    assert!(matches!(
        deviations[0].inner(),
        Deviation::UnexpectedIe { id: 60_000, .. }
    ));
    assert!(matches!(
        deviations[1].inner(),
        Deviation::UndecodableIe { id: CONNECTION, .. }
    ));
    assert!(deviations[1].to_string().contains("ConnectionListRes"));
    let answer = oxirush_toy::aper::check::answer(&deviations);
    assert_eq!(answer, Some((CauseProtocol::transfer_syntax_error, true)));
    let diagnostics = pdu.criticality_diagnostics(&deviations);
    let items = diagnostics.ies_criticality_diagnostics.unwrap().0;
    let items: Vec<_> = items.iter().map(|item| item.ie_id.0).collect();
    assert_eq!(items, [60_000, CONNECTION]);
    Ok(())
}

/// A list whose items are read in one pass has the items that its codec has, also after a
/// value in fragments.
#[test]
fn check_finds_the_items_around_values_in_fragments() -> Result<(), Error> {
    let long = single(99, Criticality::Ignore, &vec![0x5a; 20_000]);
    let wrong = ie::ConnectionItem::field(Criticality::Reject, connection(2))?;
    let list = ConnectionListResAck(vec![long, wrong]);
    let pdu = build_toy!(ResetResponse, ConnectionListResAck(list),)?;
    let said: Vec<_> = checked(&pdu).iter().map(ToString::to_string).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("IE 99, at position 0, is not an IE of the list"));
    assert!(said[1].contains("ConnectionItem (IE 46), at position 1, is reject"));
    let list = pdu.ie::<ie::ConnectionListResAck>().unwrap()?;
    assert_eq!(
        list.items().collect::<Result<Vec<_>, _>>()?,
        [connection(2)]
    );
    assert_eq!(<ie::ConnectionListResAck as Ie>::ID, RESPONSE_LIST);
    Ok(())
}
