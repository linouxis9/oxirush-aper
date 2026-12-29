# Changelog

Use matching revisions of oxirush-aper, oxirush-ngap and oxirush-s1ap.
Regenerate the protocol bindings when updating the generator.

## 0.5.0 - unreleased

### Security

- `Debug` shows the length of `Octets`, including message bodies, private values and IE values.
  Use `as_slice()` for explicit access.
- `Reader` and `Writer` omit input and output bytes from `Debug`.
  Errors for invalid open types and unbounded octet strings in trees report lengths.
- In 0.1.0 to 0.4.0, `Debug` of `Reader`, `Writer` and `Octets` printed bytes, which can include a key.
  So did the error of a tree with a key in the wrong form. Check the logs written with those versions.

### Added

- `check` reports `UnknownChoice` for an IE whose alternative is an IE that the type does not have.
  The report of that IE follows.
- `check` reports a mandatory extension that is missing.
- `check::ignored_is_missing()` adds the missing IE for an ignored value that a procedure needs.
- `decode_with_faults()` of a PDU decodes like `decode()` and reports the faults of the encoding.
- `Octets` has `as_mut_slice`, `push`, `extend_from_slice`, `resize`, `truncate` and `clear`.
  `OwnedOctets` is `Octets<'static>`.
- `Reader` and `Writer` support lower-bounded integers with `unsigned_from` and `signed_from`.
  Use `signed_unbounded` for an unconstrained integer.
- `Reader::choice_index` checks the open type of an unknown CHOICE addition.
  Use `Reader::index` for ENUMERATED.
- `Error::is_of_later_version` identifies unknown ENUMERATED and CHOICE additions, and extension
  integers that do not fit in their `u64` or `i64`.
- `ErrorKind::Limit` distinguishes a decoder limitation from a demonstrated wire error.
- `ErrorKind::UnexpectedIe` identifies an unexpected list item. `ErrorIe::list` identifies the list.
- `Encode::room` sets the initial capacity of `encode`. The default is 64 octets.
- `from_items` and `items` build and read lists of single-container IEs with the assigned ID and criticality.
- `put_ie::<T>` replaces the first occurrence or inserts the IE in object-set order.
  On PDUs it preserves the bytes of other IEs and extension additions.
- `OPT Name(option)` in a PDU builder writes an IE for `Some(value)`.
- The macro that builds a PDU builds a transfer that is a list of IEs, as a `Containing` for its field.
- A generated struct with an optional field has `new()`, which takes the mandatory fields.
  Write `GTPTunnel::new(address, 1)` instead of a literal with `ie_extensions: None`,
  and `X { field: Some(value), ..X::new(mandatory) }` to set an optional field.
  A list takes an array, a `Vec` or its own type.
  Two arguments that take the same values, such as two numbers, take only their own types. A struct with
  two mandatory fields of one type, or with two plain numbers, has no `new()`.
- The errors of `oxirush_utils::identity` convert to `Error`, of the kind `Argument`: `Plmn::new(mcc, mnc)?`
  works in a function that returns this `Error`. The crate depends on oxirush-utils, without features.
- A number that ASN.1 writes as 1, 2 or 4 octets, such as `GTPTEID`, converts from and to `u8`, `u16` or
  `u32`. Write `GTPTEID::from(1)` instead of `GTPTEID([0, 0, 0, 1])`, and `u32::from(teid)` instead of
  `u32::from_be_bytes(teid.0)`.
- `TransportLayerAddress` accepts IPv4, IPv6 or an address pair. `ip_addresses()` returns the addresses.
- `initiating()` on a PDU kind identifies the initiating message for a response.
- `check()` reports list items as `Deviation::InList` and extension fields as `Deviation::InExtensions`.
  `Deviation::inner()` returns the innermost diagnostic.
