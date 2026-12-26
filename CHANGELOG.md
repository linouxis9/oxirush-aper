# Changelog

All notable changes to `oxirush-aper` are recorded here.

## 0.5.0 - unreleased

### Security

- `Debug` shows lengths for `Octets`, including message, IE and private open values. Use `as_slice` for explicit byte access.
- Report the length of invalid open type and unbounded OCTET STRING text in tree errors.
- No error and no `Debug` prints a key. In 0.1.0 to 0.4.0, `Debug` of a PDU prints a key in a
  message that should not have one, and the error of a tree prints the start of a key with a
  wrong digit. `Debug` of a `Reader` or a `Writer` prints its octets. If one of these versions
  wrote to a log, look for keys in that log.

### Added

- `inspect::tree_of_ie()`: the tree of a PDU with the IEs of its message that one name
  names alone decoded, and each other IE as its octets in its place; `inspect::named_ie()`,
  the IE that a path names after the root. A path into that IE selects and edits in this
  tree as in the tree of the PDU. `inspect::select()` and `inspect::set()` take a path read
  once (`oxirush_utils::tree::Path`) as well as its text.
- `inspect::tree_with_ie_alone()`: the tree of a PDU with the IEs that one name names,
  decoded, and no other IE, in which a path into those IEs selects what it selects in the
  tree of the PDU.
- `initiating()` of the kind of a PDU that `__procedures!` writes (`NgapPduKind` of
  oxirush-ngap, `S1apPduKind` of oxirush-s1ap): the initiating message of the procedure
  of a successful or an unsuccessful outcome, which the outcome answers. It is `None`
  for an initiating message and for a procedure that the specification does not have.
  The protocol crates have it with no change of their generated files.
- `Encode::room`: the number of octets that `encode` reserves for a value, 64 by default.
  A generated string, a container of IEs and a message return the length of the octets
  that they hold.
- `from_items()` and `items()` of each type that is a list of single containers of IEs, as
  `ERABToBeSetupListCtxtSUReq` of S1AP. `from_items` gives each item its identifier and the
  criticality that the specification assigns it. `items` decodes each item.
- `Deviation::InList`: `check()` compares the items of each list with what the
  specification assigns them. It reports an item with another criticality, of another IE or
  that does not decode, and names the list and the position of the item. The caller wrote
  the criticality of each item, and `check()` did not say when it was wrong.
- `unsigned_from()`, `signed_from()` and `signed_unbounded()` of `Reader` and `Writer`: an
  `INTEGER` without an upper bound, or without a lower one. `unsigned(0, u64::MAX, false)`
  has another encoding.
- `Deviation::InExtensions`: `check()` compares the extensions of a value with those that its
  type has. An unknown one with the criticality `reject` makes a receiver reject the message.
- `ErrorKind::UnexpectedIe`, and `ErrorIe::list` with the list that holds the IE of an
  error.
- `From<Ipv4Addr>`, `From<Ipv6Addr>`, `From<IpAddr>` and `From<(Ipv4Addr, Ipv6Addr)>` of a
  `TransportLayerAddress`, and `ip_addresses()`, which gives its two addresses.
- `put_ie::<T>(value)` of a PDU, of a message and of a transfer: it changes the IE, or adds
  it with the criticality and at the place that the specification gives it. `set_ie`
  changes an IE that is there.
- `OPT Name(option)` in the macros that build a PDU: the IE is written when the option has
  a value.
- `Error::is_of_later_version()`: the octets hold an ENUMERATED or a CHOICE with an index
  after the extension marker that this version does not have.
- The generator writes a table on the page of each message and of each transfer: its IEs,
  with the type, the presence and the criticality of each. A field whose octets contain a
  type names the type.

### Changed

- `check_structure` skips fragmented IE values without collecting them.
- IE readers skip unselected fragments without copying them. They assemble selected values only when needed.
- **Breaking** Both `utf8_string` methods take size bounds and an extension flag. Use `0, UNBOUNDED, false` for unconstrained strings. The writer returns a `Result`.
- Trees omit assigned extension criticalities and preserve explicit overrides.
- Encoding and decoding are faster. The number of instructions for values of NGAP,
  counted on x86-64:

  | Value | Encoding | Decoding |
  |---|---|---|
  | AMF-UE-NGAP-ID | 282 → 213 | 171 → 113 |
  | NAS-PDU, 60 octets | about 1,000 → 214 | 126 → 74 |
  | NAS-PDU, 300 octets | about 1,000 → 272 | 142 → 89 |
  | AMFName | 752 → 395 | 610 → 455 |
  | GUAMI | 465 → 243 | 276 → 168 |
  | UserLocationInformationNR | 1,284 → 297 | 336 → 276 |

- `encode` allocates once for these values. An octet string of 60 octets took two
  allocations.
- `check` encodes the value of an IE again only when the value uses an extension of its
  type. It takes about 45 % fewer instructions for a PDU of NGAP, and 40 % fewer for one
  of S1AP.
- A PDU and the IEs of a message are read at fixed places where a sender wrote them in the
  usual layout. `decode` of a PDU takes a quarter of the instructions, `protocol_ies` 30 %
  fewer. Another layout is read as before.
- `check_structure` allocates nothing for a message without a deviation, and takes less
  than half the instructions.
- The tree of a PDU is written and read faster (feature `inspect`): `to_tree` and
  `from_tree` take about half the instructions for PDUs of NGAP and of S1AP, and
  allocate less. A value is decoded once to make its tree, where it was decoded, encoded
  and decoded again. The bindings no longer hold code for this, and a program with the
  trees of NGAP is about 450 KB smaller.
- The bindings read and write the extension bit and the presence bits of a SEQUENCE as
  one number. Generate them again to get this. The generator refuses a SEQUENCE with an
  extension marker and 64 members that may be absent, which it accepted: the marker is
  the 65th bit.
