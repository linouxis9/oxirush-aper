//! Each field of ITU-T X.691 (02/2021) that the crate reads and writes, against the
//! octets that its clause gives: the notes of the clauses where they have an example,
//! and the encoding worked out from the clause otherwise.

use oxirush_aper::{
    AsnType, BitString, Bits, Encode, Error, ErrorKind, ObjectIdentifier, Reader, UNBOUNDED,
    Writer, encode, encode_strict,
};

/// What a writer gives for the fields that `write` writes.
fn written(write: impl FnOnce(&mut Writer<'_>)) -> Vec<u8> {
    let mut octets = Vec::new();
    write(&mut Writer::new(&mut octets));
    octets
}

#[test]
fn a_constrained_whole_number_has_the_four_forms_of_11_5_7() {
    // The bit-field case: the table of §11.5.7.1, by the range.
    for (upper, bits) in [
        (1u64, 1),
        (2, 2),
        (3, 2),
        (4, 3),
        (7, 3),
        (8, 4),
        (15, 4),
        (16, 5),
        (31, 5),
        (32, 6),
        (63, 6),
        (64, 7),
        (127, 7),
        (128, 8),
        (254, 8),
    ] {
        let octets = written(|w| {
            w.unsigned(upper, 0, upper, false).unwrap();
            // A bit after it shows where the field ends.
            w.bit(true);
        });
        let mut reader = Reader::new(&octets);
        assert_eq!(reader.unsigned(0, upper, false).unwrap(), upper);
        assert_eq!(reader.position(), bits, "a range of {}", upper + 1);
        assert!(reader.bit().unwrap());
    }
    // One value: no bit (§11.5.4).
    assert!(written(|w| w.unsigned(5, 5, 5, false).unwrap()).is_empty());
    assert_eq!(Reader::new(&[]).unsigned(5, 5, false).unwrap(), 5);

    // The one-octet case (§11.5.7.2) and the two-octet case (§11.5.7.3) are
    // octet-aligned.
    let octets = written(|w| {
        w.bit(true);
        w.unsigned(256, 1, 256, false).unwrap();
        w.bit(true);
        w.unsigned(0x1234, 0, 65535, false).unwrap();
        w.bit(true);
        w.unsigned(257, 1, 257, false).unwrap();
    });
    assert_eq!(octets, [0x80, 0xff, 0x80, 0x12, 0x34, 0x80, 0x01, 0x00]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.unsigned(1, 256, false).unwrap(), 256);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.unsigned(0, 65535, false).unwrap(), 0x1234);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.unsigned(1, 257, false).unwrap(), 257);

    // The indefinite length case (§11.5.7.4), with the length of §13.2.6 a). The note
    // of that clause: `INTEGER (256..1234567) ::= 256` is 00xxxxxx 00000000.
    assert_eq!(
        written(|w| w.unsigned(256, 256, 1234567, false).unwrap()),
        [0x00, 0x00]
    );
    assert_eq!(
        Reader::new(&[0x00, 0x00])
            .unsigned(256, 1234567, false)
            .unwrap(),
        256
    );
    // When the length starts with the two last bits of an octet: 00 00000000.
    let octets = written(|w| {
        w.bits(0b111111, 6).unwrap();
        w.unsigned(256, 256, 1234567, false).unwrap();
    });
    assert_eq!(octets, [0b1111_1100, 0x00]);
    // The range of (256..1234567) takes three octets: the length is in two bits.
    assert_eq!(
        written(|w| w.unsigned(1234567, 256, 1234567, false).unwrap()),
        [0b1000_0000, 0x12, 0xd5, 0x87]
    );
    // Five octets for (0..1099511627775): the length is in three bits.
    assert_eq!(
        written(|w| w.unsigned(1099511627775, 0, 1099511627775, false).unwrap()),
        [0b1000_0000, 0xff, 0xff, 0xff, 0xff, 0xff]
    );
    assert_eq!(
        written(|w| w.unsigned(1, 0, 1099511627775, false).unwrap()),
        [0x00, 0x01]
    );
    // Eight octets for every number of 64 bits.
    assert_eq!(
        written(|w| w.unsigned(u64::MAX, 0, u64::MAX, false).unwrap()),
        [0b1110_0000, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    );
    assert_eq!(
        Reader::new(&[0b1110_0000, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff])
            .unsigned(0, u64::MAX, false)
            .unwrap(),
        u64::MAX
    );

    // Bounds that are negative.
    assert_eq!(
        written(|w| w.signed(-127, -127, 127, false).unwrap()),
        [0x00]
    );
    assert_eq!(
        written(|w| w.signed(127, -127, 127, false).unwrap()),
        [0xfe]
    );
    assert_eq!(Reader::new(&[0xfe]).signed(-127, 127, false).unwrap(), 127);
    assert_eq!(
        Reader::new(&[0x00, 0x00])
            .signed(i64::MIN, i64::MAX, false)
            .unwrap(),
        i64::MIN
    );
    assert_eq!(
        written(|w| w.signed(i64::MAX, i64::MIN, i64::MAX, false).unwrap()),
        [0b1110_0000, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    );

    // A number outside its constraint is not written, and a field that holds one is
    // not read: three bits hold 0 to 7 for (0..4).
    let mut octets = Vec::new();
    let error = Writer::new(&mut octets)
        .unsigned(5, 0, 4, false)
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Encode);
    assert_eq!(
        error.to_string(),
        "the value does not encode: 5 is outside its constraint (0..4)"
    );
    let error = Reader::new(&[0b1010_0000])
        .unsigned(0, 4, false)
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Decode);
    assert_eq!(
        error.to_string(),
        "the octets do not decode: 5 is outside its constraint (0..4)"
    );
    assert!(
        Writer::new(&mut octets)
            .signed(-128, -127, 127, false)
            .is_err()
    );
    assert!(octets.is_empty());
}

