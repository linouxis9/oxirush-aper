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

//! A member and an IE that are an `OCTET STRING (CONTAINING X)`: they hold the octets, and
//! have the type of what the octets contain.

use std::borrow::Cow;

use oxirush_toy::aper::Containing;
use oxirush_toy::toy::*;
use oxirush_toy::{BitString, Error, ErrorKind, Octets, build_toy, ie};

fn tunnel() -> Tunnel<'static> {
    Tunnel::gTPTunnel(GTPTunnel {
        transport_layer_address: TransportLayerAddress(BitString::from([127, 0, 0, 22])),
        gtp_teid: GTPTEID([0, 0, 0x20, 0x01]),
        ie_extensions: None,
    })
}

fn failure() -> FailureTransfer {
    FailureTransfer {
        cause: CauseNas::normal_release.into(),
        ie_extensions: None,
    }
}

/// A SETUP REQUEST with one item, whose transfers are `setup` and `failure`.
fn request<'a>(
    setup: impl Into<Containing<'a, SetupTransfer<'a>>>,
    failure: Option<Containing<'a, FailureTransfer>>,
) -> Result<TOYPDU<'static>, Error> {
    let item = TransferItem {
        transfer_id: 5,
        setup_transfer: setup.into(),
        failure_transfer: failure,
        ie_extensions: None,
    };
    build_toy!(SetupRequest, TransferList(vec![item]))
}

#[test]
fn a_member_is_written_and_read_by_its_type() -> Result<(), Error> {
    let setup = build_toy!(SetupTransfer,
        Tunnel(tunnel()),
        OPT TransferKind(Some(TransferKind::ipv4)),
    )?;
    // The macro writes the octets of the struct.
    assert_eq!(oxirush_toy::encode(&setup.decode()?)?, setup.to_vec());
    let octets = request(setup, Some(Containing::of(&failure())?))?.encode()?;

    let pdu = TOYPDU::decode(&octets)?;
    let list = pdu.ie::<ie::TransferList>()?;
    let item = &list.0[0];
    // The octets of the PDU are borrowed until somebody keeps them.
    assert!(item.setup_transfer.is_borrowed());
    let setup = item.setup_transfer.decode()?;
    assert_eq!(setup.ie::<ie::Tunnel>()?, tunnel());
    assert_eq!(setup.ie::<ie::TransferKind>()?, TransferKind::ipv4);
    let refused = item.failure_transfer.as_ref().map(Containing::decode);
    assert_eq!(refused, Some(Ok(failure())));

    let kept: TransferItem<'static> = item.clone().into_owned();
    drop(octets);
    assert_eq!(kept.setup_transfer.decode()?.ie::<ie::Tunnel>()?, tunnel());
    Ok(())
}

#[test]
fn octets_pass_through_as_they_are() -> Result<(), Error> {
    // An empty container, and one octet that is no transfer
    for octets in [&[0, 0, 0][..], &[0xff]] {
        let sent = request(octets, None)?.encode()?;
        let pdu = TOYPDU::decode(&sent)?;
        let list = pdu.ie::<ie::TransferList>()?;
        assert_eq!(*list.0[0].setup_transfer, octets);
        assert_eq!(Octets::from(list.0[0].setup_transfer.clone()), octets);
    }
    let pdu = request(vec![0xff], None)?;
    let list = pdu.ie::<ie::TransferList>()?;
    let error = list.0[0].setup_transfer.decode().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Decode);
    let text = error.to_string();
    assert!(text.contains("do not decode as SetupTransfer"), "{text}");
    Ok(())
}

/// `Containing` takes what `Octets` takes.
#[test]
fn encoded_octets_convert_whoever_holds_them() {
    let octets = [0x12, 0x34];
    let vec = octets.to_vec();
    let fields: [Containing<FailureTransfer>; 7] = [
        octets.into(),
        (&octets).into(),
        octets[..].into(),
        (&vec).into(),
        vec.clone().into(),
        vec.clone().into_boxed_slice().into(),
        Cow::from(&vec[..]).into(),
    ];
    assert!(fields.iter().all(|field| **field == octets));
}

#[test]
fn an_ie_has_the_type_that_it_contains() -> Result<(), Error> {
    let pdu = build_toy!(
        SetupFailure,
        Cause(CauseNas::normal_release),
        FailureTransfer(Containing::of(&failure())?),
    )?;
    assert_eq!(pdu.ie::<ie::FailureTransfer>()?.decode()?, failure());
    let owned = pdu.ie::<ie::FailureTransfer>()?.into_owned();
    drop(pdu);
    assert_eq!(owned.decode()?, failure());
    assert_eq!(format!("{owned:?}"), format!("{} octets", owned.len()));

    let setup = build_toy!(SetupTransfer, Tunnel(tunnel()))?;
    let pdu = build_toy!(SetupResponse, SetupTransfer(setup.clone()))?;
    assert_eq!(pdu.ie::<ie::SetupTransfer>()?, setup);
    Ok(())
}
