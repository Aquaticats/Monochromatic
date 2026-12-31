//! What:
//!     The shared MP3 data types and fixed structural constants:
//!     the channel layout,
//!     the four window block types,
//!     the side information that describes one frame,
//!     the working spectrum buffer,
//!     and the counts from the Layer III frame layout of ISO/IEC 11172-3 (MPEG-1)
//!     and ISO/IEC 13818-3 (MPEG-2).
//!     The decoder reads these values and the encoder writes them,
//!     so they live in one place.
//! Why:
//!     Every stage of the decode pipeline passes the same frame vocabulary,
//!     and one shared definition keeps the header parser,
//!     the side-information parser and the synthesis stage agreeing on field types and counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const GRANULE_LINES = 576;
//! export const SUBBANDS = 32;
//! export const SUBBAND_LINES = 18;
//! export const SFB_LONG = 22;
//! export const SFB_SHORT = 13;
//! export type ChannelMode = "Stereo" | "JointStereo" | "DualMono" | "Mono";
//! export type BlockType = "Long" | "Start" | "Short" | "Stop";
//! export type GranuleSideInfo = { part2_3_length: number; /* ... */ };
//! export type SideInfo = { main_data_begin: number; /* ... */ };
//! export type GranuleSpectrum = { lines: Float32Array[]; nonzero: number[] };
//! ```
//!
//! Layer III packs two granules per frame for MPEG-1 and one granule for MPEG-2 and
//! MPEG-2.5,
//! and each granule carries up to 576 frequency lines per channel.
//! A frame therefore yields 1152 PCM samples per channel for MPEG-1 and 576 for MPEG-2,
//! as the two versions' frame layouts in ISO/IEC 11172-3 and ISO/IEC 13818-3 define.

/// What:
///     `GRANULE_LINES: usize` is 576,
///     the number of frequency lines one granule holds for one channel in Layer III.
///     `usize` is the unsigned integer wide enough to index arrays on the current CPU
///     (its siblings `u32`,
///     `u64` and `i32` would need casts at indexing sites or are not unsigned).
/// Why:
///     The spectrum arrays,
///     side-information bounds and synthesis loops all count in lines,
///     and one named constant keeps their lengths tied together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRANULE_LINES = 576;
/// ```
pub const GRANULE_LINES: usize = 576;
/// What:
///     `SUBBANDS: usize` is 32,
///     the number of polyphase subbands the synthesis filterbank splits the spectrum into.
///     Its siblings `u8` and `u32` are narrower or wider than array indexing wants;
///     `usize` matches the array sizes and loop bounds.
/// Why:
///     Several tables and loops use the subband count,
///     and the named value explains where 32 comes from in each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUBBANDS = 32;
/// ```
pub const SUBBANDS: usize = 32;
/// What:
///     `SUBBAND_LINES: usize` is 18,
///     the number of frequency lines in one subband (`GRANULE_LINES / SUBBANDS`).
///     Its siblings `u8` and `u32` would need casts to index the line arrays;
///     `usize` is the index type.
/// Why:
///     Alias reduction and synthesis process lines in subband-sized chunks,
///     and this constant names that chunk length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUBBAND_LINES = 18;
/// ```
pub const SUBBAND_LINES: usize = 18;
/// What:
///     `SFB_LONG: usize` is 22,
///     the number of scalefactor bands a long block uses.
///     Its siblings `u8` and `u32` would need casts when indexing the band tables;
///     `usize` is the index type.
/// Why:
///     Scalefactor parsing and requantization loop over these bands,
///     and the standard fixes the count at 22.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_LONG = 22;
/// ```
pub const SFB_LONG: usize = 22;
/// What:
///     `SFB_SHORT: usize` is 13,
///     the number of scalefactor bands in each of the three short-block windows.
///     Its sibling the long count `SFB_LONG` is 22;
///     `usize` is the index type for the band arrays.
/// Why:
///     Short blocks have 13 bands per window,
///     and the side-information and scalefactor tables size their short-block rows from this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SFB_SHORT = 13;
/// ```
pub const SFB_SHORT: usize = 13;

