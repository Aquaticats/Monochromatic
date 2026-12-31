// SPDX-License-Identifier: LGPL-3.0-or-later
//! IMA ADPCM in Microsoft WAVE,
//! including packed three-bit codes.
//! Adapted on 2026-12-31 from FFmpeg n9.1 `libavcodec/adpcm.c` and `adpcm_data.c`,
//! copyright (c) 2001-2003 The FFmpeg project.
//! The IMA tables come from the ADPCM
//! reference implementation identified by FFmpeg.
//! The four-bit arithmetic follows
//! adpcm_ima_expand_nibble and the player's previous single-rounding convention.

/// What:
/// signed 16-bit predictor amplitudes use the common output scale.
/// Why:
/// mono and stereo blocks use the same normalized sample range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCALE } from "./adpcm";
/// ```
use super::SCALE;
/// What:
/// the initial step index is the only block field that can name a nonexistent step.
/// Why:
/// reject the block before looking up any samples or exposing partial PCM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Throw an Error for an invalid step index.
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// IMA's step size for each allowed eight-bit state,
/// from ff_adpcm_step_table.
const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// Four-bit index adjustments,
/// indexed by magnitude without the sign bit.
const CHANGE: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
/// Three-bit codes use a different progression,
/// from FFmpeg adpcm_index_table3.
const THREE_CHANGE: [i32; 4] = [-1, -1, 1, 2];

/// Store the 89 by 16 four-bit transitions as signed deltas and
/// next-step indices.
/// A seven-bit index covers all 89 steps.
/// Padding the
/// other rows keeps every masked lookup in bounds,
/// even on malformed input.
/// Channel::read rejects the unused indices before reading a code.
const TRANSITIONS: [[i32; 16]; 128] = {
    let mut table = [[0; 16]; 128];
    let mut step = 0;
    while step < STEPS.len() {
        let mut code = 0;
        while code < 16 {
            let magnitude = code & 7;
            let delta = ((2 * magnitude as i32 + 1) * STEPS[step]) >> 3;
            let signed = if code & 8 == 0 { delta } else { -delta };
            let change = step as i32 + CHANGE[magnitude];
            let last = (STEPS.len() - 1) as i32;
            let next = if change < 0 {
                0
            } else if change > last {
                last
            } else {
                change
            };
            table[step][code] = (signed << 8) | next;
            code += 1;
        }
        step += 1;
    }
    table
};

/// What:
/// state belongs to a single channel for the duration of the current block.
/// Why:
/// every block is independently decodable after a seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Channel = { predictor: number, index: number };
/// ```
struct Channel {
    /// Widen the signed 16-bit predictor before adding the next delta.
    predictor: i32,
    /// Index into the 89-entry step table.
    index: i32,
}

/// Initialize from the wire and expand one delta at a time.
impl Channel {
    /// Four bytes hold a little-endian predictor,
    /// one index and one reserved byte.
    fn read(header: &[u8]) -> io::Result<Self> {
        let index = header[2];
        if usize::from(index) >= STEPS.len() {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "IMA ADPCM step index exceeds 88",
            ));
        }
        return Ok(Self {
            predictor: i32::from(i16::from_le_bytes([header[0], header[1]])),
            index: i32::from(index),
        });
    }

    /// Clamp in signed integer space before using this value for the next sample.
    #[inline]
    fn update(
        &mut self,
        change: i32,
        signed_delta: i32,
    ) -> f32 {
        self.index = (self.index + change).clamp(0, (STEPS.len() - 1) as i32);
        self.predictor =
            (self.predictor + signed_delta).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        return self.predictor as f32 * SCALE;
    }

    /// Four-bit codes have a three-bit magnitude.
    /// Combining the terms before shifting
    /// preserves the previous player's PCM when the step size is odd.
    #[inline]
    fn four(
        &mut self,
        code: u8,
    ) -> f32 {
        let entry = TRANSITIONS[(self.index & 127) as usize][usize::from(code & 15)];
        self.index = entry & 127;
        self.predictor =
            (self.predictor + (entry >> 8)).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        return self.predictor as f32 * SCALE;
    }

    /// Three-bit IMA uses the separately rounded terms from adpcm_ima_wav_expand_nibble.
    #[inline]
    fn three(
        &mut self,
        code: u8,
    ) -> f32 {
        let step = STEPS[self.index as usize];
        let delta =
            (step >> 2) + (step >> 1) * i32::from(code & 1) + step * i32::from((code >> 1) & 1);
        let signed = if code & 4 == 0 { delta } else { -delta };
        return self.update(THREE_CHANGE[usize::from(code & 3)], signed);
    }
}

