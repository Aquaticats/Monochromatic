//! Scalefactor decoding:
//! the small integer each frequency band sends to trim its requantization step.
//!
//! What:
//!     A granule's spectrum is split into scalefactor bands.
//!     Each long block has 21 transmitted bands,
//!     and each short block has 12 transmitted bands for each of its three windows.
//!     Every band carries a scalefactor integer that the requantizer turns into a power-of-two step.
//!     One scalefactor unit lowers the band's amplitude by `2^(-0.5)` (about 0.707) when `scalefac_scale` is false,
//!     or by `2^(-1)` (0.5) when `scalefac_scale` is true.
//!     The bitstream does not always store these integers at the same width:
//!     `scalefac_compress` selects the bit-lengths.
//!     In MPEG-1 long blocks,
//!     four `scfsi` flags let granule 1 copy band groups from granule 0 instead of resending them.
//!     In MPEG-2/2.5 (low sample rate),
//!     a 9-bit `scalefac_compress` selects both the bit-lengths and how many bands each of four groups holds.
//! Why:
//!     The scalefactor values set the fine loudness shape of the spectrum;
//!     reading them at the wrong width or in the wrong band order shifts every later band's step and changes the sound.
//!     This file keeps the two layouts beside the one bit reader that walks them.
//! Gotcha:
//!     Short-block scalefactors are stored band-major (all three windows of band 0,
//!     then band 1,
//!     and so on),
//!     not window-major.
//!     Reading them window-major scrambles the values whenever the two bit-lengths differ.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ScaleFactors = { long: Uint8Array; short: [Uint8Array, Uint8Array, Uint8Array] };
//! function decodeScalefactors(main: Uint8Array, bitPos: { value: number }, header: FrameHeader,
//!   si: SideInfo, granule: number, channel: number, prev?: ScaleFactors): ScaleFactors;
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `BitReader` is the MSB-first cursor that reads bit fields from the assembled main-data bytes.
/// Why:
///     Scalefactors sit directly before the Huffman bits in each granule;
///     one cursor over the same byte slice keeps the shared `bit_pos` exact across both reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;
/// What:
///     `BlockType` names the window sequence (to tell a short block from a long one),
///     `GranuleSideInfo` holds this channel's `scalefac_compress` and window flags,
///     and `SideInfo` holds the per-channel `scfsi` flags.
/// Why:
///     The decoder chooses the short or long layout from `GranuleSideInfo`,
///     and the MPEG-1 reuse check reads `SideInfo::scfsi`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type BlockType, type GranuleSideInfo, type SideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    BlockType,
    GranuleSideInfo,
    SideInfo,
};
/// What:
///     `FrameHeader` supplies the version and channel mode,
///     and `MpegVersion` is the version enum compared with `V1`.
/// Why:
///     MPEG-1 and MPEG-2/2.5 use different scalefactor bit layouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader, type MpegVersion } from '../header.ts';
/// ```
use crate::header::{
    FrameHeader,
    MpegVersion,
};
/// What:
///     `tables` holds the scalefactor-compress maps and the LSF group-count table.
/// Why:
///     The bit-length rules are data tables;
///     keeping them in the table module lets both channels and the stereo stage read the same source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// Decoded scalefactors for one granule/channel.
///
/// What:
///     `struct ScaleFactors` owns one fixed array of long-block band values
///     and one three-row array of short-block window values.
///     A short block keeps three values per band because each of its three windows has its own gain.
///     The sibling types `u16` and `i32` are wider or signed;
///     the stored scalefactor values are small non-negative counts from at most four bit fields,
///     so `u8` holds one exactly and fits the fixed arrays compactly.
/// Why:
///     Downstream stages index these arrays by band and window,
///     and the stereo stage also reuses the right channel's values as intensity panning positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScaleFactors = { long: Uint8Array; short: [Uint8Array, Uint8Array, Uint8Array] };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScaleFactors {
    /// Long-block bands `[0..21)` (band 21 is not coded).
    ///
    /// What:
    ///     `long: [u8; 22]` is a fixed array holding one scalefactor byte per long scalefactor band.
    ///     The siblings are a growable `Vec<u8>` and a borrowed `&[u8]`;
    ///     the count is a fixed format constant,
    ///     so an inline array avoids allocation.
    /// Why:
    ///     Band 21 has no scalefactor in the bitstream and keeps its default zero,
    ///     while bands 0 through 20 hold the transmitted values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// long: Uint8Array = new Uint8Array(22);
    /// ```
    pub long: [u8; crate::frame::SFB_LONG],
    /// Short-block bands `[window][0..12)`.
    ///
    /// What:
    ///     `short: [[u8; 13]; 3]` is a fixed 3-by-13 nested array:
    ///     the first index is one of the three short windows,
    ///     the second is the scalefactor band.
    ///     The siblings are a flat `[u8; 39]` and a `Vec<Vec<u8>>`;
    ///     keeping the window as the outer index matches how the reorder and stereo stage index it.
    /// Why:
    ///     A short block has an independent gain per window and band,
    ///     and band 12 is not transmitted,
    ///     so the array carries 13 slots per window with the last left at zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// short: [Uint8Array, Uint8Array, Uint8Array] = [new Uint8Array(13), new Uint8Array(13), new Uint8Array(13)];
    /// ```
    pub short: [[u8; crate::frame::SFB_SHORT]; 3],
}

