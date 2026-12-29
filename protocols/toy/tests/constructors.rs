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

//! The constructor of a SEQUENCE that has optional members, and the conversions of the
//! values that it takes.

use std::net::Ipv4Addr;

use oxirush_toy::BitString;
use oxirush_toy::toy::*;

#[test]
fn a_constructor_converts_the_mandatory_members() {
    let tunnel = GTPTunnel {
        transport_layer_address: TransportLayerAddress(BitString::from([10, 0, 0, 9])),
        gtp_teid: GTPTEID([0, 0, 0x20, 0x01]),
        ie_extensions: None,
    };
    assert_eq!(GTPTunnel::new(Ipv4Addr::new(10, 0, 0, 9), 0x2001), tunnel);
    let failure = FailureTransfer::new(CauseNas::normal_release);
    assert_eq!(failure.cause, Cause::nas(CauseNas::normal_release));

    // An optional member, beside the others
    let item = Item {
        cause: Some(failure.cause),
        ..Item::new(1)
    };
    assert_eq!((item.item_id, item.ie_extensions), (1, None));
    assert!(item.cause.is_some());
    // Without a mandatory member
    assert_eq!(CriticalityDiagnostics::new().procedure_code, None);
}

#[test]
fn a_list_converts_from_an_array() {
    let plmn = PLMNIdentity([0x02, 0xf8, 0x39]);
    let area = AreaItem::new([0, 0, 1], [plmn]);
    assert_eq!(area.broadcast_plmns, BroadcastPLMNs(vec![plmn]));
}

#[test]
fn a_well_known_number_converts_from_and_to_a_number() {
    let teid = GTPTEID::from(0x2001);
    assert_eq!(teid, GTPTEID([0, 0, 0x20, 0x01]));
    assert_eq!(u32::from(teid), 0x2001);
    assert_eq!(u8::from(RAC::from(7)), 7);
}