#[test]
fn an_integer_with_an_extension_marker_has_a_bit_before_it() {
    // §13.1: within the root, as without the marker.
    // The one octet of (0..255) is octet-aligned after the bit.
    assert_eq!(
        written(|w| w.unsigned(255, 0, 255, true).unwrap()),
        [0x00, 0xff]
    );
    assert_eq!(
        written(|w| w.unsigned(5, 0, 7, true).unwrap()),
        [0b0101_0000]
    );
    // Outside it, an unconstrained whole number: its length, then its octets in
    // two's complement (§11.8, §11.4).
    assert_eq!(
        written(|w| w.unsigned(256, 0, 255, true).unwrap()),
        [0x80, 0x02, 0x01, 0x00]
    );
    assert_eq!(
        written(|w| w.signed(-1, 0, 255, true).unwrap()),
        [0x80, 0x01, 0xff]
    );
    assert_eq!(
        written(|w| w.signed(128, 0, 100, true).unwrap()),
        [0x80, 0x02, 0x00, 0x80]
    );
    for (value, octets) in [
        (255u64, vec![0x00, 0xff]),
        (256, vec![0x80, 0x02, 0x01, 0x00]),
        (
            u64::MAX,
            vec![
                0x80, 0x09, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            ],
        ),
    ] {
        assert_eq!(
            written(|w| w.unsigned(value, 0, 255, true).unwrap()),
            octets
        );
        assert_eq!(Reader::new(&octets).unsigned(0, 255, true).unwrap(), value);
    }
    // What the bindings do not hold: a negative number where the root has none, and
    // more than 64 bits.
    let negative = Reader::new(&[0x80, 0x01, 0xff]).unsigned(0, 255, true);
    assert_eq!(
        negative.unwrap_err().to_string(),
        "the octets do not decode: -1 is negative"
    );
    let large = [0x80, 0x09, 0x01, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(Reader::new(&large).unsigned(0, 255, true).is_err());
    assert!(Reader::new(&large).signed(0, 255, true).is_err());
    // The largest number of 64 bits has a zero octet first in two's complement: nine
    // octets, and one more is refused.
    let largest = [
        0x80, 0x09, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ];
    assert_eq!(
        Reader::new(&largest).unsigned(0, 255, true).unwrap(),
        u64::MAX
    );
    let padded = [
        0x80, 0x0a, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ];
    assert!(Reader::new(&padded).unsigned(0, 255, true).is_err());
}

#[test]
fn a_whole_number_without_an_upper_bound_has_its_length_before_it() {
    // A number outside the root of an extensible constraint is an unconstrained whole
    // number (§13.1, §11.8) after the extension bit, which pads to the length: in two's
    // complement, as few octets as hold it (§11.4.6). None is in the root (0..0) but 0,
    // and none in (1..1) but 1.
    let outside = |value: i64| match value {
        0 => written(|w| w.signed(value, 1, 1, true).unwrap()),
        _ => written(|w| w.signed(value, 0, 0, true).unwrap()),
    };
    let read = |octets: &[u8]| Reader::new(&[&[0x80][..], octets].concat()).signed(0, 0, true);
    for (value, octets) in [
        (0i64, vec![0x01, 0x00]),
        (127, vec![0x01, 0x7f]),
        (128, vec![0x02, 0x00, 0x80]),
        (-128, vec![0x01, 0x80]),
        (-129, vec![0x02, 0xff, 0x7f]),
        (4096, vec![0x02, 0x10, 0x00]),
        (
            i64::MAX,
            vec![0x08, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        ),
        (i64::MIN, vec![0x08, 0x80, 0, 0, 0, 0, 0, 0, 0]),
    ] {
        assert_eq!(outside(value), [&[0x80][..], &octets].concat(), "{value}");
        assert_eq!(read(&octets).unwrap(), value);
    }
    // No octet is no number.
    assert!(read(&[0x00]).is_err());
    assert!(Reader::new(&[0x80, 0x00]).unsigned(0, 255, true).is_err());

    // A normally small non-negative whole number (§11.6): six bits after a zero bit up
    // to 63, and a semi-constrained number (§11.7) after a one bit above.
    assert_eq!(written(|w| w.small(0)), [0b0000_0000]);
    assert_eq!(written(|w| w.small(63)), [0b0111_1110]);
    assert_eq!(written(|w| w.small(64)), [0b1000_0000, 0x01, 0x40]);
    for value in [0, 1, 63, 64, 255, 256, 70000] {
        let octets = written(|w| w.small(value));
        assert_eq!(Reader::new(&octets).small().unwrap(), value);
    }
    let largest = [0x80, 0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
    assert_eq!(Reader::new(&largest).small().unwrap(), u64::MAX);

    // A writer gives a number its least octets (§11.3.6, §11.4.6). A reader takes
    // octets that only extend the sign before them, up to the octets that a number of
    // 64 bits may have: eight, and nine in two's complement.
    assert_eq!(read(&[0x02, 0x00, 0x05]).unwrap(), 5);
    assert_eq!(read(&[0x02, 0xff, 0xfb]).unwrap(), -5);
    let mut padded = [0x00; 10];
    padded[0] = 0x09;
    padded[9] = 0x05;
    assert_eq!(read(&padded).unwrap(), 5);
    let eight = [0x80, 0x08, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(Reader::new(&eight).small().unwrap(), 0);
    // More octets are refused whatever they hold: zero in ten octets of two's
    // complement, and in nine octets of a number without a sign.
    let ten = [0x0a, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let nine = [0x80, 0x09, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    for error in [
        read(&ten).unwrap_err(),
        Reader::new(&nine).small().unwrap_err(),
        // The index of an addition, after its two bits.
        Reader::new(&[0xc0, 0x09, 0, 0, 0, 0, 0, 0, 0, 0, 0])
            .index(3, 2, true)
            .unwrap_err(),
    ] {
        assert_eq!(
            error.to_string(),
            "the octets do not decode: the number does not fit in 64 bits"
        );
    }
    let eight = [0xc0, 0x08, 0, 0, 0, 0, 0, 0, 0, 1];
    assert_eq!(Reader::new(&eight).index(3, 2, true).unwrap(), 4);
}

/// The octets are those of pycrate 0.8.1.
#[test]
fn an_integer_without_an_upper_bound_is_its_distance_from_the_lower_one() {
    // INTEGER (0..MAX) and INTEGER (1..MAX): a semi-constrained whole number (§11.7).
    let zero = [0, 5, 127, 255, 256, 65535, 65536, 1 << 63, u64::MAX];
    let zero_octets = [
        &[0x01, 0x00][..],
        &[0x01, 0x05],
        &[0x01, 0x7f],
        &[0x01, 0xff],
        &[0x02, 0x01, 0x00],
        &[0x02, 0xff, 0xff],
        &[0x03, 0x01, 0x00, 0x00],
        &[0x08, 0x80, 0, 0, 0, 0, 0, 0, 0],
        &[0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
    ];
    for (value, octets) in zero.into_iter().zip(zero_octets) {
        assert_eq!(
            written(|w| w.unsigned_from(value, 0, false).unwrap()),
            octets
        );
        assert_eq!(
            Reader::new(octets).unsigned_from(0, false).unwrap(),
            value,
            "{octets:?}"
        );
    }
    // INTEGER (-5..MAX)
    for (value, octets) in [
        (-5, &[0x01, 0x00][..]),
        (0, &[0x01, 0x05]),
        (250, &[0x01, 0xff]),
        (251, &[0x02, 0x01, 0x00]),
        (i64::MAX, &[0x08, 0x80, 0, 0, 0, 0, 0, 0, 0x04]),
    ] {
        assert_eq!(
            written(|w| w.signed_from(value, -5, false).unwrap()),
            octets
        );
        assert_eq!(Reader::new(octets).signed_from(-5, false).unwrap(), value);
    }
    // The widest distance.
    let widest = [0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
    assert_eq!(
        written(|w| w.signed_from(i64::MAX, i64::MIN, false).unwrap()),
        widest
    );
    assert_eq!(
        Reader::new(&widest).signed_from(i64::MIN, false).unwrap(),
        i64::MAX
    );

    // INTEGER (10..MAX, ...): a value below 10 has the extension bit.
    for (value, octets) in [
        (10, &[0x00, 0x01, 0x00][..]),
        (266, &[0x00, 0x02, 0x01, 0x00]),
        (9, &[0x80, 0x01, 0x09]),
    ] {
        assert_eq!(
            written(|w| w.unsigned_from(value, 10, true).unwrap()),
            octets
        );
        assert_eq!(Reader::new(octets).unsigned_from(10, true).unwrap(), value);
    }
    // INTEGER (-5..MAX, ...)
    for (value, octets) in [(-5, [0x00, 0x01, 0x00]), (-6, [0x80, 0x01, 0xfa])] {
        assert_eq!(written(|w| w.signed_from(value, -5, true).unwrap()), octets);
        assert_eq!(Reader::new(&octets).signed_from(-5, true).unwrap(), value);
    }

    // Outside the constraint, and outside the root for a strict writer.
    let mut octets = Vec::new();
    let outside = [
        Writer::new(&mut octets).unsigned_from(9, 10, false),
        Writer::new(&mut octets).signed_from(-6, -5, false),
        Writer::strict(&mut octets).unsigned_from(9, 10, true),
        Writer::strict(&mut octets).signed_from(-6, -5, true),
    ];
    assert_eq!(
        outside.map(|written| written.unwrap_err().to_string()),
        [
            "the value does not encode: 9 is outside its constraint (10..MAX)",
            "the value does not encode: -6 is outside its constraint (-5..MAX)",
            "the value does not encode: 9 is outside the root of its constraint (10..MAX, ...)",
            "the value does not encode: -6 is outside the root of its constraint (-5..MAX, ...)",
        ]
    );
    assert!(octets.is_empty());
    // A number that the type of the method cannot hold.
    let largest = &[0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff][..];
    for error in [
        Reader::new(largest).unsigned_from(1, false).unwrap_err(),
        Reader::new(largest).signed_from(0, false).unwrap_err(),
    ] {
        assert_eq!(
            error.to_string(),
            "the octets do not decode: the number does not fit in 64 bits"
        );
    }
}

/// The octets are those of pycrate 0.8.1.
#[test]
fn an_integer_without_a_lower_bound_is_its_octets_in_twos_complement() {
    // INTEGER, and INTEGER (MIN..10), whose upper bound is not encoded (§11.8).
    for (value, octets) in [
        (0, &[0x01, 0x00][..]),
        (127, &[0x01, 0x7f]),
        (128, &[0x02, 0x00, 0x80]),
        (255, &[0x02, 0x00, 0xff]),
        (32767, &[0x02, 0x7f, 0xff]),
        (32768, &[0x03, 0x00, 0x80, 0x00]),
        (-1, &[0x01, 0xff]),
        (-128, &[0x01, 0x80]),
        (-129, &[0x02, 0xff, 0x7f]),
        (-32768, &[0x02, 0x80, 0x00]),
        (-32769, &[0x03, 0xff, 0x7f, 0xff]),
        (
            i64::MAX,
            &[0x08, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        ),
        (i64::MIN, &[0x08, 0x80, 0, 0, 0, 0, 0, 0, 0]),
    ] {
        assert_eq!(written(|w| w.signed_unbounded(value)), octets, "{value}");
        assert_eq!(Reader::new(octets).signed_unbounded().unwrap(), value);
    }
    // SEQUENCE { b BOOLEAN, n INTEGER, c BOOLEAN, m INTEGER (1..MAX) }: the length is
    // aligned, and the next field follows the last octet.
    let sequence = [0x80, 0x02, 0xff, 0x7f, 0x80, 0x01, 0xff];
    let octets = written(|w| {
        w.bit(true);
        w.signed_unbounded(-129);
        w.bit(true);
        w.unsigned_from(256, 1, false).unwrap();
    });
    assert_eq!(octets, sequence);
    let mut reader = Reader::new(&sequence);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.signed_unbounded().unwrap(), -129);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.unsigned_from(1, false).unwrap(), 256);
    // No octet, and 2^63.
    assert!(Reader::new(&[0x00]).signed_unbounded().is_err());
    let above = [0x09, 0x00, 0x80, 0, 0, 0, 0, 0, 0, 0];
    assert!(Reader::new(&above).signed_unbounded().is_err());
}

#[test]
fn a_length_determinant_has_the_forms_of_11_9() {
    // The notes of §11.9.3.6 and §11.9.3.7: 4 is 0 0000100, and 130 is 10 000000
    // 10000010.
    assert_eq!(
        written(|w| {
            w.length(4);
        }),
        [0x04]
    );
    assert_eq!(
        written(|w| {
            w.length(130);
        }),
        [0x80, 0x82]
    );
    assert_eq!(
        written(|w| {
            w.length(127);
        }),
        [0x7f]
    );
    assert_eq!(
        written(|w| {
            w.length(128);
        }),
        [0x80, 0x80]
    );
    assert_eq!(
        written(|w| {
            w.length(16383);
        }),
        [0xbf, 0xff]
    );

    // Note 2 of §11.9.3.8.1: 144K + 1 items are fragments of 64K, 64K and 16K items,
    // then one item.
    let mut left = 144 * 1024 + 1;
    let mut fragments = Vec::new();
    let octets = written(|w| {
        loop {
            let (count, more) = w.length(left);
            fragments.push(count);
            left -= count;
            if !more {
                break;
            }
        }
    });
    assert_eq!(octets, [0xc4, 0xc4, 0xc1, 0x01]);
    assert_eq!(fragments, [65536, 65536, 16384, 1]);
    let mut reader = Reader::new(&octets);
    assert_eq!(reader.length().unwrap(), (65536, true));
    assert_eq!(reader.length().unwrap(), (65536, true));
    assert_eq!(reader.length().unwrap(), (16384, true));
    assert_eq!(reader.length().unwrap(), (1, false));

    // The note of §11.9.3.8.3: a multiple of 16K is followed by a length of zero.
    let mut fragments = Vec::new();
    let octets = written(|w| {
        let mut left = 32768;
        loop {
            let (count, more) = w.length(left);
            fragments.push((count, more));
            left -= count;
            if !more {
                break;
            }
        }
    });
    assert_eq!(octets, [0xc2, 0x00]);
    assert_eq!(fragments, [(32768, true), (0, false)]);

    // A fragment of no block, and of more than four, is none.
    for first in [0xc0, 0xc5, 0xff] {
        let error = Reader::new(&[first]).length().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Decode);
    }

    // The note of §11.9.3.3: the length of `IA5String (SIZE (3..6))` is in a bit-field
    // of two bits, that of `(SIZE (40000..40254))` in one of eight bits, that of
    // `(SIZE (0..32000))` in two octets, and `(SIZE (64000))` has none.
    assert_eq!(written(|w| w.size(6, 3, 6).unwrap()), [0b1100_0000]);
    let octets = written(|w| {
        w.bit(true);
        w.size(40254, 40000, 40254).unwrap();
    });
    assert_eq!(octets, [0b1111_1111, 0b0000_0000]);
    let octets = written(|w| {
        w.bit(true);
        w.size(32000, 0, 32000).unwrap();
    });
    assert_eq!(octets, [0x80, 0x7d, 0x00]);
    assert!(written(|w| w.size(64000, 64000, 64000).unwrap()).is_empty());
    assert_eq!(Reader::new(&[0xc0]).size(3, 6).unwrap(), 6);

    // A size outside its constraint.
    let mut octets = Vec::new();
    let error = Writer::new(&mut octets).size(7, 3, 6).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value does not encode: a size of 7 is outside its constraint (3..6)"
    );
    // Three bits hold 0 to 7 for a size of (1..5).
    let error = Reader::new(&[0b1110_0000]).size(1, 5).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the octets do not decode: a size of 8 is outside its constraint (1..5)"
    );
}

#[test]
fn an_enumerated_and_a_choice_are_an_index() {
    // §14.2: three values are a constrained whole number of (0..2).
    assert_eq!(written(|w| w.index(2, 3, false).unwrap()), [0b1000_0000]);
    assert_eq!(Reader::new(&[0b1000_0000]).index(3, 0, false).unwrap(), 2);
    // Two bits hold an index that no value has.
    let error = Reader::new(&[0b1100_0000]).index(3, 0, false).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the octets do not decode: the type has no index 3"
    );
    // §14.3: with an extension marker a bit comes first, and an addition is a
    // normally small number.
    assert_eq!(written(|w| w.index(2, 3, true).unwrap()), [0b0100_0000]);
    assert_eq!(written(|w| w.index(3, 3, true).unwrap()), [0b1000_0000]);
    assert_eq!(written(|w| w.index(5, 3, true).unwrap()), [0b1000_0010]);
    assert_eq!(Reader::new(&[0b1000_0010]).index(3, 4, true).unwrap(), 5);
    // An addition that this version does not have.
    let error = Reader::new(&[0b1000_0010]).index(3, 2, true).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the octets do not decode: the type has no index 2 after its extension marker"
    );
    // §23.4: a CHOICE of one alternative has no index.
    assert!(written(|w| w.index(0, 1, false).unwrap()).is_empty());
    assert_eq!(Reader::new(&[]).index(1, 0, false).unwrap(), 0);
    let error = Reader::new(&[0b1100_0000]).index(3, 0, false).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the octets do not decode: the type has no index 3"
    );
}

#[test]
fn an_octet_string_is_aligned_unless_it_has_two_octets_at_most() {
    // §17.6: one size of two octets at most is a bit-field.
    let octets = written(|w| {
        w.bit(true);
        w.octet_array(&[0xab, 0xcd]);
    });
    assert_eq!(octets, [0b1101_0101, 0b1110_0110, 0b1000_0000]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.octet_array::<2>().unwrap(), [0xab, 0xcd]);
    // §17.7: one size of more is octet-aligned, without a length.
    let octets = written(|w| {
        w.bit(true);
        w.octet_array(&[1, 2, 3]);
    });
    assert_eq!(octets, [0x80, 1, 2, 3]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.octet_array::<3>().unwrap(), [1, 2, 3]);
    // The same through the strings whose size is an argument.
    let octets = written(|w| {
        w.bit(true);
        w.octet_string(&[0xab, 0xcd], 2, 2, false).unwrap();
        w.octet_string(&[1, 2, 3], 3, 3, false).unwrap();
        w.octet_string(&[], 0, 0, false).unwrap();
    });
    assert_eq!(octets, [0b1101_0101, 0b1110_0110, 0b1000_0000, 1, 2, 3]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.octet_string(2, 2, false).unwrap(), [0xab, 0xcd]);
    assert_eq!(reader.octet_string(3, 3, false).unwrap(), [1, 2, 3]);
    assert_eq!(reader.octet_string(0, 0, false).unwrap(), []);

    // §17.8: a size that varies is a length, then the octets, octet-aligned. No octet
    // is nothing, and no padding (§11.9.3.3, note 2).
    let octets = written(|w| {
        w.bit(true);
        w.octet_string(&[0xaa], 0, 3, false).unwrap();
        w.bit(true);
        w.octet_string(&[], 0, 3, false).unwrap();
        w.bit(true);
    });
    assert_eq!(octets, [0b1010_0000, 0xaa, 0b1001_0000]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.octet_string(0, 3, false).unwrap(), [0xaa]);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.octet_string(0, 3, false).unwrap(), []);
    assert!(reader.bit().unwrap());

    // A range of 256 sizes or more: the length is octet-aligned, in one octet or two
    // (§11.5.7.2, §11.5.7.3).
    let octets = written(|w| {
        w.bit(true);
        w.octet_string(&[0x11, 0x22, 0x33], 1, 1000, false).unwrap();
    });
    assert_eq!(octets, [0x80, 0x00, 0x02, 0x11, 0x22, 0x33]);
    let octets = written(|w| {
        w.bit(true);
        w.octet_string(&[0x11], 1, 256, false).unwrap();
    });
    assert_eq!(octets, [0x80, 0x00, 0x11]);

    // No upper bound: an unconstrained length, in fragments from 16K octets.
    assert_eq!(
        written(|w| w.octet_string(&[7, 8], 0, UNBOUNDED, false).unwrap()),
        [2, 7, 8]
    );
    let long = vec![0x5a; 40000];
    let octets = written(|w| w.octet_string(&long, 0, UNBOUNDED, false).unwrap());
    assert_eq!(octets.len(), 1 + 32768 + 2 + 7232);
    assert_eq!(
        (octets[0], octets[32769], octets[32770]),
        (0xc2, 0x9c, 0x40)
    );
    let read = Reader::new(&octets)
        .octet_string(0, UNBOUNDED, false)
        .unwrap();
    assert_eq!(read, long);
    assert!(!read.is_borrowed());
    // In one piece, the octets are borrowed.
    assert!(
        Reader::new(&[2, 7, 8])
            .octet_string(0, UNBOUNDED, false)
            .unwrap()
            .is_borrowed()
    );

    // §17.3: with an extension marker a bit comes first, and a string outside the
    // root has an unconstrained length.
    assert_eq!(
        written(|w| w.octet_string(&[1, 2, 3], 3, 3, true).unwrap()),
        [0x00, 1, 2, 3]
    );
    assert_eq!(
        written(|w| w.octet_string(&[1, 2], 3, 3, true).unwrap()),
        [0x80, 2, 1, 2]
    );
    assert_eq!(
        Reader::new(&[0x80, 2, 1, 2])
            .octet_string(3, 3, true)
            .unwrap(),
        [1, 2]
    );

    // The octets of an open type are written as they are given. A complete encoding
    // is one octet at least (§11.1.4, §11.2): a value that is written in place has it.
    assert_eq!(written(|w| w.open_type(&[9])), [1, 9]);
    assert_eq!(written(|w| w.open_type(&[])), [0]);
    let in_place = written(|w| {
        let start = w.begin_open_type();
        w.end_open_type(start);
    });
    assert_eq!(in_place, [1, 0]);
}

