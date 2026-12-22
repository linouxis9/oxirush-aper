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

//! The pages of the bindings that say more than a type does: the IEs of each message and of
//! each transfer, and the type that the octets of a field contain.

use std::collections::BTreeMap;
use std::fmt::Write;

use anyhow::{Result, ensure};
use regex::Regex;

use crate::registry::{Registry, alone, canonical};

/// Adds to `bindings` the documentation that `registry` gives.
///
/// `contained` has the members that are octets of another type, as ASN.1 names them, each
/// with the type.
pub(crate) fn documented(
    bindings: &str,
    registry: &Registry,
    contained: &BTreeMap<String, String>,
) -> Result<String> {
    let mut tables = BTreeMap::new();
    let messages = registry.procedures.values();
    let messages = messages.flat_map(|procedure| procedure.messages.iter().flatten());
    for message in messages.chain(&registry.transfers) {
        if let Some(ies) = &message.ies {
            tables.insert(message.name.as_str(), table(registry, ies)?);
        }
    }
    let contained: BTreeMap<String, &str> = contained
        .iter()
        .map(|(member, ty)| (canonical(member), name(ty)))
        .collect();
    let summary = Regex::new(r"^\s*/// `([A-Za-z][A-Za-z0-9-]*) ::= SEQUENCE`")?;
    let octets = Regex::new(r"^\s*pub (\w+): (?:Option<)?Octets<")?;
    let mut out = String::with_capacity(bindings.len());
    for line in bindings.lines() {
        if let Some(ty) = octets
            .captures(line)
            .and_then(|found| contained.get(&canonical(&found[1])))
        {
            writeln!(out, "/// The octets of a [`{ty}`].")?;
        }
        writeln!(out, "{line}")?;
        let table = summary.captures(line).and_then(|found| {
            let (_, [name]) = found.extract();
            tables.remove(name)
        });
        out.push_str(&table.unwrap_or_default());
    }
    ensure!(
        tables.is_empty(),
        "the bindings lack the messages {:?}",
        tables.keys()
    );
    Ok(out)
}

/// The lines of the page of a message that list its IEs, in the order of its object set.
fn table(registry: &Registry, ies: &[(u16, String, String)]) -> Result<String> {
    let mut out = String::from(
        "///\n/// | IE | Type | Presence | Criticality |\n/// | --- | --- | --- | --- |\n",
    );
    for (id, criticality, presence) in ies {
        let ie = &registry.ies[id];
        // An IE that the macros do not take has its number alone.
        let known = match &ie.marker {
            Some(marker) => format!("[`{marker}`](crate::ie::{marker})"),
            None => format!("{} ({id})", ie.name),
        };
        let ty = match (alone(&ie.contents), alone(&ie.types)) {
            (Some(ty), _) => format!("[`{}`], in octets", name(&ty)),
            (None, Some(ty)) => format!("[`{}`]", name(&ty)),
            (None, None) => String::new(),
        };
        writeln!(out, "/// | {known} | {ty} | {presence} | {criticality} |")?;
    }
    Ok(out)
}

/// The name of a type of the bindings, of its path.
fn name(path: &str) -> &str {
    let name = path.rsplit(':').next().unwrap_or(path);
    name.split('<').next().unwrap_or(name)
}
