// SPDX-License-Identifier: LGPL-3.0-or-later
//! Microsoft ADPCM blocks in RIFF WAVE.
//! Ported on 2026-12-31 from FFmpeg n9.1 `libavcodec/adpcm.c` and `adpcm_data.c`,
//! copyright (c) 2001-2003 The FFmpeg project.
//! FFmpeg credits libsndfile for
//! ff_adpcm_AdaptationTable,
//! ff_adpcm_AdaptCoeff1 and ff_adpcm_AdaptCoeff2.

/// Scale all original signed 16-bit audio values consistently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCALE } from "./adpcm";
/// ```
use super::SCALE;
/// What:
/// read only the bounded coefficient list and distinguish malformed data from unsupported tables.
/// Why:
/// never use an unchecked coefficient selector as an array index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
};

/// WAVE coefficients in their original units of 1/256.
/// FFmpeg stores these same pairs divided by four and uses a denominator of 64.
const COEFFICIENTS: [(i32, i32); 7] = [
    (256, 0),
    (512, -256),
    (0, 0),
    (192, 64),
    (240, 0),
    (460, -208),
    (392, -232),
];
/// Gain adjustment for each signed four-bit code,
/// in units of 1/256.
const ADAPTATION: [i32; 16] = [
    230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
];

/// Read a signed little-endian predictor,
/// delta or coefficient from an already checked block.
fn signed(
    bytes: &[u8],
    pos: usize,
) -> i32 {
    return i32::from(i16::from_le_bytes([bytes[pos], bytes[pos + 1]]));
}

/// Check the standard WAVE predictor list before committing to fixed arithmetic bounds.
pub(super) fn verify_coefficients(input: &mut impl Read) -> io::Result<()> {
    // A two-byte count followed by two signed words per predictor.
    let mut data = [0_u8; 2 + 4 * COEFFICIENTS.len()];
    input.read_exact(&mut data)?;
    let count = u16::from_le_bytes([data[0], data[1]]);
    if usize::from(count) != COEFFICIENTS.len() {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "custom Microsoft ADPCM predictor count",
        ));
    }
    for (pair, expected) in data[2..].as_chunks::<4>().0.iter().zip(COEFFICIENTS) {
        if (signed(pair, 0), signed(pair, 2)) != expected {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "custom Microsoft ADPCM coefficients",
            ));
        }
    }
    return Ok(());
}

/// What:
/// Microsoft ADPCM predicts from two previous signed samples in each channel.
/// Why:
/// independent channel states let stereo decode each byte directly to one sample pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Channel = { a: number, b: number, recent: number, older: number, delta: number };
/// ```
struct Channel {
    /// Weight for the immediately preceding sample.
    a: i32,
    /// Weight for the sample before it.
    b: i32,
    /// Most recent predictor value.
    recent: i32,
    /// Second most recent predictor value.
    older: i32,
    /// Current scale of a four-bit signed error.
    delta: i32,
}

/// The preamble stores fields for all channels in turn.
impl Channel {
    /// The validated packet includes seven bytes per channel before its coded samples.
    fn read(
        block: &[u8],
        width: usize,
        channel: usize,
    ) -> io::Result<Self> {
        let Some(&(a, b)) = COEFFICIENTS.get(usize::from(block[channel])) else {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "unknown Microsoft ADPCM predictor",
            ));
        };
        let pos = width + 2 * channel;
        return Ok(Self {
            a,
            b,
            delta: signed(block, pos),
            recent: signed(block, pos + 2 * width),
            older: signed(block, pos + 4 * width),
        });
    }

    /// Recover one signed sample,
    /// clamping before feeding it into the next prediction.
    #[inline]
    fn sample<const MODE: usize>(
        &mut self,
        code: u8,
    ) -> f32 {
        // A four-bit signed nibble ranges from -8 through 7.
        let residual = i32::from((code << 4) as i8 >> 4) * self.delta;
        // Division truncates negative predictions toward zero, matching adpcm_ms_expand_nibble.
        let estimate = match MODE {
            // The first three predictor pairs are exact integer expressions,
            // including zero prediction when the residual alone determines the sample.
            0 => self.recent,
            1 => 2 * self.recent - self.older,
            2 => 0,
            _ => (self.a * self.recent + self.b * self.older) / 256,
        };
        self.older = self.recent;
        let sample = estimate + residual;
        self.recent = if i32::from(sample as i16) == sample {
            sample
        } else {
            clipped(sample)
        };
        // Bound the following multiplication by the largest table entry (at code -8).
        self.delta =
            ((ADAPTATION[usize::from(code)] * self.delta) >> 8).clamp(16, i32::MAX / ADAPTATION[8]);
        return self.recent as f32 * SCALE;
    }
}

