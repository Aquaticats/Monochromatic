//! Side-information parser:
//! the bytes between the frame header (and optional CRC) and the main data.
//!
//! What:
//!     Every Layer III frame starts with a 4-byte header,
//!     then a fixed-size side-information block,
//!     then the main data whose Huffman-coded spectrum the side information describes.
//!     This parser reads that middle block into [`SideInfo`]:
//!     `main_data_begin` tells how many bytes before this frame the main data starts,
//!     `scfsi` says which granule-1 scalefactor groups reuse granule 0's,
//!     and each granule/channel record carries the bit lengths,
//!     Huffman table choices,
//!     gain,
//!     window shape and flags that the rest of the decoder follows.
//!     The block is not self-describing about its own length;
//!     the header's version and channel count fix that length:
//!     MPEG-1 stereo is 32 bytes,
//!     MPEG-1 mono and MPEG-2 stereo are 17 bytes,
//!     and MPEG-2 mono is 9 bytes.
//! Why:
//!     Everything downstream reads these fields in fixed order.
//!     Parsing them in one place makes the bit position accounting checkable,
//!     and lets a malformed frame be refused before any entropy work starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseSideInfo(header: FrameHeader, bytes: Uint8Array): SideInfo { /* fields below */ }
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `Error` is the crate's decoding-failure enum,
///     and `Result<T>` is its alias for functions that may refuse bad input.
/// Why:
///     This parser can refuse a frame whose side information names an impossible block type
///     or too many Huffman pairs;
///     returning `Result` lets the caller skip that frame while keeping the stream going.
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
///     `BitReader` is the MSB-first cursor over a byte slice.
/// Why:
///     MP3 fields are packed across byte boundaries in little runs of bits,
///     so all reads go through one cursor that tracks the exact bit position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;
/// What:
///     `BlockType` names the four window sequences,
///     and `SideInfo` is the record this parser fills.
/// Why:
///     The window-switching flag selects one of `BlockType`'s values,
///     and every parsed field lands in the `SideInfo` structure the entropy stage reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type BlockType, type SideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    BlockType,
    SideInfo,
};
/// What:
///     `FrameHeader` holds the version and channel mode that select which side-info fields exist,
///     and `MpegVersion` names the version values compared here.
/// Why:
///     MPEG-1 frames carry two granules and `scfsi`,
///     while MPEG-2/2.5 frames carry one granule,
///     no `scfsi`,
///     a 9-bit `scalefac_compress`,
///     and no transmitted `preflag`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader, type MpegVersion } from '../header.ts';
/// ```
use crate::header::{
    FrameHeader,
    MpegVersion,
};

