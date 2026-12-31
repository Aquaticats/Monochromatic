//! What:
//!     The ten Huffman codebooks Parametric Stereo reads its quantized parameters with:
//!     IID intensity differences (two quantization widths,
//!     each frequency- and time-differential),
//!     ICC coherence differences (frequency- and time-differential) and the optional
//!     IPD and OPD phase differences (each frequency- and time-differential).
//!     Each codebook is a list of `(symbol, bit length)` pairs in canonical code order plus an
//!     integer offset that turns the symbol into a signed step;
//!     the standard tables are the ones the original comment labels Tables 8.B.*.
//!     A worked example:
//!     the IID fine frequency-differential codebook starts with `(28, 4)`,
//!     `(32, 4)`,
//!     `(29, 3)`,
//!     and
//!     has offset -30.
//!     `SbrBook::new` builds canonical codes by adding `1 << (32 - length)` to a running counter:
//!     the first entry becomes the 4-bit code 0000 and decodes to symbol 28 - 30 = -2;
//!     the second becomes 0001 and decodes to 32 - 30 = +2;
//!     the third becomes 001 (3 bits) and decodes to 29 - 30 = -1.
//!     Codebooks are in canonical order,
//!     meaning a sequence of lengths alone decides every
//!     bit pattern,
//!     so only the symbol and length per row are stored here.
//! Why:
//!     PS sends parameter bands as Huffman-coded differences from the previous band or the
//!     previous envelope,
//!     so the decoder needs these exact tables to turn bit patterns into the
//!     signed steps that `read_par` accumulates and clips into the parameter rows.
//!     Keeping the number data in one file keeps the bitstream logic in `ps_data_bitstream.rs`
//!     and `extension_bitstream.rs` short enough to read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Codebook = readonly [readonly (readonly [symbol: number, bitLength: number])[], offset: number];
//! const HUFF_IID_DF1: Codebook; // one per codebook name below
//! ```

/// What:
///     `HUFF_IID_DF1` is the fine-quantization (quantization index 1,
///     modes above 2) IID
///     frequency-differential codebook,
///     with offset -30:
///     each decoded symbol (0 to 60) plus the offset is one IID delta between -30 and +30
///     relative to the previous parameter band of the same envelope.
///     The type is a borrowed static slice of `(u8, u8)` pairs plus an `i32` offset.
///     `u8` holds the symbol and bit length (both far below 255;
///     siblings `u16` and `i8`
///     would widen the table or fail for symbols above 127),
///     and `i32` holds the negative
///     offset without overflow (its sibling `i8` would overflow on addition and `u32` cannot
///     be negative).
///     The outer `&` lends the slice from the binary's read-only table,
///     so no allocation
///     happens and the sibling owned `Vec<(u8, u8)>` is unnecessary.
/// Why:
///     `read_par` selects it when IID is enabled,
///     the stream uses fine quantization and the
///     delta is coded against the previous band (the frequency-differential flag is false).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IID_DF1: Codebook = [[[28, 4], [32, 4], /* ... */], -30];
/// ```
pub(super) const HUFF_IID_DF1: (&[(u8, u8)], i32) = (
    &[
        (28, 4),
        (32, 4),
        (29, 3),
        (31, 3),
        (27, 5),
        (33, 5),
        (26, 6),
        (34, 6),
        (25, 7),
        (35, 7),
        (24, 8),
        (36, 8),
        (37, 9),
        (40, 11),
        (19, 12),
        (41, 12),
        (22, 10),
        (38, 10),
        (9, 17),
        (51, 17),
        (11, 17),
        (49, 17),
        (13, 16),
        (47, 16),
        (16, 14),
        (18, 13),
        (42, 13),
        (44, 14),
        (12, 17),
        (48, 17),
        (4, 18),
        (5, 18),
        (2, 18),
        (3, 18),
        (15, 15),
        (21, 11),
        (39, 11),
        (45, 15),
        (8, 18),
        (52, 18),
        (6, 18),
        (7, 18),
        (55, 18),
        (56, 18),
        (53, 18),
        (54, 18),
        (17, 14),
        (43, 14),
        (59, 18),
        (60, 18),
        (57, 18),
        (58, 18),
        (0, 18),
        (1, 18),
        (10, 18),
        (50, 18),
        (14, 16),
        (46, 16),
        (20, 12),
        (23, 10),
        (30, 1),
    ],
    -30,
);