- `BitString::from([u8; N])` allocates nothing for eight octets or fewer.
- `Reader::octet_array` of two octets reads nothing when only one is left. It read that
  octet before the error.
- **Breaking:** the feature `inspect` takes oxirush-utils 0.6: its trees and paths are the
  types of that version. The text of a refused value is shorter, and says what was
  expected and what was found: `invalid Cause: expected a name, found 0 at /protocol`.
- The texts of errors are shorter: `UE-Core-ID (IE 10), at position 1, must come before
  UE-RAN-ID (IE 11)`.
- The errors of a bit string, of a character string and of an object identifier of a tree
  have the same form: `expected 2 octets for 12 bits, found 3`.
- An IE that a message or a transfer does not have no longer compiles in the macros that
  build a PDU and in `Ie::field_of`. It was an error of the kind `Argument` at run time. A
  criticality before the IE writes it, as `IGNORE Name(value)`.
- **Breaking:** an IE that a message or a transfer does not have no longer compiles in the
  macros that read IEs. No valid message has it, so the call was a mistake. The method `ie`
  of a PDU or a message still reads any IE.
- **Breaking:** `Reader` and `Writer` return an error of the kind `Argument` for an argument
  that is not possible, such as a lower bound above the upper one or more than 64 bits. A
  debug build panicked, and a release build read or wrote other octets. `Writer::bits()` and
  `Writer::index()` return a `Result` for it: write `?` after the call.
- `items::<L>()` skips an item of another IE only when its criticality is `ignore` or
  `notify`. An item of criticality `reject` is an error of the kind `UnexpectedIe`. It
  skipped each of them.
- The iterator `Items` has the IE of the item as its parameter, in the place of the list.
- A reader takes three encodings that it refused, and notes each as a new `Fault`:
  the bitmap of 64 extension additions or fewer with its length in the form of more
  (`SmallLengthAsLarge`, X.691 §11.9.3.4), an extension bit set with no addition
  present (`NoAddition`, §19.1), and an extension addition of no octet that it skips
  (`EmptyOpenType`, §11.1.4). Each says its value without ambiguity, and a peer's
  encoder may write it; `decode_strict` still refuses it.