/// What:
///     `enum ChannelMode` is the stereo/mono layout from the header's two-bit `mode` field.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]` gives it debug printing,
///     copy semantics for a tiny enum,
///     equality comparison,
///     and a default value;
///     `#[default]` marks `Mono` as that default.
/// Why:
///     The header parser turns the two mode bits into this enum,
///     and the stereo stage matches on it to decide whether to run mid/side or intensity
///     decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChannelMode =
///   | { kind: "Stereo" }
///   | { kind: "JointStereo"; msStereo: boolean; intensityStereo: boolean }
///   | { kind: "DualMono" }
///   | { kind: "Mono" };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChannelMode {
    /// What:
    ///     `Stereo` is the mode for two independent left and right channels.
    /// Why:
    ///     A normal stereo stream sends separate channels and needs no joint-stereo matrix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Stereo" }
    /// ```
    Stereo,
    /// What:
    ///     `JointStereo` is the mode where the two channels are reconstructed with help from
    ///     each other;
    ///     its two fields come from the header's `mode_extension` bits.
    /// Why:
    ///     The stereo stage needs to know whether mid/side,
    ///     intensity stereo,
    ///     or both were used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "JointStereo", msStereo: boolean, intensityStereo: boolean }
    /// ```
    JointStereo {
        /// What:
        ///     `ms_stereo: bool` says whether mid/side stereo is active for this frame.
        ///     Its sibling `u8` could store 0 or 1,
        ///     but the mode-extension bit is already a flag and `bool` makes the true/false meaning
        ///     direct.
        /// Why:
        ///     The stereo stage checks this flag before applying the mid/side sum and difference.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// msStereo: boolean
        /// ```
        ms_stereo: bool,
        /// What:
        ///     `intensity_stereo: bool` says whether intensity stereo is active.
        ///     Its siblings `u8` and `bool` differ only in carrying 0/1 versus a true/false meaning;
        ///     this bit is a flag,
        ///     so `bool` is direct.
        /// Why:
        ///     The stereo stage needs this flag to reconstruct the right channel's high bands from
        ///     the left channel and the scalefactors.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// intensityStereo: boolean
        /// ```
        intensity_stereo: bool,
    },
    /// What:
    ///     `DualMono` is the mode for two independent mono programmes in one frame.
    /// Why:
    ///     The header's mode bits distinguish it from true stereo,
    ///     and `channels()` still counts two coded channels for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "DualMono" }
    /// ```
    DualMono,
    /// What:
    ///     `Mono` is the single-channel default layout.
    /// Why:
    ///     `Default` gives freshly built test or placeholder headers one channel,
    ///     and the header parser maps the two-bit mono value here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Mono" }
    /// ```
    #[default]
    Mono,
}

/// What:
///     `impl ChannelMode` is an inherent implementation block on `ChannelMode`.
/// Why:
///     Every caller that needs a channel count asks this method instead of matching the enum again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on the ChannelMode union
/// ```
impl ChannelMode {
    /// What:
    ///     `channels(self)` returns 1 for `Mono` and 2 for every other mode.
    ///     `self` is the enum value copied in;
    ///     `#[must_use]` warns a caller that ignores the return value.
    ///     `usize` is the count type used by array indexing and allocation sizes;
    ///     `u8` would need casts at those sites and `u32` is not the platform index type.
    /// Why:
    ///     The decoder allocates one or two channels of PCM and side information,
    ///     and the side-information length and synthesis loops all depend on this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function channels(mode: ChannelMode): number {
    ///   return mode.kind === "Mono" ? 1 : 2;
    /// }
    /// ```
    #[must_use]
    pub fn channels(self) -> usize {
        // What:
        //     `match self { Self::Mono => return 1, _ => return 2 }` checks whether the enum
        //     is the single-channel variant;
        //     `_` is the wildcard arm that matches every other variant.
        //     `return` exits with the count instead of using a tail expression.
        // Why:
        //     Only mono differs;
        //     every other mode has two coded channels and shares the wildcard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.kind === "Mono") return 1;
        // return 2;
        // ```
        match self {
            Self::Mono => return 1,
            _ => return 2,
        }
    }
}

