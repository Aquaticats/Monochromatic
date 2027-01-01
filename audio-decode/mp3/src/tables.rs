//! What:
//!     The constant tables that ISO/IEC 11172-3 (MPEG-1) and ISO/IEC 13818-3
//!     (MPEG-2 low sample rate,
//!     LSF) define for reading an MP3 frame:
//!     the bitrate and sample-rate rows of the 4-byte header,
//!     the two bit-width numbers a Layer III scalefactor group can use,
//!     the scalefactor-band boundaries that say how many spectral lines share one volume,
//!     the preflag boost table,
//!     and the MPEG-2 scalefactor partition tables.
//! Why:
//!     The decoder turns every bit of a frame into sound through these numbers.
//!     A wrong bitrate row makes the decoder cut a frame at the wrong byte and lose sync;
//!     a wrong band boundary moves a spectral line from one volume group to the next,
//!     which a listener hears as a wrong loudness in that narrow frequency range.
//!     They are data from the standards,
//!     kept separate from the code so a reader can check a value against the table in the standard.
//!     In this package `header.rs` reads `BITRATE_V1_L3`,
//!     `BITRATE_V2_L3` and `SAMPLE_RATE`;
//!     `decode/scalefactors.rs` reads `SCALEFAC_COMPRESS_V1`,
//!     `lsf_scale_params` and `lsf_scale_params_intensity`;
//!     `layer12.rs` imports `SAMPLE_RATE`;
//!     and `decode/requantize.rs`,
//!     `decode/stereo.rs` and `decode/huffman.rs` read `sfb_long_offsets`,
//!     `sfb_short_offsets` and `PRETAB`.
//!
//! # What the band boundaries do to the sound, in numbers
//!
//!     A Layer III granule has 576 frequency lines
//!     (the decoder's `GRANULE_LINES`),
//!     grouped into "scalefactor bands" whose lines share one scalefactor.
//!     For a 44.1 kHz MPEG-1 long block,
//!     the boundaries are `0, 4, 8, 12, ...`:
//!     lines 0 through 3 form the first band,
//!     lines 4 through 7 the second,
//!     and the bands widen toward high frequencies until line 576.
//!     At 22.05 kHz (MPEG-2) the same first band is six lines wide (`0, 6, 12, ...`)
//!     because each line is twice as wide in hertz,
//!     so six LSF lines cover a similar frequency span to four MPEG-1 lines.
//!     If the decoder used the 44.1 kHz table on a 22.05 kHz stream,
//!     it would give the 5th and 6th lines the wrong volume and shift every later band:
//!     a pure tone would be attenuated or boosted by several decibels.
//!     The short-block tables cover one window's 192 lines (576 / 3);
//!     the reorder step interleaves the three windows after decoding.
//!
//! # The MPEG-2 scalefactor partition, in numbers
//!
//!     MPEG-2 does not send a simple 4-bit index to a width pair like MPEG-1.
//!     It packs a `scalefac_compress` number (9 bits) that is split into four bit widths
//!     `slen[0..3]` and chooses one of six block-number tables of band counts.
//!     A worked example:
//!     for `scalefac_compress = 499` (in the 400..499 range),
//!     subtracting 400 gives 99,
//!     whose quarters are `4, 4, 3, 0`:
//!     the first two scalefactor groups use 4 bits per band,
//!     the third uses 3 bits,
//!     and the fourth is empty.
//!     The chosen block number is 1,
//!     whose long-block counts are six, five, seven and three bands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const BITRATE_V1_L3: readonly number[];
//! export const SAMPLE_RATE: readonly number[];
//! export function sfb_long_offsets(sampleRate: number): Uint16Array;
//! export function sfb_short_offsets(sampleRate: number): Uint16Array;
//! export function lsf_scale_params(compress: number, blocktype: number): [Uint8Array, Uint8Array];
//! ```

