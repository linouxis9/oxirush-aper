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

//! The alternatives after the extension marker of a CHOICE. Each is in an open type of its
//! own (X.691 §23.8), and `check()` finds in it what it finds in the others.

use oxirush_toy::toy::*;
use oxirush_toy::{BitString, Criticality, Deviation, Error, Fault, Octets, build_toy};

/// The IE Target of a NOTIFICATION: identifier, name and position.
const TARGET: Option<(u16, &str, usize)> = Some((47, "Target", 1));

/// The value of an addition starts here in a Target: after the octet of the index and the
/// octet of the length.
const VALUE: usize = 2;

/// A Target with the identifiers of a UE and an extension of this many octets.
fn pair(extension: Option<usize>) -> Target<'static> {
    let extensions = |octets| {
        ProtocolExtensionContainer(vec![ProtocolExtensionField {
            id: ProtocolExtensionID(999),
            criticality: Criticality::Reject,
            extension_value: Octets::owned(vec![0; octets]),
        }])
    };
    Target::uE_ID_pair(UEIDPair {
        ue_core_id: UECoreID(1),
        ue_ran_id: UERANID(2),
        ie_extensions: extension.map(extensions),
    })
}

/// What `check()` reports of a NOTIFICATION whose IE Target has these octets.
fn checked(target: Vec<u8>) -> Result<Vec<Deviation>, Error> {
    let mut pdu = build_toy!(
        Notification,
        UE_IDs(UEIDs::uE_Core_ID(UECoreID(1))),
        Target(pair(None)),
    )?;
    let mut ies = pdu.protocol_ies()?.into_owned();
    ies.0[1].value = Octets::owned(target);
    pdu.set_protocol_ies(ies)?;
    let octets = pdu.encode()?;
    TOYPDU::decode(&octets)?.check()
}

fn not_canonical(fault: Fault, bit: usize) -> Deviation {
    let ie = TARGET;
    Deviation::NotCanonical { ie, fault, bit }
}

#[test]
fn a_fault_inside_an_addition_is_at_its_bit_of_the_value() -> Result<(), Error> {
    let octets = oxirush_toy::encode(&pair(None))?;
    assert_eq!(checked(octets.clone())?, []);
    // Two bits say what the pair has, and three how many octets the first number has. The
    // rest of the octet is padding
    let mut padded = octets.clone();
    padded[VALUE] |= 1;
    let bit = 8 * VALUE + 5;
    assert_eq!(checked(padded)?, [not_canonical(Fault::Padding, bit)]);
    // An octet after the pair, in the open type
    let mut trailing = octets.clone();
    trailing[VALUE - 1] += 1;
    trailing.push(0);
    let bit = 8 * octets.len();
    assert_eq!(
        checked(trailing)?,
        [not_canonical(Fault::TrailingOctets, bit)]
    );
    Ok(())
}

#[test]
fn an_unknown_extension_inside_an_addition_is_reported() -> Result<(), Error> {
    // The second one does not fit in 16,384 octets, so the addition is in fragments
    for octets in [1, 20_000] {
        let deviations = checked(oxirush_toy::encode(&pair(Some(octets)))?)?;
        let told: Vec<_> = deviations.iter().map(Deviation::to_string).collect();
        assert_eq!(
            told,
            [
                "in the extensions of UE-ID-pair of Target (IE 47), at position 1: IE 999, at \
                 position 0, is not an IE of the extension set, nor of the protocol"
            ]
        );
        assert!(deviations[0].rejects());
    }
    Ok(())
}

/// The octets of an addition in fragments are not in one piece in the value, so its faults
/// are at the start of its open type.
#[test]
fn a_fault_inside_an_addition_in_fragments_is_at_the_start_of_the_addition() -> Result<(), Error> {
    let mut octets = oxirush_toy::encode(&pair(Some(20_000)))?;
    octets[VALUE] |= 1;
    let deviations = checked(octets)?;
    assert_eq!(deviations.len(), 2);
    assert_eq!(deviations[0], not_canonical(Fault::Padding, 8));
    Ok(())
}

#[test]
fn a_size_outside_the_root_inside_an_addition_is_reported() -> Result<(), Error> {
    let tunnel = |octets: usize| {
        let address = BitString::new(vec![1; octets], 8 * octets);
        Target::tunnel(Tunnel::gTPTunnel(GTPTunnel {
            transport_layer_address: TransportLayerAddress(address.unwrap()),
            gtp_teid: GTPTEID([0, 0, 0, 1]),
            ie_extensions: None,
        }))
    };
    assert_eq!(checked(oxirush_toy::encode(&tunnel(20))?)?, []);
    // SIZE (1..160, ...)
    let deviations = checked(oxirush_toy::encode(&tunnel(21))?)?;
    assert!(
        matches!(deviations[..], [Deviation::OutsideRoot { id: 47, .. }]),
        "{deviations:?}"
    );
    Ok(())
}

#[test]
fn an_unknown_choice_addition_still_needs_its_open_type() -> Result<(), Error> {
    // Target has three additions. Index 3 therefore belongs to a later version.
    let later = checked(vec![0x83, 1, 0])?;
    assert!(matches!(later[..], [Deviation::OutsideRoot { id: 47, .. }]));
    for truncated in [
        vec![0x83],
        vec![0x83, 1],
        vec![0x83, 0xc1],
        vec![0x83, 0xc5],
    ] {
        let deviations = checked(truncated)?;
        assert!(matches!(
            deviations[..],
            [Deviation::UndecodableIe { id: 47, .. }]
        ));
    }
    Ok(())
}