- Octets after a complete encoding are read, and a reader that notes faults notes them
  as `TrailingOctets` (X.691 §11.1.4): the value is the one that the octets before them
  encode. `decode`, the decoding of a PDU, the trees, the IEs of a message and the
  items of a list read past them, where they were an error ("the value is followed by N
  octets"); a message keeps them with its octets, and a PDU does not keep those after
  it. `decode_strict` still refuses them. The octet of an encoding of no bit is
  padding: one that is not zero is noted as `Padding`, where it was refused as an octet
  after the value. `Reader::finish` takes `&mut self`, returns nothing and puts the
  reader at the end of its octets.
- A reader notes a value or a size of the root of an extensible constraint that is
  after the extension bit set, in the form of one outside the root, as
  `RootAsExtension` (X.691 §13.1, §16.6, §17.3, §30.4): an INTEGER, an OCTET STRING, a
  BIT STRING and a known-multiplier character string. The reader took them without a
  fault, so `decode_strict` took them; it now refuses them.

### Fixed

- `set_protocol_ies` refuses to discard unreadable extension additions. It leaves the message unchanged on failure.
- `put_ie` preserves untouched IE headers, repeated fields and extension additions, including noncanonical encodings.
- Reject spare constrained-integer lengths and truncated open types of unknown CHOICE additions.
- Decode each known extension using the type assigned by its enclosing object set.
- `ErrorKind::Limit` distinguishes a local representation limit from a protocol error. An object identifier accepts the full 32-bit range of its second arc under 2.
- `answer` prioritizes transfer syntax errors regardless of IE criticality. `Deviation::inner` exposes nested diagnoses. `omitted_diagnostics_items` reports truncation.
- Use exact ASN.1 names for registry entries. Reject unresolved types and object sets.
- Check the relative order of known extension IDs, even if both use Ignore.
- Report a repeated extension ID with its first position.
- Resolve an extension container by its type, including aliases and indented definitions.
- Check the values, padding and nested IEs in CHOICE extension additions.
- `from_tree` accepts raw octets of a type from an unregistered protocol.
  Use a hex string or `{"octets": "…"}`.
- An ENUMERATED or a CHOICE of a later version is `Deviation::OutsideRoot`, and its cause is
  the one of the criticality of the IE (clause 10.3 of TS 38.413 and TS 36.413). It was
  `Deviation::UndecodableIe` with `transfer_syntax_error`.

### Removed

- `check::deviations`, `check::structure_deviations` and `check::Wrong`, which were hidden
  from the documentation. `check()` and `check_structure()` of a PDU report the same.

## 0.4.0 - 2026-11-16

The trees of a protocol crate are read and written by one walker over a table of the
types that the generator writes, in the place of an `impl Tree` on each type: the same
trees and errors, in less time, and with tens of thousands of generated lines fewer.
oxirush-ngap 0.8 and oxirush-s1ap 0.6 take this version.

### Added

- `inspect::at` gives the type of the value at a path of the tree of a PDU, from an IE
  of a message through members, alternatives, entries of lists, transfers and the IEs
  that a transfer, an extension container or a value holds by name: the name of the
  type, what its tree takes, and the IEs of the object set of a transfer or of an
  extension container. `inspect::tree_at` reads octets of that type as the tree of a PDU
  shows them. The `inspect` module of a protocol crate has `at(path)` and
  `tree_at(path, octets)`.
- `inspect::takes` says what the tree of a value of each type takes, as an
  `oxirush_utils::tree::Takes`: the members of a SEQUENCE, the alternatives of a CHOICE,
  the names of an ENUMERATED, the readable form of a well-known type, the bounds of a
  number and the size of octets. The IEs of a container are a message, and a transfer is
  the value that its octets contain.
- `value_tree` and `value_from_tree` in the `inspect` module of a protocol crate: the
  tree of a value of a type of the bindings, as the tree of a PDU shows it, and the
  value that a tree writes. They take the place of `Tree` on each type.
- The extension set of each type that has an extension container: the generator writes
  them (`__extension_sets!` in `inspect_registry.rs`), and `inspect::Protocol` has them
  (`extension_sets`, `extension_set`).
- `encode_into` of a PDU of a protocol crate appends its octets to a buffer that the
  caller keeps. `encode` now allocates the octets of the PDU once, at their size.
- `inspect::schema` (hidden, with `inspect`): the types of a protocol as one table, and
  a walker that reads the octets of a value of a row as its tree and writes a tree as
  its octets, with the reader and the writer of the typed bindings and their errors.

### Changed

- Breaking: a type of the bindings no longer implements `json::Tree`. The generator
  writes the table of the types of a protocol (`SCHEMA` in `inspect_registry.rs`, one row
  for each type), and the walker of `inspect::schema` reads and writes the trees of the
  IEs, the transfers and the messages: the same trees with the same errors.
  oxirush-ngap has 30,690 generated lines fewer, oxirush-s1ap 13,168. The typed decoder
  still says whether a value is exact.
- Breaking: `json` and the functions of `protocol` behind the methods that the bindings
  generate (`of_message`, `protocol_ies`, `set_protocol_ies`, `message_octets`,
  `holds_key`, `items_of_fields`) are hidden from the documentation: a program calls the
  methods of the PDUs and messages of oxirush-ngap and oxirush-s1ap. `protocol::ie_name`
  is private.
- Breaking: the macros of a protocol crate no longer write the module `hooks` and its
  `--cfg oxirush_<protocol>_hooks`. `__hooks!` is removed, and `__procedures!` and
  `__inspect!` no longer take `hooks`. The fuzz targets of `protocols/fuzz/` find the
  types of the protocol from the crate's `Deviation`, and call the public API alone.
- Breaking: the paths of a protocol read its types from the table of the types.
  `inspect::kinds` makes, once, what the generator wrote as the list of the types
  (`__types!` in `inspect_registry.rs`, with `__names!`, `__kind!`, `__shape!` and
  `__optional!`), which is removed. `inspect::Protocol` has no `types` and no
  `enumerations`, and has `enumerated`, the names of the values of an ENUMERATED. The
  paths read the same types: oxirush-ngap has 1,182 generated lines fewer, oxirush-s1ap
  557. The generator no longer writes `type_form`.
- oxirush-utils 0.3. A tree holds the names that the table of the types gives
  (members, alternatives, values of an ENUMERATED, IEs, messages) without copying them:
  the tree of an NGAP INITIAL CONTEXT SETUP REQUEST of 212 octets takes 119 allocations
  instead of 206.
- The tree of a PDU is read from its octets in one pass with the table of the types,
  each IE by name, without decoding a view first: the same trees, in 11.6 µs in the
  place of 27.5 µs for an NGAP INITIAL CONTEXT SETUP REQUEST of 212 octets. A row of the
  table has the name of its type in the bindings, and `inspect::Typed` says whether
  octets are a value that writes them back (`shown`) and the row of its type (`row`).
- The message of a tree is written in one pass with the table of the types, each IE by
  name and each transfer as its decoded value: the same octets, in 7.0 µs in the place
  of 29 µs for an NGAP INITIAL CONTEXT SETUP REQUEST of 212 octets. A tree that the one
  pass does not write, such as one with an error, is written through the view, which
  says why: the errors and their order are those of before.
- The generator writes a perfect hash of the names of the IEs (`IE_HASH`) and of the
  types of the bindings (`TYPE_HASH`) beside `SCHEMA`: a name is found in one probe of
  `inspect::Hashed` and one comparison. On an NGAP INITIAL CONTEXT SETUP REQUEST of 212
  octets, `paths` takes 9.9 µs where it took 10.9 µs, `select` 2.0 µs (2.3 µs), and
  `from_tree` 6.8 µs (7.1 µs).
- `inspect::Protocol` has the rows of the containers of IEs (`containers`) and the index
  of each IE in `ie_names` by its identifier (`ie_index`), made when the tables are
  compiled. The tree of an NGAP INITIAL CONTEXT SETUP REQUEST of 212 octets takes 7.8 µs
  where it took 8.6 µs, and its PDU is written from it in 6.3 µs (6.8 µs).
- The tree of a PDU writes a transport layer address from its bits, and an IPv4 address
  without the machinery of `fmt`: the tree of an NGAP INITIAL CONTEXT SETUP REQUEST of
  212 octets takes 7.3 µs where it took 7.7 µs.

### Removed

- `inspect::enumerations` and `inspect::forms`: the readable form and the values of an
  ENUMERATED are read from the row of the type.
- `Serialize` and `Deserialize` of `Criticality` and `Presence` with `inspect`, and the
  `impl_serde!` that the generator wrote after each type with the feature `serde` of a
  protocol crate: oxirush-ngap and oxirush-s1ap no longer have that feature. A value goes
  to JSON through its tree, `to_tree()`, which any serde format serializes.
- From the repository: the README sections "The macros of a protocol crate" (with
  `tests/toy/`) and "With oxirush-ngap" (with `family/`), and `tests/readme.rs` with
  `protocols/tests/readme.py`. The macros are shown in the READMEs of oxirush-ngap and
  oxirush-s1ap and tested on TOY (`protocols/toy/`); the README blocks run as
  documentation tests.

### Generator, tests and fuzzing

- The generator writes the dictionaries of the fuzz targets of a protocol beside its
  bindings: `fuzz/octets.dict`, the header of each message and each IE of each message
  as aligned PER writes them, and `fuzz/names.dict`, the names of the messages, the IEs,
  and the members, alternatives and values of the types. The fuzz workflows pass the
  first to `decode`, `json` and `exact`, and the second to `paths`, `edit`, `tree` and
  `jer`; the Reproduce workflow and the TOY job compare both with what the generator
  writes.
- The tests of the tables that `__protocol!` and `__inspect!` wrote into each protocol
  crate are the checks of `checks`, behind the hidden feature `__checks`: a protocol
  crate runs them from `tests/` with `__registry_tests!` and `__inspect_tests!`.
- `checks::generated` makes the tree of a message from the tables of its protocol, with
  octets that say each choice: the IEs of its object set, each value within the root of
  its constraints. `__generated_tests!` writes a test that writes 16 such trees of each
  message as PDUs, encodes and decodes each, compares the tree read back with it and
  checks the PDU. The fuzz target `generated` of `protocols/fuzz/` does the same with
  the fuzzer's octets, and with `GENERATED_SEEDS` writes each PDU into that directory as
  a seed of the targets that read octets.
- The fuzz targets that start from a fixture PDU (`edit`, `tree`, `transfer` and `jer`)
  skip PDUs whose tree has more than 32,768 values, which took 3 to 5 seconds an
  execution. Skipped PDUs keep their index, so existing corpus inputs pick the same PDU.

### Migration from 0.3

| 0.3 | 0.4 |
|-----|-----|
| `Tree::to_tree(&value)`, `T::from_tree(..)` on a type of oxirush-ngap or oxirush-s1ap | `inspect::value_tree(&value)?`, `inspect::value_from_tree::<T>(&tree)?` of that crate |
| `serde_json::to_string(&criticality)`, `features = ["serde"]` of a protocol crate | `to_tree()` of the PDU, which any serde format serializes |
| `inspect::enumerations`, `inspect::forms` | `inspect::at(path)` of the protocol crate, and what its `takes` says |
| `__hooks!`, `hooks` in `__procedures!` and `__inspect!` | nothing |

## 0.3.0 - 2026-11-09

A path of `inspect` is the names of the tree joined: `value` after the name of an
IE is refused, with the path to write. oxirush-ngap 0.7 and oxirush-s1ap 0.5 take
this version.

### Added

- `Deviation::rejects` and `check::answer`, the rule of clause 10.3 of TS 38.413 and
  of TS 36.413 that a receiver of a message acts on, which each receiver wrote: whether
  a deviation rejects the message, and the protocol cause of the answer to all the
  deviations of a message, with whether it rejects the message. The cause is that of
  the first deviation that rejects it, even after one of the criticality `notify`
  (clause 10.5), or of the first that the receiver reports; an IE of the criticality
  `ignore` is ignored, also one whose value does not decode.

### Changed

- A path of `inspect` is the names of the tree joined: `value` after the name of an
  IE, or after its position, where its value has no member of that name, is refused
  by `select`, `check_path`, `enumerated_at`, `set`, `remove`, `insert` and `open`
  with the path that the names of the tree write, without it and without each such
  `value` after another IE: ``a path is the tree's names joined: write
  `/ngap/Cause/nas`, at /ngap/Cause/value/nas``. The `value` of a bit string whose
  size varies stays, with its `length`. The paths refused it as a name that the
  value has not, or as a path that selects nothing where the IE is not there, and
  `check_path` took it after an identifier that has no type; `open` opened nothing.
- oxirush-utils 0.2.2, whose readers of a tree refuse a name that a type has not
  with the nearest of its names, where it has more than twelve.
- The writer of the test of a README, `protocols/tests/readme.py`, compiles the
  test with the features that `required-features` of the `[[test]]` named `readme`
  of the crate's Cargo.toml names, and always where it names none: it compiled it
  with `serde` alone. A crate whose test needs `serde` names it there:
  `[[test]] name = "readme" required-features = ["serde"]`.

### Fixed

- `from_tree` with debug assertions panicked on a tree that writes the name of an extension
  container or of a transfer in another spelling, such as `iEExtensions`.
- `tree_of_jer` reads a transfer, the octets of an `OCTET STRING (CONTAINING …)`,
  that the JSON Encoding Rules write as the value that it contains, as pycrate
  writes it, as its decoded value: it made it `{"octets": null}`, which `from_tree`
  refused. The PDUs of the vectors of oxirush-ngap with a transfer, 169 of its 479,
  were not written from the values of pycrate.
- `protocols/benches/build_cost.py` reads a relative path that a `--config` gives,
  a file of configuration or the value of a key `path`, as one of the crate, where
  cargo reads it: it built a copy of the crate with the path resolved against the
  copy, and a patch of the build failed.

## 0.2.1 - 2026-11-08

### Added

- `Deviation::ExtensionAdditions`: extension additions after the IEs of a message
  or of a transfer, which its extension bit says follow its container (X.691
  §19.7 to §19.9), what a later version of its type adds. `check` and
  `check_structure` report them after the IEs, with the bit at which they start:
  a receiver skips them and answers nothing for them, and the codec of the type,
  which has no place for them, writes the message without them.

### Fixed

- `set_protocol_ies` keeps the extension additions of the message after the IEs
  that it writes, as they were: it wrote the message without them, and `check`
  said nothing of them. The nightly fuzzing of oxirush-s1ap 0.4.0 found a RESET
  ACKNOWLEDGE with some, which the target `exact` put back shorter.
- Each path that `paths` lists selects its value, where the fuzzing of
  oxirush-ngap 0.6.0 and oxirush-s1ap 0.4.0 found two kinds of tree in which it
  did not:
  - an IE that a value holds alone and that has no name, as one of an
    identifier that NGAP does not have in the `choice-Extensions` of
    `SONInformation`, is its identifier in digits in a tree, which `from_tree`
    reads: `select`, the edits and `check_path` take the digits after the
    member that holds it, where no segment is a position, as they took
    `@id=N`;
  - an entry of a list of IEs, or of a container in the place of the value of
    an IE, that holds the IE whose value the list or the container is, as an
    `E-RABSetupListCtxtSURes` in the list of that name, is listed by its
    position: after an IE its name stays on the IE, and `select` took the name
    of the entry so, for the list itself, and its criticality for the one
    beside the IE.

## 0.2.0 - 2026-11-08

### Changed

- The paths of `inspect` read the tree of a PDU, the family `Trees` on the engine of
  oxirush-utils: an IE goes by its name, its position or `@id=N` to its value, as in a
  NAS message, `criticality` after the value is the criticality beside it, the IEs of
  a container go by name in its place, and an IE that a value holds alone by its
  name after the member that holds it. The view is the codec of a tree, which the
  protocol crates no longer show: `tree_parts` writes a tree, and `tree_of_jer` reads
  the values of a PDU that another implementation wrote in the JSON Encoding Rules.
  A tree has a transfer as its value or as `{"octets": "…"}` alone, and no other form.
- oxirush-utils 0.2.1, whose `Next::entry_member` and `Next::beside` the trees take.
- `Criticality` is the type of the bindings too: for the `Criticality` of the
  ASN.1 of a protocol, the generator writes `pub use oxirush_aper::Criticality`,
  and this crate gives it its codec, its tree and its serde. `Display` and
  `name()` give `reject`, `ignore` and `notify`, as ASN.1 names them.
- `Direction` is the direction of a PDU: `Pdu::direction()`,
  `Message::DIRECTION`, the object sets, `Deviation::UnknownProcedure` and the
  errors of a wrong message have it. `Display` and `name()` give
  `InitiatingMessage` and the two others, which `named()` reads.
- `ObjectSet` is public: the direction, the procedure code, the name and the
  criticality of the procedure of a message, and each IE of its object set with
  its criticality and its `Presence`, which, as `Criticality`, the bindings take
  for theirs. The marker type of a protocol finds them: `object_sets()`,
  `object_set(direction, code)` and `object_set_named(name)`, beside
  `ie_names()` and `item_criticality(id)`.
- `build_ngap!` and `build_s1ap!` take the message alone, and the criticality
  of the PDU before it where it is not that of its procedure:
  `build_ngap!(IGNORE NGSetupRequest, ...)`. A variant of the kind of a PDU is
  the name of the type of its message, as `NGSetupFailure`.
- `set_ie::<T>(value)` of a message and of a transfer changes an IE, and
  `Ie::field(criticality, value)` and `Ie::field_of::<M>(value)` build one.
- A field of the macro that extracts IEs takes the one value that the type of an
  IE is a name for by `From`, which the bindings implement, as
  `From<AMFUENGAPID> for u64`.
- `Reader` and `Writer` have one method per form, with `extensible: bool`
  last: `unsigned(lower, upper, extensible)`, `signed`, `octet_string`,
  `bit_string`, `printable_string` and `visible_string`.
  `Reader::index(root, additions, extensible)` reads the index of an
  `ENUMERATED` and of a `CHOICE`, as `Writer::index` writes it, and its error
  says that the type has no such index.
- The methods of the PDU of a protocol and its `Display` are written once, in
  `__pdu!`, which the protocol crate calls with the clauses of its specification
  that their documentation cites, the octets of a UE CONTEXT RELEASE REQUEST for
  its examples, and the IEs of the identifiers of a UE that `Display` shows. The
  generator writes the types, their codecs and the registry alone.
- A PDU decodes one way: `decode` borrows the octets of its message from what it
  is given, and `into_owned()` keeps it after them. `decode_value` is the one way
  to the message, which borrows from the PDU.
- `decode` and `encode` of a PDU are its codec, `set_protocol_ies` writes the
  message with the codec of the container, and `check` and `check_structure` read
  the container once, with a reader that notes its faults for `check`: the
  readers and the writers that did the same octet by octet go, and so does the
  walk that skipped to an IE of the usual layout. `field`, the walk of the
  readers and the macros, stays.
- An error has the kinds of what a program does with it: the eight of the paths and
  of the JSON forms are two, `Path` (a path that is not well formed, a name that the
  value at its place cannot have, an edit that selects nothing, a path past the
  limits) and `Value` (JSON that is no value of its type or no tree, a tree nested
  past the limits, an edit that is refused). Its public surface is `kind()`, `ie()`,
  `reason()`, `fields()` and `Display`: the functions that make one are hidden, for
  the bindings alone.
- An IE has one name in the macros and in the module `ie` of a protocol: the one
  after its identifier, as `AMFOverloadResponse`. The name of its type, which the
  one IE of a type had too, as `OverloadResponse`, is no longer one.
- The generator writes no `new` for a `SEQUENCE`: a struct literal builds one,
  with its members by their names. The `new` of a bit string of one size, which
  refuses a number that its bits do not hold, stays. The macro of the
  protocols builds the criticality diagnostics of a protocol with literals.
- The inspection tables of a protocol write the names of the members of each
  `SEQUENCE`, of the alternatives of each `CHOICE` and of the values of each
  `ENUMERATED` once, in its module `names`, which the trees of the bindings and
  the paths share: the bindings of NGAP are 2926 lines shorter, those of S1AP
  1259.
- oxirush-utils 0.2.0, whose trees read a member of a `SEQUENCE` by its name.
- The generator writes the codec of each member of a `SEQUENCE` in one line:
  the bindings of NGAP are 4794 lines shorter, those of S1AP 2106.

### Fixed

- `check_path` takes `*` in an IE that a value holds alone, as `select` does: the
  value of the IE and the criticality beside it.
- `family/` runs the block of the README that uses oxirush-ngap with the revision
  of oxirush-ngap that takes this crate, which no published version does yet:
  its copy of the block was that of 0.1.
- The generator writes the oracle of a protocol whose CHOICE of a fixed-size BIT
  STRING longer than 16 bits has an alternative of the type NULL: the fix-up of
  rasn's decoder of such a CHOICE refused that alternative as one that it did not
  recognize. TOY has one, in `NodeID`.

### Removed

- The oracle of the tests of the protocol crates, rasn, which the benchmarks
  alone keep: `protocols/oracle/` and its tests `codec.rs` and `compare.rs`, the
  comparison of a value with rasn (`read`, `same_octets`, `same_json`), the
  observer of the hooks of a protocol crate (`hooks::observe`) and
  `Protocol::jer`, which only the oracle read, and the list of its types that the
  generator wrote, `oracle/src/types.rs`; `tests/rasn.rs`, the dev-dependency on
  rasn, and the fuzz target `value`, which compared a value with rasn. The
  bindings for rasn of a protocol crate, `rasn/src/bindings.rs`, which the
  generator writes with the fix-ups of rasn's codec that they need, and
  `protocols/rasn/`, their codecs in the place of rasn's, are those of the
  benchmarks; the vectors of pycrate, the captures and the comparison with
  Wireshark stay.
- The family of the paths of a view and the functions of a view that only the
  protocol crates called: `view_parts`, `of_the_pdu` and `view_of_jer`.
- `inspect::view`, and what the view of a PDU kept for edits that only a view
  written by hand made, now that it is the codec of a tree alone: the marks
  `_edited`, `_original_id`, `_ie_name` and `_raw_message`, an IE written with
  its name as its `id`, and the octets received of a transfer or an IE beside an
  edited value, which a tree never has (`EDITED`, `written_ie`,
  `received_transfer`). `inspect` exports `named_ies` and `listed_ies` alone of
  what reads a view, which the tests of the tables take. The tests of a view
  written by hand, `tests/inspect.rs` and those of `tests/trees.rs` that TOY
  has, go: `tests/trees.rs` keeps the tests of a protocol written by hand for
  what TOY cannot have, types that hold one another 256 deep and the types of
  another protocol.
- `json::to_value(&x)`, which is `x.to_tree()`.
- `protocol::CriticalityOf`, the associated type `check::Diagnostics::Criticality`,
  the parameter of `protocol::ObjectSet` and the conversions between two
  criticalities.
- The `procedures` module of a registry, and the second decoding of each IE that
  a build with debug assertions made in `check()`.
- `check::deviations`, `check::structure_deviations` and `check::Wrong` are
  hidden: only the checks of a PDU call them.
- The macros `__with_ie_mut!` and `__build_ie!` (`with_ngap_ie_mut!` and
  `build_ngap_ie!` of the protocol crates), the module `messages` of a
  registry, `protocol::__Field`, and `Protocol::__procedure_criticality`.
- `ErrorKind::NoSuchMember`, `NothingSelected`, `NotOpened`, `Form`, `Edit` and
  `Limit`, which are `Path` or `Value`, and the functions of `Error` named after a
  kind, as `Error::argument`, which `Error::new(kind, what)` is (hidden).
- `procedure_name()` of a PDU: `kind()` names its message, and `Display` shows it.
- `encode_into` of a PDU, which `oxirush_aper::encode_into(&pdu, &mut octets)`
  is; `protocol::message_octets_as_its_type`, which `message_octets` is; and the
  hook `message_octets_both_ways`.
- `Message::__decode_owned`, and the fields of the `Protocol` of the generator
  that only the documentation of a PDU took: `aliases`, `ue_ids` (and `UeIds`),
  `release_request`, `release_display`, `other_message`, `no_message` and
  `examples`; `bindings()` takes no examples, and `__hooks!` no owned PDU.
- The `_extensible` twin of each form of `Reader` and `Writer`,
  `Reader::enumerated` and `Reader::choice`, and the forms that no binding
  takes: `unconstrained`, `semi_constrained`, `semi_constrained_unsigned` and
  `ia5_string`. The generator refuses an `INTEGER` without an upper bound and
  an `IA5String`, as it refuses the other types that it does not write.

### Migration from 0.1

| 0.1 | 0.2 |
|-----|-----|
| `json::to_value(&x)` | `x.to_tree()` |
| `Criticality::reject` (of the bindings) | `Criticality::Reject` |
| `pdu.direction() == "InitiatingMessage"` | `pdu.direction() == Direction::Initiating` |
| `Error::wrong_message(expected, held, "SuccessfulOutcome", code)` | `Error::wrong_message(expected, held, Direction::Successful, code)` |
| `impl Diagnostics { type Criticality = ...; }` | no such type: the criticality is `Criticality` |
| `build_ngap!(InitiatingMessage, NGSetup, NGSetupRequest, ...)` | `build_ngap!(NGSetupRequest, ...)` |
| `build_ngap!(SuccessfulOutcome, NGSetup, IGNORE, NGSetupResponse, ...)` | `build_ngap!(IGNORE NGSetupResponse, ...)` |
| `NgapPduKind::Unsuccessful_NGSetup` | `NgapPduKind::NGSetupFailure` |
| `with_ngap_ie_mut!(m, M, AMF_UE_NGAP_ID(id) = 9u64)` | `m.set_ie::<ie::AMF_UE_NGAP_ID>(9u64)` |
| `build_ngap_ie!(REJECT Item(v))` | `ie::Item::field(Criticality::Reject, v)` (trait `Ie` in scope) |
| `build_ngap_ie!(Msg, Cause(v))` | `ie::Cause::field_of::<Msg>(v)` |
| `inspect::message_ies(name)`, `message_ie_criticalities(name)` | `Ngap::object_set_named(name)?.ies` |
| `inspect::message_criticality(name)` | `Ngap::object_set_named(name)?.criticality` |
| `inspect::message_named(name)` | `Ngap::object_set_named(name)`, its `direction` and `procedure_code` |
| `inspect::message_names()` | `Ngap::object_sets()` |
| `inspect::message_name(&pdu)` | `Ngap::object_set(pdu.direction(), pdu.procedure_code())?.name` |
| `inspect::ie_names()`, `inspect::item_criticality(id)` | `Ngap::ie_names()`, `Ngap::item_criticality(id)` (a `Criticality`) |
| `reader.unsigned(0, 255)`, `writer.unsigned(v, 0, 255)` | `reader.unsigned(0, 255, false)`, `writer.unsigned(v, 0, 255, false)` |
| `reader.unsigned_extensible(0, 255)` (and of each form) | `reader.unsigned(0, 255, true)` |
| `reader.enumerated(root, additions, ext)`, `reader.choice(...)` | `reader.index(root, additions, ext)` |
| `pdu.procedure_name()` | `pdu.kind()`, or `pdu.to_string()` |
| `ErrorKind::NoSuchMember`, `NothingSelected`, `NotOpened` | `ErrorKind::Path` |
| `ErrorKind::Form`, `Edit`, `Limit` (of a tree) | `ErrorKind::Value` (`Path` for the limits of a path) |
| `ie::OverloadResponse` (the name of the type of an IE) | `ie::AMFOverloadResponse` (its name after `id-`) |
| `GUAMI::new(plmn, region, set, pointer, None)` (of the bindings) | `GUAMI { plmn_identity, amf_region_id, amf_set_id, amf_pointer, ie_extensions: None }` |

### Added

- The octets of an IE of one protocol may carry a type of another, as the
  transparent containers of a handover between 5GS and EPS do: S1AP's in
  NGAP, and NGAP's in S1AP (TS 38.413 clauses 9.3.1.20 and 9.3.1.21, TS
  36.413 clauses 9.2.1.56 and 9.2.1.57). The tables of a protocol name them,
  `foreign`, with the protocol of each, and a program registers the tables of
  that protocol with `register()`, which each protocol crate has in its
  module `inspect`. The trees, the views and the paths of the first protocol
  then write, open, list and edit such a container by the name of its type,
  with the tables of the other: its members, its IEs by their names and its
  enumerations. Without registration, the name is refused with the call that
  registers it. The generator writes the table from what the build of the
  protocol says, `Protocol::foreign`.