/// What:
///     `HUFF_IID_DT1` is the fine-quantization IID time-differential codebook with offset -30;
///     each symbol plus the offset is a delta from the same band of the previous envelope.
///     It uses the same `(&[(u8, u8)], i32)` shape and width reasons as `HUFF_IID_DF1`.
/// Why:
///     `read_par` selects it when the time-differential flag is set,
///     so the decoder adds the
///     delta to `iid_par[e_prev][b]` instead of accumulating across bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IID_DT1: Codebook = [[[31, 2], [26, 7], /* ... */], -30];
/// ```
pub(super) const HUFF_IID_DT1: (&[(u8, u8)], i32) = (
    &[
        (31, 2),
        (26, 7),
        (34, 7),
        (27, 6),
        (33, 6),
        (35, 8),
        (24, 9),
        (36, 9),
        (39, 11),
        (41, 12),
        (9, 15),
        (10, 15),
        (48, 15),
        (49, 15),
        (17, 13),
        (23, 10),
        (37, 10),
        (43, 13),
        (11, 15),
        (12, 15),
        (4, 16),
        (56, 16),
        (2, 16),
        (3, 16),
        (59, 16),
        (60, 16),
        (57, 16),
        (58, 16),
        (0, 16),
        (1, 16),
        (5, 16),
        (55, 16),
        (6, 16),
        (54, 16),
        (13, 15),
        (15, 14),
        (20, 12),
        (40, 12),
        (22, 11),
        (38, 11),
        (45, 14),
        (47, 15),
        (7, 16),
        (53, 16),
        (18, 13),
        (42, 13),
        (16, 14),
        (44, 14),
        (8, 16),
        (52, 16),
        (14, 15),
        (46, 15),
        (50, 16),
        (51, 16),
        (19, 13),
        (21, 12),
        (25, 9),
        (28, 5),
        (32, 5),
        (29, 3),
        (30, 1),
    ],
    -30,
);

/// What:
///     `HUFF_IID_DF0` is the coarse-quantization (quantization index 0) IID
///     frequency-differential codebook, with offset -14:
///     decoded symbols (0 to 28) become deltas from -14 to +14 against the previous band.
///     The type and widths are the same as `HUFF_IID_DF1`.
/// Why:
///     `read_par` picks it when IID is enabled, the stream uses coarse quantization and the
///     delta is frequency-differential, so the accumulated value stays within the coarse
///     -7 to +7 range checked by `read_par`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IID_DF0: Codebook = [[[14, 1], [15, 3], /* ... */], -14];
/// ```
pub(super) const HUFF_IID_DF0: (&[(u8, u8)], i32) = (
    &[
        (14, 1),
        (15, 3),
        (13, 3),
        (16, 4),
        (12, 4),
        (17, 5),
        (11, 5),
        (10, 6),
        (18, 6),
        (19, 6),
        (9, 7),
        (20, 8),
        (8, 9),
        (7, 10),
        (21, 11),
        (22, 13),
        (6, 13),
        (23, 14),
        (24, 14),
        (5, 15),
        (25, 15),
        (4, 16),
        (3, 17),
        (0, 17),
        (1, 17),
        (2, 17),
        (26, 17),
        (27, 18),
        (28, 18),
    ],
    -14,
);

/// What:
///     `HUFF_IID_DT0` is the coarse-quantization IID time-differential codebook with offset -14;
///     each symbol becomes a delta from the same band of the previous envelope.
/// Why:
///     `read_par` picks it when IID is enabled,
///     coarse quantization is used and the
///     time-differential flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IID_DT0: Codebook = [[[14, 1], [13, 2], /* ... */], -14];
/// ```
pub(super) const HUFF_IID_DT0: (&[(u8, u8)], i32) = (
    &[
        (14, 1),
        (13, 2),
        (15, 3),
        (12, 4),
        (16, 5),
        (11, 6),
        (17, 7),
        (10, 8),
        (18, 9),
        (9, 10),
        (19, 11),
        (8, 12),
        (20, 13),
        (21, 14),
        (7, 15),
        (22, 17),
        (6, 17),
        (23, 19),
        (0, 19),
        (1, 19),
        (2, 19),
        (3, 20),
        (4, 20),
        (5, 20),
        (24, 20),
        (25, 20),
        (26, 20),
        (27, 20),
        (28, 20),
    ],
    -14,
);