/// Parse the side-information block into a [`SideInfo`].
///
/// What:
///     `fn parse(header: &FrameHeader, bytes: &[u8]) -> Result<SideInfo>` reads `main_data_begin`,
///     the private-bit padding,
///     MPEG-1 `scfsi`,
///     and each granule/channel record in the exact bit order the format stores them.
///     Example:
///     an MPEG-1 stereo frame starts with 9 bits of `main_data_begin`,
///     3 private bits,
///     then 4 `scfsi` bits for the left channel and 4 for the right.
/// Why:
///     The returned record is the recipe the entropy stage follows;
///     a malformed frame returns an error instead of decoding garbage.
///
/// # Errors
/// [`Error::InvalidData`](crate::Error::InvalidData) when a granule sets
/// window switching with the reserved `block_type` 0,
/// or claims more than 288 `big_values` pairs (576 lines is all a granule has) -- the two fields
/// minimp3 (`L3_read_side_info`) and FFmpeg (`mp_decode_layer3`) refuse a frame for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parse(header: FrameHeader, bytes: Uint8Array): SideInfo {
///   const r = new BitReader(bytes);
///   const si = defaultSideInfo();
///   // read main_data_begin, private bits, scfsi, then granules below
///   return si;
/// }
/// ```
pub fn parse(
    header: &FrameHeader,
    bytes: &[u8],
) -> Result<SideInfo> {
    // What: create a bit cursor at bit position zero of the side-info bytes.
    // Why: every field below consumes bits in sequence from this cursor.
    let mut r = BitReader::new(bytes);
    // What: start with a default-filled SideInfo record.
    // Why: granules or channels a shorter frame does not carry keep defined zero values.
    let mut si = SideInfo::default();
    // What: `nch` is 1 for mono and 2 for stereo, dual-mono or joint-stereo modes.
    // Why: the private-bit count and per-channel loops depend on how many channels the frame codes.
    let nch = header.channel_mode.channels();
    // What: `mpeg1` is true only for MPEG-1, where the extra `scfsi` and `preflag` fields exist.
    // Why: MPEG-2 and MPEG-2.5 use the low-sample-rate side-info layout with different widths.
    let mpeg1 = matches!(header.version, MpegVersion::V1);

    // What: branch on the side-information layout the header's version selects.
    // Why: MPEG-1 and MPEG-2 start with different widths for main_data_begin and the private bits.
    if mpeg1 {
        // What: read `main_data_begin` as 9 bits into a 16-bit integer.
        // Why: it counts up to 511 bytes backwards into the bit reservoir, more than 8 bits can hold.
        si.main_data_begin = r.read_u16(9);
        // What: skip the private bits: 5 bits for mono and 3 for stereo.
        // Why: they are payload for other applications but sit between main_data_begin and scfsi,
        // so the cursor must advance over them to reach the fields we use.
        r.read(if nch == 1 { 5 } else { 3 });
        // What: read one 4-bit scfsi row per coded channel.
        // Why: each flag says whether one scalefactor band group of granule 1 reuses granule 0's values.
        for channel in si.scfsi.iter_mut().take(nch) {
            for band in channel.iter_mut() {
                // What: read one scfsi flag bit into this band-group slot.
                // Why: four flags per channel divide the 21 long bands into four groups.
                *band = r.read_bool();
            }
        }
    } else {
        // What: read `main_data_begin` as 8 bits.
        // Why: the MPEG-2/2.5 low-sample-rate layout allots only 8 bits to this back-pointer.
        si.main_data_begin = r.read_u16(8);
        // What: skip the private bits: 1 bit for mono and 2 for stereo.
        // Why: they still consume bit positions before the granule records start.
        r.read(if nch == 1 { 1 } else { 2 });
    }

    // What: loop over the granules this version carries: two for MPEG-1 and one for MPEG-2/2.5.
    // Why: each granule has its own channel records in the side-information block.
    for granule in si.granules.iter_mut().take(header.version.granules()) {
        // What: loop over the coded channels of this granule.
        // Why: the bitstream stores all side-info fields for one granule's channels before the next granule.
        for (ch, channel) in granule.iter_mut().take(nch).enumerate() {
            // What: borrow this channel's record as `g` for the field reads below.
            // Why: the record is mutated in place inside the already-borrowed `SideInfo`.
            let g = channel;
            // What: read `part2_3_length` as 12 bits.
            // Why: it is the bit budget for this channel's scalefactors plus Huffman data in the frame.
            g.part2_3_length = r.read_u16(12);
            // What: read `big_values` as 9 bits.
            // Why: it says how many Huffman pairs the big-value region contains,
            // and each pair holds two spectral lines.
            g.big_values = r.read_u16(9);
            // What: refuse a granule claiming more than 288 pairs.
            // Why: 288 pairs is 576 spectral lines for the whole granule,
            // and both minimp3 and FFmpeg reject frames that claim more.
            if g.big_values > 288 {
                // What: return an invalid-data error naming the side-info field.
                // Why: the caller drops this frame instead of letting Huffman decoding run past the spectrum.
                return Err(Error::invalid("mp3 side-info: big_values beyond 288"));
            }
            // What: read `global_gain` as 8 bits.
            // Why: it is the base quantizer step for every band of this granule and channel.
            g.global_gain = r.read_u8(8);
            // What: read `scalefac_compress` as 4 bits in MPEG-1 and 9 bits in MPEG-2/2.5.
            // Why: its width is part of the two side-info layouts,
            // and its value selects the scalefactor bit-length table.
            g.scalefac_compress = r.read_u16(if mpeg1 { 4 } else { 9 });
            // What: read the one-bit `window_switching_flag`.
            // Why: it decides whether block type,
            // mixed-block flag and subblock gains are present or implied.
            g.window_switching = r.read_bool();
            // What: branch on whether window switching is active.
            // Why: switched blocks omit the long-block region counts and carry block type fields instead.
            if g.window_switching {
                // What: read the 2-bit block type and map 1/2/3 to Start/Short/Stop.
                // Why: 0 is reserved when window switching is set,
                // so a stream naming it is malformed.
                g.block_type = match r.read(2) {
                    1 => BlockType::Start,
                    2 => BlockType::Short,
                    3 => BlockType::Stop,
                    // What: refuse reserved block_type 0 in a switched block.
                    // Why: the standard reserves this combination and the decoder has no window shape for it.
                    _ => {
                        return Err(Error::invalid(
                            "mp3 side-info: long block_type with window switching",
                        ));
                    }
                };
                // What: read the one-bit `mixed_block_flag`.
                // Why: it says whether the lowest subbands still use long windows while higher ones use short windows.
                g.mixed_block = r.read_bool();
                // What: read the two 5-bit Huffman table selects for the switched block's two regions.
                // Why: switched blocks have only two big-value regions,
                // leaving `table_select[2]` at zero.
                for t in g.table_select.iter_mut().take(2) {
                    *t = r.read_u8(5);
                }
                // What: read the three 3-bit `subblock_gain` values, one per short window.
                // Why: each window gets its own gain offset from the base global gain.
                for sg in &mut g.subblock_gain {
                    *sg = r.read_u8(3);
                }
                // What: leave region0_count and region1_count at their default zero values.
                // Why: switched blocks do not transmit them;
                // the Huffman stage derives their region boundaries instead.
            } else {
                // What: set the block type to Long when window switching is off.
                // Why: its two bits are not stored in this branch;
                // a non-switched block is always a long block.
                g.block_type = BlockType::Long;
                // What: read all three 5-bit Huffman table selects for the long block's three regions.
                // Why: the long-block layout stores all three here.
                for t in &mut g.table_select {
                    *t = r.read_u8(5);
                }
                // What: read the 4-bit region0_count.
                // Why: it sets the boundary between the first and second big-value Huffman tables.
                g.region0_count = r.read_u8(4);
                // What: read the 3-bit region1_count.
                // Why: it sets the boundary between the second and third big-value Huffman tables.
                g.region1_count = r.read_u8(3);
            }
            // What: branch on version for the `preflag` field.
            // Why: MPEG-1 stores one bit,
            // while MPEG-2/2.5 derives the flag from scalefac_compress.
            if mpeg1 {
                // What: read the one-bit preflag.
                // Why: it makes the decoder add the pretab boost to high-band scalefactors.
                g.preflag = r.read_bool();
            } else {
                // What: compute whether this is the intensity-coded right channel of an MPEG-2 joint-stereo pair.
                // Why: that channel's scalefac_compress indexes a different scalefactor scheme with no pretab.
                let is_right = ch == 1
                    && matches!(
                        header.channel_mode,
                        crate::frame::ChannelMode::JointStereo {
                            intensity_stereo: true,
                            ..
                        }
                    );
                // What: derive the LSF preflag as true only for a non-intensity channel with scalefac_compress at least 500.
                // Why: in the low-sample-rate layout the pretab applies when the scalefactor scheme's blocknumber is 2,
                // which is the range starting at 500,
                // and the intensity right channel uses blocknumbers 3 to 5 instead.
                g.preflag = !is_right && g.scalefac_compress >= 500;
            }
            // What: read the one-bit `scalefac_scale`.
            // Why: it chooses between the half-step and full-step scalefactor multiplier.
            g.scalefac_scale = r.read_bool();
            // What: read the one-bit `count1table_select`.
            // Why: it chooses which of the two quad Huffman tables decodes the count1 region.
            g.count1table_select = r.read_bool();
        }
    }

    // What: check in debug builds that parsing consumed exactly the side-information block length.
    // Why: the fixed lengths are a contract;
    // a mismatch would mean a field-width bug here,
    // which shows up immediately in tests.
    debug_assert_eq!(
        r.bit_pos(),
        header.side_info_len() * 8,
        "mp3 side-info bit accounting"
    );
    // What: return the parsed side information wrapped in the success variant of `Result`.
    // Why: the caller needs the owned record and the signal that no malformed field was found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return si;
    // ```
    return Ok(si);
}