/// Outside the predictor table,
/// select the general per-channel recurrence.
const GENERAL: usize = COEFFICIENTS.len();

/// Expand one checked block in playback order,
/// including its two literal warm-up frames.
pub(super) fn decode(
    block: &[u8],
    channels: usize,
    out: &mut [f32],
) -> io::Result<()> {
    let left = Channel::read(block, channels, 0)?;
    let data = &block[7 * channels..];
    if channels == 1 {
        out[0] = left.older as f32 * SCALE;
        out[1] = left.recent as f32 * SCALE;
        // The high nibble comes first, then the low nibble in the same channel.
        match block[0] {
            0 => mono::<0>(left, data, &mut out[2..]),
            1 => mono::<1>(left, data, &mut out[2..]),
            2 => mono::<2>(left, data, &mut out[2..]),
            _ => mono::<GENERAL>(left, data, &mut out[2..]),
        }
    } else {
        let right = Channel::read(block, channels, 1)?;
        out[0] = left.older as f32 * SCALE;
        out[1] = right.older as f32 * SCALE;
        out[2] = left.recent as f32 * SCALE;
        out[3] = right.recent as f32 * SCALE;
        // A stereo byte carries one code for each channel, left first.
        match (block[0], block[1]) {
            (0, 0) => stereo::<0>(left, right, data, &mut out[4..]),
            (1, 1) => stereo::<1>(left, right, data, &mut out[4..]),
            (2, 2) => stereo::<2>(left, right, data, &mut out[4..]),
            _ => stereo::<GENERAL>(left, right, data, &mut out[4..]),
        }
    }
    return Ok(());
}

/// Keep the state local to this loop.
/// Otherwise LLVM on AArch64 packs adjacent
/// i32 fields into 64-bit registers and needs shifts for each sample.
#[inline(never)]
fn mono<const MODE: usize>(
    mut state: Channel,
    data: &[u8],
    out: &mut [f32],
) {
    for (&byte, pair) in data.iter().zip(out.as_chunks_mut::<2>().0) {
        *pair = [
            state.sample::<MODE>(byte >> 4),
            state.sample::<MODE>(byte & 15),
        ];
    }
}

/// Each lane consumes one nibble.
/// Specialize integer predictors only when both channels agree.
/// Mixed predictors keep their independent coefficients.
#[inline(never)]
fn stereo<const MODE: usize>(
    mut left: Channel,
    mut right: Channel,
    data: &[u8],
    out: &mut [f32],
) {
    for (&byte, pair) in data.iter().zip(out.as_chunks_mut::<2>().0) {
        *pair = [
            left.sample::<MODE>(byte >> 4),
            right.sample::<MODE>(byte & 15),
        ];
    }
}

/// Keep saturation off the common path through the two dependent predictors.
/// A value outside the signed 16-bit range must still carry the clipped state forward.
#[cold]
#[inline(never)]
fn clipped(sample: i32) -> i32 {
    return sample.clamp(i32::from(i16::MIN), i32::from(i16::MAX));
}