/// What:
///     `BITRATE_V1_L3` maps the header's 4-bit `bitrate_index` to the bitrate in kbit/s for MPEG-1 Layer III.
///     `u32` (a 32-bit unsigned integer,
///     siblings `u8`,
///     `u16` and `i32`) is used because
///     the header stores the bitrate in a `u32` and multiplies it by 1000 to get bits per second.
///     The array is fixed at 16 entries because the header field has 16 values.
/// Why:
///     The frame length in bytes is derived from the bitrate and sample rate,
///     so a wrong entry makes the decoder slice the frame at the wrong byte.
///     Index 0 means free format (not accepted by this decoder) and 15 is reserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITRATE_V1_L3 = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0];
/// ```
pub const BITRATE_V1_L3: [u32; 16] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];

/// What:
///     `BITRATE_V2_L3` maps the header's 4-bit `bitrate_index` to kbit/s for MPEG-2 and MPEG-2.5 Layer III,
///     whose lower bitrates start at 8 kbit/s.
///     `u32` (siblings `u8`,
///     `u16`,
///     `i32`) matches the header's bitrate field and the multiplication by 1000.
/// Why:
///     MPEG-2 and MPEG-2.5 use a different bitrate table from MPEG-1;
///     reading the MPEG-1 table would make every 22 kHz stream's frame size wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITRATE_V2_L3 = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0];
/// ```
pub const BITRATE_V2_L3: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];

/// What:
///     `SAMPLE_RATE` maps the header's 2-bit `samplerate_index` to the MPEG-1 base sample rate in Hz:
///     44100,
///     48000 or 32000;
///     index 3 is reserved and holds 0.
///     `u32` (siblings `u16` and `i32`) matches the `sample_rate` field callers store and divide by.
/// Why:
///     MPEG-2 halves these rates and MPEG-2.5 quarters them,
///     so this one array feeds every sample-rate lookup and both the frame duration
///     and the scalefactor-band choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_RATE = [44100, 48000, 32000, 0];
/// ```
pub const SAMPLE_RATE: [u32; 4] = [44100, 48000, 32000, 0];

/// What:
///     `SCALEFAC_COMPRESS_V1` maps the 4-bit MPEG-1 `scalefac_compress` field to a pair
///     of bit widths `(slen1, slen2)`.
///     Each `u8` (an 8-bit unsigned integer,
///     siblings `u16`,
///     `u32`,
///     `i32`) holds a width of at most 4 bits,
///     so it uses the smallest unsigned type.
///     The 16-element array matches the 4-bit field,
///     and each pair is a two-element tuple.
/// Why:
///     Every scalefactor band's volume is sent as a `slen1`- or `slen2`-bit number;
///     if the decoder reads the wrong width it consumes the wrong number of bits and
///     all following side information and audio are misread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCALEFAC_COMPRESS_V1: readonly (readonly [number, number])[] = [
///   [0, 0], [0, 1], /* ... */ [4, 2], [4, 3],
/// ];
/// ```
pub const SCALEFAC_COMPRESS_V1: [(u8, u8); 16] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (0, 3),
    (3, 0),
    (1, 1),
    (1, 2),
    (1, 3),
    (2, 1),
    (2, 2),
    (2, 3),
    (3, 1),
    (3, 2),
    (3, 3),
    (4, 2),
    (4, 3),
];

/// What:
///     `SFB_OFFSET_LONG_V1` holds the MPEG-1 long-block scalefactor-band boundaries
///     for the three MPEG-1 sample rates:
///     one row per sample rate (index 0 = 44100,
///     1 = 48000,
///     2 = 32000 Hz),
///     each row a cumulative list of 23 line offsets (22 bands plus the final line 576).
///     The outer array is fixed at 3 rows and each row at 23 `u16` offsets
///     (16-bit unsigned integers,
///     siblings `u8` too small for 576 and `u32` wider than needed).
/// Why:
///     Requantization,
///     region derivation and stereo band maps all ask which band a spectral line belongs to,
///     and every band has one billed volume;
///     the wrong row changes the loudness balance between frequencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_LONG_V1: readonly (readonly number[])[] = [
///   [0, 4, 8, 12, 16, 20, 24, 30, /* ... */ 418, 576], // 44100 Hz
///   [0, 4, 8, 12, 16, 20, 24, 30, /* ... */ 384, 576], // 48000 Hz
///   [0, 4, 8, 12, 16, 20, 24, 30, /* ... */ 550, 576], // 32000 Hz
/// ];
/// ```
pub const SFB_OFFSET_LONG_V1: [[u16; 23]; 3] = [
    // 44100 Hz
    [
        0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 52, 62, 74, 90, 110, 134, 162, 196, 238, 288, 342,
        418, 576,
    ],
    // 48000 Hz
    [
        0, 4, 8, 12, 16, 20, 24, 30, 36, 42, 50, 60, 72, 88, 106, 128, 156, 190, 230, 276, 330,
        384, 576,
    ],
    // 32000 Hz
    [
        0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 54, 66, 82, 102, 126, 156, 194, 240, 296, 364, 448,
        550, 576,
    ],
];