- The feature `std` holds the register, a lock of the standard library:
  without it, no protocol is registered. The build of the CI for
  `thumbv7em-none-eabihf` takes `inspect` and not every feature.
- TOY (`protocols/toy/`), a protocol of five procedures that the generator
  writes from its own ASN.1 modules as it writes NGAP and S1AP, with one of each
  form that the generator writes, an alternative of the type NULL among them. Its tests are those of what the generated
  crates share, which oxirush-ngap and oxirush-s1ap held twice: the codec and the
  `Display` of a PDU, its keys, the memory that a claimed count reserves, the
  macros and the readers, `check` and the Criticality Diagnostics, the errors,
  the trees and their paths. It is a member of the workspace of the crate and
  is not published: `cargo test` at the root tests the crate alone, `cargo test
  -p oxirush-toy` TOY, and cargo-mutants runs both on each mutant of the crate.
  The mutants of the generator are judged on its bindings too. The tests of
  `oxirush_aper::protocol` on the protocol written by hand in `tests/toy/` are
  those of TOY now; the README keeps that protocol for its examples, which run
  where TOY is not, in the package.

## 0.1.0 - 2026-10-24

The first version: the aligned variant of the Packed Encoding Rules, ITU-T
X.691 (02/2021), for the constructs that the ASN.1 of NGAP (3GPP TS 38.413)
and S1AP (TS 36.413) uses.

