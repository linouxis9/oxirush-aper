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

//! The generator of oxirush-ngap and oxirush-s1ap: it reads ASN.1 and writes Rust.
//!
//! rasn-compiler parses the ASN.1 modules, resolves them and writes bindings for rasn.
//! The generator reads these bindings.
//!
//! - [`protocol`] runs the whole generator. The `build/` of a protocol crate calls it.
//! - [`asn1`] reads the modules and checks their digests.
//! - [`containers`] merges the types of the containers of IEs.
//! - [`bindings`] writes the types and their codecs.
//! - [`names`] converts ASN.1 names to Rust names.
//! - [`registry`] writes the list of the procedures and the IEs, which the macros of the
//!   protocol crate read.
//! - [`inspection`] writes the tables for the feature `inspect`.
//!
//! It also writes the dictionaries of the fuzz targets, and the bindings for rasn of the
//! benchmarks.

pub mod asn1;
pub mod bindings;
pub mod containers;
mod fuzzing;
mod hashing;
pub mod inspection;
pub mod names;
mod pages;
pub mod protocol;
pub mod registry;