- Generated message and transfer documentation lists IE types, presence and criticality.
- `paths::tree_of_ie` decodes each occurrence of a named IE. Other IEs retain their bytes and positions.
- `paths::tree_with_ie_alone` omits the other IEs. `paths::named_ie` identifies the IE in a path.
- `paths::select`, `set`, `remove`, `insert` and `open` accept a parsed
  `oxirush_utils::tree::Path` in APER and in the protocol crates.
- With the feature `tree`, protocol PDUs implement `oxirush_utils::tree::Tree`.
  Generic readers use the same message and IE names as the PDU methods.

### Changed

- **Breaking** A field and an IE that ASN.1 writes as `OCTET STRING (CONTAINING X)` are a `Containing<'a, X>`,
  which holds the octets. Write `Containing::of(&transfer)?` instead of `encode(&transfer)?.into()`,
  and `item.transfer.decode()?` instead of `decode::<X>(&item.transfer)?`.
  Octets that are already encoded still convert with `into()`.
- **Breaking** A generated PLMN identity of three octets does not convert from `[u8; 3]`, because those of a
  TAC would too. Write `PLMNIdentity(octets)` instead of `PLMNIdentity::from(octets)`.
- **Breaking** The feature `inspect` is `tree`, and the module `inspect` of a protocol crate is `paths`.
  They use oxirush-utils 0.6.
- **Breaking** The functions of trees and paths return `oxirush_utils::tree::Error`. `kind()` says what is
  wrong, `at()` where and `member()` the name.
- **Breaking** `ErrorKind` has no `Path`, `Value`, `UnknownMessage` and `UnknownIe`.
- `set` and `insert` take any value that converts to a tree. `set` adds to the end of a list with `-` or
  the index after the last item, as `insert` does.
- **Breaking** The builder macros and `Ie::field_of` require an IE assigned to the message.
  To insert a deliberate exception in a builder, supply its criticality, for example `IGNORE Name(value)`.
- **Breaking** `ie::<T>()` returns the value, or an error of the kind `MissingIe` that names the message
  and the IE. `opt_ie::<T>()` returns an `Option`. The error of a missing `req` field has the same text.
- **Breaking** Extraction macros check IE membership at compile time. Use `opt_ie::<T>()` to read an unexpected IE.
- **Breaking** A reader and a writer panic for a constraint that no type has, such as a lower
  bound above the upper one. A release build wrote or read a wrong value before.
- **Breaking** Both `utf8_string` methods take character bounds and an extension flag.
  For unconstrained strings use `0, UNBOUNDED, false`. The writer returns a `Result`.
- **Breaking** `Items` takes the item IE as its type parameter.
  `items::<L>()` returns an error for an unexpected item with criticality `reject`.
- **Breaking** `decode` ignores trailing octets. `decode_with_faults` reports `TrailingOctets`.
  Use `decode_strict` to reject them.
- **Breaking** `Reader::finish` takes `&mut self` and consumes the remaining bytes.
  Check `rest()` first if you need them.
- **Breaking** The generator rejects missing extension sets and extensible SEQUENCEs with 64 optional members.
- The reader accepts and reports `SmallLengthAsLarge`, `NoAddition` and `EmptyOpenType` for readable extension encodings.
  Strict decoding rejects them.
- `decode_strict` rejects root values encoded as extensions. `decode_with_faults` reports `RootAsExtension`.
- Trees omit assigned extension criticalities and preserve explicit overrides.
- `BitString::from([u8; N])` stores up to eight octets inline.
- IE readers and `check_structure` skip unselected fragments without copying their contents.

### Fixed

- An OBJECT IDENTIFIER whose last arc is not finished is a decoding error.
- `Reader::list` respects its 4 KiB limit on initial reservations even if one element exceeds that size.
- **Breaking** `octet_array` takes 65,535 octets at most, and a longer array does not compile. Use `octet_string`,
  which writes the length that X.691 §17.8 requires.
- `answer` prioritizes transfer syntax errors regardless of IE criticality.
  Unknown additions still use the IE's criticality.