/// What:
///     `enum BlockType` is the four window sequences a Layer III granule can use,
///     listed as `Long`,
///     `Start`,
///     `Short`,
///     `Stop`.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]` gives debug printing,
///     copy semantics,
///     equality,
///     and a default;
///     `#[default]` marks `Long` as the default.
/// Why:
///     The side-information parser stores the two-bit window-switching value as this enum,
///     and the inverse transform chooses one of the four window shapes from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockType = "Long" | "Start" | "Short" | "Stop";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockType {
    /// What:
    ///     `Long` is the ordinary block:
    ///     one 18-point inverse transform per subband,
    ///     giving good frequency resolution for steady sounds.
    /// Why:
    ///     Most granules use it,
    ///     and `Default` needs a common starting value for placeholder side information.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Long"
    /// ```
    #[default]
    Long,
    /// What:
    ///     `Start` is the first window of a long-to-short transition:
    ///     it mixes the long window's shape with the short window's shape.
    /// Why:
    ///     Before a transient the encoder switches windows gradually so the overlap does not
    ///     click,
    ///     and the transform must use the matching window shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Start"
    /// ```
    Start,
    /// What:
    ///     `Short` is the transient block:
    ///     three 6-point inverse transforms per subband,
    ///     giving better time resolution.
    /// Why:
    ///     A loud attack needs the extra time resolution,
    ///     and the transform uses this shape to localize it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Short"
    /// ```
    Short,
    /// What:
    ///     `Stop` is the last window of a short-to-long transition:
    ///     it mixes the short and long shapes on the way back.
    /// Why:
    ///     It completes the gradual window change after a transient without a click.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Stop"
    /// ```
    Stop,
}

