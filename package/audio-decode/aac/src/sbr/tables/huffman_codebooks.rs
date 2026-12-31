// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     The SBR envelope and noise Huffman codebooks,
//!     each a list of `(symbol, length)` pairs in
//!     canonical code order plus an integer offset added to the decoded symbol.
//!     The names follow what the decoder reads into them:
//!     `ENV` is an envelope codebook,
//!     `NOISE` a noise-floor codebook,
//!     `BAL` is the balanced variant used when the two channels of a coupled pair are coded together,
//!     `1_5DB` and `3_0DB` are the two amplitude resolutions of 1.5 dB and 3.0 dB,
//!     and `T` and `F` are the time-differential and frequency-differential variants
//!     selected by the `bs_df_env` / `bs_df_noise` flag in `read_envelope` and `read_noise`.
//!     The standard is ISO/IEC 14496-3 section 4.6.18 (the section the SBR module cites),
//!     whose envelope and noise codebooks are the tables in Annex 4.B.
//! Why:
//!     SBR sends envelope and noise levels as Huffman-coded differences,
//!     so the decoder needs these codebooks to turn a bit pattern into a signed step.
//!     The canonical ordering lets `SbrBook::new` derive every codeword from the lengths alone,
//!     and the offset maps the unsigned symbol to the standard's signed range (for example
//!     `-60` for the 1.5 dB envelope codebook,
//!     whose symbols cover values from -60 to +60).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Each codebook is [entries, offset] where entries is a list of [symbol, bitLength].
//! const HUFF_ENV_1_5DB_T: readonly [readonly (readonly [number, number])[], number];
//! ```