/// What:
///     `SFB_OFFSET_SHORT_V1` holds the MPEG-1 short-block band boundaries per window:
///     three rows by sample rate (44100,
///     48000,
///     32000 Hz),
///     each row a cumulative list of 14 line offsets (13 bands plus final 192).
///     The 14 `u16`s per row (siblings `u8`,
///     `u32`) hold values up to 192;
///     the fixed shape matches the standard's table.
/// Why:
///     A short block splits a granule into three windows of 192 lines,
///     and each window has its own 13 bands;
///     the reorder step uses these boundaries to interleave the three windows into subband order,
///     so a wrong table places whole frequency ranges in the wrong time slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_SHORT_V1 = [
///   [0, 4, 8, 12, 16, 22, 30, 40, 52, 66, 84, 106, 136, 192], // 44100 Hz
///   [0, 4, 8, 12, 16, 22, 28, 38, 50, 64, 80, 100, 126, 192], // 48000 Hz
///   [0, 4, 8, 12, 16, 22, 30, 42, 58, 78, 104, 138, 180, 192], // 32000 Hz
/// ];
/// ```
pub const SFB_OFFSET_SHORT_V1: [[u16; 14]; 3] = [
    // 44100 Hz
    [0, 4, 8, 12, 16, 22, 30, 40, 52, 66, 84, 106, 136, 192],
    // 48000 Hz
    [0, 4, 8, 12, 16, 22, 28, 38, 50, 64, 80, 100, 126, 192],
    // 32000 Hz
    [0, 4, 8, 12, 16, 22, 30, 42, 58, 78, 104, 138, 180, 192],
];

/// What:
///     `SFB_OFFSET_LONG_V2` holds the long-block band boundaries for MPEG-2 LSF:
///     rows are indexed 0 = 22050,
///     1 = 24000,
///     2 = 16000 Hz,
///     each row 23 `u16` offsets (22 bands plus 576).
///     (The 22050 and 16000 Hz rows are identical in the standard:
///     both start with six-line bands,
///     and the 16000 Hz band ends happen to fall on the same line counts.)
/// Why:
///     Half-rate MPEG-2 streams have half as many frequency bins per hertz as MPEG-1,
///     so they need their own wider band table;
///     using the MPEG-1 table would give the wrong band every line above the first four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_LONG_V2 = [
///   [0, 6, 12, /* ... */ 522, 576], // 22050 Hz
///   [0, 6, 12, /* ... */ 540, 576], // 24000 Hz
///   [0, 6, 12, /* ... */ 522, 576], // 16000 Hz
/// ];
/// ```
pub const SFB_OFFSET_LONG_V2: [[u16; 23]; 3] = [
    // 22050 Hz
    [
        0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464,
        522, 576,
    ],
    // 24000 Hz
    [
        0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 114, 136, 162, 194, 232, 278, 332, 394, 464,
        540, 576,
    ],
    // 16000 Hz
    [
        0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464,
        522, 576,
    ],
];