/// What:
///     `struct GranuleSideInfo` is the decoded side information for one granule of one channel:
///     the recipe the entropy stage needs to read that granule's main data,
///     namely the bit budget,
///     Huffman table choices,
///     region boundaries and scalefactor controls.
///     `#[allow(clippy::struct_excessive_bools)]` silences Clippy's advice to replace many
///     booleans with an enum,
///     because each `bool` here mirrors one bit of the standard's side-information layout.
///     `#[derive(Debug, Clone, Default, PartialEq, Eq)]` gives debug printing,
///     copying for tests and buffering,
///     a zeroed default,
///     and equality comparison.
/// Why:
///     The entropy stage reads these fields to decode one granule,
///     and keeping them together as one value lets the decoder pass one granule's parameters
///     through the pipeline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GranuleSideInfo = {
///   part2_3_length: number;
///   big_values: number;
///   global_gain: number;
///   scalefac_compress: number;
///   window_switching: boolean;
///   block_type: BlockType;
///   mixed_block: boolean;
///   table_select: number[];
///   subblock_gain: number[];
///   region0_count: number;
///   region1_count: number;
///   preflag: boolean;
///   scalefac_scale: boolean;
///   count1table_select: boolean;
/// };
/// ```
#[allow(clippy::struct_excessive_bools)] // mirrors the bitstream's one-bit flags
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GranuleSideInfo {
    /// What:
    ///     `part2_3_length: u16` is the number of bits in this granule/channel's main data
    ///     (scalefactors plus Huffman code words).
    ///     `u16` holds the 12-bit field the standard sends;
    ///     its siblings `u8` are too narrow (4095 does not fit),
    ///     and `u32`/`usize` would widen the struct without need.
    /// Why:
    ///     The bit reader stops at this budget so the next granule starts where this one ended,
    ///     and the decoder rejects a budget past the frame's main data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// part2_3_length: number
    /// ```
    pub part2_3_length: u16,
    /// What:
    ///     `big_values: u16` is the number of big-value pairs in the Huffman region;
    ///     the standard stores half the line count here.
    ///     `u16` fits the 9-bit field;
    ///     its sibling `u8` cannot hold 288,
    ///     and `u32` would be wider than the field needs.
    /// Why:
    ///     The Huffman stage knows how many pairs are big values before the `count1` quad region begins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// big_values: number
    /// ```
    pub big_values: u16,
    /// What:
    ///     `global_gain: u8` is the global quantizer gain;
    ///     the requantizer's step size includes `2^(global_gain / 4)`.
    ///     `u8` matches the 8-bit field;
    ///     its siblings `u16` and `u32` would be wider than the field.
    /// Why:
    ///     Requantization turns integer Huffman values into floating-point spectrum lines using
    ///     this gain and the scalefactors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// global_gain: number
    /// ```
    pub global_gain: u8,
    /// What:
    ///     `scalefac_compress: u16` selects how the scalefactor bit lengths split into `slen1` and `slen2`.
    ///     `u16` holds both the 4-bit MPEG-1 field and the 9-bit MPEG-2 field;
    ///     its sibling `u8` cannot hold the MPEG-2 value and `u32` is wider.
    /// Why:
    ///     The scalefactor stage looks up the compression table with this index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scalefac_compress: number
    /// ```
    pub scalefac_compress: u16,
    /// What:
    ///     `window_switching: bool` is true when the block type is not `Long`,
    ///     meaning the encoder switched windows.
    ///     Its sibling `u8` would store the raw bit;
    ///     the flag is only tested for true/false,
    ///     so `bool` reads directly.
    /// Why:
    ///     The side-information parser and scalefactor stage branch on whether window switching is active.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// window_switching: boolean
    /// ```
    pub window_switching: bool,
    /// What:
    ///     `block_type: BlockType` is the window sequence sent for this granule.
    ///     Its sibling field `window_switching` says whether switching is active;
    ///     this enum says which of the four sequences it is.
    /// Why:
    ///     The inverse transform and alias reduction need the exact window shape for the block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// block_type: BlockType
    /// ```
    pub block_type: BlockType,
    /// What:
    ///     `mixed_block: bool` is true for `Start` and `Stop` blocks where the lowest two subbands
    ///     stay in long-block form while the rest use short blocks.
    ///     Its sibling `u8` would store the raw bit;
    ///     the decoder only tests it as a flag so `bool` is direct.
    /// Why:
    ///     Mixed blocks use different scalefactor band boundaries in their lower subbands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mixed_block: boolean
    /// ```
    pub mixed_block: bool,
    /// What:
    ///     `table_select: [u8; 3]` holds one Huffman table number per big-value region
    ///     (two regions for short blocks,
    ///     three for long blocks).
    ///     The array is fixed length 3 with the sibling `Vec<u8>` that can grow;
    ///     three is the standard's maximum region count so a fixed array avoids an allocation.
    ///     `u8` holds each 5-bit table number;
    ///     its sibling `u16` would be wider than the field.
    /// Why:
    ///     Huffman decoding picks the table for each region from this array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// table_select: [number, number, number]
    /// ```
    pub table_select: [u8; 3],
    /// What:
    ///     `subblock_gain: [u8; 3]` holds the per-window gain offset for the three short windows.
    ///     The fixed array of three mirrors the three windows;
    ///     `u8` holds each 3-bit field and its sibling `u16` would be wider.
    /// Why:
    ///     Requantization adds this gain to the short-window scalefactors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// subblock_gain: [number, number, number]
    /// ```
    pub subblock_gain: [u8; 3],
    /// What:
    ///     `region0_count: u8` is the boundary after the first big-value region in a long block.
    ///     `u8` holds the 4-bit field;
    ///     its siblings `u16` and `u32` would be wider.
    /// Why:
    ///     The Huffman stage splits big values into regions at the boundaries derived from
    ///     `region0_count` and `region1_count`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// region0_count: number
    /// ```
    pub region0_count: u8,
    /// What:
    ///     `region1_count: u8` is the boundary after the second big-value region in a long block.
    ///     `u8` holds the 4-bit field;
    ///     its siblings `u16` and `u32` would be wider.
    /// Why:
    ///     The third region starts after this boundary,
    ///     and each region reads its own Huffman table from `table_select`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// region1_count: number
    /// ```
    pub region1_count: u8,
    /// What:
    ///     `preflag: bool` adds 1 to the high-band scalefactors of a long block.
    ///     Its sibling `u8` would store the raw bit;
    ///     only its truth is tested,
    ///     so `bool` reads directly.
    /// Why:
    ///     The scalefactor stage adds the preflag table when this flag is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preflag: boolean
    /// ```
    pub preflag: bool,
    /// What:
    ///     `scalefac_scale: bool` selects the scalefactor multiplier:
    ///     false uses 0.5,
    ///     true uses 1.0.
    ///     Its sibling `u8` would store the raw bit;
    ///     a flag that selects between two steps is clearer as a boolean.
    /// Why:
    ///     Requantization combines this step multiplier with the scalefactors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scalefac_scale: boolean
    /// ```
    pub scalefac_scale: bool,
    /// What:
    ///     `count1table_select: bool` selects the Huffman table for the `count1` quad region.
    ///     Its sibling `u8` would store the raw bit;
    ///     the decoder only checks which of two tables to use,
    ///     so `bool` is direct.
    /// Why:
    ///     The Huffman stage uses this flag to choose between the two quad codebooks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// count1table_select: boolean
    /// ```
    pub count1table_select: bool,
}

