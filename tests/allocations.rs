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

//! What allocates, counted by an allocator that stands in for that of the system.

#[path = "common/allocations.rs"]
mod counter;
use counter::allocations;
use oxirush_aper::{BitString, Bits, ErrorKind, Reader, Writer};

#[test]
fn a_bit_string_of_64_bits_or_fewer_allocates_nothing() {
    let (count, _, address) = allocations(|| BitString::from([10, 0, 0, 1]));
    assert_eq!((count, address.len()), (0, 32));
    let (count, _, longest) = allocations(|| BitString::from([0xff; 8]));
    assert_eq!((count, longest.len()), (0, 64));
    let (count, _, bits) = allocations(|| BitString::from(Bits::from(0xe000u16)));
    assert_eq!((count, bits.len()), (0, 16));
    // The octets of a longer one are kept in one allocation.
    let (count, _, key) = allocations(|| BitString::from([0x5a; 32]));
    assert_eq!((count, key.len()), (1, 256));
}

#[test]
fn a_fragmented_integer_is_checked_without_assembling_it() {
    for size in [16_384, 65_535, 65_536] {
        let mut octets = Vec::new();
        Writer::new(&mut octets).open_type(&vec![1; size]);
        let mut reader = Reader::new(&octets);
        let (_, bytes, error) = allocations(|| reader.signed_unbounded().unwrap_err());
        assert_eq!(error.kind(), ErrorKind::Limit);
        assert!(
            bytes < size,
            "allocated {bytes} bytes for a {size}-octet number"
        );
        assert!(reader.rest().is_empty());

        // A missing final length or truncated body still takes precedence.
        octets.pop();
        let mut reader = Reader::new(&octets);
        let (_, bytes, error) = allocations(|| reader.unsigned_from(0, false).unwrap_err());
        assert_eq!(error.kind(), ErrorKind::Decode);
        assert!(bytes < size);
    }
}
