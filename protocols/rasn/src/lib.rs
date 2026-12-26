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

//! Protocol bindings for the rasn benchmarks.
//!
//! The generator uses the same ASN.1 modules and type names as the protocol crate.

// The bindings of the protocol, which the generator of the crate writes in its
// `rasn/src/`.
#[allow(clippy::all, missing_docs)]
pub mod bindings {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bindings.rs"));
}

pub use rasn;

/// Decodes an aligned PER value and ignores any trailing octets.
pub fn decode<T: rasn::Decode>(octets: &[u8]) -> Result<T, String> {
    if octets.is_empty() {
        return Err("there are no octets".into());
    }
    match rasn::aper::decode_with_remainder::<T>(octets) {
        Ok((value, _)) => Ok(value),
        Err(error) => Err(error.to_string()),
    }
}

/// Encodes a value in aligned PER.
pub fn encode<T: rasn::Encode>(value: &T) -> Result<Vec<u8>, String> {
    rasn::aper::encode(value).map_err(|error| error.to_string())
}
