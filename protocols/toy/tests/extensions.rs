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

//! The extensions of a value: the extension container of a SEQUENCE and the alternative of a
//! CHOICE that holds an extension. `check()` compares them with the extension set of their
//! type (clause 10.3.4.2 of TS 38.413 and TS 36.413).

use oxirush_toy::toy::*;
use oxirush_toy::{Criticality, Deviation, Error, Octets, build_toy};

/// The IE that the extension set of an Item has, with the criticality `ignore`.
const EXTENSION_INDEX: u16 = 40;
/// An identifier that no IE has.
const UNKNOWN: u16 = 999;

fn extension(id: u16, criticality: Criticality) -> ProtocolExtensionField<'static> {
    ProtocolExtensionField {
        id: ProtocolExtensionID(id),
        criticality,
        extension_value: Octets::owned(vec![0]),
    }
}

/// A SETUP REQUEST with these extensions in its first area and in its second item.
fn setup(
    of_area: Vec<ProtocolExtensionField<'static>>,
    of_item: Vec<ProtocolExtensionField<'static>>,
) -> Result<TOYPDU<'static>, Error> {
    let some = |extensions: Vec<_>| {
        (!extensions.is_empty()).then_some(ProtocolExtensionContainer(extensions))
    };
    let area = AreaItem {
        tac: TAC([0, 0, 1]),
        broadcast_plmns: BroadcastPLMNs(vec![PLMNIdentity([0x02, 0xf8, 0x39])]),
        ie_extension: some(of_area),
    };
    let item = |id, ie_extensions| Item {
        item_id: id,
        cause: None,
        ie_extensions,
    };
    let items = Items::from_items([item(1, None), item(2, some(of_item))])?;
    build_toy!(SetupRequest, Areas(Areas(vec![area])), Items(items))
}

/// What `check()` reports of the octets of the PDU. Here all of it is of extensions:
/// `check_structure()` decodes no value, and reports nothing.
fn checked(pdu: &TOYPDU<'_>) -> Result<Vec<Deviation>, Error> {
    let octets = pdu.encode()?;
    let read = TOYPDU::decode(&octets)?;
    assert_eq!(read.check_structure()?, []);
    read.check()
}

fn told(deviations: &[Deviation]) -> Vec<String> {
    deviations.iter().map(Deviation::to_string).collect()
}

#[test]
fn an_extension_that_the_type_does_not_have_is_reported() -> Result<(), Error> {
    let known = extension(EXTENSION_INDEX, Criticality::Ignore);
    assert_eq!(checked(&setup(vec![], vec![known.clone()])?)?, []);

    let unknown = |criticality| extension(UNKNOWN, criticality);
    let pdu = setup(
        vec![unknown(Criticality::Reject)],
        vec![known, unknown(Criticality::Notify)],
    )?;
    let deviations = checked(&pdu)?;
    assert_eq!(
        told(&deviations),
        [
            "in the extensions of AreaItem of Areas (IE 26), at position 0: IE 999, at \
             position 0, is not an IE of the extension set, nor of the protocol",
            "in the Items (IE 22), at position 1: in the extensions of Item (IE 23), \
             at position 1: IE 999, at position 1, is not an IE of the extension set, nor of \
             the protocol",
        ]
    );
    // The receiver acts by the criticality of the extension
    let answers: Vec<_> = deviations
        .iter()
        .map(|deviation| (deviation.cause(), deviation.rejects(), deviation.ie()))
        .collect();
    assert_eq!(
        answers,
        [
            (
                Some(CauseProtocol::abstract_syntax_error_reject),
                true,
                Some((UNKNOWN, Criticality::Reject))
            ),
            (
                Some(CauseProtocol::abstract_syntax_error_ignore_and_notify),
                false,
                Some((UNKNOWN, Criticality::Notify))
            ),
        ]
    );
    Ok(())
}

#[test]
fn an_extension_with_another_criticality_is_reported() -> Result<(), Error> {
    let pdu = setup(
        vec![],
        vec![extension(EXTENSION_INDEX, Criticality::Reject)],
    )?;
    assert_eq!(
        told(&checked(&pdu)?),
        [
            "in the Items (IE 22), at position 1: in the extensions of Item (IE 23), at \
          position 1: the criticality of ExtensionIndex (IE 40), at position 0, is reject, and \
          the extension set assigns it ignore"
        ]
    );
    Ok(())
}

