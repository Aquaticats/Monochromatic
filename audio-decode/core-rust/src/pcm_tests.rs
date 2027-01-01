// SPDX-License-Identifier: LGPL-3.0-or-later
//! Check shared PCM conversion against the old wide-integer form and the old finite check.
//! Value checks keep the faster iterator loops bit-for-bit equal to the previous formulas.

/// Import the converters and the compile-time law table under test.
/// Why:
/// The tests compare each public converter with the arithmetic the previous loops used.
use super::{
    alaw,
    floats,
    integers,
    law_table,
    mulaw,
    signed16,
    signed24_big,
    signed24_little,
    signed32_big,
    signed32_little,
    signed64,
};
/// Import the error kind named by the non-finite error.
use std::io::ErrorKind;

/// What:
///     The old 64-bit integer conversion formula:
///     mask the sample,
///     widen to float,
///     divide by the most negative magnitude.
///     `bits` is the stored width in bits.
/// Why:
///     The new converters work in 32-bit integers and a constant divisor;
///     comparing against this form checks every bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldInteger(value: bigint, mask: bigint, bits: number): number {
///   return Number(value & mask) / 2 ** (bits - 1);
/// }
/// ```
fn old_integer(
    value: i64,
    mask: i64,
    bits: u32,
) -> f32 {
    return (value & mask) as f32 / (1_u64 << (bits - 1)) as f32;
}

/// What:
///     Produce evenly spaced signed samples across `bits` width,
///     plus the endpoints and one-step neighbors.
///     `bits` is 24 or 32.
/// Why:
///     A sample that covers every sign and many bit patterns checks 24 and 32 bit unpacking without a 16-million-value loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleValues(bits: number): number[] {
///   const min = bits === 24 ? -(1 << 23) : -(1 << 31);
///   const max = bits === 24 ? (1 << 23) - 1 : (1 << 31) - 1;
///   return [min, min + 1, -1, 0, 1, max - 1, max, ...spreadAcross(min, max, 256)];
/// }
/// ```
fn sample_values(bits: u32) -> Vec<i32> {
    let (minimum, maximum) = if bits == 24 {
        (-(1_i32 << 23), (1_i32 << 23) - 1)
    } else {
        (i32::MIN, i32::MAX)
    };
    let span = i64::from(maximum) - i64::from(minimum);
    let mut values = vec![minimum, minimum + 1, -1, 0, 1, maximum - 1, maximum];
    for step in 0..=u8::MAX {
        let offset = span * i64::from(step) / i64::from(u8::MAX);
        let value = i32::try_from(i64::from(minimum) + offset).expect("sample inside i32");
        values.push(value);
    }
    return values;
}

/// Check every signed 16-bit value,
/// in both byte orders,
/// against the old formula.
#[test]
fn signed16_matches_the_old_form_for_every_value() {
    let mut little = Vec::new();
    let mut big = Vec::new();
    let mut expected = Vec::new();
    for value in i16::MIN..=i16::MAX {
        little.extend_from_slice(&value.to_le_bytes());
        big.extend_from_slice(&value.to_be_bytes());
        expected.push(f32::from(value) * (1.0 / -f32::from(i16::MIN)));
    }
    let little_actual = signed16(&little, -1, i16::from_le_bytes);
    let big_actual = signed16(&big, -1, i16::from_be_bytes);
    for (name, actual) in [("little", little_actual), ("big", big_actual)] {
        assert_eq!(actual.len(), expected.len(), "{name} length");
        for (index, wanted) in expected.iter().enumerate() {
            assert_eq!(
                actual[index].to_bits(),
                wanted.to_bits(),
                "{name} sample {index}"
            );
        }
    }
}

/// Check 24 and 32 bit samples in both byte orders against the old wide-integer formula.
#[test]
fn integers_match_the_old_wide_form_for_24_and_32_bit_samples() {
    for bits in [24_u32, 32_u32] {
        let values = sample_values(bits);
        let mut little = Vec::new();
        let mut big = Vec::new();
        let mut expected = Vec::new();
        for value in &values {
            if bits == 24 {
                let little_bytes = value.to_le_bytes();
                little.extend_from_slice(&little_bytes[..3]);
                let big_bytes = value.to_be_bytes();
                big.extend_from_slice(&big_bytes[1..]);
            } else {
                little.extend_from_slice(&value.to_le_bytes());
                big.extend_from_slice(&value.to_be_bytes());
            }
            expected.push(old_integer(i64::from(*value), -1, bits));
        }
        let (little_actual, big_actual) = if bits == 24 {
            (
                integers(&little, -1, signed24_little),
                integers(&big, -1, signed24_big),
            )
        } else {
            (
                integers(&little, -1, signed32_little),
                integers(&big, -1, signed32_big),
            )
        };
        for (name, actual) in [("little", little_actual), ("big", big_actual)] {
            assert_eq!(actual.len(), expected.len(), "{bits} {name} length");
            for (index, wanted) in expected.iter().enumerate() {
                assert_eq!(
                    actual[index].to_bits(),
                    wanted.to_bits(),
                    "{bits} {name} sample {index}"
                );
            }
        }
    }
}

/// Check the 64-bit integer path still scales the most negative and extreme values like the old form.
#[test]
fn signed64_matches_the_old_wide_form() {
    for value in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX] {
        let bytes = value.to_le_bytes();
        let actual = signed64(&bytes, -1);
        let wanted = old_integer(value, -1, 64);
        assert_eq!(actual, [wanted], "{value}");
    }
}

/// Check a finite float block converts bit-for-bit and every non-finite position returns the old error.
#[test]
fn floats_matches_the_old_values_and_error() {
    let finite = [
        0.5_f32.to_le_bytes(),
        (-1.25_f32).to_le_bytes(),
        2.0_f32.to_le_bytes(),
    ]
    .concat();
    let converted = floats(&finite, f32::from_le_bytes).expect("finite block");
    assert_eq!(converted, [0.5, -1.25, 2.0]);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for position in 0..3 {
            let mut bytes = Vec::new();
            for index in 0..3 {
                let value = if index == position {
                    bad
                } else {
                    index as f32 + 0.5
                };
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            let error = floats(&bytes, f32::from_le_bytes).expect_err("non-finite block");
            assert_eq!(error.kind(), ErrorKind::InvalidData);
            assert_eq!(error.to_string(), "non-finite PCM sample");
        }
    }
}

/// Check both G.711 tables still expand every codeword to the value the compile-time table holds.
#[test]
fn g711_tables_match_the_old_form() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    let a_law = law_table(false);
    let mu_law = law_table(true);
    let alaw_actual = alaw(&bytes);
    let mulaw_actual = mulaw(&bytes);
    for (name, actual, expected) in [
        ("alaw", alaw_actual, a_law),
        ("mulaw", mulaw_actual, mu_law),
    ] {
        assert_eq!(actual.len(), bytes.len(), "{name} length");
        for (index, byte) in bytes.iter().enumerate() {
            assert_eq!(
                actual[index].to_bits(),
                expected[usize::from(*byte)].to_bits(),
                "{name} code {byte}"
            );
        }
    }
}
