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

//! Measures IE reads, validation and edits at APER length boundaries.
//!
//! The input is a generated TOY release request. The outer PDU is already decoded.
//! Edits start with a borrowed message body.

use criterion::{Criterion, criterion_group, criterion_main};
use oxirush_aper::protocol::Pdu;
use oxirush_toy::toy::{Cause, CauseNas, TOYPDU};
use oxirush_toy::{ErrorKind, Octets, build_toy, ie};
use std::hint::black_box;
use std::time::Duration;

#[path = "../../tests/common/allocations.rs"]
mod counter;

fn measure<T>(criterion: &mut Criterion, name: &str, size: usize, operation: impl Fn() -> T) {
    let (calls, bytes, _) = counter::allocations(&operation);
    let id = format!("{name}/{size}");
    println!("{id}: {calls} allocations, {bytes} bytes requested");
    criterion.bench_function(&id, |bencher| bencher.iter(&operation));
}

fn messages(criterion: &mut Criterion) {
    for size in [127, 128, 16_383, 16_384, 65_535, 65_536] {
        let pdu = build_toy!(
            ReleaseRequest,
            UE_Core_ID(42u64),
            UE_RAN_ID(7u32),
            Cause(Cause::nas(CauseNas::normal_release)),
            NAS_PDU(vec![0x42; size]),
        )
        .unwrap();
        assert!(pdu.check().unwrap().is_empty());
        measure(criterion, "read", size, || {
            black_box(&pdu).ie::<ie::NAS_PDU>().unwrap().unwrap()
        });
        measure(criterion, "check", size, || {
            black_box(&pdu).check().unwrap()
        });
        measure(criterion, "structure", size, || {
            black_box(&pdu).check_structure().unwrap()
        });

        let mut body = pdu.value().to_vec();
        body[0] |= 0x80;
        // A single extension addition. Removing its last octet forces a late failure.
        body.extend([1, 1, 0x55]);
        let edit = |bytes| {
            let mut request = TOYPDU::__of(
                pdu.direction(),
                pdu.procedure_code(),
                pdu.criticality(),
                Octets::borrowed(black_box(bytes)),
            );
            request.put_ie::<ie::UE_RAN_ID>(8u32)?;
            Ok::<_, oxirush_toy::Error>(request)
        };
        let truncated = &body[..body.len() - 1];
        let changed = edit(&body).unwrap();
        assert_eq!(changed.ie::<ie::UE_RAN_ID>().unwrap().unwrap().0, 8);
        assert!(changed.value().ends_with(&[1, 1, 0x55]));
        assert_eq!(edit(truncated).unwrap_err().kind(), ErrorKind::Decode);
        measure(criterion, "put", size, || edit(&body).unwrap());
        measure(criterion, "put-truncated", size, || {
            edit(truncated).unwrap_err()
        });
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
        .sample_size(40);
    targets = messages
}
criterion_main!(benches);