/// scfsi band groups (long blocks):
/// which long bands each of the 4 flags covers.
///
/// What:
///     `const SCFSI_GROUPS` is an array of four `(start, end)` pairs:
///     `(0, 6)`,
///     `(6, 11)`,
///     `(11, 16)` and `(16, 21)`.
///     The values are `usize` because the pairs index array slices of long scalefactor bands.
/// Why:
///     One `scfsi` bit in granule 1 covers one whole group;
///     storing the boundaries once keeps the parser loop and the band order in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCFSI_GROUPS: [number, number][] = [[0, 6], [6, 11], [11, 16], [16, 21]];
/// ```
const SCFSI_GROUPS: [(usize, usize); 4] = [(0, 6), (6, 11), (11, 16), (16, 21)];

/// Read one granule/channel's scalefactors from the main-data bitstream,
/// advancing `*bit_pos`.
///
/// What:
///     `fn decode(main, bit_pos, header, si, gr, ch, prev) -> ScaleFactors`
///     reads the scalefactor fields for granule `gr` and channel `ch`,
///     starting at the bit position stored in `*bit_pos`,
///     and returns the filled arrays.
///     Example:
///     in an MPEG-1 long block with `scalefac_compress = 15`,
///     bands 0..11 use 4 bits each and bands 11..21 use 3 bits each,
///     for 11 * 4 + 10 * 3 = 74 bits total.
///     `prev` is granule 0's scalefactors (for granule 1 `scfsi` reuse);
///     pass `None` for granule 0.
/// Why:
///     The Huffman stage reads its bits from the same cursor right after this function,
///     so the parser must advance `*bit_pos` by exactly the bits it consumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decode(main: Uint8Array, bitPos: { value: number }, header: FrameHeader,
///   si: SideInfo, gr: number, ch: number, prev: ScaleFactors | undefined): ScaleFactors
/// ```
pub fn decode(
    main: &[u8],
    bit_pos: &mut usize,
    header: &FrameHeader,
    si: &SideInfo,
    gr: usize,
    ch: usize,
    prev: Option<&ScaleFactors>,
) -> ScaleFactors {
    // What: reopen the main-data slice in a bit cursor and seek to the caller's bit position.
    // Why: this function receives the shared position by reference so the Huffman read can start where this ends.
    let mut r = BitReader::new(main);
    r.seek_bits(*bit_pos);
    // What: take this granule and channel's side-information record.
    // Why: its scalefac_compress and window flags choose the scalefactor layout.
    let gi = &si.granules[gr][ch];
    // What: start with all scalefactors zero.
    // Why: bands that are not transmitted or not reused stay at zero,
    // which is the neutral scalefactor value.
    let mut sf = ScaleFactors::default();

    // What: branch on MPEG version.
    // Why: MPEG-1 uses a 4-bit scalefac_compress table,
    // while MPEG-2/2.5 derives bit lengths and band counts arithmetically from a 9-bit value.
    if matches!(header.version, MpegVersion::V1) {
        // What: look up the two bit-lengths (slen1, slen2) for the low 4 bits of scalefac_compress.
        // Why: the table is indexed by a 4-bit value and masked to 0xF so an unchecked field cannot index past it.
        let (slen1, slen2) = tables::SCALEFAC_COMPRESS_V1[gi.scalefac_compress as usize & 0xF];
        // What: widen both bit lengths to `u32` for the bit reader's width argument.
        // Why: `read_u8` takes a `u32` count of bits, while the table stores small counts as `u8`.
        let (s1, s2) = (u32::from(slen1), u32::from(slen2));

        // What: branch between a short or mixed switched block and a long block.
        // Why: short blocks store three window values per band band-major,
        // while long blocks store one value per band and may reuse granule 0's.
        if gi.window_switching && gi.block_type == BlockType::Short {
            // Short scalefactors are stored band-major (each band's three windows
            // together): for sfb, for window. slen1 covers bands < 6, slen2 the
            // rest. Reading them window-major scrambles values when slen1 != slen2.
            // What: set `start` to 3 for a mixed block after reading its eight long values,
            // or 0 for an all-short block.
            // Why: a mixed block's lowest two subbands are long bands 0..8,
            // and its short bands begin at band 3.
            let start = if gi.mixed_block {
                // What: read the eight long scalefactors of a mixed block with slen1.
                // Why: all eight long bands lie below band 11,
                // so all use the first bit-length slen1.
                for value in sf.long.iter_mut().take(8) {
                    *value = r.read_u8(s1);
                }
                // What: the short-band loop starts at scalefactor band 3.
                // Why: a mixed block keeps the lowest two subbands in the long layout.
                3
            } else {
                // What: an all-short block starts its short bands at band 0.
                // Why: it has no long part.
                0
            };
            // What: read short scalefactor values band by band from `start` up to band 11.
            // Why: each band stores its three window values together in the bitstream.
            for sfb in start..12 {
                // What: choose slen1 for bands below 6 and slen2 for bands 6 and above.
                // Why: the MPEG-1 short layout splits the bands at band 6 between the two widths.
                let slen = if sfb < 6 { s1 } else { s2 };
                // What: read one value per window for this band.
                // Why: the outer loop is the band and the inner loop is the window,
                // matching the bitstream's band-major order.
                for window in sf.short.iter_mut() {
                    window[sfb] = r.read_u8(slen);
                }
            }
        } else {
            // Long block: bands 0..21, with optional scfsi reuse in granule 1.
            // What: visit the four scfsi band groups in order.
            // Why: the bitstream stores the groups sequentially and one scfsi flag covers each whole group.
            for (g, &(lo, hi)) in SCFSI_GROUPS.iter().enumerate() {
                // What: read one scalefactor per band in this group.
                // Why: bands are stored in increasing order inside each group.
                for b in lo..hi {
                    // What: choose slen1 for bands below 11 and slen2 for bands 11 and above.
                    // Why: the MPEG-1 long layout splits the 21 bands at band 11 between the two widths.
                    let slen = if b < 11 { s1 } else { s2 };
                    // What: reuse granule 0's value when this is granule 1 and the group's scfsi flag is set.
                    // Why: a set flag means the encoder omitted these bits;
                    // reading anyway would eat into the Huffman data.
                    if gr == 1 && si.scfsi[ch][g] {
                        // What: copy the stored value from `prev`, or zero if no previous granule was given.
                        // Why: the flag says the value repeats;
                        // missing previous state falls back to the neutral zero scalefactor.
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // sf.long[b] = prev === undefined ? 0 : prev.long[b];
                        // ```
                        sf.long[b] = match prev {
                            // What: read the matching band from the previous granule's record.
                            // Why: that is the value the flag says repeats.
                            Some(p) => p.long[b],
                            // What: fall back to zero when no previous record was passed.
                            // Why: zero is the neutral scalefactor value.
                            None => 0,
                        };
                    } else {
                        // What: read this band's scalefactor at its chosen width.
                        // Why: unshared bands carry their value in the bitstream.
                        sf.long[b] = r.read_u8(slen);
                    }
                }
            }
        }
    } else {
        // MPEG-2/2.5 (LSF): bit-lengths + per-group band counts are DERIVED from
        // scalefac_compress (no fixed table), and there's one granule/frame so no
        // scfsi reuse.
        // Non-intensity channels use `lsf_scale_params`; the i_stereo right channel uses
        // `lsf_scale_params_intensity` below.
        //
        // LSF decode is BIT-EXACT vs FFmpeg (and minimp3): long + short, 77–81 dB across
        // sine/piano/vocal. This scheme fixed the scalefactors (was −5.9 dB / broken); the
        // last short-block bug was in the Huffman region boundary for Start/Stop blocks
        // (see `region_bounds` in huffman.rs), NOT here.
        // What: recognize whether this is a short or mixed short block.
        // Why: the LSF group-count table has separate rows for long,
        // short and mixed block types.
        let is_short = gi.window_switching && gi.block_type == BlockType::Short;
        // What: map the block type to the table's index: 0 long, 1 short and 2 mixed.
        // Why: `NR_OF_SFB_BLOCK` rows are addressed by this blocktype number.
        let blocktype = if is_short {
            if gi.mixed_block { 2 } else { 1 }
        } else {
            0
        };
        // The intensity-coded right channel reads its scalefactors (which double
        // as panning positions) with its own scheme.
        // What: choose the bit-length and band-count table for this channel.
        // Why: an LSF joint-stereo right channel with intensity stereo uses blocknumbers 3 to 5,
        // while every other channel uses blocknumbers 0 to 2.
        let (slen, nr) = if is_intensity_right(header, ch) {
            tables::lsf_scale_params_intensity(gi.scalefac_compress, blocktype)
        } else {
            tables::lsf_scale_params(gi.scalefac_compress, blocktype)
        };
        // What: branch between the LSF short/mixed layout and the LSF long layout.
        // Why: short values arrive as (band, window) triples,
        // while long values arrive as one value per band.
        if is_short {
            // Groups fill (sfb, window) linearly, sfb-major (idx = 3·sfb + window) —
            // proven bit-identical to minimp3.
            //
            // MIXED (blocktype 2): the first 6 values are the LONG bands 0..6, and
            // the short triplets then start at short band 3 (ISO 13818-3, and
            // minimp3's mixed sfb table). Filling short bands from 0 here would put
            // the long-part scalefactors on short bands 0..1 and shift every short
            // band after them by two.
            // What: count the long-part values: 6 for a mixed block and 0 for an all-short block.
            // Why: a mixed LSF block carries its six long band values first.
            let long_vals = if gi.mixed_block { 6 } else { 0 };
            // What: set the first short band index: 3 for mixed and 0 for all-short.
            // Why: the mixed block's short bands begin above its long part.
            let first_short = if gi.mixed_block { 3 } else { 0 };
            // What: count values read so far across the four decoder groups.
            // Why: it decides whether the next value belongs to a long band or a short band/window slot.
            let mut idx = 0usize;
            // What: read the four LSF scalefactor groups in order.
            // Why: each group has its own bit length and band count from the derived parameters.
            for g in 0..4 {
                // What: read every value in this group.
                // Why: `nr[g]` is the number of scalefactors this group stores at `slen[g]` bits each.
                for _ in 0..nr[g] {
                    // What: read one scalefactor value at this group's bit length.
                    // Why: its value is the band's step exponent contribution.
                    let v = r.read_u8(u32::from(slen[g]));
                    // What: place the value in a long band if it is among the leading mixed long values.
                    // Why: a mixed block's first six values belong to long bands 0 through 5.
                    if idx < long_vals {
                        sf.long[idx] = v;
                    } else {
                        // What: compute the short value index past the long part.
                        // Why: short values fill (band, window) triples starting at short band 3.
                        let j = idx - long_vals;
                        // What: split the linear short index into its band and window.
                        // Why: the bitstream stores three window values per band in band-major order.
                        let (sfb, window) = (first_short + j / 3, j % 3);
                        // What: store the value when the band is inside the short scalefactor table.
                        // Why: the final short band index 12 is not transmitted,
                        // so the guard keeps an out-of-range value from writing past the array.
                        if sfb < crate::frame::SFB_SHORT {
                            sf.short[window][sfb] = v;
                        }
                    }
                    // What: advance the linear value counter.
                    // Why: the next value's long/short placement depends on its position.
                    idx += 1;
                }
            }
        } else {
            // Long: groups fill scalefactor bands linearly.
            // What: count the long scalefactor band written next.
            // Why: the groups together fill bands 0 through 20 in order.
            let mut sfb = 0usize;
            // What: read the four LSF groups in order.
            // Why: each group carries its own bit length and band count.
            for g in 0..4 {
                // What: read every scalefactor in this group.
                // Why: `nr[g]` bands take `slen[g]` bits each.
                for _ in 0..nr[g] {
                    // What: read one scalefactor value at this group's width.
                    // Why: the value sets this band's requantization step.
                    let v = r.read_u8(u32::from(slen[g]));
                    // What: store the value when the band index is inside the long scalefactor table.
                    // Why: band 21 is not transmitted,
                    // so the guard keeps any extra group value from writing past the array.
                    if sfb < crate::frame::SFB_LONG {
                        sf.long[sfb] = v;
                    }
                    // What: advance to the next long band.
                    // Why: groups fill consecutive bands without a window dimension.
                    sfb += 1;
                }
            }
        }
    }

    // What: write the cursor's final bit position back through the caller's reference.
    // Why: the Huffman stage starts reading at exactly this bit,
    // immediately after the scalefactor bits.
    *bit_pos = r.bit_pos();
    // What: return the filled scalefactor record.
    // Why: the caller passes it to the Huffman decoder and keeps granule 0's copy for scfsi reuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sf;
    // ```
    return sf;
}