#[test]
fn a_bit_string_is_aligned_unless_it_has_one_size_of_sixteen_bits_at_most() {
    // §16.9: one size of sixteen bits at most is a bit-field.
    let ten = Bits::new(0b10_0000_0001, 10).unwrap();
    let octets = written(|w| {
        w.bit(true);
        w.bits_sized(ten, 10, 10).unwrap();
        w.bit(true);
    });
    assert_eq!(octets, [0b1100_0000, 0b0011_0000]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.bits_sized(10, 10).unwrap(), ten);
    assert!(reader.bit().unwrap());
    // Sixteen bits are a bit-field too, read where the bit before them ends.
    let sixteen = Bits::new(0x8001, 16).unwrap();
    let octets = written(|w| {
        w.bit(true);
        w.bits_sized(sixteen, 16, 16).unwrap();
    });
    assert_eq!(octets, [0b1100_0000, 0x00, 0b1000_0000]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.bits_sized(16, 16).unwrap(), sixteen);

    // §16.10: one size of more is octet-aligned, and what follows it is not.
    let twenty = Bits::new(0xabcde, 20).unwrap();
    let octets = written(|w| {
        w.bit(true);
        w.bits_sized(twenty, 20, 20).unwrap();
        w.bit(true);
    });
    assert_eq!(octets, [0x80, 0xab, 0xcd, 0xe8]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.bits_sized(20, 20).unwrap(), twenty);
    assert!(reader.bit().unwrap());
    // The same as a long string: the bit after it is not one of its bits.
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    let read = reader.bit_string(20, 20, false).unwrap();
    assert_eq!(read, BitString::new(vec![0xab, 0xcd, 0xe0], 20).unwrap());
    assert!(reader.bit().unwrap());

    // §16.11: a size that varies is a length, then the bits, octet-aligned.
    let octets = written(|w| {
        w.bit(true);
        w.bits_sized(Bits::new(0x3f_ffff, 22).unwrap(), 22, 32)
            .unwrap();
    });
    assert_eq!(octets, [0b1000_0000, 0xff, 0xff, 0xfc]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(
        reader.bits_sized(22, 32).unwrap(),
        Bits::new(0x3f_ffff, 22).unwrap()
    );

    // A key of 256 bits is its 32 octets, which are borrowed.
    let key = BitString::from([0x5a; 32]);
    let octets = written(|w| {
        w.bit(true);
        w.bit_string(&key, 256, 256, false).unwrap();
    });
    assert_eq!(octets.len(), 33);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.bit_string(256, 256, false).unwrap(), key);

    // §16.6: with an extension marker a bit comes first.
    let sixteen = BitString::from([0xe0, 0x00]);
    assert_eq!(
        written(|w| w.bit_string(&sixteen, 16, 16, true).unwrap()),
        [0b0111_0000, 0b0000_0000, 0b0000_0000]
    );
    let read = Reader::new(&[0b0111_0000, 0, 0])
        .bit_string(16, 16, true)
        .unwrap();
    assert_eq!(read, sixteen);
    let eight = BitString::from([0xe0]);
    assert_eq!(
        written(|w| w.bit_string(&eight, 16, 16, true).unwrap()),
        [0x80, 0x08, 0xe0]
    );
    assert_eq!(
        Reader::new(&[0x80, 0x08, 0xe0])
            .bit_string(16, 16, true)
            .unwrap(),
        eight
    );

    // No upper bound: an unconstrained length, which counts bits, in fragments from
    // 16K bits.
    let bits = BitString::new(vec![0xff; 2501], 20001).unwrap_err();
    assert_eq!(bits.kind(), ErrorKind::Argument);
    let mut long = vec![0xff; 2501];
    long[2500] = 0x80;
    let bits = BitString::new(long, 20001).unwrap();
    let octets = written(|w| w.bit_string(&bits, 0, UNBOUNDED, false).unwrap());
    assert_eq!(octets.len(), 1 + 2048 + 2 + 453);
    assert_eq!(octets[0], 0xc1);
    assert_eq!(
        Reader::new(&octets)
            .bit_string(0, UNBOUNDED, false)
            .unwrap(),
        bits
    );
}

