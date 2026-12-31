//! The entropy stage over one frame:
//! side information,
//! bit-reservoir assembly,
//! Huffman decoding,
//! requantization and joint-stereo undo.
//!
//! What:
//!     This is the first half of decoding one MP3 frame.
//!     In order it:
//!     reads the side information into a per-granule recipe,
//!     checks that the granule bit budgets fit the bytes this frame can reach,
//!     joins borrowed bytes from the bit reservoir with this frame's main data,
//!     then for each granule and channel reads scalefactors and Huffman coefficients,
//!     requantizes them into 576 spectral lines,
//!     reorders short blocks while doing so,
//!     and finally undoes mid/side and intensity stereo.
//!     Example:
//!     a frame says `main_data_begin = 120`,
//!     so its first 120 bytes of main data come from the saved tail of earlier frames.
//!     The parser joins those 120 bytes with the frame's own main data,
//!     then reads each granule's bits from position 0.
//!     The finished spectrum goes one granule at a time to the transform stage through the `granule` callback.
//!     If the stream was cut so that some granules start in bytes the decoder never saw,
//!     those granules are handed over as silence instead of out-of-phase Huffman garbage,
//!     and the bit position advances over their declared lengths.
//! Why:
//!     The entropy half owns the bit reservoir and the reused spectrum buffer;
//!     the transform half owns the IMDCT overlap and synthesis history.
//!     `entropy` is a free function over the reservoir and spectrum only,
//!     so a caller can lend it those while holding the transform state for the callback.
//! Gotcha:
//!     A refused frame (bad side information or impossible bit budget) still carries its main data into the reservoir,
//!     because later frames' `main_data_begin` pointers count through those bytes.
//!     The reused spectrum is cleared only where the previous granule left data;
//!     `dirty` and `touched_lines` are the watermark that makes that safe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function entropy<S>(reservoir: Reservoir, [spectrum, dirty]: [GranuleSpectrum, [number, number]],
//!   header: FrameHeader, sideInfoBytes: Uint8Array, frameMainData: Uint8Array,
//!   state: S, granule: (state: S, side: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum) => void): boolean;
//! ```

/// What:
///     `Error` is the crate's decoding-failure enum and `Result<T>` is its result alias.
/// Why:
///     Bad side information and impossible bit budgets are refused with an error the caller can handle per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, type Result } from '../error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `GRANULE_LINES` is the fixed 576 lines per granule per channel,
///     `GranuleSideInfo` is one granule's per-channel recipe,
///     `GranuleSpectrum` owns the two channels' line arrays,
///     `SUBBAND_LINES` is the fixed 18 lines per subband,
///     and `SideInfo` is the parsed side-information record for the whole frame.
/// Why:
///     This stage fills one granule spectrum,
///     uses the subband width for its dirty watermark,
///     and reads the side-information fields of each granule and channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, type GranuleSideInfo, type GranuleSpectrum, SUBBAND_LINES, type SideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
    SUBBAND_LINES,
    SideInfo,
};
/// What:
///     `FrameHeader` supplies the version,
///     channel count and side-info length selection for the frame.
/// Why:
///     Its version decides how many granules the frame has and whether it is MPEG-1 or MPEG-2/2.5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader } from '../header.ts';
/// ```
use crate::header::FrameHeader;

/// What:
///     `huffman` decodes and dequantizes the coded coefficients,
///     `reservoir` holds the main-data bytes saved from earlier frames,
///     `scalefactors` reads each channel's scalefactor values,
///     `sideinfo` parses the frame's side-information block,
///     and `stereo` undoes joint stereo on the finished spectrum.
/// Why:
///     Those five stages form the entropy pipeline in order;
///     this file holds the loop and bit-budget checks that connect them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as huffman from './huffman.ts';
/// // import * as reservoir from './reservoir.ts';
/// // import * as scalefactors from './scalefactors.ts';
/// // import * as sideinfo from './sideinfo.ts';
/// // import * as stereo from './stereo.ts';
/// ```
use super::{
    huffman,
    reservoir,
    scalefactors,
    sideinfo,
    stereo,
};

