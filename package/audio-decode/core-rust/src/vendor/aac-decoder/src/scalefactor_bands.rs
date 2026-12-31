// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Scalefactor bands (clause 8.3.4):
//! the first spectral coefficient of each
//! band of a window,
//! `swb_offset_long_window` and `swb_offset_short_window`,
//! by sampling frequency (Tables 45 to 57).
//!
//! Each table is transcribed as printed,
//! with the offset that closes its
//! last band,
//! the window's coefficient count,
//! at the end;
//! its length is
//! thus `num_swb + 1`.

use crate::sampling_frequency::SamplingFrequency;

/// The most scalefactor bands of any window:
/// the 51 of a long window at
/// 32 kHz (Table 47).
pub const MAX_BANDS: usize = 51;

/// `swb_offset_long_window`,
/// or `swb_offset_short_window` where `short`,
/// at
/// `frequency`:
/// the first coefficient of each scalefactor band of a window,
/// then the window's coefficient count.
pub fn swb_offsets(frequency: SamplingFrequency, short: bool) -> &'static [u16] {
    use SamplingFrequency::*;
    match (short, frequency) {
        (false, Hz96000 | Hz88200) => &LONG_88200_96000,
        (false, Hz64000) => &LONG_64000,
        (false, Hz48000 | Hz44100) => &LONG_44100_48000,
        (false, Hz32000) => &LONG_32000,
        (false, Hz24000 | Hz22050) => &LONG_22050_24000,
        (false, Hz16000 | Hz12000 | Hz11025) => &LONG_11025_TO_16000,
        (false, Hz8000) => &LONG_8000,
        (true, Hz96000 | Hz88200) => &SHORT_88200_96000,
        (true, Hz64000) => &SHORT_64000,
        (true, Hz48000 | Hz44100 | Hz32000) => &SHORT_32000_TO_48000,
        (true, Hz24000 | Hz22050) => &SHORT_22050_24000,
        (true, Hz16000 | Hz12000 | Hz11025) => &SHORT_11025_TO_16000,
        (true, Hz8000) => &SHORT_8000,
    }
}

/// Table 45:
/// num_swb_long_window 49,
/// at 44.1 and 48 kHz.
const LONG_44100_48000: [u16; 50] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 1024,
];

/// Table 46:
/// num_swb_short_window 14,
/// at 32,
/// 44.1 and 48 kHz.
const SHORT_32000_TO_48000: [u16; 15] = [0, 4, 8, 12, 16, 20, 28, 36, 44, 56, 68, 80, 96, 112, 128];

/// Table 47:
/// num_swb_long_window 51,
/// at 32 kHz.
const LONG_32000: [u16; 52] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 960, 992, 1024,
];

/// Table 48:
/// num_swb_long_window 40,
/// at 8 kHz.
const LONG_8000: [u16; 41] = [
    0, 12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 172, 188, 204, 220, 236, 252, 268,
    288, 308, 328, 348, 372, 396, 420, 448, 476, 508, 544, 580, 620, 664, 712, 764, 820, 880, 944,
    1024,
];

/// Table 49:
/// num_swb_short_window 15,
/// at 8 kHz.
const SHORT_8000: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 60, 72, 88, 108, 128,
];

/// Table 50:
/// num_swb_long_window 43,
/// at 11.025,
/// 12 and 16 kHz.
const LONG_11025_TO_16000: [u16; 44] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 100, 112, 124, 136, 148, 160, 172, 184, 196, 212,
    228, 244, 260, 280, 300, 320, 344, 368, 396, 424, 456, 492, 532, 572, 616, 664, 716, 772, 832,
    896, 960, 1024,
];

/// Table 51:
/// num_swb_short_window 15,
/// at 11.025,
/// 12 and 16 kHz.
const SHORT_11025_TO_16000: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 60, 72, 88, 108, 128,
];

/// Table 52:
/// num_swb_long_window 47,
/// at 22.05 and 24 kHz.
const LONG_22050_24000: [u16; 48] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 52, 60, 68, 76, 84, 92, 100, 108, 116, 124, 136,
    148, 160, 172, 188, 204, 220, 240, 260, 284, 308, 336, 364, 396, 432, 468, 508, 552, 600, 652,
    704, 768, 832, 896, 960, 1024,
];

/// Table 53:
/// num_swb_short_window 15,
/// at 22.05 and 24 kHz.
const SHORT_22050_24000: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 64, 76, 92, 108, 128,
];

/// Table 54:
/// num_swb_long_window 47,
/// at 64 kHz.
const LONG_64000: [u16; 48] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 100, 112, 124, 140,
    156, 172, 192, 216, 240, 268, 304, 344, 384, 424, 464, 504, 544, 584, 624, 664, 704, 744, 784,
    824, 864, 904, 944, 984, 1024,
];

/// Table 55:
/// num_swb_short_window 12,
/// at 64 kHz.
const SHORT_64000: [u16; 13] = [0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 92, 128];

/// Table 56:
/// num_swb_long_window 41,
/// at 88.2 and 96 kHz.
const LONG_88200_96000: [u16; 42] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 96, 108, 120, 132,
    144, 156, 172, 188, 212, 240, 276, 320, 384, 448, 512, 576, 640, 704, 768, 832, 896, 960, 1024,
];

/// Table 57:
/// num_swb_short_window 12,
/// at 88.2 and 96 kHz.
const SHORT_88200_96000: [u16; 13] = [0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 92, 128];

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [SamplingFrequency; 12] = {
        use SamplingFrequency::*;
        [
            Hz96000, Hz88200, Hz64000, Hz48000, Hz44100, Hz32000, Hz24000, Hz22050, Hz16000,
            Hz12000, Hz11025, Hz8000,
        ]
    };

    #[test]
    fn bands_cover_each_window_in_steps_of_four_coefficients() {
        for frequency in ALL {
            for (short, lines) in [(false, 1024), (true, 128)] {
                let offsets = swb_offsets(frequency, short);
                assert_eq!(offsets[0], 0);
                assert_eq!(offsets[offsets.len() - 1], lines);
                // Clause 9.1: every band holds a multiple of 4 coefficients.
                assert!(offsets.windows(2).all(|w| w[0] < w[1] && w[0] % 4 == 0));
                assert!(offsets.len() - 1 <= MAX_BANDS);
            }
        }
    }

    #[test]
    fn band_counts_follow_the_tables() {
        let counts = [41, 41, 47, 49, 49, 51, 47, 47, 43, 43, 43, 40];
        let short = [12, 12, 12, 14, 14, 14, 15, 15, 15, 15, 15, 15];
        for ((frequency, long), short) in ALL.into_iter().zip(counts).zip(short) {
            assert_eq!(
                swb_offsets(frequency, false).len() - 1,
                long,
                "{frequency:?}"
            );
            assert_eq!(
                swb_offsets(frequency, true).len() - 1,
                short,
                "{frequency:?}"
            );
        }
    }

    #[test]
    fn spot_entries_read_as_printed() {
        use SamplingFrequency::*;
        // Table 45, swb 24; Table 48, swb 39; Table 54, swb 29; Table 57,
        // swb 11.
        assert_eq!(swb_offsets(Hz44100, false)[24], 196);
        assert_eq!(swb_offsets(Hz8000, false)[39], 944);
        assert_eq!(swb_offsets(Hz64000, false)[29], 304);
        assert_eq!(swb_offsets(Hz96000, true)[11], 92);
    }
}