#[test]
fn a_character_string_is_its_characters_in_eight_bits() {
    // §30.5: a PrintableString of (SIZE (1..150, ...)), as the name of a node.
    let octets = written(|w| w.printable_string("amf1", 1, 150, true).unwrap());
    assert_eq!(octets, [0b0000_0001, 0b1000_0000, b'a', b'm', b'f', b'1']);
    let read = Reader::new(&octets).printable_string(1, 150, true).unwrap();
    assert_eq!(read, "amf1");
    assert!(matches!(read, std::borrow::Cow::Borrowed(_)));
    // A character that the type has not.
    let mut unwritten = Vec::new();
    let error = Writer::new(&mut unwritten)
        .printable_string("amf_1", 1, 150, true)
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value does not encode: expected the characters of a PrintableString, found '_'"
    );
    let error = Reader::new(&[0x00, 0x00, b'_'])
        .printable_string(1, 150, true)
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "the octets do not decode: a character string is no PrintableString"
    );
    // A VisibleString has it.
    let octets = written(|w| w.visible_string("amf_1", 0, UNBOUNDED, false).unwrap());
    assert_eq!(octets, [5, b'a', b'm', b'f', b'_', b'1']);
    assert_eq!(
        Reader::new(&octets)
            .visible_string(0, UNBOUNDED, false)
            .unwrap(),
        "amf_1"
    );

    // §30.5.6, §30.5.7: one size of two characters is a bit-field, and a size that
    // varies up to two characters is octet-aligned.
    let octets = written(|w| {
        w.bit(true);
        w.visible_string("ab", 2, 2, false).unwrap();
    });
    assert_eq!(octets, [0b1011_0000, 0b1011_0001, 0b0000_0000]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.visible_string(2, 2, false).unwrap(), "ab");
    let octets = written(|w| {
        w.bit(true);
        w.visible_string("ab", 1, 2, false).unwrap();
    });
    assert_eq!(octets, [0b1100_0000, b'a', b'b']);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.visible_string(1, 2, false).unwrap(), "ab");

    // §30.6: a UTF8String is its octets after their length, whatever its size
    // constraint.
    let octets = written(|w| w.utf8_string("né", 0, UNBOUNDED, false).unwrap());
    assert_eq!(octets, [3, b'n', 0xc3, 0xa9]);
    assert_eq!(
        Reader::new(&octets)
            .utf8_string(0, UNBOUNDED, false)
            .unwrap(),
        "né"
    );
    assert!(
        Reader::new(&[1, 0xc3])
            .utf8_string(0, UNBOUNDED, false)
            .is_err()
    );
}

