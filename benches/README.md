# Benchmarks of oxirush-aper

We measured five NGAP values using oxirush-aper and [rasn](https://crates.io/crates/rasn) 0.30.
The benchmark uses handwritten APER implementations and rasn derives for matching ASN.1 types.
Both codecs read and write the same bytes. This test excludes PDU validation and network traffic.

## Results at `c635f6b`

We used core 3 on an Intel Xeon E5-2680 v4 (Broadwell, 2.4 GHz).
The KVM guest ran Linux 7.0 and Rust 1.98.1 on NUMA node 0.
The tables show medians of ten rounds on 2026-12-21.

Each round includes a warm-up and three timed loops per value, operation and codec.
The program records the fastest loop. The largest variation was AMFName encoding with oxirush-aper, from 50 to 71 ns.

The ratio compares medians. The program reports a ratio only if the ranges do not overlap and the medians differ by more than 10%.

### Time per call

| Value (octets) | Decoding | rasn 0.30 | rasn | Encoding | rasn 0.30 | rasn |
|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 11 ns | 59 ns | 5.4× slower | 36 ns | 127 ns | 3.5× slower |
| NAS-PDU (61) | 10 ns | 99 ns | 10× slower | 37 ns | 200 ns | 5.4× slower |
| AMFName (18) | 45 ns | 366 ns | 8.2× slower | 51 ns | 396 ns | 7.7× slower |
| GUAMI (7) | 34 ns | 444 ns | 13× slower | 36 ns | 299 ns | 8.2× slower |
| UserLocationInformationNR (19) | 51 ns | 481 ns | 9.4× slower | 40 ns | 555 ns | 14× slower |

### Decoding one value

| Value (octets) | Cycles | Instructions | Allocations | rasn: cycles | rasn: instructions | rasn: allocations | rasn, instructions |
|---|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 31 | 117 | 0 | 172 | 552 | 0 | 4.7× more |
| NAS-PDU (61) | 28 | 80 | 0 | 281 | 608 | 1 (60 octets) | 7.6× more |
| AMFName (18) | 130 | 461 | 0 | 1,061 | 3,026 | 2 (32 octets) | 6.6× more |
| GUAMI (7) | 99 | 172 | 0 | 1,265 | 3,241 | 3 (4 octets) | 19× more |
| UserLocationInformationNR (19) | 148 | 282 | 0 | 1,419 | 3,584 | 1 (5 octets) | 13× more |

### Encoding one value

| Value (octets) | Cycles | Instructions | Allocations | rasn: cycles | rasn: instructions | rasn: allocations | rasn, instructions |
|---|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 104 | 201 | 1 (64 octets) | 369 | 998 | 1 (8 octets) | 5.0× more |
| NAS-PDU (61) | 106 | 201 | 1 (68 octets) | 583 | 1,459 | 2 (69 octets) | 7.3× more |
| AMFName (18) | 153 | 383 | 1 (64 octets) | 1,141 | 3,339 | 2 (26 octets) | 8.7× more |
| GUAMI (7) | 108 | 231 | 1 (64 octets) | 856 | 2,373 | 1 (8 octets) | 10× more |
| UserLocationInformationNR (19) | 115 | 285 | 1 (64 octets) | 1,598 | 4,003 | 3 (56 octets) | 14× more |

## Run the measurements

Run from the root of the repository on Linux. Choose an available core.
Use `--perf ''` if hardware counters are unavailable.

```sh
python3 benches/compare.py --core 3 --rounds 10 --perf perf
cargo bench --manifest-path benches/Cargo.toml --bench fields
cargo bench --manifest-path benches/Cargo.toml --bench messages
```

The first command compares the codecs. It saves the rounds in `benches/target/results.json`,
or in `$CARGO_TARGET_DIR/results.json` if set. The second runs the Criterion benchmarks for individual fields.

The third command times reads, validation and edits on synthetic TOY release requests.
It covers the 127/128, 16,383/16,384 and 65,535/65,536 octet boundaries.
The edit cases include an extension addition and a late failure on a truncated addition.

A counting allocator records requests and bytes. For cycles and instructions, the program subtracts two `perf stat` observations and divides by the additional calls.
The JSON keeps the raw pairs. A missing or non-increasing pair makes that counter unavailable without discarding the timing.
