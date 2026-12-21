# Benchmarks of oxirush-aper

A package of its own, which the published crate does not have. It fetches
[rasn](https://crates.io/crates/rasn) 0.30 and compares the two crates on
five values of NGAP (TS 38.413 clause 9.4), each with the same type in both:
written by hand as the generated bindings of oxirush-ngap write it, and
derived for rasn. Both read and write the same octets. The
[README](../README.md#performance) sums the comparison up, and `fields`
times with criterion the fields that a message of NGAP or S1AP is made of.
From the root of the repository:

```sh
python3 benches/compare.py --core 3 --perf "sudo -n perf"
cd benches && cargo bench --bench fields
```

## The comparison with rasn

The time of one call, the median of ten rounds:

| Value (octets) | Decoding | rasn 0.30 | rasn | Encoding | rasn 0.30 | rasn |
|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 11 ns | 59 ns | 5.4× slower | 36 ns | 127 ns | 3.5× slower |
| NAS-PDU (61) | 10 ns | 99 ns | 10× slower | 37 ns | 200 ns | 5.4× slower |
| AMFName (18) | 45 ns | 366 ns | 8.2× slower | 51 ns | 396 ns | 7.7× slower |
| GUAMI (7) | 34 ns | 444 ns | 13× slower | 36 ns | 299 ns | 8.2× slower |
| UserLocationInformationNR (19) | 51 ns | 481 ns | 9.4× slower | 40 ns | 555 ns | 14× slower |

What `perf stat` and the allocator count for one call, decoding:

| Value (octets) | Cycles | Instructions | Allocations | rasn: cycles | rasn: instructions | rasn: allocations | rasn, instructions |
|---|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 31 | 117 | 0 | 172 | 552 | 0 | 4.7× more |
| NAS-PDU (61) | 28 | 80 | 0 | 281 | 608 | 1 (60 octets) | 7.6× more |
| AMFName (18) | 130 | 461 | 0 | 1,061 | 3,026 | 2 (32 octets) | 6.6× more |
| GUAMI (7) | 99 | 172 | 0 | 1,265 | 3,241 | 3 (4 octets) | 19× more |
| UserLocationInformationNR (19) | 148 | 282 | 0 | 1,419 | 3,584 | 1 (5 octets) | 13× more |

Encoding:

| Value (octets) | Cycles | Instructions | Allocations | rasn: cycles | rasn: instructions | rasn: allocations | rasn, instructions |
|---|---|---|---|---|---|---|---|
| AMF-UE-NGAP-ID (2) | 104 | 201 | 1 (64 octets) | 369 | 998 | 1 (8 octets) | 5.0× more |
| NAS-PDU (61) | 106 | 201 | 1 (68 octets) | 583 | 1,459 | 2 (69 octets) | 7.3× more |
| AMFName (18) | 153 | 383 | 1 (64 octets) | 1,141 | 3,339 | 2 (26 octets) | 8.7× more |
| GUAMI (7) | 108 | 231 | 1 (64 octets) | 856 | 2,373 | 1 (8 octets) | 10× more |
| UserLocationInformationNR (19) | 115 | 285 | 1 (64 octets) | 1,598 | 4,003 | 3 (56 octets) | 14× more |

## The method of the comparison

Each operation of the two crates ran once a round, for about 0.2 s, in turns,
ten rounds: a time is the median of the ten. The ten times of a value spread by
up to 39 % above their median (encoding AMFName with this crate, 50 to 71 ns),
and two times are about the same when their medians are within 10 % or their
ten times overlap; none is here. The cycles and the instructions, the median of
the rounds, are those that `perf stat` counts for the calls alone: the
difference between a run of twice the calls and one of the calls. A counting
allocator counts the allocations. The figures were taken at c635f6b on core 3
of an Intel Xeon E5-2680 v4 (Broadwell, 2.4 GHz; a KVM guest bound to NUMA
node 0; Linux 7.0, Rust 1.98.1), on 2026-12-21.