#[test]
fn an_object_identifier_is_the_contents_octets_of_ber_after_their_length() {
    // §24, and ITU-T X.690 (02/2021) §8.19.5 for {2 100 3}.
    let identifier = ObjectIdentifier::new(vec![2, 100, 3]).unwrap();
    let octets = written(|w| w.object_identifier(&identifier));
    assert_eq!(octets, [3, 0x81, 0x34, 0x03]);
    assert_eq!(
        Reader::new(&octets).object_identifier().unwrap(),
        identifier
    );
}

#[test]
fn the_additions_of_a_sequence_are_a_bitmap_and_open_types() {
    // §19.7 to §19.9: three additions, of which the first and the last are present.
    let octets = written(|w| {
        w.additions(&[true, false, true]).unwrap();
        w.open_type(&[0xaa]);
        w.open_type(&[0xbb, 0xcc]);
        w.bit(true);
    });
    assert_eq!(
        octets,
        [0b0000_0101, 0b0100_0000, 1, 0xaa, 2, 0xbb, 0xcc, 0x80]
    );
    // A reader that knows the first one.
    let mut reader = Reader::new(&octets);
    let mut additions = reader.additions().unwrap();
    assert!(additions.present());
    assert_eq!(reader.open_type().unwrap(), [0xaa]);
    additions.skip_rest(&mut reader).unwrap();
    assert!(reader.bit().unwrap());
    // One that knows none.
    let mut reader = Reader::new(&octets);
    reader.skip_additions().unwrap();
    assert!(reader.bit().unwrap());
    // One that knows more than the encoding has.
    let mut reader = Reader::new(&octets);
    let mut additions = reader.additions().unwrap();
    let present: Vec<bool> = (0..5).map(|_| additions.present()).collect();
    assert_eq!(present, [true, false, true, false, false]);

    // More than 64 additions: an unconstrained length after a one bit (§11.9.3.4).
    let many: Vec<bool> = (0..70).map(|at| at % 7 == 0).collect();
    let octets = written(|w| w.additions(&many).unwrap());
    assert_eq!(octets[..2], [0x80, 70]);
    let mut reader = Reader::new(&octets);
    let mut additions = reader.additions().unwrap();
    let read: Vec<bool> = (0..70).map(|_| additions.present()).collect();
    assert_eq!(read, many);
    let mut none = Vec::new();
    assert!(Writer::new(&mut none).additions(&[]).is_err());
}

#[test]
fn a_sequence_whose_extension_bit_is_set_and_no_addition_is_present_is_read() {
    // What the clauses give no encoding for, and a peer may write, is read as the
    // value that it says, as a reader that knows the additions reads it. The faults
    // that a reader notes are in tests/faults.rs.
    let read = |octets: &[u8]| {
        let mut reader = Reader::new(octets);
        reader.skip_additions().unwrap();
        assert!(reader.rest().is_empty());
        let mut reader = Reader::new(octets);
        let additions = reader.additions().unwrap();
        additions.skip_rest(&mut reader).unwrap();
        assert!(reader.rest().is_empty());
    };
    // §19.8: a bitmap of no bit, in the form of more than 64 (§11.9.3.4), and §19.1: a
    // bitmap of three additions of which none is present, and one of seventy.
    read(&[0x80, 0x00]);
    read(&[0b0000_0100, 0x00]);
    read(&[&[0x80, 70][..], &[0; 9]].concat());
    // §11.9.3.4: one addition that is present, counted in the form of more than 64,
    // then its open type, and 64 of them.
    read(&[0x80, 0x01, 0x80, 0x01, 0xaa]);
    read(&[&[0x80, 64][..], &[0xff; 8], &[0x01, 0xaa].repeat(64)].concat());
    // §19.9, §11.2.1: one addition, present, of no octet (§11.1.4).
    read(&[0b0000_0001, 0x00]);
    // The same additions as the clauses have them are read.
    let mut reader = Reader::new(&[0b0000_0001, 0x01, 0x00]);
    reader.skip_additions().unwrap();
    assert!(reader.rest().is_empty());
    let mut seventy = vec![0x80, 70, 0x80];
    seventy.extend([0; 8]);
    seventy.extend([0x01, 0xaa]);
    let mut reader = Reader::new(&seventy);
    reader.skip_additions().unwrap();
    assert!(reader.rest().is_empty());
    // A writer writes none of them: no addition, and none that is present.
    let mut octets = Vec::new();
    assert!(Writer::new(&mut octets).additions(&[]).is_err());
    assert!(Writer::new(&mut octets).additions(&[false, false]).is_err());
    assert!(octets.is_empty());
}

#[test]
fn an_open_type_is_written_into_the_octets_that_hold_it() {
    // A value of 127 octets has a length of one octet, one of 128 a length of two.
    for length in [0usize, 1, 127, 128, 16383, 16384, 40000] {
        let value = vec![0x5a; length];
        let octets = written(|w| {
            w.bit(true);
            let start = w.begin_open_type();
            w.octets(&value);
            w.end_open_type(start);
            w.bit(true);
        });
        // No octet is no complete encoding: in place, it is one zero octet.
        let complete = if value.is_empty() {
            vec![0]
        } else {
            value.clone()
        };
        let separately = written(|w| {
            w.bit(true);
            w.open_type(&complete);
            w.bit(true);
        });
        assert_eq!(octets, separately, "{length} octets");
        let mut reader = Reader::new(&octets);
        assert!(reader.bit().unwrap());
        let read = reader.open_type().unwrap();
        assert_eq!(read, complete);
        assert!(reader.bit().unwrap());
    }
    // A value that ends within an octet is padded to it.
    let octets = written(|w| {
        let start = w.begin_open_type();
        w.bits(0b101, 3).unwrap();
        w.end_open_type(start);
        w.bit(true);
    });
    assert_eq!(octets, [1, 0b1010_0000, 0x80]);
}

#[test]
fn a_reader_stops_at_the_end_of_the_octets() {
    // Each field, from octets that end before it does.
    let ended = "the octets do not decode: the octets end before the value does";
    assert_eq!(Reader::new(&[]).bit().unwrap_err().to_string(), ended);
    assert_eq!(Reader::new(&[0xff]).bits(9).unwrap_err().to_string(), ended);
    assert_eq!(Reader::new(&[]).octet().unwrap_err().to_string(), ended);
    assert_eq!(
        Reader::new(&[1, 2]).octets(3).unwrap_err().to_string(),
        ended
    );
    assert_eq!(
        Reader::new(&[0x12])
            .unsigned(0, 65535, false)
            .unwrap_err()
            .to_string(),
        ended
    );
    assert_eq!(
        Reader::new(&[0x80]).length().unwrap_err().to_string(),
        ended
    );
    assert_eq!(
        Reader::new(&[3, 1, 2]).open_type().unwrap_err().to_string(),
        ended
    );
    assert_eq!(
        Reader::new(&[0xc1, 0]).open_type().unwrap_err().to_string(),
        ended
    );
    assert!(Reader::new(&[1, 2]).octet_array::<3>().is_err());
    assert!(Reader::new(&[0xff]).bits_sized(10, 10).is_err());
    assert!(
        Reader::new(&[0xff; 31])
            .bit_string(256, 256, false)
            .is_err()
    );
    assert!(Reader::new(&[0x80, 0x10]).bit_string(16, 16, true).is_err());
    assert!(
        Reader::new(&[0x00, 0x80])
            .printable_string(1, 150, true)
            .is_err()
    );
    assert!(
        Reader::new(&[5, 1])
            .utf8_string(0, UNBOUNDED, false)
            .is_err()
    );
    assert!(Reader::new(&[0b0000_0011]).skip_additions().is_err());

    // Bits near the end, and across it: every count from every position of a few
    // octets is what a reader of one bit at a time gives.
    let octets = [
        0xa5, 0x3c, 0xf0, 0x0f, 0x81, 0x7e, 0x55, 0xaa, 0x12, 0x34, 0x56,
    ];
    for start in 0..octets.len() * 8 {
        for count in 0..=64 {
            let mut reader = Reader::new(&octets);
            (0..start).for_each(|_| assert!(reader.bit().is_ok()));
            let mut bit_by_bit = reader.clone();
            let slowly: Option<u64> = (0..count).try_fold(0u64, |number, _| {
                Some(number << 1 | u64::from(bit_by_bit.bit().ok()?))
            });
            assert_eq!(reader.bits(count).ok(), slowly, "{count} bits from {start}");
        }
    }

    // A complete encoding ends with its value; the octets after it are the rest, which
    // the end takes (tests/faults.rs has what a reader notes of them).
    let mut reader = Reader::new(&[0x80, 0x00]);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.rest(), [0x00]);
    reader.finish();
    assert!(reader.rest().is_empty());
}