- `Reader` and `Writer`: a method for each field, with the bounds of its
  constraint as arguments. Whole numbers with and without a constraint or an
  extension marker, normally small numbers, length determinants with their
  fragments, the indexes of `ENUMERATED` and `CHOICE`, the preamble and the
  extension additions of a `SEQUENCE`, `OCTET STRING`, `BIT STRING`,
  `PrintableString`, `VisibleString`, `IA5String`, `UTF8String`,
  `OBJECT IDENTIFIER` and open types, which a writer encodes in place.
- A value outside the root of an extensible constraint is written as an
  extension, which a receiver of a later version of the type reads.
  `Writer::strict` and `encode_strict` refuse it: a sender of this version
  sends none.
- A value that is whole in another form than the one that its clause gives
  it is read, and noted as a `Fault` with its clause and its bit: a length
  of 127 or less in two octets, a fragment that is not the largest, a
  normally small number in the form of a larger one, a whole number in more
  octets than it needs, padding bits that are not zero, and an arc of an
  object identifier that starts with an octet that holds nothing (X.690
  §8.19.2).
  A reader of `Reader::noting` has them as its `faults`, `decode_with_faults`
  gives them, and `decode_strict` refuses them. An extension bit without an addition that is present, and an
  addition of no octet, are refused by every reading.