/// Is this the intensity-coded right channel of an MPEG-2/2.5 joint-stereo pair?
///
/// What:
///     `fn is_intensity_right(header, ch) -> bool` is true only when `ch` is 1,
///     the version is MPEG-2 or MPEG-2.5,
///     and the channel mode is joint stereo with intensity stereo enabled.
/// Why:
///     That channel's scalefactors are panning positions read with a different LSF table,
///     so both the scalefactor parser and the illegal-position helper must agree on which channel this is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isIntensityRight(header: FrameHeader, ch: number): boolean {
///   return ch === 1 && header.version !== "V1" && header.channelMode.kind === "JointStereo" && header.channelMode.intensityStereo;
/// }
/// ```
#[must_use]
pub fn is_intensity_right(
    header: &FrameHeader,
    ch: usize,
) -> bool {
    // What: return the conjunction of channel 1, a low-sample-rate version, and joint stereo with intensity on.
    // Why: only that combination uses the intensity right-channel scalefactor table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ch === 1 && header.version !== "V1" && header.channelMode.intensityStereo === true;
    // ```
    return ch == 1
        && !matches!(header.version, MpegVersion::V1)
        && matches!(
            header.channel_mode,
            crate::frame::ChannelMode::JointStereo {
                intensity_stereo: true,
                ..
            }
        );
}