#[test]
fn a_writer_writes_bits_as_a_reader_reads_them() {
    // Fields of every width at every position, read back.
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..200 {
        let fields: Vec<(u64, usize)> = (0..40)
            .map(|_| {
                let count = (next() % 65) as usize;
                let value = match count {
                    0 => 0,
                    64 => next(),
                    count => next() & ((1 << count) - 1),
                };
                (value, count)
            })
            .collect();
        let octets = written(|w| {
            for (value, count) in &fields {
                w.bits(*value, *count).unwrap();
            }
        });
        let total: usize = fields.iter().map(|(_, count)| count).sum();
        assert_eq!(octets.len(), total.div_ceil(8));
        let mut reader = Reader::new(&octets);
        for (value, count) in &fields {
            assert_eq!(reader.bits(*count).unwrap(), *value);
        }
        assert_eq!(reader.position(), total);
    }
}

/// X.691 clauses 13.1, 17.3, 16.6 and 30.4: a value outside the root of an extensible
/// constraint is written with the extension bit, as a receiver of a later version of
/// the type reads it. A strict writer refuses it, and writes nothing of it.
#[test]
fn a_strict_writer_refuses_what_is_outside_the_root_of_an_extensible_constraint() {
    let refused = |write: &dyn Fn(&mut Writer<'_>) -> Result<(), Error>| {
        let (mut any, mut none) = (Vec::new(), Vec::new());
        write(&mut Writer::new(&mut any)).unwrap();
        assert!(!any.is_empty());
        let error = write(&mut Writer::strict(&mut none)).unwrap_err();
        assert!(none.is_empty());
        assert_eq!(error.kind(), ErrorKind::Encode);
        error.reason()
    };
    assert_eq!(
        refused(&|w| w.unsigned(256, 0, 255, true)),
        "256 is outside the root of its constraint (0..255, ...)"
    );
    assert_eq!(
        refused(&|w| w.signed(-1, 0, 255, true)),
        "-1 is outside the root of its constraint (0..255, ...)"
    );
    assert_eq!(
        refused(&|w| w.octet_string(&[1, 2], 3, 3, true)),
        "a size of 2 is outside the root of its constraint (3, ...)"
    );
    let eight = BitString::from_octets(vec![0xab]);
    assert_eq!(
        refused(&|w| w.bit_string(&eight, 16, 32, true)),
        "a size of 8 is outside the root of its constraint (16..32, ...)"
    );
    assert_eq!(
        refused(&|w| w.printable_string("", 1, 150, true)),
        "a size of 0 is outside the root of its constraint (1..150, ...)"
    );
    assert_eq!(
        refused(&|w| w.visible_string("", 1, 150, true)),
        "a size of 0 is outside the root of its constraint (1..150, ...)"
    );
    assert_eq!(
        refused(&|w| w.printable_string("ab", 1, 1, true)),
        "a size of 2 is outside the root of its constraint (1, ...)"
    );

    // Within the root, a strict writer writes what the other one writes.
    let both = |write: &dyn Fn(&mut Writer<'_>) -> Result<(), Error>| {
        let (mut any, mut strict) = (Vec::new(), Vec::new());
        write(&mut Writer::new(&mut any)).unwrap();
        write(&mut Writer::strict(&mut strict)).unwrap();
        assert_eq!(any, strict);
        any
    };
    // The extension bit, then the one octet of a number of 256 values, aligned.
    assert_eq!(both(&|w| w.unsigned(255, 0, 255, true)), [0x00, 0xff]);
    assert_eq!(both(&|w| w.octet_string(&[1, 2, 3], 3, 3, true)).len(), 4);
    assert!(!both(&|w| w.printable_string("amf", 1, 150, true)).is_empty());
}

/// TS 38.413 clause 9.3.3.21: an AMF name is a PrintableString (SIZE (1..150, ...)).
/// One of no character encodes, as an extension, and is no AMF name of this version.
#[test]
fn encode_strict_refuses_a_value_that_is_none_of_this_version_of_its_type() {
    struct Name(&'static str);
    impl AsnType for Name {
        const NAME: &'static str = "AMFName";
    }
    impl Encode for Name {
        fn encode(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
            writer.printable_string(self.0, 1, 150, true)
        }
    }
    assert_eq!(encode(&Name("")).unwrap(), [0x80, 0x00]);
    let error = encode_strict(&Name("")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Encode);
    assert_eq!(
        error.to_string(),
        "a value of AMFName does not encode: a size of 0 is outside the root of its \
         constraint (1..150, ...)"
    );
    assert_eq!(
        encode_strict(&Name("amf-1")).unwrap(),
        encode(&Name("amf-1")).unwrap()
    );
}

/// A size read or written after an unconstrained length is within its constraint, and a
/// refusal says the constraint as the type has it: one size, a range, or no bound.
#[test]
fn a_size_after_an_unconstrained_length_is_within_its_constraint() {
    for (lower, upper) in [(2, 2), (1, 4), (0, UNBOUNDED)] {
        assert!(Reader::check_size(lower, lower, upper).is_ok());
        assert!(Writer::check_size(lower, lower, upper).is_ok());
    }
    assert!(Reader::check_size(4, 1, 4).is_ok());
    for (size, lower, upper, shown) in [
        (3, 2, 2, "(2)"),
        (0, 1, 4, "(1..4)"),
        (5, 1, 4, "(1..4)"),
        (1, 2, UNBOUNDED, "(2..MAX)"),
    ] {
        let read = Reader::check_size(size, lower, upper).unwrap_err();
        assert_eq!(read.kind(), ErrorKind::Decode);
        let written = Writer::check_size(size, lower, upper).unwrap_err();
        assert_eq!(written.kind(), ErrorKind::Encode);
        for error in [read, written] {
            let reason = format!("a size of {size} is outside its constraint {shown}");
            assert!(error.to_string().contains(&reason), "{error}");
        }
    }
}

/// A constrained whole number with a negative bound reads the offset from its lower
/// bound, and an offset beyond the range is refused with the number that it is.
#[test]
fn a_number_of_a_range_with_a_negative_bound_is_its_offset_from_the_bound() {
    // -2..=3 has six values, in three bits: 0b111 is the offset 7, the number 5
    let octets = written(|w| w.signed(-1, -2, 3, false).unwrap());
    assert_eq!(octets, [0b0010_0000]);
    assert_eq!(Reader::new(&octets).signed(-2, 3, false).unwrap(), -1);
    let error = Reader::new(&[0b1110_0000])
        .signed(-2, 3, false)
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("5 is outside its constraint (-2..3)"),
        "{error}"
    );
}

/// A VisibleString whose size constraint has an extension marker: a bit, then the string
/// within the root, or a string of any size after its length.
#[test]
fn an_extensible_visible_string_has_its_bit_and_its_string() {
    for text in ["ab", "abcdef"] {
        let octets = written(|w| w.visible_string(text, 1, 4, true).unwrap());
        assert_eq!(
            Reader::new(&octets).visible_string(1, 4, true).unwrap(),
            text
        );
        // The bit says whether the size is outside the root
        assert_eq!(octets[0] & 0x80 != 0, text.len() > 4, "{text}");
    }
}