- `check` verifies the order of known extension IDs, reports duplicates and checks assigned criticalities.
  Each recognized extension uses the type assigned by its enclosing object set.
- The decoder checks padding, nested IEs and value faults inside CHOICE additions.
  It rejects truncated open types of unknown additions.
- The decoder rejects spare constrained INTEGER lengths.
- `Reader::octet_array` leaves the input unchanged when a two-octet array is one octet short.
- OBJECT IDENTIFIER accepts the full 32-bit second arc under arc 2.
- `set_protocol_ies` refuses to discard unreadable extension additions. An error leaves the PDU unchanged.
- The generator uses exact ASN.1 names and rejects unresolved references.
  It resolves extension containers through aliases and accepts indented definitions.
- `from_tree` accepts raw bytes of an unregistered protocol as a hex string or `{"octets": "…"}`.

### Removed

- **Breaking** `Octets::to_mut`. Use `push`, `extend_from_slice` or `as_mut_slice`.
- Use `check()` and `check_structure()` on the PDU in place of the hidden
  `check::deviations`, `check::structure_deviations` and `check::Wrong`.

### Migration from 0.4

| 0.4 | 0.5 |
|-----|-----|
| `features = ["inspect"]` | `features = ["tree"]` |
| `inspect::select(..)` | `paths::select(..)` |
| `ErrorKind::Path` | `tree::ErrorKind::Path`, `Limit`, `NotAList`, `Scalar`, `NothingSelected` or `NoSuchMember` |
| `ErrorKind::Value` | `tree::ErrorKind::Value`, `MissingMember` or `Refused` |
| `ErrorKind::UndecodableIe` of a path into octets | `tree::ErrorKind::OctetsOnly` |
| `ErrorKind::UnknownMessage`, `UnknownIe` | `tree::ErrorKind::NoSuchMember`, or `OctetsOnly` for an IE without a type |
| `octets.to_mut().push(1)` | `octets.push(1)` |
| `__inspect!`, `src/inspect_registry.rs` | `__paths!`, `src/tree_registry.rs` |

## 0.4.0 - 2026-11-16

The generated crates use a shared table of ASN.1 types for inspection.

### Added

- `inspect::at(path)`: the type of the value at a path, and what its tree takes.
  `inspect::tree_at(path, octets)` returns the tree of octets of that type.
- `inspect::takes`: what the tree of each type takes.
- `value_tree` and `value_from_tree` in the module `inspect` of a protocol crate.
- `encode_into` of a PDU. `encode` allocates once.
- The IEs that can extend each type: `extension_sets` of `inspect::Protocol`.

### Changed

- **Breaking** the generated types do not implement `json::Tree`. Use `value_tree` and
  `value_from_tree`.
- **Breaking** the module `json` and the functions behind the methods of a PDU, such as
  `of_message` and `protocol_ies`, are hidden. Call the methods. `protocol::ie_name` is
  private.
- **Breaking** there are no more `hooks` in the macros of a protocol crate.
- **Breaking** `inspect::Protocol` has `enumerated` instead of `types` and `enumerations`.
- **Breaking** it uses oxirush-utils 0.3. A tree does not copy the names of members and values.
- Inspection uses a schema, name hashes, container rows and an IE index to read and write trees.
- The generator writes fuzz dictionaries. The `generated` target checks trees built from the protocol tables.
- The fixture-based fuzz targets bound the number of tree values they visit.

### Removed

- **Breaking** `inspect::enumerations` and `inspect::forms`. Use `inspect::at(path)`.
- **Breaking** the feature `serde` of the protocol crates, and serde for `Criticality` and
  `Presence`. Use the tree of a PDU, which implements `Serialize`.

### Migration from 0.3