/// TS 38.413 and TS 36.413 clause 10.3.6: the receiver rejects the message.
#[test]
fn an_extension_that_is_there_again_is_reported() -> Result<(), Error> {
    let known = extension(EXTENSION_INDEX, Criticality::Ignore);
    let other = extension(EXTENSION_INDEX, Criticality::Reject);
    let unknown = extension(UNKNOWN, Criticality::Ignore);
    let pdu = setup(vec![], vec![known.clone(), unknown, known, other])?;
    let deviations = checked(&pdu)?;
    let at = "in the Items (IE 22), at position 1: in the extensions of Item (IE 23), at \
              position 1: ";
    let expected = [
        "IE 999, at position 1, is not an IE of the extension set, nor of the protocol",
        "ExtensionIndex (IE 40), at position 2, is also at position 0",
        "ExtensionIndex (IE 40), at position 3, is also at position 0",
        "the criticality of ExtensionIndex (IE 40), at position 3, is reject, and the extension \
         set assigns it ignore",
    ];
    assert_eq!(
        told(&deviations),
        expected.map(|text| format!("{at}{text}"))
    );
    assert_eq!(
        deviations[1].cause(),
        Some(CauseProtocol::abstract_syntax_error_falsely_constructed_message)
    );
    assert!(deviations[1].rejects());
    Ok(())
}

/// An extension of a CHOICE, which is an IE.
fn single(id: u16, criticality: Criticality) -> ProtocolIEField<'static> {
    ProtocolIEField {
        id: ProtocolIEID(id),
        criticality,
        value: Octets::owned(vec![0]),
    }
}

/// The Cause has one alternative for the IEs that extend it.
#[test]
fn an_extension_of_a_choice_is_compared_too() -> Result<(), Error> {
    let release = |id, criticality| {
        let cause = Cause::choice_Extensions(single(id, criticality));
        build_toy!(ErrorIndication, Cause(cause),)
    };
    assert_eq!(checked(&release(41, Criticality::Ignore)?)?, []);
    let deviations = checked(&release(UNKNOWN, Criticality::Reject)?)?;
    assert_eq!(
        told(&deviations),
        [
            "Cause (IE 15), at position 0, selects an unknown alternative",
            "in the extensions of Cause (IE 15), at position 0: IE 999, at position 0, is not an \
          IE of the extension set, nor of the protocol"
        ]
    );
    assert!(!deviations[0].rejects());
    assert!(deviations[1].rejects());
    Ok(())
}

/// The ASN.1 has more than one name for the alternative, and the container of an extension
/// can be a type with a name of its own.
#[test]
fn an_extension_of_a_choice_is_found_by_its_type() -> Result<(), Error> {
    let notified = |target| {
        build_toy!(
            Notification,
            UE_IDs(UEIDs::uE_Core_ID(UECoreID(1))),
            Target(target),
        )
    };
    let known = Target::target_Extension(single(41, Criticality::Ignore));
    assert_eq!(checked(&notified(known)?)?, []);
    let node = NodeID::choice_extension(single(UNKNOWN, Criticality::Reject));
    let named = single(UNKNOWN, Criticality::Reject);
    for (target, ty) in [
        (Target::node(node), "NodeID of Target"),
        (Target::target_Extension(named), "Target"),
    ] {
        let deviations = checked(&notified(target)?)?;
        let expected = format!(
            "in the extensions of {ty} (IE 47), at position 1: IE 999, at position 0, is not an \
             IE of the extension set, nor of the protocol"
        );
        // A Target with an unknown alternative is itself unknown. An
        // alternative in its nested NodeID does not change the Target.
        let mut wanted = Vec::new();
        if ty == "Target" {
            wanted.push("Target (IE 47), at position 1, selects an unknown alternative".to_owned());
        }
        wanted.push(expected);
        assert_eq!(told(&deviations), wanted);
        assert!(deviations.iter().all(Deviation::rejects));
    }
    Ok(())
}