/// What:
///     `HUFF_ICC_DF` is the ICC coherence frequency-differential codebook with offset -7:
///     the 15 rows cover deltas from -7 to +7 relative to the previous band.
///     It uses the same `(&[(u8, u8)], i32)` shape;
///     the symbols and lengths fit `u8` and the
///     offset -7 fits `i32`.
/// Why:
///     `read_par` uses it for coherence values when the frame is frequency-differential;
///     the
///     accumulated index is checked to stay in 0 through 7.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ICC_DF: Codebook = [[[7, 1], [8, 2], /* ... */], -7];
/// ```
pub(super) const HUFF_ICC_DF: (&[(u8, u8)], i32) = (
    &[
        (7, 1),
        (8, 2),
        (6, 3),
        (9, 4),
        (5, 5),
        (10, 6),
        (4, 7),
        (11, 8),
        (12, 9),
        (3, 10),
        (13, 11),
        (2, 12),
        (14, 13),
        (1, 14),
        (0, 14),
    ],
    -7,
);

/// What:
///     `HUFF_ICC_DT` is the ICC coherence time-differential codebook with offset -7;
///     each symbol is a delta from the previous envelope's coherence index in the same band.
/// Why:
///     `read_par` uses it when ICC is enabled and the time-differential flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ICC_DT: Codebook = [[[7, 1], [8, 2], /* ... */], -7];
/// ```
pub(super) const HUFF_ICC_DT: (&[(u8, u8)], i32) = (
    &[
        (7, 1),
        (8, 2),
        (6, 3),
        (9, 4),
        (5, 5),
        (10, 6),
        (4, 7),
        (11, 8),
        (3, 9),
        (12, 10),
        (2, 11),
        (13, 12),
        (1, 13),
        (0, 14),
        (14, 14),
    ],
    -7,
);

/// What:
///     `HUFF_IPD_DF` is the inter-channel phase difference (IPD) frequency-differential codebook,
///     with offset 0:
///     its symbols 0 to 7 are already the phase index values,
///     which
///     `read_par` masks with 7 so they stay in the 8-step angle table.
///     The offset is `i32` even though it is zero because all codebook constants share one type.
/// Why:
///     The phase extension in `extension_bitstream.rs` reads IPD with it when the time-differential flag is off,
///     so adjacent bands predict each other's angle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IPD_DF: Codebook = [[[1, 3], [4, 4], /* ... */], 0];
/// ```
pub(super) const HUFF_IPD_DF: (&[(u8, u8)], i32) = (
    &[
        (1, 3),
        (4, 4),
        (5, 4),
        (3, 4),
        (6, 4),
        (2, 4),
        (7, 4),
        (0, 1),
    ],
    0,
);

/// What:
///     `HUFF_IPD_DT` is the IPD time-differential codebook with offset 0;
///     each symbol is a phase index delta from the same band of the previous envelope,
///     masked to 3 bits after addition.
/// Why:
///     The phase extension uses it when the IPD time-differential flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_IPD_DT: Codebook = [[[5, 4], [4, 5], /* ... */], 0];
/// ```
pub(super) const HUFF_IPD_DT: (&[(u8, u8)], i32) = (
    &[
        (5, 4),
        (4, 5),
        (3, 5),
        (2, 4),
        (6, 4),
        (1, 3),
        (7, 3),
        (0, 1),
    ],
    0,
);

/// What:
///     `HUFF_OPD_DF` is the overall phase difference (OPD) frequency-differential codebook with
///     offset 0,
///     whose symbols 0 to 7 are phase indices modulo 8.
/// Why:
///     The phase extension reads OPD with it when the OPD delta is frequency-differential.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_OPD_DF: Codebook = [[[7, 3], [1, 3], /* ... */], 0];
/// ```
pub(super) const HUFF_OPD_DF: (&[(u8, u8)], i32) = (
    &[
        (7, 3),
        (1, 3),
        (3, 4),
        (6, 4),
        (2, 4),
        (5, 5),
        (4, 5),
        (0, 1),
    ],
    0,
);

/// What:
///     `HUFF_OPD_DT` is the OPD time-differential codebook with offset 0,
///     giving phase index
///     deltas relative to the previous envelope's OPD.
/// Why:
///     The phase extension reads OPD with it when the OPD delta is time-differential.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_OPD_DT: Codebook = [[[5, 4], [2, 4], /* ... */], 0];
/// ```
pub(super) const HUFF_OPD_DT: (&[(u8, u8)], i32) = (
    &[
        (5, 4),
        (2, 4),
        (6, 4),
        (4, 5),
        (3, 5),
        (1, 3),
        (7, 3),
        (0, 1),
    ],
    0,
);