/// A writer counts the octets that it has written, with the one that is not full.
#[test]
fn a_writer_counts_its_octets() {
    let mut octets = Vec::new();
    let mut writer = Writer::new(&mut octets);
    assert!(writer.is_empty());
    assert_eq!(writer.len(), 0);
    writer.bit(true);
    assert!(!writer.is_empty());
    assert_eq!(writer.len(), 1);
    for _ in 0..8 {
        writer.bit(false);
    }
    assert_eq!(writer.len(), 2);
}

/// A constrained whole number with an extension marker within its root is its distance
/// from the lower bound, in the bits of its range (§13.2.6 b)).
#[test]
fn a_whole_number_is_written_as_its_distance_from_its_lower_bound() {
    // The bit of the root, then 5 - 3 in the 3 bits of a range of 8
    assert_eq!(written(|w| w.unsigned(5, 3, 10, true).unwrap()), [0x20]);
}

/// A bit string of a size above 16 bits is octet-aligned, and the field after it starts in
/// its last octet; one of 16 bits at most is a bit-field (§16.9, §16.10).
#[test]
fn the_field_after_an_aligned_bit_string_starts_in_its_last_octet() {
    let mut octets = vec![0xff; 8];
    octets.push(0xfc);
    let bits = BitString::new(octets, 70).unwrap();
    let written = written(|w| {
        w.bit_string(&bits, 70, 70, false).unwrap();
        w.bit(true);
    });
    let mut expected = vec![0xff; 8];
    expected.push(0xfe);
    assert_eq!(written, expected);
    let short = BitString::new(vec![0xa0], 4).unwrap();
    let octets = self::written(|w| {
        w.bit(true);
        w.bit_string(&short, 4, 4, false).unwrap();
    });
    assert_eq!(octets, [0b1101_0000]);
    // Of two octets, the first bits of the second, and the field after them where they
    // end.
    let twelve = BitString::new(vec![0xab, 0xc0], 12).unwrap();
    let octets = self::written(|w| {
        w.bit(true);
        w.bit_string(&twelve, 12, 12, false).unwrap();
        w.bit(true);
    });
    assert_eq!(octets, [0b1101_0101, 0b1110_0100]);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.bit_string(12, 12, false).unwrap(), twelve);
    assert!(reader.bit().unwrap());
}

/// A string of a known multiplier and of one size above two characters is octet-aligned
/// (§30.5.7), read and written so.
#[test]
fn a_string_of_one_size_above_two_characters_is_aligned() {
    let octets = written(|w| {
        w.bit(true);
        w.visible_string("abc", 3, 3, false).unwrap();
    });
    assert_eq!(octets, [0x80, b'a', b'b', b'c']);
    let mut reader = Reader::new(&octets);
    assert!(reader.bit().unwrap());
    assert_eq!(reader.visible_string(3, 3, false).unwrap(), "abc");
}

/// A bit string whose padding bits are zero is read where it is, without a copy; one whose
/// padding is not zero is a copy, without those bits.
#[test]
fn a_bit_string_is_read_in_place_when_its_padding_is_zero() {
    // 70 bits, the last one set, then two bits of padding
    let mut octets = vec![0xff; 8];
    octets.push(0b0000_0100);
    let bits = Reader::new(&octets).bit_string(70, 70, false).unwrap();
    assert_eq!(bits.as_octets().as_ptr(), octets.as_ptr());
    octets[8] = 0b0000_0111;
    let bits = Reader::new(&octets).bit_string(70, 70, false).unwrap();
    assert_ne!(bits.as_octets().as_ptr(), octets.as_ptr());
    assert_eq!(bits.as_octets()[8], 0b0000_0100);
}

/// A number of a range above 64K is in the fewest octets that hold it (§11.5.7.4): one
/// that has an octet of zeros before it is noted, and a number of one octet, zero
/// included, is not.
#[test]
fn a_number_with_a_length_has_no_octet_of_zeros_before_it() {
    for value in [0, 5, 0x105] {
        let octets = written(|w| w.unsigned(value, 0, 1 << 20, false).unwrap());
        let mut reader = Reader::noting(&octets);
        assert_eq!(reader.unsigned(0, 1 << 20, false).unwrap(), value);
        assert!(reader.faults().is_empty(), "{value}: {:?}", reader.faults());
    }
    let mut reader = Reader::noting(&[0x40, 0x00, 0x05]);
    assert_eq!(reader.unsigned(0, 1 << 20, false).unwrap(), 5);
    assert_eq!(reader.faults()[0].fault, oxirush_aper::Fault::LongNumber);
}

/// A fragment of 32K that more fragments follow is noted: a sender writes fragments of 64K
/// before the last (§11.9.3.8).
#[test]
fn a_fragment_of_32k_before_the_last_is_noted() {
    let mut reader = Reader::noting(&[0xc2]);
    assert_eq!(reader.length_after(32768).unwrap(), (32768, true));
    assert_eq!(reader.faults()[0].fault, oxirush_aper::Fault::SmallFragment);
}

/// An extension bit with a bitmap of no addition is read, and an alternative of an
/// extension that the CHOICE does not have is refused.
#[test]
fn an_extension_of_nothing_is_read_and_an_index_of_nothing_is_refused() {
    // A bitmap of no addition is the value without its additions (§19.1).
    let mut additions = Reader::new(&[0x80, 0x00]).additions().unwrap();
    assert!(!additions.present());
    // The extension bit, then the index 1 of the additions, of which the CHOICE has one
    let error = Reader::new(&[0x81]).index(2, 1, true).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Decode);
    assert_eq!(Reader::new(&[0x80]).index(2, 1, true).unwrap(), 2);
}

/// An OCTET STRING of no octet takes no bit, and no padding.
#[test]
fn an_octet_string_of_no_octet_takes_no_padding() {
    let mut reader = Reader::new(&[0b1100_0000]);
    assert!(reader.bit().unwrap());
    assert!(reader.octet_string(0, 0, false).unwrap().is_empty());
    assert!(reader.bit().unwrap());
}

/// The room that a list reserves for a count that a peer claims is 4 KiB at most.
#[test]
fn a_list_reserves_4_kib_at_most() {
    let octets = vec![0; 1 << 20];
    let reader = Reader::new(&octets);
    assert_eq!(reader.list::<u64>(1 << 30).capacity(), 4096 / 8);
    assert_eq!(reader.list::<[u8; 4096]>(2).capacity(), 1);
    assert_eq!(reader.list::<[u8; 4097]>(2).capacity(), 0);
}

/// Octets and bit strings compare, hash and convert by their contents.
#[test]
fn octets_and_bit_strings_compare_hash_and_convert_by_their_contents() {
    use oxirush_aper::Octets;
    use std::borrow::Cow;
    use std::hash::{BuildHasher, RandomState};
    let state = RandomState::new();
    let one = Octets::from(&[1, 2]);
    let two = Octets::from(Cow::Borrowed(&[3, 4][..]));
    assert_eq!(one.as_ref(), [1, 2]);
    assert_eq!(two.as_slice(), [3, 4]);
    assert_ne!(one, two);
    assert_eq!(one, Octets::from(vec![1, 2]));
    assert_eq!(
        state.hash_one(&one),
        state.hash_one(Octets::from(vec![1, 2]))
    );
    assert_ne!(state.hash_one(&one), state.hash_one(&two));
    let (same, other) = (&[1u8, 2][..], &[1u8, 3][..]);
    assert!(one == *same && one != *other);
    assert!(one == same && one != other);
    assert!(one == vec![1, 2] && one != vec![1, 3]);
    assert!(one == [1, 2] && one != [1, 3]);
    assert!(*same == one && *other != one);
    assert!(vec![1, 2] == one && vec![1, 3] != one);

    let bits = BitString::from(&[0xf0][..]);
    assert_eq!((bits.len(), bits.is_empty()), (8, false));
    assert!(BitString::default().is_empty());
    assert_eq!(BitString::from(&[0xf0]), bits);
    assert_eq!(BitString::from(vec![0xf0]), bits);
    assert_ne!(BitString::from(vec![0xf1]), bits);
    assert_ne!(BitString::new(vec![0xf0], 4).unwrap(), bits);
    assert_eq!(
        state.hash_one(&bits),
        state.hash_one(BitString::from(vec![0xf0]))
    );
    assert_ne!(
        state.hash_one(&bits),
        state.hash_one(BitString::from(vec![0x0f]))
    );
    assert!(!Bits::new(1, 1).unwrap().is_empty());
}

