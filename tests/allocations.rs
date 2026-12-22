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

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use oxirush_aper::{BitString, Bits};

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

// The system allocator does the work, and is given what this one is given.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The allocations of `make`, and what it makes.
fn allocations<T>(make: impl FnOnce() -> T) -> (usize, T) {
    let before = ALLOCATIONS.with(Cell::get);
    let made = make();
    (ALLOCATIONS.with(Cell::get) - before, made)
}

#[test]
fn a_bit_string_of_64_bits_or_fewer_allocates_nothing() {
    let (count, address) = allocations(|| BitString::from([10, 0, 0, 1]));
    assert_eq!((count, address.len()), (0, 32));
    let (count, longest) = allocations(|| BitString::from([0xff; 8]));
    assert_eq!((count, longest.len()), (0, 64));
    let (count, bits) = allocations(|| BitString::from(Bits::from(0xe000u16)));
    assert_eq!((count, bits.len()), (0, 16));
    // The octets of a longer one are kept in one allocation.
    let (count, key) = allocations(|| BitString::from([0x5a; 32]));
    assert_eq!((count, key.len()), (1, 256));
}