/// What:
///     `SFB_OFFSET_SHORT_V2` holds the MPEG-2 LSF short-block band boundaries per window:
///     three rows by sample rate (22050,
///     24000,
///     16000 Hz),
///     each 14 `u16` offsets covering the 192 lines of one window in 13 bands.
/// Why:
///     As with the MPEG-1 short table,
///     these boundaries drive the reorder of three short windows into the transform's input,
///     and the LSF bands differ from MPEG-1
///     because each frequency bin is twice as wide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_SHORT_V2 = [
///   [0, 4, 8, 12, 18, 24, /* ... */ 132, 174, 192], // 22050 Hz
///   [0, 4, 8, 12, 18, 26, /* ... */ 136, 180, 192], // 24000 Hz
///   [0, 4, 8, 12, 18, 26, /* ... */ 134, 174, 192], // 16000 Hz
/// ];
/// ```
pub const SFB_OFFSET_SHORT_V2: [[u16; 14]; 3] = [
    // 22050 Hz
    [0, 4, 8, 12, 18, 24, 32, 42, 56, 74, 100, 132, 174, 192],
    // 24000 Hz
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 136, 180, 192],
    // 16000 Hz
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 134, 174, 192],
];

/// What:
///     `SFB_OFFSET_LONG_V25_8000` is the long-block band boundary row for the MPEG-2.5 8000 Hz extension:
///     23 `u16` offsets covering 22 bands up to line 576.
///     Its last bands are only two lines wide (`566, 568, 570, ...`) because at
///     8 kHz the top frequencies are packed into very narrow bands.
/// Why:
///     MPEG-2.5 at 8 kHz is treated by reference decoders with its own band grid;
///     the 22050 Hz grid would put too many lines into the high bands and distort them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_LONG_V25_8000 = [0, 12, 24, /* ... */ 566, 568, 570, 572, 574, 576];
/// ```
pub const SFB_OFFSET_LONG_V25_8000: [u16; 23] = [
    0, 12, 24, 36, 48, 60, 72, 88, 108, 132, 160, 192, 232, 280, 336, 400, 476, 566, 568, 570, 572,
    574, 576,
];

/// What:
///     `SFB_OFFSET_SHORT_V25_8000` is the short-block band boundary row for the MPEG-2.5 8000 Hz extension:
///     14 `u16` offsets per window up to line 192,
///     with several two-line bands at the top.
/// Why:
///     It matches the eight-kilohertz long grid for short blocks;
///     reordering short windows with this row keeps the top bands in their own slots
///     instead of mixing them into wider bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_OFFSET_SHORT_V25_8000 = [0, 8, 16, 24, 36, 52, /* ... */ 164, 166, 192];
/// ```
pub const SFB_OFFSET_SHORT_V25_8000: [u16; 14] =
    [0, 8, 16, 24, 36, 52, 72, 96, 124, 160, 162, 164, 166, 192];