- The values: `Octets`, which borrows from the octets that are decoded or
  owns its own, `Bits` for a bit string of 64 bits at most, `BitString` for
  the others, and `ObjectIdentifier`.
- `AsnType`, `Decode` and `Encode`, which generated bindings implement, and
  `decode`, `encode` and `encode_into` for a complete encoding.
- `Error`, with an `ErrorKind`, the reason, and the names of the fields on the
  way to where a decoding stopped. An error that the bindings of a protocol
  make about an IE of a message has it: `ie()` gives an `ErrorIe`, the
  identifier of the IE, its `Criticality` and its position. The errors that
  bindings make of a PDU, of its message and of its IEs have one wording, in
  constructors of `Error`: `wrong_message`, `missing_ie`, `undecodable_ie`
  and the others.
- The `inspect` feature: `json`, with which bindings write and read their
  values as the trees of `oxirush_utils::tree` (`json::Value`), whose `Tree`
  the bindings implement: the form of the JSON Encoding Rules, with octets in
  hexadecimal in lower case, the members in their order and names read
  however they are written, and the readers of the ASN.1 types that the trees
  do not know (`read_bits`, `read_bit_string`, `read_text`,
  `read_object_identifier`, `read_octets`). A well-known type of 3GPP has a
  readable form, `Form`, which its tree shows and in which it is read, as
  well as in the form of the rules: `"208-93"` for a PLMN identity, a number
  for an identifier of a fixed size, an IP address for a transport layer
  address, the digits of an IMSI. A string of decimal digits is never read
  as octets: `"310410"` for a PLMN identity, or `"123456"` for a TAC, is
  refused with the two values that it could be (310-410 and the octets
  0x310410, which are 134-001), and octets whose hexadecimal has no letter
  are written after `0x`, as `"0x134001"`.
  And `inspect`, hidden from the documentation, the plumbing that NGAP and
  S1AP share: the views and the trees of their PDUs and the paths into a
  view, on the trees and the paths of `oxirush-utils`. An edit is done in the
  place of the view, at each place that its path selects or at none; `open`
  opens every place of a segment in one walk, and takes what each place has
  as a selection does. An alternative of the type `NULL` is `{"pLMNWide":
  null}`, whose `null` a path lists and selects. A view marks an IE, a
  transfer or a message whose typed value encodes to other octets than those
  received, and a tree has those octets in its place; every PDU that decodes
  has a tree, a procedure that the protocol does not have by its code and
  its direction, and a message that has no list of IEs or does not decode by
  its octets. The message of a procedure that the protocol does not have is
  a container of IEs to the paths too, each IE of the type of its
  identifier, so that what `paths` lists there is what `select` takes.