/// What:
///     `struct SideInfo` holds one frame's side information for both granules and both channels.
///     `#[derive(Debug, Clone, Default, PartialEq, Eq)]` gives debug printing,
///     copying,
///     a zeroed default for empty or concealed frames,
///     and equality comparison.
/// Why:
///     The side-information parser reads one block into this value,
///     and the entropy stage needs the reservoir pointer plus per-granule,
///     per-channel recipes together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SideInfo = {
///   main_data_begin: number;
///   private_bits: number;
///   scfsi: boolean[][];
///   granules: GranuleSideInfo[][];
/// };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SideInfo {
    /// What:
    ///     `main_data_begin: u16` is the back-pointer into the bit reservoir,
    ///     where this frame's main data starts in bytes before the current frame's main-data
    ///     boundary.
    ///     `u16` holds the 9-bit MPEG-1 and 8-bit MPEG-2 pointers;
    ///     its sibling `u8` is too narrow for MPEG-1's 511-byte range and `u32` is wider.
    /// Why:
    ///     The reservoir stage uses this pointer to find where the frame's main data begins
    ///     across frame boundaries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// main_data_begin: number
    /// ```
    pub main_data_begin: u16,
    /// What:
    ///     `private_bits: u8` holds the frame's private bits,
    ///     which this decoder reads past and does not use.
    ///     `u8` holds the 5-bit MPEG-1 or 8-bit MPEG-2 field;
    ///     its sibling `u16` would be wider than the field.
    /// Why:
    ///     The side-information parser must skip those bits to reach the scalefactor selection bits,
    ///     even though their value is unused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private_bits: number
    /// ```
    pub private_bits: u8,
    /// What:
    ///     `scfsi: [[bool; 4]; 2]` is the scalefactor selection information:
    ///     for each of the two channels,
    ///     four flags say whether a scalefactor-band group reuses granule 0's scalefactors.
    ///     The nested fixed arrays hold four groups per channel without allocation;
    ///     their sibling `Vec` would grow and allocate for a fixed four-by-two table.
    ///     `bool` represents each one-bit flag;
    ///     its sibling `u8` would store the raw bit.
    /// Why:
    ///     The scalefactor stage reuses the previous granule's scalefactors for any group whose
    ///     flag is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scfsi: [[boolean, boolean, boolean, boolean], [boolean, boolean, boolean, boolean]]
    /// ```
    pub scfsi: [[bool; 4]; 2],
    /// What:
    ///     `granules: [[GranuleSideInfo; 2]; 2]` is indexed as `[granule][channel]`,
    ///     giving each granule and channel its own recipe.
    ///     The fixed array of two granules and two channels matches the standard's maximum;
    ///     its sibling `Vec` would allocate for a fixed size.
    /// Why:
    ///     MPEG-1 frames use both entries,
    ///     MPEG-2 frames use the first granule only,
    ///     and this shape lets the decoder index without branching on allocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// granules: [[GranuleSideInfo, GranuleSideInfo], [GranuleSideInfo, GranuleSideInfo]]
    /// ```
    pub granules: [[GranuleSideInfo; 2]; 2],
}

