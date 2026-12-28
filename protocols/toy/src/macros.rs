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

//! The macros of TOY, as those of oxirush-ngap and oxirush-s1ap: those of oxirush-aper
//! with the bindings of the protocol.

/// Read the IEs of a message of TOY, as `extract_ngap_ies!` reads those of NGAP.
///
/// ```
/// use oxirush_toy::{Error, extract_toy_ies, toy::*};
///
/// fn ran_id(request: &ReleaseRequest) -> Result<u32, Error> {
///     extract_toy_ies!(request, ReleaseRequest, req id: u32 = UE_RAN_ID(id));
///     Ok(id)
/// }
/// ```
///
/// An IE that the message does not have does not compile. The method `ie` reads one.
///
/// ```compile_fail
/// use oxirush_toy::{Error, extract_toy_ies, toy::*};
///
/// fn ran_id(request: &SetupRequest) -> Result<u32, Error> {
///     extract_toy_ies!(request, SetupRequest, req id: u32 = UE_RAN_ID(id));
///     Ok(id)
/// }
/// ```
#[macro_export]
macro_rules! extract_toy_ies {
    ($($arguments:tt)*) => {
        $crate::aper::__extract_ies!($crate, toy, $($arguments)*)
    };
}

/// Build a PDU of TOY, as `build_ngap!` builds one of NGAP.
///
/// An IE that the message does not have needs a criticality:
///
/// ```
/// use oxirush_toy::{build_toy, toy::*};
///
/// let pdu = build_toy!(SetupRequest, IGNORE UE_RAN_ID(7u32))?;
/// # Ok::<(), oxirush_toy::Error>(())
/// ```
///
/// Without one it does not compile:
///
/// ```compile_fail
/// use oxirush_toy::{build_toy, toy::*};
///
/// let pdu = build_toy!(SetupRequest, UE_RAN_ID(7u32))?;
/// # Ok::<(), oxirush_toy::Error>(())
/// ```
///
/// The transfer of another type does not compile either:
///
/// ```compile_fail
/// use oxirush_toy::{build_toy, toy::*};
///
/// let failure = build_toy!(SetupTransfer, TransferKind(TransferKind::ipv4))?;
/// let pdu = build_toy!(SetupFailure, FailureTransfer(failure))?;
/// # Ok::<(), oxirush_toy::Error>(())
/// ```
///
/// Nor does it for one IE of a message or of a transfer:
///
/// ```compile_fail
/// use oxirush_toy::{Ie, ie, toy::*};
///
/// let ie = ie::UE_RAN_ID::field_of::<SetupRequest>(7u32)?;
/// # Ok::<(), oxirush_toy::Error>(())
/// ```
#[macro_export]
macro_rules! build_toy {
    ($($arguments:tt)*) => {
        $crate::aper::__build!($crate, toy, "build_toy!", $($arguments)*)
    };
}