#[test]
fn a_reader_counts_the_bits_that_it_read_and_those_that_are_left() {
    let octets = [0u8; 5];
    let mut reader = Reader::new(&octets);
    assert_eq!((reader.position(), reader.remaining()), (0, 40));
    reader.bits(3).unwrap();
    assert_eq!((reader.position(), reader.remaining()), (3, 37));
    reader.bits(14).unwrap();
    assert_eq!((reader.position(), reader.remaining()), (17, 23));
    assert_eq!(reader.rest().len(), 2);
    reader.octet().unwrap();
    assert_eq!((reader.position(), reader.remaining()), (32, 8));
    // A read that fails moves nothing.
    assert!(reader.octets(2).is_err());
    assert_eq!((reader.position(), reader.remaining()), (32, 8));
    assert!(reader.octet_array::<2>().is_err());
    assert_eq!((reader.position(), reader.remaining()), (32, 8));
    reader.finish();
    assert_eq!((reader.position(), reader.remaining()), (40, 0));
}

#[test]
fn additions_of_which_none_is_present_are_refused_whatever_their_number() {
    for count in [0, 1, 63, 64, 65, 200, 16_384] {
        let mut octets = Vec::new();
        let refused = Writer::new(&mut octets).additions(&vec![false; count]);
        assert_eq!(
            refused.unwrap_err().to_string(),
            "the value does not encode: a SEQUENCE has no addition to write",
            "{count}"
        );
        assert!(octets.is_empty());
    }
}

/// A constraint that no type has is an error of the caller, whatever the octets and the
/// value are, and nothing is written.
#[test]
fn an_argument_that_is_not_possible_is_an_error() {
    // The extension bit is not set, then set.
    for octets in [&[0u8; 16][..], &[0x80, 0x01, 0x05, 0, 0, 0, 0, 0]] {
        let reader = || Reader::new(octets);
        for (error, expected) in [
            (
                reader().bits(65).unwrap_err(),
                "a u64 holds 64 bits, not 65",
            ),
            (
                reader().unsigned(5, 1, true).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
            (
                reader().signed(5, -1, true).unwrap_err(),
                "the lower bound 5 is above the upper bound -1",
            ),
            (
                reader().size(5, 1).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
            (
                reader().size(0, 65536).unwrap_err(),
                "size() takes an upper bound below 65536, not 65536: use length()",
            ),
            (
                reader().bits_sized(0, 65).unwrap_err(),
                "Bits holds 64 bits at most, not 65: use bit_string()",
            ),
            (
                reader().bits_sized(5, 1).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
            (
                reader().index(0, 1, true).unwrap_err(),
                "the root of a type has one value at least",
            ),
            (
                reader().octet_string(5, 1, true).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
            (
                reader().bit_string(70000, 65536, true).unwrap_err(),
                "the lower bound 70000 is above the upper bound 65536",
            ),
            (
                reader().visible_string(5, 1, true).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
            (
                Reader::check_size(3, 5, 1).unwrap_err(),
                "the lower bound 5 is above the upper bound 1",
            ),
        ] {
            assert_eq!(error.kind(), ErrorKind::Argument, "{error}");
            assert_eq!(error.to_string(), expected);
        }
    }
    type Write = fn(&mut Writer<'_>) -> Result<(), Error>;
    let writes: [(Write, &str); 12] = [
        (|w| w.bits(0, 65), "a u64 holds 64 bits, not 65"),
        (
            |w| w.unsigned(5, 5, 1, true),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |w| w.signed(5, 5, -1, true),
            "the lower bound 5 is above the upper bound -1",
        ),
        (
            |w| w.size(5, 5, 1),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |w| w.size(5, 0, 65536),
            "size() takes an upper bound below 65536, not 65536: use length()",
        ),
        (
            |w| w.bits_sized(Bits::EMPTY, 0, 65),
            "Bits holds 64 bits at most, not 65: use bit_string()",
        ),
        (
            |w| w.index(0, 0, true),
            "the root of a type has one value at least",
        ),
        (
            |w| w.octet_string(&[1], 5, 1, true),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |w| w.bit_string(&BitString::default(), 5, 1, true),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |w| w.visible_string("a", 5, 1, true),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |w| w.printable_string("a", 5, 1, false),
            "the lower bound 5 is above the upper bound 1",
        ),
        (
            |_| Writer::check_size(3, 5, 1),
            "the lower bound 5 is above the upper bound 1",
        ),
    ];
    let mut octets = Vec::new();
    for (write, expected) in writes {
        let error = write(&mut Writer::new(&mut octets)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Argument, "{error}");
        assert_eq!(error.to_string(), expected);
    }
    // An index that the type does not have is a wrong value.
    let error = Writer::new(&mut octets).index(9, 3, false).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Encode);
    assert_eq!(
        error.to_string(),
        "the value does not encode: the type has no index 9"
    );
    assert!(octets.is_empty());
}

#[test]
fn utf8_bounds_use_character_counts_for_fixed_and_extensible_sizes() {
    let utf8 = "é🎲";
    let mut octets = Vec::new();
    Writer::new(&mut octets)
        .utf8_string(utf8, 2, 2, false)
        .unwrap();
    assert_eq!(octets[0], 6);
    assert_eq!(Reader::new(&octets).utf8_string(2, 2, false).unwrap(), utf8);
    assert!(Reader::new(&octets).utf8_string(1, 1, false).is_err());
    let mut rejected = Vec::new();
    assert!(
        Writer::new(&mut rejected)
            .utf8_string(utf8, 1, 1, false)
            .is_err()
    );
    assert!(
        Writer::strict(&mut rejected)
            .utf8_string(utf8, 1, 1, true)
            .is_err()
    );
    assert!(rejected.is_empty());
    assert_eq!(
        Reader::new(&octets)
            .utf8_string(3, 1, true)
            .unwrap_err()
            .kind(),
        oxirush_aper::ErrorKind::Argument
    );
}

#[test]
fn an_extension_index_must_fit_the_result_type() {
    // The first addition fits, but the second would wrap the returned index.
    assert_eq!(
        Reader::new(&[0x80]).index(u64::MAX, 2, true).unwrap(),
        u64::MAX
    );
    assert!(Reader::new(&[0x81]).index(u64::MAX, 2, true).is_err());
}

#[test]
fn a_constrained_integer_length_must_fit_the_permitted_range() {
    // A three-octet maximum gives two length bits. The fourth code is unused.
    let good = [0x80, 1, 0, 0];
    assert_eq!(Reader::new(&good).unsigned(0, 65536, false).unwrap(), 65536);
    for (upper, code) in [
        (65536, 0xc0),
        (1 << 32, 0xa0),
        (1 << 40, 0xc0),
        (1 << 48, 0xe0),
    ] {
        let invalid = [code, 0, 0, 0, 0, 0, 0, 0, 0];
        let error = Reader::new(&invalid).unsigned(0, upper, false).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Decode);
    }
}

/// A fixed OCTET STRING omits its length only below 64K (X.691 §17.7 and §17.8).
#[test]
fn a_large_fixed_octet_array_uses_fragment_lengths() {
    fn check<const N: usize>() {
        let data = [0x55; N];
        let encoded = written(|writer| {
            writer.bit(true);
            writer.octet_array(&data);
            writer.bit(true);
        });
        let generic = written(|writer| {
            writer.bit(true);
            writer.octet_string(&data, N, N, false).unwrap();
            writer.bit(true);
        });
        assert!(encoded == generic, "{N} octets");
        assert_eq!(encoded[0], 0x80);
        if N >= 65_536 {
            assert_eq!(encoded[1], 0xc4);
            assert_eq!(encoded[65_538], (N - 65_536) as u8);
        } else {
            assert_eq!(encoded[1], 0x55);
        }
        let mut reader = Reader::new(&encoded);
        assert!(reader.bit().unwrap());
        assert!(reader.octet_array::<N>().unwrap() == data);
        assert!(reader.bit().unwrap());
        let mut short = Reader::new(&encoded[..encoded.len() - 2]);
        assert!(short.bit().unwrap());
        assert!(short.octet_array::<N>().is_err());
    }
    check::<65_535>();
    check::<65_536>();
    check::<65_537>();

    // A readable but incorrect count is a constraint error.
    let mut excess = vec![0xc4];
    excess.extend([0x55; 65_536]);
    excess.extend([1, 0x55]);
    assert!(Reader::new(&excess).octet_array::<65_536>().is_err());
    assert!(Reader::new(&[1, 0x55]).octet_array::<65_536>().is_err());
}
