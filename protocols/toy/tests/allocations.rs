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

//! Allocations while traversing complete and fragmented IEs.

#[path = "../../../tests/common/allocations.rs"]
mod counter;
use counter::allocations;
use oxirush_toy::{Error, build_toy, ie, toy::*};

#[test]
fn an_unselected_fragmented_ie_is_not_reassembled() -> Result<(), Error> {
    for size in [127, 128, 16_381, 16_382, 16_383, 16_384, 65_535, 65_536] {
        let data = vec![0x42; size];
        let pdu = build_toy!(ReleaseRequest, NAS_PDU(data.clone()), UE_RAN_ID(7u32))?;
        let (count, bytes, ran) = allocations(|| pdu.ie::<ie::UE_RAN_ID>().unwrap().unwrap());
        assert_eq!(ran.0, 7);
        assert_eq!((count, bytes), (0, 0), "skipping {size} octets");
        let (count, bytes, nas) = allocations(|| pdu.ie::<ie::NAS_PDU>().unwrap().unwrap());
        assert_eq!(nas.0, data);
        // From 16,382 octets, the two-octet inner length takes the outer
        // open type to its first fragment boundary.
        if size < 16_382 {
            assert!(nas.0.is_borrowed());
            assert_eq!((count, bytes), (0, 0));
        } else {
            assert!(!nas.0.is_borrowed());
            assert_eq!(count, 2, "{size} octets, {bytes} bytes allocated");
            assert!(
                bytes <= 2 * size + 4,
                "{size} octets, {bytes} bytes allocated"
            );
        }
    }
    Ok(())
}

#[test]
fn editing_a_small_ie_does_not_collect_or_reassemble_its_neighbours() -> Result<(), Error> {
    use oxirush_toy::aper::protocol::Pdu;

    for size in [127, 128, 16_383, 16_384, 65_535, 65_536] {
        let data = vec![0x42; size];
        let mut pdu = build_toy!(ReleaseRequest, NAS_PDU(data.clone()), UE_RAN_ID(7u32))?;
        let (count, bytes, edited) = allocations(|| pdu.put_ie::<ie::UE_RAN_ID>(8u32));
        edited?;
        assert!(count <= 2, "{size} octets, {count} allocations");
        assert!(
            bytes <= pdu.value().len() + 80,
            "{size} octets, {bytes} bytes allocated"
        );
        assert_eq!(pdu.ie::<ie::UE_RAN_ID>().unwrap()?.0, 8);
        assert_eq!(pdu.ie::<ie::NAS_PDU>().unwrap()?.0, data);
    }
    Ok(())
}

#[test]
fn checking_headers_only_does_not_collect_fragmented_values() -> Result<(), Error> {
    for size in [127, 128, 16_381, 16_382, 16_383, 16_384, 65_535, 65_536] {
        let pdu = build_toy!(
            ReleaseRequest,
            UE_Core_ID(42u64),
            UE_RAN_ID(7u32),
            Cause(Cause::nas(CauseNas::normal_release)),
            NAS_PDU(vec![0x42; size]),
        )?;
        let (count, bytes, deviations) = allocations(|| pdu.check_structure().unwrap());
        assert_eq!(deviations, []);
        assert_eq!((count, bytes), (0, 0), "checking {size} octets");
    }
    Ok(())
}

#[test]
fn writing_the_same_ie_keeps_the_received_envelope() -> Result<(), Error> {
    use oxirush_toy::aper::protocol::Pdu;

    for size in [127, 128, 16_383, 16_384, 65_535, 65_536] {
        let data = vec![0x42; size];
        let known = build_toy!(ReleaseRequest, NAS_PDU(data.clone()))?;
        let mut body = known.value().to_vec();
        body[5] |= 1; // Nonzero padding after the IE criticality.
        for code in [known.procedure_code(), 200] {
            let mut pdu = TOYPDU::__of(
                known.direction(),
                code,
                known.criticality(),
                body.as_slice().into(),
            );
            let (count, _, result) = allocations(|| pdu.put_ie::<ie::NAS_PDU>(data.as_slice()));
            result?;
            assert!(pdu.value().is_borrowed(), "size {size}, procedure {code}");
            assert_eq!(pdu.value().as_slice(), body);
            // Only the candidate encoding. No copy of the message or its fragments.
            assert_eq!(count, 1, "size {size}, procedure {code}");
        }
    }
    Ok(())
}