/// What:
///     `sfb_long_offsets` selects the long-block band boundary row for a sample rate
///     and returns a borrowed `'static` reference to it (`&'static [u16; 23]` lives for the whole program;
///     its siblings would be a copied array or a `Vec<u16>`).
/// Why:
///     Callers only read the offsets and ask once per granule,
///     so returning a reference to the constant table avoids copying 23 numbers each time.
///     A worked example:
///     `sfb_long_offsets(44100)[1]` is 4,
///     so band 0 contains lines 0..3 and band 1 starts at line 4;
///     `sfb_long_offsets(22050)[1]` is 6,
///     so band 0 contains lines 0..5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfb_long_offsets(sampleRate: number): Uint16Array {
///   switch (sampleRate) {
///     case 48000: return SFB_OFFSET_LONG_V1[1];
///     /* ... */
///     default: return SFB_OFFSET_LONG_V1[0];
///   }
/// }
/// ```
#[must_use]
pub fn sfb_long_offsets(sample_rate: u32) -> &'static [u16; 23] {
    // What:     `match sample_rate` compares the 32-bit rate against the nine supported
    //           values and returns the matching constant row; the `_` arm catches 44100 Hz
    //           and any other value.
    // Why:      One table drives every caller, and returning the row directly is a pointer
    //           copy with no allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (sampleRate) { case 48000: return ...; default: return ...; }
    // ```
    match sample_rate {
        48000 => return &SFB_OFFSET_LONG_V1[1],
        32000 => return &SFB_OFFSET_LONG_V1[2],
        // What:     MPEG-2, and MPEG-2.5 11025/12000 which reference decoders give
        //           the same 22050 long grid (not the 24000 grid, despite 12000 being
        //           near 24000: 11025/12000 are the low-rate family).
        // Why:      This matches minimp3's sample-rate index mapping and the standard's
        //           MPEG-2 LSF tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 22050: case 11025: case 12000: return SFB_OFFSET_LONG_V2[0];
        // ```
        22050 | 11025 | 12000 => return &SFB_OFFSET_LONG_V2[0],
        24000 => return &SFB_OFFSET_LONG_V2[1],
        16000 => return &SFB_OFFSET_LONG_V2[2],
        // What:     MPEG-2.5 8000 Hz has its own narrow-top bands.
        // Why:      It is the only rate whose 576 lines are so wide near the top that
        //           two-line bands are needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 8000: return SFB_OFFSET_LONG_V25_8000;
        // ```
        8000 => return &SFB_OFFSET_LONG_V25_8000,
        // What:     44100 Hz and any unexpected rate fall back to the 44100 Hz table.
        // Why:      `FrameHeader::parse` rejects other rates before decoding, so the
        //           fallback only keeps this function total and deterministic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return SFB_OFFSET_LONG_V1[0];
        // ```
        _ => return &SFB_OFFSET_LONG_V1[0],
    }
}

/// What:
///     `sfb_short_offsets` selects the short-block band boundary row for a sample rate
///     and returns a borrowed `'static [u16; 14]` reference (siblings:
///     copied array,
///     `Vec<u16>`).
/// Why:
///     The short-block reorder and intensity-stereo band maps need one of 14 offsets per window;
///     returning a reference to the constant row avoids a copy per call.
///     A worked example:
///     at 44100 Hz band 0 is lines 0..3 of each of the three windows,
///     while at 22050 Hz band 5 starts at line 24 rather than 22.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfb_short_offsets(sampleRate: number): Uint16Array { /* switch on rate */ }
/// ```
#[must_use]
pub fn sfb_short_offsets(sample_rate: u32) -> &'static [u16; 14] {
    // What:     `match sample_rate` chooses the MPEG-1, MPEG-2 LSF or MPEG-2.5 8 kHz
    //           short row; each arm returns a reference to a constant.
    // Why:      Splitting MPEG-1 and MPEG-2 rows by rate is what makes short-block reorder
    //           place each band's lines in the right slots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (sampleRate) { /* return the matching row */ }
    // ```
    match sample_rate {
        48000 => return &SFB_OFFSET_SHORT_V1[1],
        32000 => return &SFB_OFFSET_SHORT_V1[2],
        22050 => return &SFB_OFFSET_SHORT_V2[0],
        24000 => return &SFB_OFFSET_SHORT_V2[1],
        // What:     MPEG-2.5 11025/12000 share the 16000 Hz short grid (reference decoders'
        //           index 0), even though their long blocks use the 22050 grid.
        // Why:      This asymmetry is the table mapping minimp3 and the standard use;
        //           reusing the 22050/24000 short grids here would move lines between bands
        //           on the narrow top bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 16000: case 11025: case 12000: return SFB_OFFSET_SHORT_V2[2];
        // ```
        16000 | 11025 | 12000 => return &SFB_OFFSET_SHORT_V2[2],
        8000 => return &SFB_OFFSET_SHORT_V25_8000,
        // What:     44100 Hz and any unexpected rate fall back to the 44100 Hz short row.
        // Why:      Valid streams always match an earlier arm; the fallback keeps the
        //           function total without an error path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return SFB_OFFSET_SHORT_V1[0];
        // ```
        _ => return &SFB_OFFSET_SHORT_V1[0],
    }
}