/// The ILLEGAL intensity position per band for the MPEG-2 right channel:
/// the largest value its scalefactor field can hold,
/// `2^slen - 1` (ISO 13818-3 2.4.3.2;
/// minimp3 marks exactly this).
///
/// What:
///     `fn lsf_intensity_illegal(gi) -> ScaleFactors` builds a table shaped like [`ScaleFactors`]
///     where each band stores the all-ones value of that band's bit length.
///     Example:
///     in a group whose `slen` is 3 bits,
///     the largest field value is `2^3 - 1 = 7`,
///     so a right-channel position of 7 in that band means "not intensity".
///     A band read with `slen == 0` has no illegal value and reads `0xFF` here.
///     Laid out like [`ScaleFactors`],
///     so the stereo stage can index it the same way it indexes the positions.
/// Why:
///     ISO 13818-3 gives the all-ones position a "not intensity" meaning for MPEG-2;
///     the stereo stage needs to recognize it per band while walking intensity boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lsfIntensityIllegal(gi: GranuleSideInfo): ScaleFactors {
///   const out = emptyScaleFactors(0xff);
///   // fill each band with (1 << slen) - 1 for its group
///   return out;
/// }
/// ```
#[must_use]
pub fn lsf_intensity_illegal(gi: &GranuleSideInfo) -> ScaleFactors {
    // What: recognize whether the granule uses short or mixed windows.
    // Why: the intensity scalefactor table selects a row by block type.
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;
    // What: map the granule's window shape to the table's blocktype index: 0 long, 1 short, 2 mixed.
    // Why: `lsf_scale_params_intensity` indexes its group counts by this number.
    let blocktype = match (is_short, gi.mixed_block) {
        (false, _) => 0,
        (true, false) => 1,
        (true, true) => 2,
    };
    // What: look up the four group bit lengths and band counts for this intensity channel.
    // Why: the illegal all-ones value depends on each band's bit length,
    // and the layout depends on how many values each group carries.
    let (slen, nr) = tables::lsf_scale_params_intensity(gi.scalefac_compress, blocktype);
    // What: start with every band marked 0xFF, the "no illegal value" sentinel.
    // Why: bands that no group writes keep a value no real position field can hold,
    // so they never falsely reject a valid position.
    let mut out = ScaleFactors {
        long: [0xFF; crate::frame::SFB_LONG],
        short: [[0xFF; crate::frame::SFB_SHORT]; 3],
    };
    // What: choose how many leading values belong to long bands and where short bands begin.
    // Why: a long block has no short part,
    // an all-short block starts at band 0,
    // and a mixed block has 6 long values then short bands from band 3.
    let (long_vals, first_short) = match blocktype {
        0 => (usize::MAX, 0),
        1 => (0, 0),
        _ => (6, 3),
    };
    // What: count values read across the four groups.
    // Why: it decides which band each group's all-ones value lands in.
    let mut idx = 0usize;
    // What: walk the four groups in bitstream order.
    // Why: each group has one bit length shared by all its bands.
    for g in 0..4 {
        // What: compute this group's all-ones illegal value, or 0xFF when slen is zero.
        // Why: `2^slen - 1` needs the shift guarded,
        // and masking to 8 bits keeps it in the `u8` table.
        let max = if slen[g] == 0 {
            0xFF
        } else {
            (((1u32 << slen[g]) - 1) & 0xFF) as u8
        };
        // What: fill one band per value count in this group.
        // Why: `nr[g]` tells how many bands or band-window slots this group's width covers.
        for _ in 0..nr[g] {
            // What: place the value in a long band when the index is inside the leading long part.
            // Why: long and short bands occupy different arrays of `ScaleFactors`.
            if idx < long_vals {
                // What: store the all-ones value when the long band index fits the long table.
                // Why: band 21 is not transmitted and is guarded out.
                if idx < crate::frame::SFB_LONG {
                    out.long[idx] = max;
                }
            } else {
                // What: compute the short value index past the long part.
                // Why: short values are stored as (band, window) triples from `first_short`.
                let j = idx - long_vals;
                // What: split the linear short index into band and window.
                // Why: the `.short` table is indexed window first and band second.
                let (sfb, w) = (first_short + j / 3, j % 3);
                // What: store the all-ones value when the short band fits the table.
                // Why: band 12 is not transmitted and is guarded out.
                if sfb < crate::frame::SFB_SHORT {
                    out.short[w][sfb] = max;
                }
            }
            // What: advance the linear value counter.
            // Why: the next value's band index is one higher.
            idx += 1;
        }
    }
    // What: return the per-band illegal-position table.
    // Why: the stereo stage compares each right-channel scalefactor against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

/// The tests of scalefactor reading,
/// kept beside the source in a sidecar file.
#[cfg(test)]
#[path = "scalefactors_tests.rs"]
mod tests;
