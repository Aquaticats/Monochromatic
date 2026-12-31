//! Reconstruct one FLAC channel from raw samples or predictions and residuals.
//! Safe Rust port of FFmpeg n9.1 `libavcodec/flacdec.c` (Copyright (c) 2003 Alex Beregszaszi)
//! and `libavcodec/flacdsp_template.c` (Copyright (c) 2012 Mans Rullgard).
//! Modified on 2026-12-31 to choose exact arithmetic from per-channel bounds.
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
    // RFC 9639 section 9.2.7 requires a residual in the first partition.
    // Some older files fill it with warm-up samples. libFLAC, FFmpeg and Symphonia
    // consume its parameter and decode the remaining partitions. Accept that layout
    // only when another partition supplies residuals. The frame CRC still applies.
    let partition_samples = samples.len() / partitions;
    if !samples.len().is_multiple_of(partitions)
        || partition_samples < order
        || samples.len() <= order
    {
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
            // The parameter is constant across this entire partition.
            bits.rice_partition(parameter, coded)?;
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
    // Specialize the streamable subset through order 12 (RFC 9639 section 7).
    // Above that, pad with zeros to the next group of four, up to FLAC's maximum order.
    return match coefficients.len() {
        0 => {
            // Folded residuals are already signed 32-bit values. At narrower widths
            // a direct residual can still be outside the subframe's sample range.
            let limit = 1_i64 << (width - 1);
            if width < 32 && samples.iter().any(|v| return !(-limit..limit).contains(v)) {
                return Err(invalid("FLAC residual exceeds channel precision"));
            }
            Ok(())
        }
        1 => restore::<1>(samples, coefficients, shift, width),
        2 => restore::<2>(samples, coefficients, shift, width),
        3 => restore::<3>(samples, coefficients, shift, width),
        4 => restore::<4>(samples, coefficients, shift, width),
        5 => restore::<5>(samples, coefficients, shift, width),
        6 => restore::<6>(samples, coefficients, shift, width),
        7 => restore::<7>(samples, coefficients, shift, width),
        8 => restore::<8>(samples, coefficients, shift, width),
        9 => restore::<9>(samples, coefficients, shift, width),
        10 => restore::<10>(samples, coefficients, shift, width),
        11 => restore::<11>(samples, coefficients, shift, width),
        12 => restore::<12>(samples, coefficients, shift, width),
        13..=16 => restore::<16>(samples, coefficients, shift, width),
        17..=20 => restore::<20>(samples, coefficients, shift, width),
        21..=24 => restore::<24>(samples, coefficients, shift, width),
        25..=28 => restore::<28>(samples, coefficients, shift, width),
        _ => restore::<32>(samples, coefficients, shift, width),
    };
}

/// What:
/// update the partial prediction sums in transposed direct form.
/// The newest sample contributes once to each of the next N predictions.
/// Why:
/// each multiply uses the same sample and independent older sums.
/// This leaves only the first product on the dependency chain for the next sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = 0; i < taps.length - 1; i++) sums[i] = sums[i + 1] + taps[i] * sample;
/// sums[taps.length - 1] = taps[taps.length - 1] * sample;
/// ```
#[inline]
fn contribute<const N: usize, T>(
    sums: &mut [T; N],
    taps: &[T; N],
    sample: T,
) where
    T: Copy + std::ops::Add<Output = T> + std::ops::Mul<Output = T>,
{
    // Traverse in order, reading each older contribution before overwriting it.
    for pos in 0..N - 1 {
        sums[pos] = sums[pos + 1] + taps[pos] * sample;
    }
    // The latest position cannot have an older contribution.
    sums[N - 1] = taps[N - 1] * sample;
}

/// The constant capacity N lets the compiler keep the shorter filters in registers.
/// Only the actual coefficient count determines how many warm-up samples to read.
fn restore<const N: usize>(
    samples: &mut [i64],
    coefficients: &[i64],
    shift: u8,
    width: u8,
) -> io::Result<()> {
    // Bound every partial sum, including the worst negative input.
    // Sample and coefficient widths alone would reject many quiet filters.
    // The sum of absolute coefficients is at most 32 times 2^14.
    if width <= i32::BITS as u8
        && coefficients.iter().map(|c| return c.abs()).sum::<i64>()
            <= i64::from(i32::MAX) >> (width - 1)
    {
        return restore_using::<N, i32>(samples, coefficients, shift, width, |v| return v as i32);
    }
    // Signed 64-bit sums fit 32 products of 15-bit coefficients and 33-bit samples.
    return restore_using::<N, i64>(samples, coefficients, shift, width, std::convert::identity);
}

/// What:
/// Choose the accumulator width once per subframe while retaining one prediction loop.
/// Why:
/// ARM can multiply narrow values faster.
/// Only validated samples enter
/// the filter.
/// Add the untrusted residual at full width before checking it.
/// In TypeScript,
/// `const value = residual + widen(sum >> shift)`.
fn restore_using<const N: usize, T>(
    samples: &mut [i64],
    coefficients: &[i64],
    shift: u8,
    width: u8,
    cast: impl Fn(i64) -> T,
) -> io::Result<()>
where
    T: Copy
        + Into<i64>
        + std::ops::Add<Output = T>
        + std::ops::Mul<Output = T>
        + std::ops::Shr<u8, Output = T>,
{
    let mut taps = [cast(0); N];
    for (tap, &coefficient) in taps.iter_mut().zip(coefficients) {
        *tap = cast(coefficient);
    }
    let mut sums = [cast(0); N];
    let (history, residuals) = samples.split_at_mut(coefficients.len());
    // Warm-up values were read at their encoded width.
    for &value in history.iter() {
        contribute(&mut sums, &taps, cast(value));
    }
    let limit = 1_i64 << (width - 1);
    for sample in residuals {
        // A signed shift rounds negative predictions down as required by FLAC.
        let value = *sample + (sums[0] >> shift).into();
        if !(-limit..limit).contains(&value) {
            // Never feed a value wider than the channel back into the predictor.
            return Err(invalid("FLAC prediction exceeds channel precision"));
        }
        *sample = value;
        contribute(&mut sums, &taps, cast(value));
    }
    return Ok(());
}

/// What:
/// decode a single channel,
/// including low zero bits omitted by the encoder.
/// Why:
/// each channel can use a different number of omitted bits and a different predictor.
/// Return true for a constant-zero subframe.
/// A zero difference means identical stereo channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subframe(bits: Bits, samples: BigInt64Array, precision: number): boolean;
/// ```
pub(super) fn subframe(
    bits: &mut Bits<'_>,
    samples: &mut [i64],
    precision: u8,
) -> io::Result<bool> {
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
        0 => {
            let value = bits.signed(width)? << wasted;
            // Every channel starts in a fresh zero-filled plane. Keep a silent plane untouched.
            if value != 0 {
                samples.fill(value);
            }
            return Ok(value == 0);
        }
        // The verbatim method stores every sample independently.
        1 => bits.verbatim(samples, width)?,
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
    return Ok(false);
}
