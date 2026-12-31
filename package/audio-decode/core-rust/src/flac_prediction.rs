//! Reconstruct one FLAC channel from raw samples or predictions and residuals.
//! Safe Rust port of FFmpeg n9.1 `libavcodec/flacdec.c` (Copyright (c) 2003 Alex Beregszaszi)
//! and `libavcodec/flacdsp_template.c` (Copyright (c) 2012 Mans Rullgard).
//! Modified on 2026-12-31 to share wide arithmetic across all sample widths.
//! LGPL-3.0-or-later.

/// What:
/// `Bits` reads packet fields and `invalid` reports bad data.
/// Why:
/// one reader carries the bit position between channels,
/// including partial bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bits, invalid } from "./flac_bits";
/// ```
use super::bits::{
    Bits,
    invalid,
};
/// What:
/// Rust's standard I/O error and result types.
/// Why:
/// expose malformed data through the same interface as input failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error and let the caller handle it.
/// ```
use std::io;

/// What:
/// a residual is the difference between the stored sample and its prediction.
/// The folded sign is the low bit of the number reconstructed from the quotient and remainder.
/// Why:
/// `u32` holds the whole encoded word.
/// `i32` loses the high bit and `u64` would
/// allow values beyond the FLAC limit.
/// Return `i64` to add it to a signed 33-bit prediction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rice(bits: Bits, k: number): bigint {
///   const value = (bits.zeros(0xffffffff >>> k) << BigInt(k)) | bits.read(k);
///   return (value >> 1n) ^ -(value & 1n);
/// }
/// ```
fn rice(
    bits: &mut Bits<'_>,
    k: u8,
) -> io::Result<i64> {
    // What: `?` propagates an error before extracting the successful value.
    // Why: a missing unary terminator must stop decoding at the packet boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotient = bits.zeros(0xffffffff >>> k);
    // ```
    let quotient = bits.zeros(u32::MAX >> k)?;
    // The largest non-escape Rice parameter is 30, so the remainder always fits.
    let folded = (quotient << k) | bits.read(k)? as u32;
    // FLAC permits residuals from -(2^31 - 1) to 2^31 - 1.
    if folded == u32::MAX {
        // What: `Err` sends a failure back and `Ok` wraps a successful result.
        // Why: keep a corrupt residual out of the prediction history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw invalid("FLAC residual exceeds the signed range");
        // ```
        return Err(invalid("FLAC residual exceeds the signed range"));
    }
    // Widen both unsigned parts before applying the sign.
    return Ok(i64::from(folded >> 1) ^ -i64::from(folded & 1));
}

/// What:
/// fill the part of each partition after the verbatim predictor warm-up.
/// Why:
/// the first partition includes the warm-up in its length but omits it on the wire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const block of partitions(samples)) {
///   const coded = block.subarray(first ? order : 0);
///   readResiduals(coded);
/// }
/// ```
fn residuals(
    bits: &mut Bits<'_>,
    samples: &mut [i64],
    order: usize,
) -> io::Result<()> {
    // A two-bit method selects four-bit or five-bit Rice parameters.
    let method = bits.small(2)?;
    if method > 1 {
        // The remaining methods are reserved.
        return Err(invalid("FLAC residual coding method is reserved"));
    }
    let parameter_bits = 4 + method;
    // An all-ones parameter switches to a raw signed residual width.
    let escape = (1_u8 << parameter_bits) - 1;
    // `usize` matches slice lengths. A four-bit exponent gives at most 32768 partitions.
    let partitions = 1_usize << bits.small(4)?;
    // RFC 9639 section 9.2.7 requires at least one residual after the warm-up.
    // FFmpeg n9.1 permits an empty first partition, so this check is stricter.
    let partition_samples = samples.len() / partitions;
    if !samples.len().is_multiple_of(partitions) || partition_samples <= order {
        // This also rejects a zero-length partition before splitting the slice.
        return Err(invalid("FLAC residual partitions do not fit this block"));
    }
    // Borrow disjoint pieces of the output so no auxiliary residual buffer is needed.
    let mut skip = order;
    for partition in samples.chunks_exact_mut(partition_samples) {
        // Each partition has its own Rice parameter.
        let parameter = bits.small(parameter_bits)?;
        // `&mut` lets the loop write into the caller's output slice.
        let coded = &mut partition[skip..];
        skip = 0;
        if parameter == escape {
            // A five-bit raw width can also be zero for an all-zero partition.
            let raw = bits.small(5)?;
            for sample in coded {
                // Write directly through the borrowed slot.
                *sample = bits.signed(raw)?;
            }
        } else {
            for sample in coded {
                // Keep the per-partition parameter constant for this run.
                *sample = rice(bits, parameter)?;
            }
        }
    }
    // All residual slots now hold signed errors.
    return Ok(());
}

/// What:
/// fixed prediction coefficients in order from newest to oldest source sample.
/// Why:
/// a common loop handles both these finite differences and transmitted coefficients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixed: readonly (readonly bigint[])[] = [[], [1n], [2n, -1n], ...];
/// ```
const FIXED: [&[i64]; 5] = [&[], &[1], &[2, -1], &[3, -3, 1], &[4, -6, 4, -1]];

