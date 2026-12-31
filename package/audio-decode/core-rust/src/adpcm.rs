// SPDX-License-Identifier: LGPL-3.0-or-later
//! Adaptive differential pulse-code modulation in native RIFF WAVE.
//! Each block carries its own starting values,
//! so a seek can start at a block boundary.
//! Adapted on 2026-12-31 from FFmpeg n9.1 `libavcodec/adpcm.c` and `adpcm_data.h`,
//! copyright (c) 2001-2003 The FFmpeg project.
//! The previously shipped Symphonia fork
//! also accepts four-bit IMA packets labelled as three bits.
//! Check their packing
//! against wSamplesPerBlock before deciding which representation to decode.

/// What:
/// standard exact reads and error kinds for a malformed or unsupported WAVE layout.
/// Why:
/// the caller can rewind the original source when it needs another decoder.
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

/// Decode IMA WAVE's independent per-channel step indices and delta codes.
#[path = "adpcm_ima.rs"]
mod ima;
/// QuickTime framing in CAF uses the same nibble transitions as WAVE.
pub(crate) use ima::quicktime;
/// Decode Microsoft WAVE's two-sample predictors and signed nibble residuals.
#[path = "adpcm_ms.rs"]
mod ms;

/// Microsoft WAVEFORMAT tag WAVE_FORMAT_ADPCM.
pub(super) const MICROSOFT: u16 = 0x0002;
/// Microsoft WAVEFORMAT tag WAVE_FORMAT_DVI_ADPCM,
/// also called IMA ADPCM.
pub(super) const IMA: u16 = 0x0011;

/// Output samples are signed 16-bit amplitudes for both codecs.
const SCALE: f32 = 1.0 / 32768.0;

/// The WAVE block packing determines both the decoder and its output length.
#[derive(Clone, Copy)]
enum Codec {
    /// Four-bit IMA codes,
    /// including mislabeled recordings with a matching sample count.
    Ima4,
    /// Three-bit IMA codes packed into 96-bit groups in each channel.
    Ima3,
    /// Four-bit Microsoft ADPCM using the standard seven coefficient pairs.
    Microsoft,
}

/// What:
/// verified block shape retained by the WAVE format structure.
/// Why:
/// seeks use decoded frames per block and compressed bytes per block separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layout = { frames: number, codec: "ima4" | "ima3" | "microsoft" };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Layout {
    /// Number of interleaved sample frames after expanding one encoded block.
    pub frames: u16,
    /// The checked layout includes the width of the stored deltas.
    codec: Codec,
}

/// Disallow unchecked combinations of channel count,
/// alignment,
/// precision and samples per block.
impl Layout {
    /// Read only the format extension.
    /// The caller has consumed WAVEFORMAT's first 16 bytes.
    pub fn read(
        input: &mut impl Read,
        size: u32,
        tag: u16,
        channels: u16,
        block: u16,
        bits: u16,
    ) -> io::Result<Self> {
        // Both formats require cbSize and wSamplesPerBlock in addition to the PCM fields.
        if size < 20 || !matches!(channels, 1 | 2) {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "ADPCM requires mono or stereo block metadata",
            ));
        }
        // The size of the WAVEFORMATEX extension excludes the two-byte cbSize field.
        let mut fields = [0; 4];
        input.read_exact(&mut fields)?;
        let extra = u16::from_le_bytes([fields[0], fields[1]]);
        let frames = u16::from_le_bytes([fields[2], fields[3]]);
        if 18 + u32::from(extra) > size || frames == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "invalid ADPCM extension length or sample count",
            ));
        }
        let width = usize::from(channels);
        let length = usize::from(block);
        let samples = usize::from(frames);
        let codec = match tag {
            IMA if extra == 2 && matches!(bits, 3 | 4) => {
                // Each predictor, step index and reserved byte occupy four bytes per channel.
                let Some(payload) = length.checked_sub(4 * width) else {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "missing IMA block header",
                    ));
                };
                let nibbles = 1 + payload * 2 / width;
                // The fixture invented-ima-adpcm-3bits.wav names 1017 samples in a 1024-byte
                // stereo block. Only four-bit codes describe that block exactly.
                if samples == nibbles && (width == 1 || payload.is_multiple_of(4 * width)) {
                    Codec::Ima4
                } else if bits == 3
                    && payload.is_multiple_of(12 * width)
                    && samples == 1 + payload / (12 * width) * 32
                {
                    // FFmpeg ff_adpcm_ima_block_sizes and ff_adpcm_ima_block_samples.
                    Codec::Ima3
                } else {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "IMA block packing disagrees with its sample count",
                    ));
                }
            }
            MICROSOFT if extra >= 32 && bits == 4 => {
                // Predictor selector, delta and two warm-up samples occupy seven bytes per channel.
                let Some(payload) = length.checked_sub(7 * width) else {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "missing Microsoft ADPCM block header",
                    ));
                };
                if samples != 2 + payload * 2 / width {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Microsoft ADPCM block sample count mismatch",
                    ));
                }
                // Leave custom coefficient sets to a reader that can interpret them.
                ms::verify_coefficients(input)?;
                Codec::Microsoft
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    "unsupported WAVE ADPCM format",
                ));
            }
        };
        return Ok(Self {
            frames,
            codec,
        });
    }

    /// Report effective delta precision,
    /// including the mislabeled four-bit layout.
    pub fn precision(self) -> u32 {
        return if matches!(self.codec, Codec::Ima3) {
            3
        } else {
            4
        };
    }

    /// Decode one complete block behind the validated format boundary.
    /// The output allocation is bounded by the u16 sample count and two channels.
    pub fn decode(
        self,
        bytes: &[u8],
        channels: u16,
    ) -> io::Result<Vec<f32>> {
        let width = usize::from(channels);
        let mut out = vec![0.0; usize::from(self.frames) * width];
        match self.codec {
            Codec::Ima3 => ima::decode::<true>(bytes, width, &mut out)?,
            Codec::Ima4 => ima::decode::<false>(bytes, width, &mut out)?,
            Codec::Microsoft => ms::decode(bytes, width, &mut out)?,
        }
        return Ok(out);
    }
}