/// What:
///     `PRETAB` is the preflag boost table:
///     for each long-block band 0..21,
///     the amount added to its scalefactor when the frame's `preflag` bit is set.
///     The values are `u8` (8-bit unsigned integers;
///     siblings `u16`,
///     `u32`,
///     `i32`) because each is at most 3,
///     and the 22 entries match the 22 long bands.
/// Why:
///     `preflag` lets the encoder boost the high-frequency bands to model a listener's tone masking;
///     adding these numbers raises those bands' volumes by whole scalefactor steps,
///     so a missing table entry would make quiet high frequencies too loud or too quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRETAB = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 3, 2, 0];
/// ```
pub const PRETAB: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 3, 2, 0,
];

/// What:
///     `NR_OF_SFB_BLOCK` is the MPEG-2 LSF band-count table,
///     indexed `[blocknumber][blocktype][group]`:
///     six block-number rows (three non-intensity,
///     three intensity),
///     three block types (0 = long,
///     1 = short,
///     2 = mixed),
///     and four per-group counts that are `u8` (siblings `u16`,
///     `u32`) because each count is at most 18.
/// Why:
///     A `scalefac_compress` value selects one of these rows to say how many
///     scalefactor bands each of the four bit-width groups covers;
///     the parser then reads exactly that many fields,
///     so a wrong count shifts every following bit in the granule's side information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_OF_SFB_BLOCK: number[][][] = [
///   [[6, 5, 5, 5], [9, 9, 9, 9], [6, 9, 9, 9]],
///   /* ... five more blocknumber rows ... */
/// ];
/// ```
pub const NR_OF_SFB_BLOCK: [[[u8; 4]; 3]; 6] = [
    [[6, 5, 5, 5], [9, 9, 9, 9], [6, 9, 9, 9]],
    [[6, 5, 7, 3], [9, 9, 12, 6], [6, 9, 12, 6]],
    [[11, 10, 0, 0], [18, 18, 0, 0], [15, 18, 0, 0]],
    [[7, 7, 7, 0], [12, 12, 12, 0], [6, 15, 12, 0]],
    [[6, 6, 6, 3], [12, 9, 9, 6], [6, 12, 9, 6]],
    [[8, 8, 5, 0], [15, 12, 9, 0], [6, 18, 9, 0]],
];