/// The line above which a granule leaves its spectrum all +0.0,
/// given that the stages up to requantization wrote only lines below `coded`.
///
/// What:
///     `fn touched_lines(coded) -> usize` computes the watermark line from which the spectrum is still exactly +0.0
///     after the later in-place stages.
///     Example:
///     if a granule coded 64 lines and 64 is a multiple of 18,
///     alias reduction at the subband edge can reach eight lines above it,
///     so the watermark is `64 + 8 = 72`.
///     If `coded` is 0,
///     nothing was written and the watermark is 0.
///     Two later stages write the spectrum in place:
///     joint stereo maps a line of one channel to the same line of both and zero to zero,
///     so `coded` is the larger of the two channels';
///     alias reduction combines the eight lines either side of a subband edge,
///     so it can carry a value past `coded` only across the edge at or above it,
///     by eight lines.
///     Both turn +0.0 inputs into +0.0:
///     alias reduction forms `0 * cs - 0 * ca` and `0 * cs + 0 * ca` with `ca < 0 < cs`,
///     which are `0 - (-0)` and `0 + (-0)`,
///     and the stereo stages add,
///     subtract or scale by a positive factor.
///     `spectrum_is_zero_above_the_watermark` checks the claim.
/// Why:
///     The decoder reuses one spectrum buffer across granules;
///     the next granule needs to clear only up to this watermark instead of all 576 lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchedLines(coded: number): number {
///   if (coded === 0) return 0;
///   return Math.min(Math.ceil(coded / SUBBAND_LINES) * SUBBAND_LINES + 8, GRANULE_LINES);
/// }
/// ```
pub(super) fn touched_lines(coded: usize) -> usize {
    // What: when nothing was coded, report that the spectrum is zero from line 0.
    // Why: there is no written range to clear next time.
    if coded == 0 {
        return 0;
    }
    // What: round `coded` up to the next whole subband, add eight lines for alias reduction, and clamp to 576.
    // Why: this is the first line the later in-place stages are guaranteed to have left as +0.0.
    return (coded.div_ceil(SUBBAND_LINES) * SUBBAND_LINES + 8).min(GRANULE_LINES);
}

