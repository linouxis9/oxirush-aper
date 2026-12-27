# oxirush-aper

[![Crates.io](https://img.shields.io/crates/v/oxirush-aper.svg)](https://crates.io/crates/oxirush-aper)
[![Documentation](https://docs.rs/oxirush-aper/badge.svg)](https://docs.rs/oxirush-aper)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Read and write ASN.1 values in aligned PER, the binary encoding defined by ITU-T X.691.
The crate uses `alloc` and supports `no_std`. The library contains no unsafe code.

For 5G messages use [oxirush-ngap](https://github.com/linouxis9/oxirush-ngap).
For 4G messages use [oxirush-s1ap](https://github.com/linouxis9/oxirush-s1ap).
Both re-export this crate as `aper`. Use `oxirush-aper` directly to implement a codec for another ASN.1 type.

## Implement an ASN.1 type

Implement `AsnType`, `Decode` and `Encode`. Read and write the fields in ASN.1 order.
For a CHOICE, `choice_index` reads the alternative and checks the length of an unknown addition.

```rust
use oxirush_aper::{Reader, Writer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut octets = Vec::new();
    let mut writer = Writer::new(&mut octets);
    // unsigned(value, lower bound, upper bound, has an extension marker)
    // INTEGER (0..7): three bits
    writer.unsigned(5, 0, 7, false)?;
    // INTEGER (0..255, ...): the extension bit, then one aligned octet
    writer.unsigned(200, 0, 255, true)?;
    // index(index, number of values, has an extension marker)
    // The fourth value of an ENUMERATED with six values and an extension marker
    writer.index(3, 6, true)?;
    // size(count, lower bound, upper bound)
    // The two items of a SEQUENCE (SIZE (1..256)) OF INTEGER (0..1)
    writer.size(2, 1, 256)?;
    writer.unsigned(1, 0, 1, false)?;
    writer.unsigned(0, 0, 1, false)?;
    assert_eq!(octets, [0xa0, 0xc8, 0x30, 0x01, 0x80]);

    // The reader takes the same bounds. The second argument of `index` is the number
    // of values after the extension marker
    let mut reader = Reader::new(&octets);
    assert_eq!(reader.unsigned(0, 7, false)?, 5);
    assert_eq!(reader.unsigned(0, 255, true)?, 200);
    assert_eq!(reader.index(6, 0, true)?, 3);
    assert_eq!(reader.size(1, 256)?, 2);
    assert_eq!((reader.bit()?, reader.bit()?), (true, false));

    // 8 does not fit in INTEGER (0..7)
    let error = Writer::new(&mut Vec::new()).unsigned(8, 0, 7, false).unwrap_err();
    let refused = "the value does not encode: 8 is outside its constraint (0..7)";
    assert_eq!(error.to_string(), refused);
    Ok(())
}
```

## Installation

When using oxirush-ngap or oxirush-s1ap, import `oxirush_ngap::aper` or
`oxirush_s1ap::aper`. Each codec reexports its APER dependency. If you also
depend on oxirush-aper directly, copy the exact `git` and `rev` from the codec’s
Cargo.toml so both use the same types.

The examples use the API in this checkout. Until version 0.5 is released,
a standalone application next to the checkout can depend on it by path.

```toml
[dependencies]
oxirush-aper = { path = "../oxirush-aper" }
```

It needs Rust 1.88 or later. No feature is on by default:

| Feature | Adds |
|---------|------|
| `inspect` | JSON trees for oxirush-ngap and oxirush-s1ap |
| `std` | Needed by oxirush-ngap and oxirush-s1ap for `inspect` |

## Write the codec of a type

Implement `Decode` and `Encode`. Both go through the fields in the order of the ASN.1, with
the bounds of each constraint:

```rust
use oxirush_aper::{AsnType, Decode, Encode, Error, Reader, Writer};
use std::borrow::Cow;

// Area ::= CHOICE {
//     tac   OCTET STRING (SIZE (3)),
//     cell  INTEGER (0..4095),
//     ...
// }
#[derive(Debug, PartialEq)]
enum Area {
    Tac([u8; 3]),
    Cell(u16),
}

impl AsnType for Area {
    const NAME: &'static str = "Area";
}

impl<'a> Decode<'a> for Area {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        // Two alternatives, and none after the extension marker
        Ok(match reader.choice_index(2, 0, true)? {
            0 => Self::Tac(reader.octet_array()?),
            _ => Self::Cell(reader.unsigned(0, 4095, false)? as u16),
        })
    }
}

impl Encode for Area {
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        match self {
            Self::Tac(tac) => {
                writer.index(0, 2, true)?;
                writer.octet_array(tac);
                Ok(())
            }
            Self::Cell(id) => {
                writer.index(1, 2, true)?;
                writer.unsigned((*id).into(), 0, 4095, false)
            }
        }
    }
}

// Cell ::= SEQUENCE {
//     id          INTEGER (0..4095),
//     area        Area,
//     name        PrintableString (SIZE (1..150)) OPTIONAL,
//     neighbours  SEQUENCE (SIZE (0..8)) OF INTEGER (0..4095),
//     ...
// }
#[derive(Debug, PartialEq)]
struct Cell<'a> {
    id: u16,
    area: Area,
    name: Option<Cow<'a, str>>,
    neighbours: Vec<u16>,
}

impl AsnType for Cell<'_> {
    const NAME: &'static str = "Cell";
}

impl<'a> Decode<'a> for Cell<'a> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        // The extension bit, then a bit for each member that may be absent
        let extended = reader.bit()?;
        let has_name = reader.bit()?;
        let id = reader.unsigned(0, 4095, false)? as u16;
        let area = Area::decode(reader)?;
        let name = match has_name {
            true => Some(reader.printable_string(1, 150, false)?),
            false => None,
        };
        let count = reader.size(0, 8)?;
        let neighbours = (0..count)
            .map(|_| reader.unsigned(0, 4095, false).map(|id| id as u16))
            .collect::<Result<_, _>>()?;
        // Skip what a later version adds
        if extended {
            reader.skip_additions()?;
        }
        Ok(Self { id, area, name, neighbours })
    }
}

impl Encode for Cell<'_> {
    fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        writer.bit(false);
        writer.bit(self.name.is_some());
        writer.unsigned(self.id.into(), 0, 4095, false)?;
        self.area.encode(writer)?;
        if let Some(name) = &self.name {
            writer.printable_string(name, 1, 150, false)?;
        }
        writer.size(self.neighbours.len(), 0, 8)?;
        for neighbour in &self.neighbours {
            writer.unsigned((*neighbour).into(), 0, 4095, false)?;
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cell = Cell {
        id: 0x123,
        area: Area::Tac([0, 0, 1]),
        name: Some("cell-1".into()),
        neighbours: vec![0x124, 0x125],
    };
    let octets = oxirush_aper::encode(&cell)?;
    assert_eq!(
        octets,
        [
            0x40, 0x01, 0x23, 0x00, 0x00, 0x00, 0x01, 0x05, 0x63, 0x65, // "cell-1" starts at 0x63
            0x6c, 0x6c, 0x2d, 0x31, 0x20, 0x01, 0x24, 0x01, 0x25,
        ],
    );

    // The name borrows from the octets
    let read: Cell = oxirush_aper::decode(&octets)?;
    assert_eq!(read, cell);
    assert!(matches!(read.name, Some(Cow::Borrowed("cell-1"))));

    // Nine neighbours, where the ASN.1 allows eight
    let crowded = Cell { neighbours: vec![0; 9], ..read };
    assert_eq!(
        oxirush_aper::encode(&crowded).unwrap_err().to_string(),
        "a value of Cell does not encode: a size of 9 is outside its constraint (0..8)",
    );
    // Octets that end too early
    assert_eq!(
        oxirush_aper::decode::<Cell>(&octets[..5]).unwrap_err().to_string(),
        "these octets do not decode as Cell: the octets end before the value does",
    );
    Ok(())
}
```

## Map ASN.1 types to Rust

Most reader and writer methods share a name.

| ASN.1 | Rust | Method |
| --- | --- | --- |
| `BOOLEAN` | `bool` | `bit` |
| `INTEGER (0..65535)` | A native integer, such as `u16` | `unsigned`, or `signed` with a negative bound |
| `INTEGER (0..MAX)` | `u64`, `i64` | `unsigned_from`, `signed_from` |
| `INTEGER` | `i64` | `signed_unbounded` |
| `ENUMERATED` | An enum | `index` |
| `CHOICE` | An enum | `Reader::choice_index` and `Writer::index` |
| `SEQUENCE (SIZE (1..256)) OF` | `Vec` | `size`, then the items |
| `SEQUENCE OF`, without an upper bound | `Vec` | `length`, then the items |
| `OCTET STRING (SIZE (n))` | `[u8; n]` | `octet_array` |
| Other `OCTET STRING` | `Octets<'a>` | `octet_string` |
| Open type | `Octets<'a>` | `open_type` |
| `BIT STRING` of up to 64 bits, without an extension marker | `Bits` | `bits_sized` |
| Other `BIT STRING` | `BitString<'a>` | `bit_string` |
| `PrintableString`, `VisibleString`, `UTF8String` | `Cow<'a, str>` | `printable_string`, `visible_string`, `utf8_string` |
| `OBJECT IDENTIFIER` | `ObjectIdentifier` | `object_identifier` |

An extensible list has an extension bit before its count.
For `SIZE (1..10, ...)`, use `size` for a count in the root. Outside the root, use `length` and process each fragment.

`utf8_string` takes bounds in characters. Its length on the wire counts octets.
An extensible UTF-8 size constraint adds no extension bit to the encoding.

## Keep a borrowed value

The reader can borrow contiguous octets from the input. Fragmented values use owned storage.
So do fixed strings of one or two octets read with `octet_string`, since they can cross byte boundaries.
Call `into_owned()` to keep the value after releasing the input buffer.

```rust
use oxirush_aper::Octets;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let received = vec![0x7e, 0x00, 0x41];
    let borrowed = Octets::from(&received[..]);
    assert!(borrowed.is_borrowed());

    let kept: Octets<'static> = borrowed.into_owned();
    drop(received);
    assert!(!kept.is_borrowed());
    assert_eq!(kept.as_slice(), [0x7e, 0x00, 0x41]);
    Ok(())
}
```

## Hold a bit string

`Bits` is a number and a length of up to 64 bits, and is `Copy`. `BitString` has any length.

```rust
use oxirush_aper::{BitString, Bits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // AMFSetID ::= BIT STRING (SIZE (10)). In octets, the first bit comes first
    let set = Bits::new(0x155, 10)?;
    assert_eq!((set.value(), set.len()), (0x155, 10));
    assert_eq!(set.to_vec(), [0x55, 0x40]);
    assert_eq!(Bits::from_octets(&[0x55, 0x40], 10)?, set);

    // 1024 needs 11 bits
    assert_eq!(Bits::new(0x400, 10).unwrap_err().to_string(), "1024 does not fit in 10 bits");

    // TransportLayerAddress ::= BIT STRING (SIZE (1..160, ...))
    let address = BitString::from([10, 0, 0, 1]);
    assert_eq!((address.as_octets(), address.len()), (&[10, 0, 0, 1][..], 32));
    Ok(())
}
```

## Read and write an open type

An open type contains the length and encoded bytes of another value.
An information element (IE) in NGAP or S1AP uses an open type for its value.
Write the value between `begin_open_type` and `end_open_type`, then read it using the type assigned to that IE.

```rust
use oxirush_aper::{Reader, Writer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut octets = Vec::new();
    let mut writer = Writer::new(&mut octets);
    let start = writer.begin_open_type();
    writer.unsigned(0x1234, 0, 65535, false)?;
    writer.end_open_type(start);
    assert_eq!(octets, [0x02, 0x12, 0x34]);

    let mut reader = Reader::new(&octets);
    let held = reader.open_type()?;
    assert_eq!(held.as_ref(), [0x12, 0x34]);
    assert_eq!(Reader::new(&held).unsigned(0, 65535, false)?, 0x1234);
    Ok(())
}
```

`as_borrowed()` returns `None` for a value the reader assembled from fragments.
When decoding a nested type, make its borrowed fields owned before dropping that buffer.

```rust
use oxirush_aper::{Error, Octets, Reader, Writer};

fn held(bytes: &[u8]) -> Result<Octets<'_>, Error> {
    let open = Reader::new(bytes).open_type()?;
    match open.as_borrowed() {
        Some(piece) => Reader::new(piece).octet_string(0, 255, false),
        None => Ok(Reader::new(&open).octet_string(0, 255, false)?.into_owned()),
    }
}

assert_eq!(held(&[3, 2, 0xab, 0xcd])?, [0xab, 0xcd]);
for size in [16_383, 16_384] {
    let mut bytes = Vec::new();
    Writer::new(&mut bytes).open_type(&vec![0; size]);
    let open = Reader::new(&bytes).open_type()?;
    assert_eq!(open.is_borrowed(), size < 16_384);
}
# Ok::<(), Error>(())
```

## Read extension additions

In an extensible SEQUENCE, read the additions only when the extension bit is set.
After reading the additions you know, skip any remaining ones.

```rust
use oxirush_aper::{Error, Reader, Writer};

fn main() -> Result<(), Error> {
    // SEQUENCE { a BOOLEAN, ..., b INTEGER (0..255) OPTIONAL, c BOOLEAN OPTIONAL }
    for value in [Some(7), None] {
        let mut octets = Vec::new();
        let mut writer = Writer::new(&mut octets);
        writer.bit(value.is_some());
        writer.bit(true); // a
        if let Some(b) = value {
            writer.additions(&[true, false])?; // b is present, c is absent
            let start = writer.begin_open_type();
            writer.unsigned(b, 0, 255, false)?;
            writer.end_open_type(start);
        }
        writer.bit(true); // the field after the SEQUENCE

        let mut reader = Reader::new(&octets);
        let extended = reader.bit()?;
        let a = reader.bit()?;
        let mut b = None;
        if extended {
            let mut additions = reader.additions()?;
            if additions.present() {
                b = Some(Reader::new(&reader.open_type()?).unsigned(0, 255, false)?);
            }
            additions.skip_rest(&mut reader)?;
        }
        assert!(a);
        assert_eq!(b, value);
        assert!(reader.bit()?);
    }
    Ok(())
}
```

## Choose a decoder

These functions expect one complete value. A field reader alone cannot tell whether more fields follow.

| Input | `decode` | `decode_with_faults` | `decode_strict` |
|---|---|---|---|
| Extra octets after the value | Ignores them | Reports `TrailingOctets` | Returns an error |
| Extension bit set with no additions in the bitmap | Skips the bitmap | Reports `NoAddition` | Returns an error |
| Input ends within the value | Returns an error | Returns an error | Returns an error |

`decode_with_faults` returns the value and the first four faults. `Faults::count` includes any further faults.
Use `Reader::noting` and `finish` to check a value field by field.

```rust
use oxirush_aper::{Error, Fault, Octets, decode, decode_strict, decode_with_faults};

let input = [0x01, 0xca, 0xfe, 0x00];
assert_eq!(decode::<Octets>(&input)?, [0xca]);
let (value, faults) = decode_with_faults::<Octets>(&input)?;
assert_eq!(value, [0xca]);
assert_eq!(faults.count(), 1);
assert_eq!((faults[0].fault, faults[0].bit), (Fault::TrailingOctets, 16));
assert!(decode_strict::<Octets>(&input).is_err());

// A length of two with only one octet of data
let truncated = [0x02, 0xca];
assert!(decode::<Octets>(&truncated).is_err());
assert!(decode_with_faults::<Octets>(&truncated).is_err());
assert!(decode_strict::<Octets>(&truncated).is_err());
# Ok::<(), Error>(())
```

`decode_strict` checks the wire encoding. `encode_strict` rejects values outside the current root of an extensible constraint.
An unknown ENUMERATED or CHOICE addition sets `Error::is_of_later_version()`.
`ErrorKind::Limit` means the decoder cannot represent the value.

## Read and check an NGAP or S1AP PDU

Decoding the outer protocol data unit (PDU) leaves the message in an open type.
Bound the input size before decoding. Keep the original bytes separately if you need an exact capture.

| Task | Method |
|---|---|
| Route a PDU | Read `direction` and `procedure_code` |
| Read an IE | `ie::<T>()` reads the first occurrence. Iterate `ies::<T>()` to see repeats and later failures |
| Check message headers | `check_structure()` compares the procedure and IE headers with the specification |
| Validate known values | `check()` also reads list items and assigned extensions. Check contained transfers separately |
| Change an IE | `put_ie::<T>()` replaces the first occurrence or inserts an allowed IE in specification order |

`check()` returns an empty list when it finds no deviations. Use `Deviation::inner()` to inspect a nested problem.
Keep the outer deviation for the list or extension path. Handle `Err` separately if the container cannot be read or the decoder reaches a limit.

Use `check::answer` for a candidate cause and the decision to stop processing.
The receiver must still check the direction and procedure before sending a response. Never answer ERROR INDICATION with another ERROR INDICATION.

`Debug` shows the length of `Octets`. Treat the raw bytes, explicitly decoded fields and inspection trees as sensitive.

## Limits

- The crate supports aligned PER only.
- It does not implement `REAL`, time types, `SET`, `SET OF`, `BMPString`, `UniversalString` or `NumericString`.
- Check permitted alphabet constraints (`FROM`) in the caller.
- Write the preamble bits for `DEFAULT` members and extension addition groups yourself.
- Integers must fit in `u64` or `i64`. Each OBJECT IDENTIFIER arc must fit in `u32`.
- The library reads encoded values. The [binding generator](CONTRIBUTING.md) is a separate development tool.

## Performance

The [benchmarks](benches/README.md) compare five individual NGAP values with rasn 0.30.
The measurements cover revision `c635f6b` and exclude message validation.

## Tests and fuzzing

```sh
cargo test --all-features
```

The tests reproduce the examples of X.691 Annex A, and check each kind of field against its
clause. Fuzz targets decode, edit and build PDUs of oxirush-ngap and oxirush-s1ap.

[CONTRIBUTING.md](CONTRIBUTING.md) describes the generator and the fuzz targets. To report a
vulnerability, see [SECURITY.md](SECURITY.md).

## License

Copyright 2025-2026 Valentin D'Emmanuele. Licensed under the Apache License,
Version 2.0. See [LICENSE](LICENSE).