#[test]
fn extension_order_uses_only_the_first_occurrence_of_each_known_id() -> Result<(), Error> {
    let first = extension(EXTENSION_INDEX, Criticality::Ignore);
    let mut second = extension(48, Criticality::Ignore);
    second.extension_value = Octets::owned(vec![1, b'x']);
    let unknown = extension(UNKNOWN, Criticality::Ignore);
    let with = |fields| checked(&setup(vec![], fields)?);
    assert_eq!(with(vec![first.clone(), second.clone()])?, []);
    let unknown_between = with(vec![first.clone(), unknown, second.clone()])?;
    assert_eq!(unknown_between.len(), 1);
    assert_eq!(
        unknown_between[0].ie(),
        Some((UNKNOWN, Criticality::Ignore))
    );
    assert_eq!(unknown_between[0].cause(), None);

    let reversed = with(vec![second, first.clone(), first])?;
    assert_eq!(reversed.len(), 2);
    for deviation in &reversed {
        assert!(deviation.rejects());
        assert_eq!(
            deviation.cause(),
            Some(CauseProtocol::abstract_syntax_error_falsely_constructed_message),
        );
    }
    let Deviation::InList { item, .. } = &reversed[0] else {
        panic!()
    };
    let Deviation::InExtensions {
        extended,
        ie,
        extension,
    } = item.as_ref()
    else {
        panic!()
    };
    assert_eq!((*extended, *ie), ("Item", (23, "Item", 1)));
    assert!(matches!(
        **extension,
        Deviation::OutOfOrder {
            id: EXTENSION_INDEX,
            position: 1,
            after: 48,
            ..
        }
    ));
    assert!(
        reversed[1]
            .to_string()
            .contains("at position 2, is also at position 1")
    );
    Ok(())
}

#[test]
fn the_extension_type_depends_on_the_enclosing_asn_type() -> Result<(), Error> {
    let mut index = extension(EXTENSION_INDEX, Criticality::Ignore);
    // 0x70 encodes 8 in IndexOfItem, but has a spare padding bit in IndexOfTransfer.
    index.extension_value = Octets::owned(vec![0x70]);
    let mut pdu = setup(vec![], vec![index.clone()])?;
    assert_eq!(checked(&pdu)?, []);
    let transfers = TransferList(vec![TransferItem {
        transfer_id: 1,
        setup_transfer: Octets::EMPTY.into(),
        failure_transfer: None,
        ie_extensions: Some(ProtocolExtensionContainer(vec![index])),
    }]);
    pdu.put_ie::<oxirush_toy::ie::TransferList>(transfers)?;
    let deviations = checked(&pdu)?;
    assert_eq!(deviations.len(), 1);
    assert!(matches!(
        deviations[0].inner(),
        Deviation::NotCanonical {
            ie: Some((EXTENSION_INDEX, "ExtensionIndex", 0)),
            fault: oxirush_toy::Fault::Padding,
            ..
        }
    ));
    assert!(deviations[0].to_string().contains("TransferItem"));
    Ok(())
}

#[test]
fn an_unreadable_extension_is_distinct_from_an_unknown_id_or_an_extended_value() -> Result<(), Error>
{
    let mut bad = extension(EXTENSION_INDEX, Criticality::Ignore);
    bad.extension_value = Octets::owned(vec![0x80]);
    let later = extension(48, Criticality::Ignore); // Empty UTF8String.
    let pdu = setup(
        vec![],
        vec![bad, extension(UNKNOWN, Criticality::Ignore), later],
    )?;
    let deviations = checked(&pdu)?;
    assert_eq!(deviations.len(), 3);
    assert!(matches!(
        deviations[0].inner(),
        Deviation::UndecodableIe {
            id: EXTENSION_INDEX,
            position: 0,
            ..
        }
    ));
    assert!(matches!(
        deviations[1].inner(),
        Deviation::UnexpectedIe {
            id: UNKNOWN,
            position: 1,
            ..
        }
    ));
    assert!(matches!(
        deviations[2].inner(),
        Deviation::OutsideRoot {
            id: 48,
            position: 2,
            ..
        }
    ));
    assert_eq!(
        oxirush_toy::aper::check::answer(&deviations),
        Some((CauseProtocol::transfer_syntax_error, true)),
    );
    let shown = deviations[0].to_string();
    for part in [
        "Items",
        "Item",
        "ExtensionIndex",
        "position 1",
        "position 0",
    ] {
        assert!(shown.contains(part), "{shown}");
    }
    Ok(())
}

#[test]
fn a_known_single_extension_of_a_choice_must_decode() -> Result<(), Error> {
    let mut broken = single(41, Criticality::Ignore);
    broken.value = Octets::EMPTY;
    let cause = Cause::choice_Extensions(broken);
    let pdu = build_toy!(ErrorIndication, Cause(cause))?;
    let deviations = checked(&pdu)?;
    assert!(deviations.iter().any(|deviation| matches!(
        deviation.inner(),
        Deviation::UndecodableIe {
            id: 41,
            position: 0,
            ..
        }
    )));
    Ok(())
}