/// What:
///     `struct GranuleSpectrum` is the working buffer for one granule's decoded,
///     requantized spectrum:
///     the frequency-domain lines for both channels and each channel's nonzero line count.
///     `#[derive(Debug, Clone)]` gives debug printing and copying;
///     the default is written by the `Default` implementation below.
///     The overlap state that carries sound from one granule to the next lives in
///     `TransformState` in `decode/mod.rs`,
///     not in this buffer.
/// Why:
///     The decode pipeline threads one mutable spectrum through requantize,
///     stereo,
///     alias reduction and the inverse transform,
///     reusing the allocated arrays instead of returning a fresh zeroed spectrum per granule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GranuleSpectrum = {
///   lines: [Float32Array, Float32Array]; // 576 lines each
///   nonzero: [number, number];
/// };
/// ```
#[derive(Debug, Clone)]
pub struct GranuleSpectrum {
    /// What:
    ///     `lines: [[f32; GRANULE_LINES]; 2]` holds dequantized frequency-domain samples,
    ///     indexed as `[channel][line]`.
    ///     The fixed arrays of 576 lines avoid allocation;
    ///     their sibling `Vec<f32>` would grow and allocate on every granule.
    ///     `f32` is a 32-bit floating-point number;
    ///     its sibling `f64` would double memory and change rounding relative to the standard's
    ///     single-precision reference,
    ///     while `i32` is the quantized form before requantization.
    /// Why:
    ///     Requantization writes integer-decoded lines here,
    ///     stereo and alias reduction modify them in place,
    ///     and the inverse transform reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lines: [Float32Array, Float32Array] // [channel][line]
    /// ```
    pub lines: [[f32; GRANULE_LINES]; 2],
    /// What:
    ///     `nonzero: [usize; 2]` holds each channel's count of nonzero lines,
    ///     the boundary past which the spectrum is silent.
    ///     The fixed array holds one count per channel;
    ///     `usize` is the index type used to slice the line arrays,
    ///     while its siblings `u32` and `u16` would need casts at slice bounds.
    /// Why:
    ///     Stages can skip the silent top of the spectrum above this count,
    ///     and the decoder uses it to clear stale lines when a granule codes fewer lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nonzero: [number, number]
    /// ```
    pub nonzero: [usize; 2],
}

/// What:
///     `impl Default for GranuleSpectrum` supplies the zeroed spectrum used when a granule
///     starts or after an error.
/// Why:
///     `GranuleSpectrum` holds large fixed arrays,
///     and a zeroed value lets the decoder reuse one buffer without a constructor call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultGranuleSpectrum(): GranuleSpectrum {
///   return { lines: [new Float32Array(576), new Float32Array(576)], nonzero: [0, 0] };
/// }
/// ```
impl Default for GranuleSpectrum {
    /// What:
    ///     `default()` returns a `GranuleSpectrum` whose lines are all `0.0` and whose
    ///     nonzero counts are zero.
    /// Why:
    ///     `Default::default()` and `GranuleSpectrum::default()` construct the zeroed reusable
    ///     buffer the decoder clears and reuses between granules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): GranuleSpectrum {
    ///   return { lines: [new Float32Array(576), new Float32Array(576)], nonzero: [0, 0] };
    /// }
    /// ```
    fn default() -> Self {
        // What:
        //     `return Self { lines: [[0.0; GRANULE_LINES]; 2], nonzero: [0; 2] }` builds the
        //     struct value.
        //     `Self` is `GranuleSpectrum`;
        //     `[[0.0; GRANULE_LINES]; 2]` repeats an array of 576 floats twice,
        //     and `[0; 2]` repeats zero twice.
        //     `return` hands the value out as `default`'s result.
        // Why:
        //     The decoder needs both channels' lines cleared to `0.0` (which is also +0.0,
        //     not negative zero),
        //     and zero nonzero counts so no stale top lines are treated as live.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   lines: [new Float32Array(576), new Float32Array(576)],
        //   nonzero: [0, 0],
        // };
        // ```
        return Self {
            lines: [[0.0; GRANULE_LINES]; 2],
            nonzero: [0; 2],
        };
    }
}
