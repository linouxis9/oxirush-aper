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

//! Checks that no error and no `Debug` prints a key.
//!
//! The trees that [`generated`](super::generated) makes have keys of one repeated octet,
//! [`MARK`]. The checks print a PDU with such a key. They also write its tree with each
//! value of the IE in another form.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use oxirush_utils::tree;
use oxirush_utils::tree::Value;

use super::generated::{MARK, tree_of_ie};
use crate::inspect::Protocol;
use oxirush_utils::tree::Error;

// Returns whether `text` has four octets of a key, in hexadecimal or as numbers.
fn shows_a_key(text: &str) -> bool {
    text.to_ascii_lowercase().contains(&MARK.repeat(4)) || text.contains("90, 90, 90, 90")
}

/// Returns a tree with a key for each IE that contains one, and the path of the IE.
pub fn trees(protocol: &'static Protocol) -> Vec<(Value, String)> {
    let mut trees = Vec::new();
    for message in protocol.messages {
        for (id, ..) in message.0.ies.into_iter().flatten() {
            if !protocol.keys.contains(id) {
                continue;
            }
            let tree = tree_of_ie(protocol, message, *id);
            assert!(
                tree.to_string().contains(&MARK.repeat(4)),
                "IE {id} had no sentinel"
            );
            let name = protocol.ie_name_of(*id).unwrap_or_default();
            trees.push((tree, format!("/{}/{name}", message.0.name)));
        }
    }
    trees
}

// Values that contain a key, to write in place of another value.
fn written() -> Vec<Value> {
    let key = MARK.repeat(32);
    let texts = [
        key.clone(),
        key.to_ascii_uppercase(),
        key[1..].to_string(),
        key[2..].to_string(),
        format!("{key}{key}"),
        format!("{key}zz"),
        format!("0x{key}"),
    ];
    let mut values: Vec<Value> = [tree!([90; 32].to_vec())].into();
    for text in texts {
        values.extend([
            tree!(text.clone()),
            tree!([text.clone()]),
            tree!({"octets": text.clone()}),
            tree!({"octets": [text.clone()]}),
            tree!({"octets": text.clone(), "length": 256}),
            tree!({"value": text.clone()}),
            tree!({"value": text.clone(), "length": 256}),
            tree!({"value": text.clone(), "length": 255}),
            tree!({"key": text}),
        ]);
    }
    values
}

// Panics if `error`, of the reading of `tree`, shows a key.
fn shows_none(error: &Error) {
    let text = format!("{error} {error:?} {}", error.reason());
    assert!(!shows_a_key(&text), "an error disclosed the sentinel");
}

/// Panics if an error of `read` shows a key. `read` gets values that contain a key in
/// every form.
pub fn no_error_of_a_value(read: impl Fn(&Value) -> Result<(), Error>) {
    let mut refused = 0;
    for value in written() {
        if let Err(error) = read(&value) {
            refused += 1;
            shows_none(&error);
        }
    }
    assert!(refused > 10, "{refused}");
}

// The place of each value in `value`, as the positions of the members and items that
// lead to it.
fn places(value: &Value, at: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
    found.push(at.clone());
    let inside: Vec<&Value> = match value {
        Value::Object(members) => members.iter().map(|(_, value)| value).collect(),
        Value::Array(entries) => entries.iter().collect(),
        _ => Vec::new(),
    };
    for (index, value) in inside.into_iter().enumerate() {
        at.push(index);
        places(value, at, found);
        at.pop();
    }
}

// Returns `value` with `other` at a place.
fn replaced(value: &Value, at: &[usize], other: &Value) -> Value {
    let Some((index, at)) = at.split_first() else {
        return other.clone();
    };
    let of = |place: usize, value: &Value| match place == *index {
        true => replaced(value, at, other),
        false => value.clone(),
    };
    match value {
        Value::Object(members) => {
            let members = members.iter().enumerate();
            let members =
                members.map(|(place, (name, value))| (name.to_string().into(), of(place, value)));
            Value::Object(members.collect())
        }
        Value::Array(entries) => {
            let entries = entries.iter().enumerate();
            Value::Array(entries.map(|(place, value)| of(place, value)).collect())
        }
        value => value.clone(),
    }
}

/// Panics if an error of `read` shows a key. `read` reads the tree of a PDU.
///
/// `tree` is a message with an IE that contains a key. `read` gets it with each value in
/// the IE replaced by others that contain a key, and with such a value as the octets of
/// the message.
pub fn no_error_of_a_tree(tree: &Value, read: impl Fn(&Value) -> Result<(), Error>) {
    let mut found = Vec::new();
    let ie = &tree["ies"][0];
    places(ie, &mut Vec::new(), &mut found);
    // The members of the entry of an IE are its name, and its criticality.
    found.retain(|at| at.first() == Some(&0));
    no_error_of_a_value(|value| {
        let message = &tree["message"];
        for at in &found {
            let ie = replaced(ie, at, value);
            let tree = tree!({"message": message.clone(), "ies": [ie]});
            if let Err(error) = read(&tree) {
                shows_none(&error);
            }
        }
        read(&tree!({"message": message.clone(), "octets": value.clone()}))
    });
}

/// Panics if `print`, which decodes and prints a PDU, shows a key.
///
/// `octets` are a PDU with a key. They are decoded with every procedure code and
/// direction, because another message may have no key.
pub fn no_debug_of_a_pdu(octets: &[u8], print: impl Fn(&[u8]) -> String) {
    assert!(tree::hex(octets).contains(&MARK.repeat(4)));
    let mut octets = octets.to_vec();
    for direction in [0x00, 0x20, 0x40] {
        for code in 0..=255 {
            (octets[0], octets[1]) = (direction, code);
            let printed = print(&octets);
            assert!(
                !shows_a_key(&printed),
                "diagnostic output disclosed the sentinel"
            );
        }
    }
}