/// What:
///     `lsf_scale_params` turns the MPEG-2 non-intensity `scalefac_compress` number (up to 511)
///     and a block type (0 long,
///     1 short,
///     2 mixed) into `(slen, nr)`:
///     the four bit widths for the four scalefactor groups and the band counts for those groups,
///     both as `[u8; 4]` arrays (8-bit unsigned integers;
///     siblings `u16`,
///     `u32`,
///     `i32`,
///     chosen because the widths and counts are below 32).
///     The tuple return is used because the pair travels together through the parser.
///     It takes the inputs as `u16` values because the side information reads 9-bit fields
///     into that width (siblings `u8` too short for 9 bits,
///     `u32` wider than needed).
/// Why:
///     The MPEG-2 scalefactor syntax packs three different tables into one number;
///     this function decodes the number into the widths and counts the bit reader needs.
///     A worked example:
///     `lsf_scale_params(499, 0)` returns slen `[4, 4, 3, 0]` and `nr` `[6, 5, 7, 3]`,
///     meaning groups of 6 bands with 4-bit scalefactors,
///     5 bands with 4-bit,
///     7 with 3-bit,
///     and no fourth group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lsf_scale_params(compress: number, blocktype: number): [number[], number[]] {
///   if (compress < 400) return [pack(compress), NR_OF_SFB_BLOCK[0][blocktype]];
///   if (compress < 500) return [pack400(compress - 400), NR_OF_SFB_BLOCK[1][blocktype]];
///   return [pack500(compress - 500), NR_OF_SFB_BLOCK[2][blocktype]];
/// }
/// ```
#[must_use]
pub fn lsf_scale_params(
    scalefac_compress: u16,
    blocktype: usize,
) -> ([u8; 4], [u8; 4]) {
    // What:     `u32::from(scalefac_compress)` widens the 9-bit field to 32 bits so the
    //           shifts and divisions below stay in one unsigned type (siblings `u16` would
    //           hold the value too, but the intermediate products are easier to read in `u32`;
    //           `u64` would be wider than needed).
    // Why:      The MPEG-1 scalefactor numbers are read as 9 bits for MPEG-2, and the
    //           decomposition below uses 32-bit arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sfc = compress;
    // ```
    let sfc = u32::from(scalefac_compress);
    // What:     Each `if` arm decodes one of the three MPEG-2 scalefactor ranges:
    //           0..399 gives four groups of 2-bit..5-bit widths and block number 0;
    //           400..499 gives three groups and block number 1;
    //           500..511 gives two groups and block number 2.
    //           Every width is a small integer so the array is inferred as `[i32; 4]`
    //           in the arithmetic and converted to `u8` at the return.
    // Why:      The same `scalefac_compress` field means different partitions depending on
    //           its range; this is the 13818-3 section 2.4.3.4 decomposition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let slen: number[];
    // let blocknumber: number;
    // if (sfc < 400) { ... } else if (sfc < 500) { ... } else { ... }
    // ```
    let (slen, blocknumber) = if sfc < 400 {
        // What:     `sfc >> 4` holds the first two widths packed as `5 * a + b`;
        //           the low nibble holds the last two packed as `4 * c + d`.
        // Why:      This is how the 4-bit field pairs are packed in the standard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [Math.floor((sfc >> 4) / 5), (sfc >> 4) % 5, (sfc % 16) >> 2, sfc % 4]
        // ```
        (
            [(sfc >> 4) / 5, (sfc >> 4) % 5, (sfc % 16) >> 2, sfc % 4],
            0,
        )
    } else if sfc < 500 {
        // What:     For the 400..499 range, subtracting 400 leaves a 2-bit pair
        //           `(s >> 2) / 5` and `% 5`, then a third width `s % 4`, and the fourth is 0.
        // Why:      The middle table has only three nonzero groups.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = sfc - 400;
        // [[Math.floor((s >> 2) / 5), (s >> 2) % 5, s % 4, 0], 1]
        // ```
        let s = sfc - 400;
        ([(s >> 2) / 5, (s >> 2) % 5, s % 4, 0], 1)
    } else {
        // What:     For 500..511, subtracting 500 leaves a base-3 encoding of two widths,
        //           the last two groups empty.
        // Why:      The third table has only two nonzero groups.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = sfc - 500;
        // [[Math.floor(s / 3), s % 3, 0, 0], 2]
        // ```
        let s = sfc - 500;
        ([s / 3, s % 3, 0, 0], 2)
    };
    // What:     `NR_OF_SFB_BLOCK[blocknumber][blocktype]` picks the band-count row for
    //           the chosen block number and block type; the expression copies its `[u8; 4]`
    //           value.
    // Why:      The bit reader needs the counts beside the widths to know how many
    //           fields to read in each group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nr = NR_OF_SFB_BLOCK[blocknumber][blocktype];
    // ```
    let nr = NR_OF_SFB_BLOCK[blocknumber][blocktype];
    // What:     The tail expression converts each inferred integer width to `u8` and
    //           returns the pair `(slen, nr)`; no semicolon means it is the return value.
    // Why:      The parser stores widths and counts in byte-sized arrays,
    //           and these values fit in a byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [Uint8Array.from(slen), nr];
    // ```
    return (
        [slen[0] as u8, slen[1] as u8, slen[2] as u8, slen[3] as u8],
        nr,
    );
}