/// What:
/// read the linear prediction coefficients and the right shift for their sum.
/// Why:
/// the sign bit on the shift is reserved,
/// so no negative shift reaches reconstruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCoefficients(bits: Bits, coefficients: BigInt64Array): number;
/// ```
fn read_coefficients(
    bits: &mut Bits<'_>,
    coefficients: &mut [i64],
) -> io::Result<u8> {
    // Precision is stored as one less than its actual value.
    let precision = bits.small(4)? + 1;
    if precision == 16 {
        // An all-ones precision code is reserved.
        return Err(invalid("FLAC prediction coefficient precision is reserved"));
    }
    // Decode the five-bit signed shift before casting to an unsigned count.
    let shift = bits.signed(5)?;
    if shift < 0 {
        // FFmpeg's LPC decoder rejects negative shifts.
        return Err(invalid("FLAC prediction shift is negative"));
    }
    for coefficient in coefficients {
        // The wire starts with the coefficient for the most recent sample.
        *coefficient = bits.signed(precision)?;
    }
    // Valid shifts are between zero and fifteen.
    return Ok(shift as u8);
}

/// What:
/// reconstruct samples from differences or transmitted linear predictors.
/// Why:
/// at most 32 products of 15-bit coefficients and 33-bit samples fit in `i64`.
/// Recheck every reconstructed value before letting it into the next product.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = order; i < samples.length; ++i) {
///   let sum = 0n;
///   for (let j = 0; j < order; ++j) sum += samples[i - 1 - j] * coefficients[j];
///   samples[i] += sum >> shift;
/// }
/// ```
fn predicted(
    bits: &mut Bits<'_>,
    samples: &mut [i64],
    width: u8,
    kind: u8,
) -> io::Result<()> {
    // Fixed subframes 8 through 12 encode orders 0 through 4. LPC 32 through 63 encode 1 through 32.
    let fixed = kind < 32;
    let order = usize::from(if fixed { kind - 8 } else { kind - 31 });
    if order > samples.len() {
        // No way to fit all of the literal history into the output.
        return Err(invalid("FLAC predictor order exceeds block length"));
    }
    // The warm-up samples are already exact, before wasted bits are restored.
    for initial in &mut samples[..order] {
        // Read these at the channel's own effective width.
        *initial = bits.signed(width)?;
    }
    // The largest LPC order fits in a fixed stack array.
    let mut transmitted = [0_i64; 32];
    // Borrow the fixed table or the transmitted prefix for this subframe.
    let (coefficients, shift) = if fixed {
        (FIXED[order], 0)
    } else {
        // Read only the coefficients selected by the order.
        let level = read_coefficients(bits, &mut transmitted[..order])?;
        // Borrow the initialized part for the sum.
        (&transmitted[..order], level)
    };
    // Residuals occupy the rest of this buffer until reconstructed in place.
    residuals(bits, samples, order)?;
    // The sign bit is the exclusive upper bound of a signed field.
    let limit = 1_i64 << (width - 1);
    for position in order..samples.len() {
        // Reverse the window to pair the newest sample with coefficient zero.
        let history = &samples[position - order..position];
        // An empty history produces zero for fixed order zero.
        let mut sum = 0_i64;
        for (&previous, &coefficient) in history.iter().rev().zip(coefficients) {
            sum += previous * coefficient;
        }
        // A signed shift rounds negative predictions down as required by FLAC.
        let value = samples[position] + (sum >> shift);
        if !(-limit..limit).contains(&value) {
            // Reject runaway feedback before using it as prediction history.
            return Err(invalid("FLAC prediction exceeds channel precision"));
        }
        samples[position] = value;
    }
    // The buffer now holds signed samples.
    return Ok(());
}

/// What:
/// decode a single channel,
/// including low zero bits omitted by the encoder.
/// Why:
/// each channel can use a different number of omitted bits and a different predictor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subframe(bits: Bits, samples: BigInt64Array, precision: number): void;
/// ```
pub(super) fn subframe(
    bits: &mut Bits<'_>,
    samples: &mut [i64],
    precision: u8,
) -> io::Result<()> {
    // A set high bit would interfere with frame sync.
    if bits.small(1)? != 0 {
        // Each subframe begins with zero.
        return Err(invalid("FLAC subframe begins with a reserved bit"));
    }
    // Read the six-bit coding method before the omitted-bit flag.
    let kind = bits.small(6)?;
    // The unary count stores one less than the number of omitted bits.
    let wasted = if bits.small(1)? == 0 {
        0
    } else {
        // Leave at least one sign bit in the remaining field.
        1 + bits.zeros(u32::from(precision - 2))? as u8
    };
    let width = precision - wasted;
    // The coding method selects which part of the packet supplies the samples.
    match kind {
        // A single signed value applies to the entire channel.
        0 => samples.fill(bits.signed(width)?),
        1 => {
            // The verbatim method stores every sample independently.
            for value in samples.iter_mut() {
                // Each value has the same width for this channel.
                *value = bits.signed(width)?;
            }
        }
        // Fixed or linear prediction with residuals.
        8..=12 | 32..=63 => predicted(bits, samples, width, kind)?,
        // Reserved method codes do not imply any payload length.
        _ => return Err(invalid("FLAC subframe coding method is reserved")),
    }
    if wasted != 0 {
        // Restore the omitted low bits after predicting at the encoded width.
        for value in samples {
            // The original width is at most 33 bits, including stereo difference.
            *value <<= wasted;
        }
    }
    // The channel is ready for stereo reconstruction.
    return Ok(());
}
