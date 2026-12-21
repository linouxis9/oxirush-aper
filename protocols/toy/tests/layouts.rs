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

//! A PDU and an IE that a sender writes in the usual layout are read at fixed places, and the
//! codec reads the others. Each octet of the layout is changed here to each other octet: what
//! is read is what the codec reads, with the same faults.

use oxirush_toy::aper::{self, Fault, decode_with_faults};
use oxirush_toy::toy::*;
use oxirush_toy::{Deviation, Error, Octets, ie};

/// The first octets of a length: one, or two where the first one says so. A value of 16,384
/// octets or more comes in fragments, whose first octet is 0xc1 to 0xc4.
fn lengths() -> impl Iterator<Item = Vec<u8>> {
    (0..=0xff).flat_map(|first: u8| match first {
        0x80..=0xbf => vec![
            vec![first, 0x00],
            vec![first, 0x7f],
            vec![first, 0x80],
            vec![first, 0xff],
        ],
        _ => vec![vec![first]],
    })
}

/// The octets that follow the length `length`: those of a value, with the end of the last
/// fragment for one in fragments.
fn value(length: &[u8]) -> Vec<u8> {
    match *length {
        [first @ 0..=0x7f] => vec![0; first.into()],
        [first, second] => vec![0; usize::from(first & 0x3f) << 8 | usize::from(second)],
        [first] => vec![0; usize::from(first & 0x3f).min(4) * 16_384 + 1],
        _ => unreachable!("a length has one octet or two"),
    }
}

/// The octets of a head of a direction or an identifier, a criticality and a length, one of
/// them any octet and the others usual ones.
fn heads() -> Vec<(u8, u8, Vec<u8>)> {
    let usual = [0x00, 0x20, 0x40, 0x80];
    let short: [Vec<u8>; 3] = [vec![0x03], vec![0x80, 0x03], vec![0x81, 0x00]];
    let mut heads = Vec::new();
    for any in 0..=0xff {
        for one in usual {
            for length in &short {
                heads.push((any, one, length.clone()));
                heads.push((one, any, length.clone()));
            }
        }
    }
    for length in lengths() {
        for direction in usual {
            for criticality in usual {
                heads.push((direction, criticality, length.clone()));
            }
        }
    }
    heads
}

#[test]
fn a_pdu_of_any_layout_is_the_pdu_that_the_codec_reads() {
    for (direction, criticality, length) in heads() {
        let head = [&[direction, 2, criticality], &length[..]].concat();
        let whole = [&head[..], &value(&length)].concat();
        // Whole, an octet short, and with an octet after it.
        let more = [&whole[..], &[0]].concat();
        for octets in [&whole[..], &whole[..whole.len() - 1], &more[..]] {
            assert!(
                TOYPDU::decode(octets) == aper::decode::<TOYPDU>(octets),
                "a PDU of {} octets that starts with {head:02x?}",
                octets.len()
            );
        }
    }
}

/// The faults of the container of `pdu`, as `check` tells them.
fn faults(pdu: &TOYPDU<'_>) -> Result<Vec<(Fault, usize)>, Error> {
    let told = pdu
        .check()?
        .into_iter()
        .filter_map(|deviation| match deviation {
            Deviation::NotCanonical {
                ie: None,
                fault,
                bit,
            } => Some((fault, bit)),
            _ => None,
        });
    Ok(told.collect())
}

#[test]
fn an_ie_of_any_layout_is_the_ie_that_the_codec_reads() {
    for (_, criticality, length) in heads() {
        // RELEASE REQUEST with a UE-Core-ID of this head, then a UE-RAN-ID of 7.
        let head = [&[0x00, 0x00, 0x02, 0x00, 0x0a, criticality], &length[..]].concat();
        let ran = [0x00, 0x0b, 0x00, 0x02, 0x00, 0x07];
        let whole = [&head[..], &value(&length), &ran].concat();
        for octets in [&whole[..], &whole[..whole.len() - 1]] {
            let shown = format!(
                "a message of {} octets that starts with {head:02x?}",
                octets.len()
            );
            let pdu = TOYPDU::initiatingMessage(InitiatingMessage {
                procedure_code: ProcedureCode(2),
                criticality: Criticality::Ignore,
                value: Octets::from(octets),
            });
            let ran = pdu.ies::<ie::UE_RAN_ID>().collect::<Result<Vec<_>, _>>();
            match decode_with_faults::<ReleaseRequest>(octets) {
                Ok((message, noted)) => {
                    let read = pdu.protocol_ies().unwrap();
                    assert!(read == message.protocol_ies, "{shown}");
                    let of_message: Result<Vec<_>, _> = message.ies::<ie::UE_RAN_ID>().collect();
                    assert_eq!(ran, of_message, "{shown}");
                    let noted: Vec<_> =
                        noted.iter().map(|noted| (noted.fault, noted.bit)).collect();
                    assert_eq!(faults(&pdu).unwrap(), noted, "{shown}");
                }
                Err(_) => {
                    assert!(pdu.protocol_ies().is_err(), "{shown}");
                    assert!(ran.is_err(), "{shown}");
                    assert!(pdu.check().is_err(), "{shown}");
                }
            }
        }
    }
}
