// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     One table of offsets added to the lowest start frequency of an SBR stream.
//!     This is the standard's start-frequency offset table of ISO/IEC 14496-3 section 4.6.18.3,
//!     the section the SBR decoder cites for its frequency band tables.
//!     A row stands for one group of output sample rates,
//!     and a column stands for one of the sixteen coded `bs_start_freq` values.
//!     The value in a cell is a signed number of QMF subbands:
//!     how many subbands the start of the replicated band moves compared with the lowest
//!     start frequency `start_min` that the sample rate alone allows.
//! Why:
//!     The encoder sends only a four-bit index,
//!     and the decoder turns it into a real subband number by reading this offset.
//!     The six rows cover the sample rates the decoder groups in `make_f_master`,
//!     from 16 kHz up to 192 kHz.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SBR_OFFSET: readonly (readonly number[])[] = [
//!   [-8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7],
//!   // five more rows, one per output sample rate group
//! ];
//! ```

/// What:
///     `SBR_OFFSET` is the `6 x 16` table of signed start-frequency offsets.
///     The outer index is the sample-rate row the decoder picks in `make_f_master`,
///     and the inner index is the coded `bs_start_freq` value (0 to 15).
///     Each cell is an `i8`,
///     an unsigned/signed 8-bit integer (siblings `u8`,
///     `i16`,
///     `i32`,
///     `usize`);
///     the values range from -8 to 24,
///     which fits in a signed byte and in nothing narrower,
///     and `u8` could not carry the negative offsets.
/// Why:
///     `make_f_master` adds the cell to the minimum start subband,
///     so one small table lookup replaces the standard's piecewise arithmetic for every rate and index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SBR_OFFSET: readonly (readonly number[])[] = /* 6 rows of 16 offsets */;
/// ```
pub const SBR_OFFSET: [[i8; 16]; 6] = [
    [-8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7],
    [-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13],
    [-5, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16],
    [-6, -4, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16],
    [-4, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20],
    [-2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20, 24],
];
