//! What:
//!     The scalefactor-band boundary tables of ISO/IEC 14496-3 Annex 4.A for
//!     the ordinary 1024-sample long transform and 128-sample short transform.
//!     A scalefactor band is a run of neighbouring spectral coefficients that share one scale factor,
//!     and each table lists the first coefficient index of every band,
//!     ending with the transform's coefficient count:
//!     1024 for a long window and 128 for one short window.
//!     For example the 48 kHz long table starts 0,
//!     4,
//!     8,
//!     12 and ends 1024,
//!     so band 0 holds coefficients 0 to 3,
//!     band 1 holds 4 to 7,
//!     and `num_swb`,
//!     the band count,
//!     is the table length minus one.
//! Why:
//!     The encoder splits the spectrum at these edges before quantising,
//!     and the decoder must split it at the same edges to find each band's scale factor.
//!     The standard groups several sampling rates onto one table,
//!     so `swb_offsets` picks the row by `fs_index` and window type rather
//!     than storing a separate table per rate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function swbOffsets(long: boolean, fsIndex: number): Uint16Array { /* ... */ }
//! ```

// ---- Long-window (1024) offsets ------------------------------------------

/// What:
///     The 1024-sample long-window band starts for sampling-frequency indices 0 and 1 (96000 and 88200 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_96: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_96: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 96, 108, 120, 132,
    144, 156, 172, 188, 212, 240, 276, 320, 384, 448, 512, 576, 640, 704, 768, 832, 896, 960, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency index 2 (64000 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_64: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_64: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 100, 112, 124, 140,
    156, 172, 192, 216, 240, 268, 304, 344, 384, 424, 464, 504, 544, 584, 624, 664, 704, 744, 784,
    824, 864, 904, 944, 984, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency indices 3 and 4 (48000 and 44100 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_48: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_48: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency index 5 (32000 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_32: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_32: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 960, 992, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency indices 6 and 7 (24000 and 22050 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_24: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_24: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 52, 60, 68, 76, 84, 92, 100, 108, 116, 124, 136,
    148, 160, 172, 188, 204, 220, 240, 260, 284, 308, 336, 364, 396, 432, 468, 508, 552, 600, 652,
    704, 768, 832, 896, 960, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency indices 8 through 10 (16000,
///     12000 and 11025 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_16: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_16: &[u16] = &[
    0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 100, 112, 124, 136, 148, 160, 172, 184, 196, 212,
    228, 244, 260, 280, 300, 320, 344, 368, 396, 424, 456, 492, 532, 572, 616, 664, 716, 772, 832,
    896, 960, 1024,
];

/// What:
///     The 1024-sample long-window band starts for sampling-frequency indices 11 and 12 (8000 and 7350 Hz),
///     one row of the ISO/IEC 14496-3 Annex 4.A scalefactor-band tables.
///     Values are spectral-coefficient indices and the last is 1024,
///     the transform length,
///     so this row has one more entry than it has bands.
/// Why:
///     A long block is split at these edges so each band can carry one scale factor,
///     and the decoder must pick the same row the encoder did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_8: readonly number[] = [/* band starts, ending in 1024 */];
/// ```
const LONG_8: &[u16] = &[
    0, 12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 172, 188, 204, 220, 236, 252, 268,
    288, 308, 328, 348, 372, 396, 420, 448, 476, 508, 544, 580, 620, 664, 712, 764, 820, 880, 944,
    1024,
];

// ---- Short-window (128) offsets ------------------------------------------

/// What:
///     The 128-sample short-window band starts for sampling-frequency indices 0 and 1 (96000 and 88200 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_96: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_96: &[u16] = &[0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 92, 128];
/// What:
///     The 128-sample short-window band starts for sampling-frequency index 2 (64000 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_64: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_64: &[u16] = &[0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 92, 128];
/// What:
///     The 128-sample short-window band starts for sampling-frequency indices 3 through 5 (48000,
///     44100 and 32000 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_48: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_48: &[u16] = &[0, 4, 8, 12, 16, 20, 28, 36, 44, 56, 68, 80, 96, 112, 128];
/// What:
///     The 128-sample short-window band starts for sampling-frequency indices 6 and 7 (24000 and 22050 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_24: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_24: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 64, 76, 92, 108, 128,
];
/// What:
///     The 128-sample short-window band starts for sampling-frequency indices 8 through 10 (16000,
///     12000 and 11025 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_16: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_16: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 60, 72, 88, 108, 128,
];
/// What:
///     The 128-sample short-window band starts for sampling-frequency indices 11 and 12 (8000 and 7350 Hz),
///     a short row of the ISO/IEC 14496-3 Annex 4.A band tables ending in 128.
/// Why:
///     Each of the eight short windows in a short block has its own 128 coefficients,
///     and this row gives the band edges inside one short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_8: readonly number[] = [/* band starts, ending in 128 */];
/// ```
const SHORT_8: &[u16] = &[
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 60, 72, 88, 108, 128,
];

/// What:
///     `swb_offsets(long, fs_index)` selects the band-start table for a window type and sampling-frequency index.
///     `long` is `true` for a 1024-sample long transform and `false` for one 128-sample short window;
///     `fs_index` is the four-bit sampling-frequency index the config carries
///     (0 for 96000 Hz through 12 for 7350 Hz).
///     The return `&'static [u16]` borrows a table stored in the binary for the whole program,
///     while its siblings `Vec<u16>` and `[u16; N]` would copy or need a fixed length.
/// Why:
///     The stream states only its sampling-frequency index and window sequence,
///     so this function is the one place that maps that pair to the standard's shared band table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function swbOffsets(long: boolean, fsIndex: number): Uint16Array {
///   // choose by rate group and window type
/// }
/// ```
pub fn swb_offsets(
    long: bool,
    fs_index: u8,
) -> &'static [u16] {
    if long {
        // What:     A `match` on `fs_index` picks the long-window row by rate group; the range arm `8..=10` matches indices 8, 9 and 10, and `_` catches the remaining 11 and 12.
        // Why:      The standard binds a contiguous block of sampling rates to one table, so one arm covers each block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fsIndex <= 1) return LONG_96; /* ... */
        // ```
        match fs_index {
            0 | 1 => return LONG_96,
            2 => return LONG_64,
            3 | 4 => return LONG_48,
            5 => return LONG_32,
            6 | 7 => return LONG_24,
            8..=10 => return LONG_16,
            _ => return LONG_8,
        }
    } else {
        // A second match picks the short-window row for the same rate groups; its `3..=5` arm includes 32000 Hz in the shared 48 kHz table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fsIndex <= 1) return SHORT_96; /* ... */
        // ```
        match fs_index {
            0 | 1 => return SHORT_96,
            2 => return SHORT_64,
            3..=5 => return SHORT_48,
            6 | 7 => return SHORT_24,
            8..=10 => return SHORT_16,
            _ => return SHORT_8,
        }
    }
}

/// What:
///     The unit tests for this file's tables or parser.
/// Why:
///     They check the fixed standard data and parser rules in isolation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('module tests', () => { /* tests */ });
/// ```
/// What:
///     The unit tests for this file live in its own sidecar file `swb_tests.rs`.
/// Why:
///     The linter asks unit tests to stay out of the source file so only decoder code lives here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('swb', () => { /* tests */ });
/// ```
#[cfg(test)]
#[path = "swb_tests.rs"]
mod tests;