/// The entropy stage over one frame,
/// handing each finished granule to `granule` by reference (its side info and its spectrum,
/// ready for the transform stage).
///
/// What:
///     `fn entropy<S>(reservoir, (spectrum, dirty), header, side_info_bytes, frame_main_data, state, granule)`
///     runs side-information parsing,
///     reservoir assembly,
///     per-granule scalefactor and Huffman decoding,
///     requantization and stereo undo.
///     It calls `granule(state, side, spectrum)` once per granule,
///     letting the caller write PCM or collect owned work records.
///     The `S` type parameter is the caller's state:
///     a PCM sink for `decode_frame` or the work vector of `decode_frame_entropy`,
///     which has no caller in this repository.
///     A free function over the reservoir alone,
///     so a caller can lend it the reservoir while holding the transform state for `granule`.
///     `Ok(true)` means every granule was silence standing in for missing main data.
/// Why:
///     The entropy stage and the transform stage own disjoint state;
///     keeping this function separate from `Mp3Decode` lets that boundary stay explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entropy<S>(reservoir: Reservoir, [spectrum, dirty]: [GranuleSpectrum, [number, number]],
///   header: FrameHeader, sideInfoBytes: Uint8Array, frameMainData: Uint8Array,
///   state: S, granule: (state: S, side: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum) => void): boolean
/// ```
pub(super) fn entropy<S>(
    reservoir: &mut reservoir::Reservoir,
    (spectrum, dirty): (&mut GranuleSpectrum, &mut [usize; 2]),
    header: &FrameHeader,
    side_info_bytes: &[u8],
    frame_main_data: &[u8],
    state: &mut S,
    granule: fn(&mut S, &[GranuleSideInfo; 2], &mut GranuleSpectrum),
) -> Result<bool> {
    // What: read the coded channel count and granule count from the frame header.
    // Why: both shape the side-info fields, loop bounds and bit-budget sum below.
    let channels = header.channel_mode.channels();
    let granules = header.version.granules();

    // 1. Side information → the per-granule decode recipe. A frame whose side
    //    information is invalid is refused whole (as minimp3 and FFmpeg refuse
    //    it): the granule lengths must also fit the main data the frame can
    //    reach -- its own plus the `main_data_begin` bytes before it
    //    (minimp3's `part_23_sum` check). The frame's main data still joins the
    //    reservoir, so the frames after it find their back-pointers where the
    //    stream put them.
    // What: parse the frame's side-information block into a recipe.
    // Why: every later step reads the granule lengths, gains, table choices and window flags from it.
    let si: SideInfo = match sideinfo::parse(header, side_info_bytes) {
        // What: keep the parsed side information when parsing succeeds.
        // Why: the rest of the loop uses this owned record.
        Ok(si) => si,
        // What: on a malformed side-information block, carry this frame's main data into the reservoir and return the error.
        // Why: later frames' back-pointers count through the refused frame's bytes as if it had been there.
        Err(e) => {
            reservoir.carry(frame_main_data);
            return Err(e);
        }
    };
    // What: sum the bit budgets of every coded granule and channel.
    // Why: each `part2_3_length` is the bits that granule's scalefactors plus Huffman data occupy.
    let mut part2_3_bits = 0usize;
    // What: visit every granule in the frame.
    // Why: every granule contributes its coded channels' bit lengths to the frame total.
    for granule_info in &si.granules[..granules] {
        // What: visit every coded channel of this granule.
        // Why: only `channels` of the two side-info slots are present in a mono frame.
        for channel_info in &granule_info[..channels] {
            // What: add this channel's declared bit budget to the frame total.
            // Why: the sum is compared with the bytes this frame can reach before decoding starts.
            part2_3_bits += usize::from(channel_info.part2_3_length);
        }
    }
    // What: check that those bit budgets fit the bytes this frame can reach: its own main data plus `main_data_begin`.
    // Why: a frame claiming more bits than it can address is malformed and refused whole.
    if part2_3_bits > (frame_main_data.len() + usize::from(si.main_data_begin)) * 8 {
        // What: carry the refused frame's main data into the reservoir.
        // Why: the bytes still belong in the stream for later frames' back-pointers.
        reservoir.carry(frame_main_data);
        // What: return an invalid-data error naming the impossible bit budget.
        // Why: the caller drops the frame while the decoder stays usable.
        return Err(Error::invalid(
            "mp3 side-info: part2_3_length beyond the frame's main data",
        ));
    }

    // 2. Reassemble main data across the reservoir boundary. `missing_bits`:
    //    how much of this frame's main data lies BEFORE what the reservoir
    //    holds -- the stream was cut ahead of this frame, or frames before it
    //    were lost. Zero in an intact stream.
    // What: measure how many bits at the start of this frame's logical main data are missing from the reservoir.
    // Why: granules starting in those bits must be concealed as silence rather than decoded out of phase.
    let mut missing_bits =
        usize::from(si.main_data_begin).saturating_sub(reservoir.available()) * 8;
    // What: count granules concealed as silence in this frame.
    // Why: at the end, all granules concealed means the whole frame was silence for missing main data.
    let mut concealed = 0usize;
    // What: join the borrowed tail and this frame's own main data into one byte slice and borrow it.
    // Why: all bit reads for this frame's granules come from this contiguous slice.
    let main = reservoir.assemble(si.main_data_begin, frame_main_data);

    // What: start reading bits at position 0 of the assembled main data.
    // Why: each granule and channel starts where the previous one's declared bit length ended.
    let mut bit_pos = 0usize;
    // Granule 0's scalefactors are retained per channel for granule 1 `scfsi`
    // reuse.
    // What: start the two-granule, two-channel scalefactor table with zero values.
    // Why: granule 0's values are stored here so granule 1 can reuse flagged groups without resending them.
    let mut scalefac: [[scalefactors::ScaleFactors; 2]; 2] = Default::default();
    // What: walk every granule of this frame in order.
    // Why: granules share one bitstream and the spectrum buffer, and their samples append in order.
    for gr in 0..granules {
        // `spectrum` is reused across granules and frames, not rebuilt zeroed
        // per granule: each coded channel's writer defines its lines below
        // `dirty[ch]` (a long block writes its coded lines and clears the rest; a
        // short block, whose reorder skips about, clears first), and the lines
        // above are +0.0 already. `nonzero[ch]`
        // is set alongside. Channel 1 of a mono stream is neither read nor
        // written, so it keeps its mark. Only a concealed granule must start
        // from zero.
        // What: check whether this granule starts in main-data bits the decoder never received.
        // Why: such a granule cannot be decoded; it is replaced by silence and the bit position skips its declared length.
        if missing_bits > 0 {
            // What: reset the reusable spectrum to all +0.0 and clear the dirty watermark.
            // Why: the concealed granule must hand a zero spectrum to the transform, and the next granule starts clean.
            *spectrum = GranuleSpectrum::default();
            *dirty = [0; 2];
            // This granule starts in main data that is not there. Reading it
            // from wherever the buffer happens to start decodes garbage (loud:
            // it is Huffman data read out of phase), so it is SILENT instead,
            // exactly as FFmpeg does it (`mp_decode_layer3`): a zero spectrum
            // through the transform, and the next granule starts where this
            // one's `part2_3_length`s say it ends.
            // What: sum this granule's declared bit lengths across its coded channels.
            // Why: the bit position must advance over its bits even when they were not decoded.
            let mut len = 0usize;
            // What: visit every coded channel of this concealed granule.
            // Why: its declared length is the sum of its channels' part2_3 budgets.
            for channel_info in &si.granules[gr][..channels] {
                // What: add this channel's declared bit length.
                // Why: the bit position must advance over the whole granule even while concealed.
                len += usize::from(channel_info.part2_3_length);
            }
            // What: check whether this concealed granule extends past the missing prefix into real main data.
            // Why: its tail starts inside `main`, so the next granule starts at `len - missing_bits`.
            if len >= missing_bits {
                // What: set the bit position to the first real bit after this granule's hidden prefix.
                // Why: the next granule's bits begin right there.
                bit_pos = len - missing_bits;
                // What: clear the missing-bit counter.
                // Why: no further granule is missing its start after this point.
                missing_bits = 0;
            } else {
                // What: reduce the missing-bit count by this whole concealed granule's length.
                // Why: the next granule also starts inside the missing prefix.
                missing_bits -= len;
            }
            // What: hand the zero spectrum and side information to the caller's granule callback.
            // Why: even a concealed granule produces its 576 (or 1152 interleaved) zero samples through the transform.
            granule(state, &si.granules[gr], spectrum);
            // What: count this granule as concealed.
            // Why: the returned flag tells whether every granule of the frame was concealment silence.
            concealed += 1;
            // What: skip the normal scalefactor and Huffman decode for this concealed granule.
            // Why: there is no reliable bitstream for it to read.
            continue;
        }
        // What: start this granule's per-channel coded-line watermark records at zero.
        // Why: each channel's requantizer returns where its written lines end.
        let mut coded = [0usize; 2];
        // What: walk the coded channels of this granule.
        // Why: all side-info fields for one granule's channels precede the next granule's fields.
        for ch in 0..channels {
            // What: take this granule and channel's side-information record.
            // Why: its bit length, window shape and gain fields drive the reads below.
            let gi = &si.granules[gr][ch];
            // part2 (scalefactors) + part3 (Huffman) share one bit budget.
            // What: remember where this channel's scalefactor-plus-Huffman bits start.
            // Why: the end position is this start plus `part2_3_length`,
            // which tells the Huffman stage where the count1 region must stop.
            let part2_3_start = bit_pos;
            // What: pass granule 0's scalefactors when reading granule 1, otherwise no previous record.
            // Why: MPEG-1 `scfsi` lets granule 1 copy flagged band groups from granule 0.
            let prev = if gr == 1 {
                Some(&scalefac[0][ch])
            } else {
                None
            };
            // What: read this channel's scalefactors and advance the shared bit position.
            // Why: the Huffman stage reads its bits from where the scalefactors ended.
            let sf = scalefactors::decode(main, &mut bit_pos, header, &si, gr, ch, prev);
            // What: compute the bit position where this channel's part2 and part3 bits end.
            // Why: the Huffman decoder stops reading its count1 region at this budget.
            let part2_3_end = part2_3_start + gi.part2_3_length as usize;
            // What: recognize whether this channel uses a short block (including a mixed short block).
            // Why: short blocks need the reorder fused into Huffman and requantization,
            // while long blocks write direct band ranges.
            let short = gi.window_switching && gi.block_type == crate::frame::BlockType::Short;
            // What: run the short or long Huffman-plus-requantize path and capture its nonzero count.
            // Why: `nz` is the rzero boundary the caller stores in the reused spectrum.
            let nz = if short {
                // Huffman, requantize and reorder fused too.
                // What: borrow this channel's line array for the short-block writer.
                // Why: short blocks write reordered lines in place into the reusable spectrum.
                let lines = &mut spectrum.lines[ch];
                // What: clear the lines below the previous granule's watermark.
                // Why: the short writer requires a zeroed output buffer because its reorder skips around;
                // lines above the watermark were already +0.0.
                lines[..dirty[ch]].fill(0.0);
                // What: decode, requantize and reorder this short block into `lines`.
                // Why: this fused path avoids a coefficient array and a second pass.
                let (nz, top) = huffman::decode_dequant_short(
                    main,
                    &mut bit_pos,
                    part2_3_end,
                    header,
                    gi,
                    &sf,
                    lines,
                );
                // What: record the highest line this reordered short block can have written.
                // Why: the dirty watermark uses this value to know what to clear next time.
                coded[ch] = top;
                // What: keep the rzero count as this channel's nonzero count.
                // Why: the spectrum records where the coded coefficients ended.
                nz
            } else {
                // D16: Huffman and requantize fused.
                // What: decode and requantize this long block directly into its line array.
                // Why: the fused path writes each dequantized line in the shadow of the bit reads,
                // and returns the highest line it wrote plus one.
                coded[ch] = huffman::decode_dequant_coded(
                    main,
                    &mut bit_pos,
                    part2_3_end,
                    header,
                    gi,
                    &sf,
                    &mut spectrum.lines[ch],
                );
                // What: clear stale lines from the new coded height up to the previous watermark.
                // Why: those lines may hold values from an earlier granule and this long block did not write them.
                if let Some(stale) = spectrum.lines[ch].get_mut(coded[ch]..dirty[ch]) {
                    // What: set every stale line in that range to +0.0.
                    // Why: the reusable spectrum must read as zero above the newly coded range.
                    stale.fill(0.0);
                }
                // What: return the coded height as this channel's nonzero count.
                // Why: the spectrum records where the coded coefficients ended.
                coded[ch]
            };
            // What: store this channel's nonzero line count in the spectrum record.
            // Why: later stages read it as the rzero boundary.
            spectrum.nonzero[ch] = nz;
            // What: keep this channel's scalefactors for granule 1's scfsi reuse.
            // Why: granule 1 may copy flagged groups instead of reading them.
            scalefac[gr][ch] = sf;
        }
        // Joint stereo can spread either channel's lines to the other.
        // What: update each coded channel's dirty watermark from the highest line either channel wrote.
        // Why: joint stereo can write the other channel's lines too,
        // so the watermark uses the larger coded height of the two channels.
        dirty[..channels].fill(touched_lines(coded[0].max(coded[1])));

        // 7. Joint-stereo (MS / intensity) across the two channels.
        // What: undo mid/side and intensity stereo on this granule's spectrum in place.
        // Why: the transform stage expects two independent left and right spectra.
        stereo::process(header, &si.granules[gr], &scalefac[gr][1], spectrum);

        // What: hand this finished granule's side information and spectrum to the caller's callback.
        // Why: the transform stage now turns it into PCM (or `decode_frame_entropy` collects an owned copy, with no caller here).
        granule(state, &si.granules[gr], spectrum);
    }
    // What: return whether every granule of the frame was concealment silence.
    // Why: the caller records this flag to tell a damaged silent frame from real silence.
    return Ok(concealed == granules);
}