#[cfg(feature = "tree")]
#[test]
fn the_generated_message_check_distinguishes_nested_extension_headers_from_values()
-> Result<(), Error> {
    use oxirush_toy::aper::checks::generated::{difference, of_an_extension};
    use oxirush_toy::tree;

    let nested = |deviation| Deviation::InExtensions {
        extended: "Item",
        ie: (23, "Item", 0),
        extension: Box::new(deviation),
    };
    let pdu = setup(vec![extension(UNKNOWN, Criticality::Notify)], vec![])?;
    let unknown = checked(&pdu)?.pop().unwrap();
    assert!(of_an_extension(&nested(unknown.clone())));
    // An unexpected list item is not an extension header.
    let item = Deviation::InList {
        list: "Items",
        ie: None,
        item: Box::new(unknown.inner().clone()),
    };
    assert!(!of_an_extension(&nested(item)));

    let mut bad = extension(EXTENSION_INDEX, Criticality::Ignore);
    bad.extension_value = Octets::owned(vec![0x80]);
    let invalid = checked(&setup(vec![], vec![bad])?)?.pop().unwrap();
    assert!(!of_an_extension(&nested(invalid)));

    let where_ = difference(&tree!({"field": "left"}), &tree!({"field": "right"}));
    assert!(where_.starts_with("/field"));
    assert!(!where_.contains("left") && !where_.contains("right"));
    Ok(())
}

/// The single container is the only selected alternative. Without it
/// there is no reset scope to apply (TS 38.413 §10.3.2 and §10.3.4.2).
#[test]
fn an_unknown_reset_scope_has_its_own_criticality() -> Result<(), Error> {
    use Criticality::{Ignore, Notify, Reject};
    use oxirush_toy::aper::check::{answer, ignored_is_missing};
    let cause = || Cause::misc(CauseMisc::unspecified);
    for criticality in [Ignore, Notify, Reject] {
        let scope = ResetType::choice_Extensions(single(UNKNOWN, criticality));
        let pdu = build_toy!(ResetRequest, Cause(cause()), ResetType(scope))?;
        let deviations = checked(&pdu)?;
        assert_eq!(
            answer(&deviations),
            Some((CauseProtocol::abstract_syntax_error_reject, true))
        );
        let report = pdu.criticality_diagnostics(&deviations);
        let items = report.ies_criticality_diagnostics.unwrap().0;
        assert_eq!(items.len(), 1 + usize::from(criticality != Ignore));
        assert!(
            items
                .iter()
                .all(|item| item.type_of_error == TypeOfError::not_understood)
        );
        assert!(
            items
                .iter()
                .any(|item| item.ie_id.0 == 44 && item.ie_criticality == Reject)
        );
        assert_eq!(
            items
                .iter()
                .any(|item| item.ie_id.0 == UNKNOWN && item.ie_criticality == criticality),
            criticality != Ignore
        );
    }

    // The assigned criticality is reject. An unrecognized value is
    // judged by the received criticality instead (TS 38.413 §10.3.1).
    let scope = || ResetType::choice_Extensions(single(UNKNOWN, Ignore));
    let ignored = build_toy!(ResetRequest, Cause(cause()), IGNORE ResetType(scope()))?;
    let notified = build_toy!(ResetRequest, Cause(cause()), NOTIFY ResetType(scope()))?;
    assert_eq!(answer(&ignored.check()?), None);
    assert_eq!(
        answer(&notified.check()?),
        Some((
            CauseProtocol::abstract_syntax_error_ignore_and_notify,
            false
        ))
    );

    // Without the ignored value the message has no reset scope, which is mandatory.
    for pdu in [&ignored, &notified] {
        let mut deviations = pdu.check()?;
        ignored_is_missing(&mut deviations, 44, Reject);
        assert_eq!(
            answer(&deviations),
            Some((CauseProtocol::abstract_syntax_error_reject, true))
        );
        let missing = deviations.pop().unwrap();
        assert_eq!(
            missing.to_string(),
            "ResetType (IE 44) is mandatory, and the message does not have it"
        );
        assert_eq!(deviations, pdu.check()?);
    }
    let rejected = build_toy!(ResetRequest, Cause(cause()), ResetType(scope()))?;
    let mut deviations = rejected.check()?;
    ignored_is_missing(&mut deviations, 44, Reject);
    assert_eq!(deviations, rejected.check()?);

    // The absence of the entire IE has a different diagnostic.
    let pdu = build_toy!(ResetRequest, Cause(cause()))?;
    let deviations = pdu.check()?;
    assert!(matches!(
        deviations.as_slice(),
        [Deviation::MissingIe { id: 44, .. }]
    ));
    assert_eq!(deviations[0].type_of_error(), Some(TypeOfError::missing));
    Ok(())
}