| 0.3 | 0.4 |
|-----|-----|
| `Tree::to_tree(&value)`, `T::from_tree(..)` for a type without a lifetime | `inspect::value_tree(&value)?`, `inspect::value_from_tree::<T>(&tree)?` |
| `serde_json::to_string(&criticality)` | `to_tree()` of the PDU |
| `inspect::enumerations`, `inspect::forms` | `inspect::at(path)` |
| `__hooks!`, and `hooks` in `__procedures!` and `__inspect!` | Nothing |

## 0.3.0 - 2026-11-09

### Added

- `check::answer` and `Deviation::rejects`: the cause to answer a message with, and whether to
  reject the message (clause 10.3 of TS 38.413 and of TS 36.413).

### Changed

- **Breaking** `value` after the name of an IE is an error in a path of `inspect`. The error
  has the right path: write `/ngap/Cause/nas`, not `/ngap/Cause/value/nas`. The `value` of a
  bit string stays.
- It uses oxirush-utils 0.2.2. The error for an unknown name suggests the nearest ones.

### Fixed

- `from_tree` panicked in a debug build if a tree has another spelling of an extension
  container or a transfer, such as `iEExtensions`.
- `tree_of_jer` accepts a transfer represented by its decoded value.
- `protocols/benches/build_cost.py` resolves relative paths supplied in `--config`.

## 0.2.1 - 2026-11-08

### Added

- `Deviation::ExtensionAdditions`: a message has additions of a later version after its IEs.

### Fixed

- `set_protocol_ies` keeps the extension additions of the message. It removed them.
- Every path of `paths` selects its value. Two did not: an IE without a name inside a value,
  and an IE inside a list with the same name.

## 0.2.0 - 2026-11-08

### Added

- `inspect::register()`: the trees of one protocol can then contain the handover containers of
  the other one, such as S1AP in NGAP (TS 38.413 clauses 9.3.1.20 and 9.3.1.21).
- The feature `std`, which `register()` needs.
- `ObjectSet`: a message of the specification with its IEs. `object_sets()`,
  `object_set(direction, code)` and `object_set_named(name)` of the marker type return it.
- `Direction` and `Presence` include their ASN.1 names.
- TOY exercises the shared generator, reader, writer and inspection code.
- `set_ie::<T>(value)` of a message and a transfer. `Ie::field` and `Ie::field_of` create an IE.

### Changed

- **Breaking** `Criticality` is one type for all protocols, with the variants `Reject`,
  `Ignore` and `Notify`.
- **Breaking** `build_ngap!` and `build_s1ap!` take only the message. A criticality before it
  is that of the PDU.
- **Breaking** the kinds of a PDU have the names of the messages, such as `NGSetupFailure`.
- **Breaking** `Reader` and `Writer` have one method for each form, with `extensible: bool` as
  the last argument.
- **Breaking** `Reader::index(root, additions, extensible)` replaces `enumerated` and
  `choice`.
- **Breaking** `ErrorKind` has `Path` and `Value` in place of eight kinds.
- **Breaking** an IE has one name in the macros and in the module `ie`: the one after its
  identifier.
- **Breaking** a SEQUENCE has no `new`. Write a struct literal.
- **Breaking** `decode` of a PDU borrows from the input. Call `into_owned()` to keep the PDU.
- **Breaking** the paths of `inspect` go into the tree of a PDU, not into its view.

### Removed

- **Breaking** `inspect::view` and the functions of a view. Use the tree.
- **Breaking** `json::to_value(&x)`. Write `x.to_tree()`.
- **Breaking** `with_ngap_ie_mut!` and `build_ngap_ie!`, and the ones of S1AP. Use `set_ie` and
  `Ie::field`.
- **Breaking** `procedure_name()` of a PDU. Use `kind()`.
- **Breaking** `encode_into` of a PDU. Call `oxirush_aper::encode_into(&pdu, &mut octets)`.
- **Breaking** `unconstrained`, `semi_constrained`, `semi_constrained_unsigned` and
  `ia5_string` of the reader and the writer.

### Fixed

