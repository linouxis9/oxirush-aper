# Contributing to oxirush-aper

Add a regression test for each fix. Sign off your commits with `git commit -s`.
This certifies compliance with the [Developer Certificate of Origin](https://developercertificate.org/).

## Run the tests

```sh
cargo test --workspace
cargo test --workspace --all-features
cargo test --manifest-path generator/Cargo.toml
python3 -m unittest discover -s protocols/benches
python3 -m unittest discover -s protocols/tests/wireshark
```

Rust examples in the README and library documentation run as tests.
Use an assertion to show the expected result.

## Find the code

| Directory | Contents |
|---|---|
| `src/`, `tests/` | Published library and its tests |
| `generator/` | Generator for the bindings, registry and inspection tables |
| `protocols/toy/` | Small generated protocol that tests the shared macros, codec and validation |
| `protocols/` | Shared NGAP and S1AP tools, tests, fuzz targets and benchmarks |
| `benches/` | [APER benchmarks](benches/README.md) |
| `fuzz/` | Fuzz target for individual fields |

## Regenerate TOY

Run the following commands in `protocols/toy/` after changing the generator.
If you also changed an ASN.1 module, first update `build/asn1.sha256` with `sha256sum toy/*.asn > build/asn1.sha256`.

```sh
CARGO="$(command -v cargo)" cargo run --locked --manifest-path build/Cargo.toml
rustfmt --edition 2024 src/toy.rs src/registry.rs src/inspect_registry.rs
python3 ../tests/extension_sets.py toy
git diff -- src fuzz/octets.dict fuzz/names.dict
```

Review the generated bindings, both registries and the fuzz dictionaries together.
Commit them with their source changes. The independent Python check compares the generated tables with the ASN.1 modules.

## Update the protocol crates

Check out `oxirush-aper` beside `oxirush-ngap` or `oxirush-s1ap`.
Use the APER revision in the protocol crate's `build/revisions`.
The generator, shared tools and CI workflows depend on that revision.

To update the revision, follow the protocol crate's CONTRIBUTING guide.
`protocols/build/pin.py` updates the references.
Regenerate the bindings and check the new message, transfer and extension sets.
When upgrading the ASN.1 release, review the expected counts in `protocols/tests/extension_sets.py`.

## Mutation tests and fuzzing

CI uses [cargo-mutants](https://mutants.rs) to check which changes the library and TOY tests detect.
`.github/mutants-generator.py` also compares the generator's output.

Run the field target with nightly Rust and cargo-fuzz.

```sh
cargo +nightly fuzz run fields -- -max_total_time=60 -max_len=512
```

The targets in `protocols/fuzz/` decode, edit and build protocol messages.
The `generated` target creates messages from the registry and checks the round trip through the inspection tree.

For private reports, see [SECURITY.md](SECURITY.md).