/// What:
///     `HUFF_ENV_1_5DB_T` is the 1.5 dB envelope time-differential codebook with offset -60,
///     a list of `(symbol, bit length)` pairs.
///     `u8` holds the symbol (0 to 120) and the bit length (up to 20);
///     `i32` holds the offset `-60` with room to add it to a symbol without overflow,
///     where `i8` would overflow at the upper symbols and `u32` could not hold the negative offset.
/// Why:
///     `read_envelope` selects it when the amplitude resolution is 1.5 dB,
///     the channel is not coupled,
///     and the previous envelope is the predictor (the time-differential flag is set).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_1_5DB_T = [[[60, 2], [59, 2], /* ... */], -60] as const;
/// ```
pub const HUFF_ENV_1_5DB_T: (&[(u8, u8)], i32) = (&[(60, 2), (59, 2), (61, 3), (58, 3), (62, 4), (57, 4), (63, 5), (56, 5), (64, 6), (55, 6), (65, 7), (54, 7), (66, 8), (53, 8), (67, 9), (52, 9), (51, 10), (68, 10), (50, 11), (69, 12), (49, 12), (70, 13), (48, 13), (47, 13), (71, 14), (46, 14), (72, 14), (45, 14), (44, 15), (73, 15), (41, 16), (42, 16), (43, 16), (74, 16), (36, 16), (40, 16), (76, 16), (34, 17), (39, 17), (75, 17), (37, 17), (35, 18), (38, 18), (0, 18), (1, 18), (2, 18), (3, 18), (4, 18), (5, 18), (6, 19), (7, 19), (8, 19), (9, 19), (10, 19), (11, 19), (12, 19), (13, 19), (14, 19), (15, 19), (16, 19), (17, 19), (18, 19), (19, 19), (20, 19), (21, 19), (22, 19), (23, 19), (24, 19), (25, 19), (26, 19), (27, 19), (28, 19), (29, 19), (30, 19), (31, 19), (32, 19), (33, 19), (77, 19), (78, 19), (79, 19), (80, 19), (81, 19), (82, 19), (83, 19), (84, 19), (85, 19), (86, 19), (87, 19), (88, 19), (89, 19), (90, 19), (91, 19), (92, 19), (93, 19), (94, 19), (95, 19), (96, 19), (97, 19), (98, 19), (99, 19), (100, 19), (101, 19), (102, 19), (103, 19), (104, 19), (105, 19), (106, 19), (107, 19), (108, 19), (109, 19), (110, 19), (111, 19), (112, 19), (113, 19), (114, 19), (115, 19), (116, 19), (117, 19), (118, 19), (119, 19), (120, 19)], -60);
/// What:
///     `HUFF_ENV_1_5DB_F` is the 1.5 dB envelope frequency-differential codebook with offset -60,
///     one `(symbol, bit length)` pair per possible step.
///     `u8`/`i32` for the same reasons as `HUFF_ENV_1_5DB_T`.
/// Why:
///     `read_envelope` selects it when the 1.5 dB channel is not coupled and each band is coded
///     relative to the band before it (the frequency-differential path).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_1_5DB_F = [[[60, 2], [59, 2], /* ... */], -60] as const;
/// ```
pub const HUFF_ENV_1_5DB_F: (&[(u8, u8)], i32) = (&[(60, 2), (59, 2), (61, 3), (58, 3), (57, 4), (62, 4), (56, 5), (63, 5), (55, 6), (64, 6), (54, 7), (65, 8), (53, 8), (66, 8), (52, 9), (67, 9), (51, 9), (68, 10), (50, 10), (69, 11), (49, 11), (70, 11), (71, 11), (48, 12), (72, 12), (47, 12), (73, 12), (74, 13), (46, 13), (45, 13), (75, 13), (76, 14), (77, 14), (44, 14), (43, 15), (42, 15), (41, 16), (78, 16), (79, 16), (40, 16), (39, 16), (80, 17), (81, 17), (36, 17), (37, 17), (38, 17), (34, 17), (32, 18), (82, 18), (83, 18), (85, 18), (19, 18), (35, 18), (86, 18), (87, 18), (30, 18), (33, 18), (84, 18), (88, 18), (104, 18), (9, 19), (14, 19), (16, 19), (17, 19), (23, 19), (27, 19), (29, 19), (31, 19), (90, 19), (97, 19), (102, 19), (107, 19), (108, 19), (0, 19), (1, 19), (2, 20), (3, 20), (4, 20), (5, 20), (6, 20), (7, 20), (8, 20), (10, 20), (11, 20), (12, 20), (13, 20), (15, 20), (18, 20), (20, 20), (21, 20), (22, 20), (24, 20), (25, 20), (26, 20), (28, 20), (89, 20), (91, 20), (92, 20), (93, 20), (94, 20), (95, 20), (96, 20), (98, 20), (99, 20), (100, 20), (101, 20), (103, 20), (105, 20), (106, 20), (109, 20), (110, 20), (111, 20), (112, 20), (113, 20), (114, 20), (115, 20), (116, 20), (117, 20), (118, 20), (119, 20), (120, 20)], -60);
/// What:
///     `HUFF_ENV_BAL_1_5DB_T` is the balanced 1.5 dB envelope time-differential codebook with offset -24,
///     used for the second channel of a coupled stereo pair.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it when the channels are coupled and the amplitude resolution is 1.5 dB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_BAL_1_5DB_T = [[[24, 1], [25, 2], /* ... */], -24] as const;
/// ```
pub const HUFF_ENV_BAL_1_5DB_T: (&[(u8, u8)], i32) = (&[(24, 1), (25, 2), (23, 3), (26, 4), (22, 5), (27, 6), (21, 7), (28, 8), (20, 9), (19, 11), (29, 11), (18, 12), (30, 12), (31, 15), (17, 16), (32, 16), (0, 16), (1, 16), (2, 16), (3, 16), (4, 16), (5, 16), (6, 16), (7, 16), (8, 16), (9, 16), (10, 16), (11, 16), (12, 16), (13, 16), (14, 16), (15, 16), (16, 16), (33, 16), (34, 16), (35, 16), (36, 16), (37, 16), (38, 16), (39, 17), (40, 17), (41, 17), (42, 17), (43, 17), (44, 17), (45, 17), (46, 17), (47, 17), (48, 17)], -24);
/// What:
///     `HUFF_ENV_BAL_1_5DB_F` is the balanced 1.5 dB envelope frequency-differential codebook with offset -24.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it when the channels are coupled,
///     the resolution is 1.5 dB,
///     and bands are coded relative to their neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_BAL_1_5DB_F = [[[24, 1], [23, 2], /* ... */], -24] as const;
/// ```
pub const HUFF_ENV_BAL_1_5DB_F: (&[(u8, u8)], i32) = (&[(24, 1), (23, 2), (25, 3), (22, 4), (26, 5), (27, 6), (21, 7), (20, 8), (28, 9), (19, 11), (29, 11), (18, 11), (30, 12), (17, 14), (31, 15), (32, 16), (15, 16), (16, 17), (0, 18), (1, 18), (2, 18), (3, 18), (4, 18), (5, 18), (6, 18), (7, 18), (8, 18), (9, 18), (10, 18), (11, 18), (12, 18), (13, 18), (14, 18), (33, 18), (34, 18), (35, 18), (36, 18), (37, 18), (38, 18), (39, 18), (40, 18), (41, 18), (42, 18), (43, 18), (44, 18), (45, 18), (46, 18), (47, 19), (48, 19)], -24);
/// What:
///     `HUFF_ENV_3_0DB_T` is the 3.0 dB envelope time-differential codebook with offset -31,
///     used for an uncoupled channel at the coarser amplitude resolution.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it when the channel is not coupled and `bs_amp_res` is set,
///     so each coded step means 3 dB instead of 1.5 dB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_3_0DB_T = [[[31, 1], [30, 2], /* ... */], -31] as const;
/// ```
pub const HUFF_ENV_3_0DB_T: (&[(u8, u8)], i32) = (&[(31, 1), (30, 2), (32, 3), (29, 4), (33, 5), (28, 6), (34, 7), (27, 8), (35, 9), (26, 11), (36, 11), (25, 12), (24, 13), (37, 13), (23, 14), (38, 14), (22, 14), (21, 14), (39, 14), (40, 15), (41, 16), (18, 16), (20, 16), (19, 16), (17, 17), (42, 17), (43, 18), (0, 18), (1, 18), (2, 19), (3, 19), (4, 19), (5, 19), (6, 19), (7, 19), (8, 19), (9, 19), (10, 19), (11, 19), (12, 19), (13, 19), (14, 19), (15, 19), (16, 19), (44, 19), (45, 19), (46, 19), (47, 19), (48, 19), (49, 19), (50, 19), (51, 19), (52, 19), (53, 19), (54, 19), (55, 19), (56, 19), (57, 19), (58, 19), (59, 19), (60, 19), (61, 19), (62, 19)], -31);
/// What:
///     `HUFF_ENV_3_0DB_F` is the 3.0 dB envelope frequency-differential codebook with offset -31.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it for an uncoupled channel at 3.0 dB resolution when each band is
///     coded relative to the previous band.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_3_0DB_F = [[[31, 1], [30, 2], /* ... */], -31] as const;
/// ```
pub const HUFF_ENV_3_0DB_F: (&[(u8, u8)], i32) = (&[(31, 1), (30, 2), (32, 3), (29, 4), (33, 5), (28, 6), (34, 8), (27, 8), (35, 9), (26, 9), (36, 10), (25, 10), (37, 11), (24, 11), (38, 12), (23, 12), (39, 13), (40, 14), (22, 14), (21, 15), (41, 15), (42, 15), (20, 16), (19, 16), (43, 16), (44, 16), (18, 17), (16, 17), (45, 17), (46, 17), (17, 18), (49, 18), (13, 18), (7, 18), (12, 18), (47, 18), (48, 18), (9, 19), (10, 19), (15, 19), (51, 19), (52, 19), (53, 19), (56, 19), (8, 19), (11, 19), (55, 19), (0, 20), (1, 20), (2, 20), (3, 20), (4, 20), (5, 20), (6, 20), (14, 20), (50, 20), (54, 20), (57, 20), (58, 20), (59, 20), (60, 20), (61, 20), (62, 20)], -31);
/// What:
///     `HUFF_ENV_BAL_3_0DB_T` is the balanced 3.0 dB envelope time-differential codebook with offset -12,
///     used by the second channel of a coupled pair at coarse resolution.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it when the channels are coupled and the resolution is 3.0 dB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_BAL_3_0DB_T = [[[12, 1], [13, 2], /* ... */], -12] as const;
/// ```
pub const HUFF_ENV_BAL_3_0DB_T: (&[(u8, u8)], i32) = (&[(12, 1), (13, 2), (11, 3), (10, 4), (14, 5), (15, 6), (9, 7), (8, 8), (16, 9), (7, 12), (0, 13), (1, 13), (2, 13), (3, 13), (4, 13), (5, 13), (6, 13), (17, 13), (18, 13), (19, 13), (20, 13), (21, 13), (22, 13), (23, 14), (24, 14)], -12);
/// What:
///     `HUFF_ENV_BAL_3_0DB_F` is the balanced 3.0 dB envelope frequency-differential codebook with offset -12.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_envelope` picks it when the channels are coupled,
///     the resolution is 3.0 dB,
///     and bands are coded relative to their neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_ENV_BAL_3_0DB_F = [[[12, 1], [11, 2], /* ... */], -12] as const;
/// ```
pub const HUFF_ENV_BAL_3_0DB_F: (&[(u8, u8)], i32) = (&[(12, 1), (11, 2), (13, 3), (10, 4), (14, 5), (15, 6), (9, 7), (8, 8), (16, 9), (7, 11), (17, 12), (18, 13), (0, 13), (1, 13), (2, 13), (3, 13), (4, 13), (5, 14), (6, 14), (19, 14), (20, 14), (21, 14), (22, 14), (23, 14), (24, 14)], -12);
/// What:
///     `HUFF_NOISE_3_0DB_T` is the noise-floor time-differential codebook with offset -31,
///     used for an uncoupled channel.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_noise` picks it when the channel is not coupled,
///     so the noise floor differences decode with the same codebook the standard names for a single channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_NOISE_3_0DB_T = [[[31, 1], [32, 2], /* ... */], -31] as const;
/// ```
pub const HUFF_NOISE_3_0DB_T: (&[(u8, u8)], i32) = (&[(31, 1), (32, 2), (30, 3), (29, 4), (33, 5), (28, 6), (34, 8), (27, 8), (35, 10), (26, 11), (36, 13), (42, 13), (0, 13), (1, 13), (2, 13), (3, 13), (4, 13), (5, 13), (6, 13), (7, 13), (8, 13), (9, 13), (10, 13), (11, 13), (12, 13), (13, 13), (14, 13), (15, 13), (16, 13), (17, 13), (18, 13), (19, 13), (20, 13), (21, 13), (22, 13), (23, 13), (24, 13), (25, 13), (37, 13), (38, 13), (39, 13), (40, 13), (41, 13), (43, 13), (44, 13), (45, 13), (46, 13), (47, 13), (48, 13), (49, 13), (50, 13), (51, 13), (52, 13), (53, 13), (54, 13), (55, 13), (56, 13), (57, 13), (58, 13), (59, 13), (60, 13), (61, 14), (62, 14)], -31);
/// What:
///     `HUFF_NOISE_BAL_3_0DB_T` is the balanced noise-floor time-differential codebook with offset -12,
///     used for the second channel of a coupled pair.
///     `u8`/`i32` as in the other codebooks.
/// Why:
///     `read_noise` picks it when the channels are coupled,
///     so the second channel's noise floor steps decode from the balanced table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUFF_NOISE_BAL_3_0DB_T = [[[12, 1], [11, 2], /* ... */], -12] as const;
/// ```
pub const HUFF_NOISE_BAL_3_0DB_T: (&[(u8, u8)], i32) = (&[(12, 1), (11, 2), (13, 3), (10, 5), (14, 6), (0, 8), (1, 8), (2, 8), (3, 8), (4, 8), (5, 8), (6, 8), (7, 8), (8, 8), (9, 8), (15, 8), (16, 8), (17, 8), (18, 8), (19, 8), (20, 8), (21, 8), (22, 8), (23, 8), (24, 8)], -12);