/// What:
/// collect the three 32-bit words for one channel into a 96-bit little-endian field.
/// Why:
/// three-bit codes straddle word boundaries.
/// Stereo carries one left and one right
/// word alternately and must be deinterleaved before extracting those codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = 0; i < 3; i++) bits |= BigInt(words[i * channels + channel]) << BigInt(i * 32);
/// ```
fn packed(
    bytes: &[u8],
    channels: usize,
    channel: usize,
) -> u128 {
    let words = bytes.as_chunks::<4>().0;
    let mut value = 0_u128;
    for i in 0..3 {
        let word = u32::from_le_bytes(words[i * channels + channel]);
        value |= u128::from(word) << (i * u32::BITS as usize);
    }
    return value;
}

/// Read a full set of 32 three-bit codes for each channel at a time.
fn three_bit(
    data: &[u8],
    out: &mut [f32],
    channels: usize,
    left: &mut Channel,
    mut right: Option<&mut Channel>,
) {
    for (bytes, samples) in data
        .chunks_exact(12 * channels)
        .zip(out.chunks_exact_mut(32 * channels))
    {
        let mut a = packed(bytes, channels, 0);
        if let Some(other) = right.as_deref_mut() {
            let mut b = packed(bytes, channels, 1);
            for pair in samples.as_chunks_mut::<2>().0 {
                *pair = [left.three(a as u8), other.three(b as u8)];
                a >>= 3;
                b >>= 3;
            }
        } else {
            for sample in samples {
                *sample = left.three(a as u8);
                a >>= 3;
            }
        }
    }
}

/// Restore one checked IMA packet.
/// Four-bit stereo stores groups of four bytes per channel.
pub(super) fn decode<const THREE: bool>(
    block: &[u8],
    channels: usize,
    output: &mut [f32],
) -> io::Result<()> {
    let mut left = Channel::read(block)?;
    output[0] = left.predictor as f32 * SCALE;
    let data = &block[4 * channels..];
    if channels == 1 {
        let out = &mut output[1..];
        if THREE {
            three_bit(data, out, channels, &mut left, None);
        } else {
            // The low nibble always precedes the high one in IMA WAVE.
            for (&byte, pair) in data.iter().zip(out.as_chunks_mut::<2>().0) {
                *pair = [left.four(byte), left.four(byte >> 4)];
            }
        }
        return Ok(());
    }
    let mut right = Channel::read(&block[4..])?;
    output[1] = right.predictor as f32 * SCALE;
    let out = &mut output[2..];
    if THREE {
        three_bit(data, out, channels, &mut left, Some(&mut right));
    } else {
        // Interleave left and right directly. The independent predictor chains can run in parallel.
        for (bytes, samples) in data
            .as_chunks::<8>()
            .0
            .iter()
            .zip(out.as_chunks_mut::<16>().0)
        {
            for (index, group) in samples.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let a = bytes[index];
                let b = bytes[index + 4];
                *group = [
                    left.four(a),
                    right.four(b),
                    left.four(a >> 4),
                    right.four(b >> 4),
                ];
            }
        }
    }
    return Ok(());
}

/// Decode one QuickTime IMA block from a Core Audio Format file.
/// FFmpeg n9.1 libavcodec/adpcm.c ADPCM_IMA_QT describes the big-endian
/// preamble and low nibble first.
/// Retain the old player's independent
/// block predictors and single rounding so a random seek reproduces playback.
pub(crate) fn quicktime(
    bytes: &[u8],
    channels: u16,
) -> io::Result<Vec<f32>> {
    // Two header bytes and 32 pairs of residuals per channel.
    const BLOCK: usize = 34;
    const FRAMES: usize = 64;
    let width = usize::from(channels);
    if !matches!(width, 1 | 2) || bytes.len() != width * BLOCK {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "invalid QuickTime IMA block",
        ));
    }
    let mut out = vec![0.0; FRAMES * width];
    for (lane, block) in bytes.as_chunks::<BLOCK>().0.iter().enumerate() {
        let prefix = i16::from_be_bytes([block[0], block[1]]);
        // The upper nine bits hold a signed predictor, the lower seven an index.
        let mut state = Channel {
            predictor: i32::from(prefix & !0x7f),
            index: i32::from(prefix & 0x7f).min((STEPS.len() - 1) as i32),
        };
        for (pair, &byte) in block[2..].iter().enumerate() {
            let at = lane + 2 * pair * width;
            out[at] = state.four(byte);
            out[at + width] = state.four(byte >> 4);
        }
    }
    return Ok(out);
}