- `check_path` accepts `*` for an IE inside a value, as `select` does.

### Migration from 0.1

| 0.1 | 0.2 |
|-----|-----|
| `json::to_value(&x)` | `x.to_tree()` |
| `Criticality::reject` | `Criticality::Reject` |
| `pdu.direction() == "InitiatingMessage"` | `pdu.direction() == Direction::Initiating` |
| `build_ngap!(InitiatingMessage, NGSetup, NGSetupRequest, ...)` | `build_ngap!(NGSetupRequest, ...)` |
| `build_ngap!(SuccessfulOutcome, NGSetup, IGNORE, NGSetupResponse, ...)` | `build_ngap!(IGNORE NGSetupResponse, ...)` |
| `NgapPduKind::Unsuccessful_NGSetup` | `NgapPduKind::NGSetupFailure` |
| `with_ngap_ie_mut!(m, M, AMF_UE_NGAP_ID(id) = 9u64)` | `m.set_ie::<ie::AMF_UE_NGAP_ID>(9u64)` |
| `build_ngap_ie!(REJECT Item(v))` | `ie::Item::field(Criticality::Reject, v)` |
| `build_ngap_ie!(Msg, Cause(v))` | `ie::Cause::field_of::<Msg>(v)` |
| `inspect::message_ies(name)`, `message_ie_criticalities(name)` | `Ngap::object_set_named(name)?.ies` |
| `inspect::message_criticality(name)` | `Ngap::object_set_named(name)?.criticality` |
| `inspect::message_named(name)` | `Ngap::object_set_named(name)` |
| `inspect::message_names()` | `Ngap::object_sets()` |
| `inspect::message_name(&pdu)` | `Ngap::object_set(pdu.direction(), pdu.procedure_code())?.name` |
| `inspect::ie_names()`, `inspect::item_criticality(id)` | `Ngap::ie_names()`, `Ngap::item_criticality(id)` |
| `reader.unsigned(0, 255)`, `writer.unsigned(v, 0, 255)` | `reader.unsigned(0, 255, false)`, `writer.unsigned(v, 0, 255, false)` |
| `reader.unsigned_extensible(0, 255)` | `reader.unsigned(0, 255, true)` |
| `reader.enumerated(root, additions, ext)`, `reader.choice(...)` | `reader.index(root, additions, ext)` |
| `pdu.procedure_name()` | `pdu.kind()`, or `pdu.to_string()` |
| `ErrorKind::NoSuchMember`, `NothingSelected`, `NotOpened` | `ErrorKind::Path` |
| `ErrorKind::Form`, `Edit`, `Limit` | `ErrorKind::Value`, or `Path` for the limits of a path |
| `ie::OverloadResponse` | `ie::AMFOverloadResponse` |
| `GUAMI::new(plmn, region, set, pointer, None)` | `GUAMI { plmn_identity, amf_region_id, amf_set_id, amf_pointer, ie_extensions: None }` |

## 0.1.0 - 2026-10-24

The first release implements aligned PER (ITU-T X.691, 02/2021) for the ASN.1 of NGAP (TS 38.413) and
S1AP (TS 36.413).

- `Reader` and `Writer` have a method for each kind of field.
- `Octets`, `Bits`, `BitString` and `ObjectIdentifier` are the values without a native type.
- `AsnType`, `Decode` and `Encode` are the traits of a type. `decode`, `encode` and
  `encode_into` convert whole values.
- `decode_with_faults` returns what is not canonical in an encoding, and `decode_strict`
  refuses it. `encode_strict` refuses a value outside the root of a constraint.
- `protocol` has the traits and the macros of a protocol crate.
- `check` compares a PDU with its specification and builds Criticality Diagnostics.
- `check_transfer` and `check_transfer_structure` validate contained transfers.
- The feature `inspect` has JSON trees and paths for the protocol crates.
- `no_std` with `alloc`, no dependency by default, and no `unsafe` code.