/// What:
///     `lsf_scale_params_intensity` is the right-channel variant of
///     [`lsf_scale_params`] for MPEG-2 intensity stereo (ISO 13818-3 2.4.3.2):
///     it shifts `scalefac_compress` right by one bit to drop the `intensity_scale` LSB (the panning bit,
///     read separately),
///     then looks up the intensity block numbers 3,
///     4 or 5 in [`NR_OF_SFB_BLOCK`],
///     returning `(slen, nr)` as two four-byte arrays.
/// Why:
///     An intensity-coded right channel sends its scalefactors with a different packing from the left channel;
///     using the left table would read the wrong number of bits
///     and make the stereo image wrong or the rest of the frame unreadable.
///     A worked example:
///     for `scalefac_compress = 100`,
///     the shifted value is 50,
///     which falls in the first intensity range and gives slen `[1, 2, 2, 0]`
///     and block number 3 (long-block counts `[7, 7, 7, 0]`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lsf_scale_params_intensity(compress: number, blocktype: number): [number[], number[]] {
///   const isc = compress >> 1;
///   if (isc < 180) return [int0(isc), NR_OF_SFB_BLOCK[3][blocktype]];
///   if (isc < 244) return [int1(isc - 180), NR_OF_SFB_BLOCK[4][blocktype]];
///   return [int2(isc - 244), NR_OF_SFB_BLOCK[5][blocktype]];
/// }
/// ```
#[must_use]
pub fn lsf_scale_params_intensity(
    scalefac_compress: u16,
    blocktype: usize,
) -> ([u8; 4], [u8; 4]) {
    // What:     `u32::from(scalefac_compress) >> 1` drops the intensity panning bit
    //           and widens the remaining value to 32 bits for the divisions below.
    // Why:      The panning bit belongs to the stereo panner, not the scalefactor widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isc = compress >> 1;
    // ```
    let isc = u32::from(scalefac_compress >> 1);
    // What:     The three ranges of `isc` select the intensity block number (3, 4 or 5)
    //           and its width packing: under 180 packs four widths as cut-up base 36,
    //           180..243 packs three widths in base 64, and 244 and up packs two widths in base 3.
    // Why:      These are the intensity scalefactor partitions of ISO 13818-3.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isc < 180) ... else if (isc < 244) ... else ...
    // ```
    let (slen, blocknumber) = if isc < 180 {
        // What:     `isc / 36`, `(isc % 36) / 6`, `(isc % 36) % 6` unpack a base-36,
        //           base-6, base-6 three-width number, fourth width 0.
        // Why:      First intensity range, block number 3.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [Math.floor(isc / 36), Math.floor((isc % 36) / 6), (isc % 36) % 6, 0]
        // ```
        ([isc / 36, (isc % 36) / 6, (isc % 36) % 6, 0], 3)
    } else if isc < 244 {
        // What:     Subtracting 180 leaves values under 64; `(s % 64) >> 4`,
        //           `(s % 16) >> 2`, `s % 4` are three base-4/base-16 widths, fourth 0.
        // Why:      Second intensity range, block number 4.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = isc - 180;
        // [(s % 64) >> 4, (s % 16) >> 2, s % 4, 0]
        // ```
        let s = isc - 180;
        ([(s % 64) >> 4, (s % 16) >> 2, s % 4, 0], 4)
    } else {
        // What:     Subtracting 244 leaves a base-3 pair for the two remaining widths, last two 0.
        // Why:      Third intensity range, block number 5.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = isc - 244;
        // [Math.floor(s / 3), s % 3, 0, 0]
        // ```
        let s = isc - 244;
        ([s / 3, s % 3, 0, 0], 5)
    };
    // What:     The tail expression returns the converted widths and the band-count row
    //           for this block number and block type.
    // Why:      The parser needs both to read the right channel's scalefactors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [Uint8Array.from(slen), NR_OF_SFB_BLOCK[blocknumber][blocktype]];
    // ```
    return (
        [slen[0] as u8, slen[1] as u8, slen[2] as u8, slen[3] as u8],
        NR_OF_SFB_BLOCK[blocknumber][blocktype],
    );
}

/// What:
///     `tests` is the sidecar module holding the table-structure unit tests.
/// Why:
///     The repository rule `rust/tests-in-sidecars` keeps test code out of the shipped file,
///     and the sidecar remains a child module so it can read the private-free constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './tables_tests.ts';
/// ```
#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;

// The 512-tap polyphase synthesis window `D[i]` (ISO 11172-3 Table 3-B.3) is the
// canonical ISO data generated into `decode/synth_window.rs`, where the transform
// reads it; it is not kept in this file.