- The views of `inspect` read the value of an IE and a transfer as the trees do: in
  another form than the one of X.691, as with padding bits that are not zero, they
  are their octets with the `_decode_error` of `decode_strict`, which a path list
  lists, as it lists `_lossy`.
- `protocol::Transfer`: a transfer of protocol IEs, as
  `PDUSessionResourceSetupRequestTransfer` of NGAP, with its object set,
  which the generator writes into the registry of a protocol. The macros give
  its IEs the criticality that the set assigns, the trees take it from the
  set, and `protocol::check_transfer` and `check_transfer_structure` compare
  its octets with the set as `check` does a message. `Debug` of `Octets` and
  of `BitString` prints hexadecimal in lower case.
- `check`: how a PDU of an application protocol deviates from the object set
  of its message, as a `Deviation` that a protocol tells in its own types
  through `Diagnostics`, and what its receiver answers for it: the protocol
  cause, and the item of the Criticality Diagnostics of an IE of the
  criticality `reject` or `notify`, as an item is never `ignore`. A procedure
  that the specification does not have is `UnknownProcedure`, which a
  receiver answers by the criticality of the PDU.
  `criticality_diagnostics` makes the Criticality Diagnostics of an ERROR
  INDICATION from the deviations, in one call, with the procedure code and
  the triggering message, and `criticality_diagnostics_for_response` that of
  a response of the procedure, without them (TS 38.413 clause 9.3.1.3, TS
  36.413 clause 9.2.1.21): `Diagnostics::criticality_diagnostics` takes the
  procedure code and the direction as an `Option`.
- `protocol`: what the application protocols of 3GPP in aligned PER have in
  common, written once for oxirush-ngap and oxirush-s1ap. The traits that
  their registries implement: `Protocol` for the marker type of a protocol,
  `Pdu`, `Field`, `Container` for a message or a transfer of protocol IEs,
  `Message`, `Ie` for the marker type of each IE, by the names that the macros
  take, and `List` for an IE whose value is a list of single containers. The
  readers that the protocol crates give as `ies::<T>()`, `ie::<T>()` and
  `items::<L>()` of a PDU and of a message: `Ies` reads every occurrence of an
  IE in order and decodes that IE alone, from the octets of the message of a
  PDU, which it walks without allocating, or from a message that is decoded,
  and `Items` walks the items of a list without building it. A repeated IE
  stays visible to `ies`. `check` and `check_structure` of a PDU, the second
  for the container alone without decoding a value (`check::structure_deviations`),
  `protocol_ies`, `set_protocol_ies`, `of_message`, and the macros of the
  protocol crates, hidden from the documentation, which their public macros
  call with their own path: `build_ngap!` is `__build!` of this crate. The
  registry of a protocol invokes the macros that write its procedures, its
  IEs with their marker types, its lists, the tables of `inspect`, the
  module `hooks` of its fuzz targets and its oracle, and the tests of its
  tables. The README shows the macros on the protocol of `tests/toy/`.
  `inspect::view_of_jer` and `Protocol::from_jer`, beside `Protocol::jer`: a view
  whose values another implementation wrote in the JSON Encoding Rules, as a view of
  the crate has them, where a string of decimal digits is octets; the tests of the
  protocol crates read the values of pycrate with them.
- `#![no_std]` with `alloc`, no dependency without a feature, no `unsafe`.
- The crate, oxirush-ngap and oxirush-s1ap are released in step: the two
  depend on one version of it exactly (`=0.1.0`), re-export it with its value
  types, and build on its module `inspect`, which is hidden from the
  documentation and changes with them, so that a release of the crate is one
  of both. `json::Form`, `json::Characters`, `check::ProtocolCause` and
  `check::Wrong` are `#[non_exhaustive]`, as `check::Deviation` and the
  errors are: a later version may add to them.
- In the repository and not in the crate: `generator/`, the library that
  writes the bindings of a protocol on this crate, with the type of ASN.1 of
  each binding as the first line of its documentation and none of the
  banners of the sections of the modules, and the driver that the generator
  of each protocol crate configures (`generator::protocol`); fuzz targets and
  benchmarks; and what oxirush-ngap and oxirush-s1ap share beside their code,
  which each takes from a checkout of the repository at the revision that it
  records: `protocols/` (the oracle and its tests, the fuzz targets, the
  benchmarks, the scripts of the fixtures, of the package, of a workspace and
  of the revisions, and the writer of the test of a README) and the jobs of
  `.github/workflows/protocol.yml` and `protocol-reproduce.yml`.
- The tests hold on 32 bits as on 64, which CI runs on
  `i686-unknown-linux-musl`.
