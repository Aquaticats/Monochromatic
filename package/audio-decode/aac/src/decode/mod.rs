//! How one AAC access unit becomes PCM samples (ISO/IEC 14496-3 §4.4 and §4.6).
//!
//! What:
//!     The decoder reads one compressed access unit
//!     (`raw_data_block` for plain AAC or `er_raw_data_block` for the error-resilient profiles),
//!     finds its channel elements (single channels,
//!     channel pairs,
//!     low-frequency channels,
//!     coupling channels,
//!     program-configuration elements and fill elements),
//!     decodes each channel's quantised spectrum,
//!     applies the spectral tools (M/S,
//!     intensity,
//!     TNS,
//!     prediction,
//!     coupling),
//!     transforms each spectrum into time samples with an inverse MDCT plus a windowed overlap-add,
//!     and interleaves the channels into one `DecodedAudio` buffer.
//!     The upstream `rusty_aac` 2.3.1 is the origin;
//!     Monochromatic shares the immutable windows between streams,
//!     allocates prediction history only for the profiles that read it,
//!     and retains a fixed-layout AAC-LC stream's buffers across a seek.
//!     HE-AAC (SBR and Parametric Stereo) is layered on top in [`crate::sbr`].
//! Why:
//!     Both music players decode AAC in process through this module.
//!     The top of the file holds the decoder struct and its two entry points;
//!     the sibling files hold one stage each,
//!     so a reader can follow the pipeline file by file:
//!     `decoder_setup.rs` builds a decoder,
//!     `channel_routing.rs` maps element tags to output channels,
//!     `frame.rs` reads a generic or ER frame's elements,
//!     `pair_coupling_and_fill_elements.rs` reads CPE,
//!     CCE and fill-element payloads,
//!     `channel.rs` and its siblings parse one channel's side information and spectrum,
//!     `tools.rs` applies the spectral tools,
//!     `synthesis.rs` runs the filterbank,
//!     and `output.rs` interleaves the result.
//!     Output channel order and the noise generator follow FFmpeg's model,
//!     so multichannel and noise-coded frames compare sample for sample with the reference decoder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // decode(au, pts): DecodedAudio {
//! //   const bitReader = new BitReader(au);
//! //   parseRawDataBlock(bitReader, this);
//! //   applySpectralTools(this);
//! //   imdctAndOverlapAdd(this);
//! //   return interleaveChannels(this, pts);
//! // }
//! ```

/// What:
///     `channel` holds one channel's side-information types (`Syntax`,
///     `Ltp`,
///     `Ics`),
///     the scalefactor-band lookup,
///     and the TNS and gain-control syntax of an `individual_channel_stream`.
/// Why:
///     Every element parser needs these types,
///     and the root re-exports the two functions the frame reader calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as channel from './channel.ts';
/// ```
pub(crate) mod channel;
/// What:
///     `channel_dequantise` applies pulse edits,
///     zero and intensity fills,
///     PNS noise,
///     and the `|q|^(4/3) * gain` dequantisation to one channel's bands.
/// Why:
///     The dequantisation loop is long and only runs after spectral decoding,
///     so it lives in its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as channelDequantise from './channel_dequantise.ts';
/// ```
mod channel_dequantise;
/// What:
///     `channel_routing` holds the tag-to-instance routing,
///     the `get_che` cascade copied from FFmpeg,
///     and the element allocation and layout discovery helpers.
/// Why:
///     Routing is read once per element per frame and is kept apart from the syntax parsing in `frame.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as channelRouting from './channel_routing.ts';
/// ```
mod channel_routing;
/// What:
///     `channel_spectral` is the `individual_channel_stream` reader from `global_gain` through sections,
///     scalefactors,
///     pulses,
///     TNS and the spectral Huffman decode.
/// Why:
///     It is the per-channel hot path and keeps its own file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodeIcs } from './channel_spectral.ts';
/// ```
mod channel_spectral;
/// What:
///     `channel_tns` holds the TNS reflection-coefficient table and the TNS filter parser.
/// Why:
///     TNS is an optional tool shared by every channel type,
///     and its table is large enough to own a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseTns, Tns, TnsFilter } from './channel_tns.ts';
/// ```
mod channel_tns;
/// What:
///     `decoder_setup` constructs a `Decoder`,
///     validates its configuration,
///     computes the output layout,
///     and rewinds a plain AAC-LC decoder without reallocating its channels.
/// Why:
///     Setup and reset run once per stream open or seek,
///     separate from per-frame decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as decoderSetup from './decoder_setup.ts';
/// ```
mod decoder_setup;
/// What:
///     `element` holds the per-channel state (`Sce`) and per-element state (`Element`) structs.
/// Why:
///     Sibling modules implement methods on `Decoder` and need one place that defines what an element owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Element, Sce } from './element.ts';
/// ```
mod element;
/// What:
///     `frame` reads a generic `decode_ga_frame` or error-resilient `decode_er_frame` access unit.
/// Why:
///     These are the two frame-level syntax walks that call the element parsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as frame from './frame.ts';
/// ```
mod frame;
/// What:
///     `layout` maps channel configurations and program-configuration elements to ordered output channels,
///     using the same speaker-position assignment as FFmpeg.
/// Why:
///     Both players expect a stable channel order,
///     and the layout tables are public for the SBR and player callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as layout from './layout.ts';
/// ```
pub mod layout;
/// What:
///     `layout_channel_assignments` counts paired channels and assigns speaker mask bits per height layer.
/// Why:
///     The speaker-assignment table and its fallback rules are the longest part of channel sniffing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as layoutChannelAssignments from './layout_channel_assignments.ts';
/// ```
mod layout_channel_assignments;
/// What:
///     `layout_channel_sniffing` sorts assigned channels by their channel-mask bit and handles the 22.2 order.
/// Why:
///     It turns the assigned speaker positions into the output map FFmpeg produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sniffChannelOrder } from './layout_channel_sniffing.ts';
/// ```
mod layout_channel_sniffing;
/// What:
///     `output` reports the output rate and sample count and interleaves the channel output buffers into `DecodedAudio`.
/// Why:
///     PCM interleaving runs once per decoded frame and has specialised mono,
///     stereo and multichannel loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as output from './output.ts';
/// ```
mod output;
/// What:
///     `pair_coupling_and_fill_elements` parses CPE (two channels sharing one window),
///     CCE (coupling channel) and fill-element extension payloads (SBR,
///     dynamic range,
///     unknown).
/// Why:
///     These element parsers are called by `frame.rs` and share the common-window and coupling state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as pairCouplingAndFillElements from './pair_coupling_and_fill_elements.ts';
/// ```
mod pair_coupling_and_fill_elements;
/// What:
///     `spectral` decodes Huffman-coded spectral tuples with signed lookup tables and a generic fallback.
/// Why:
///     The spectral decode is the hottest loop and is documented separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as spectral from './spectral.ts';
/// ```
pub(crate) mod spectral;
/// What:
///     `synth` is the inverse MDCT,
///     windowing and overlap-add filterbank,
///     including low-delay and LTP helpers.
/// Why:
///     Synthesis turns one channel's spectrum into time samples and keeps its overlap history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as synth from './synth.ts';
/// ```
pub(crate) mod synth;
/// What:
///     `synthesis` calls the filterbank for each element,
///     applies coupling around the transform
///     and hand off SBR payloads to the high-efficiency stage.
/// Why:
///     The order of coupling before and after IMDCT is part of the AAC standard and is kept in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as synthesis from './synthesis.ts';
/// ```
mod synthesis;
/// What:
///     `tools` applies the spectral tools:
///     M/S stereo,
///     intensity stereo,
///     TNS filtering,
///     AAC-Main prediction and dependent coupling.
/// Why:
///     These run on dequantised spectra before synthesis and are shared across profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tools from './tools.ts';
/// ```
pub(crate) mod tools;

/// What:
///     `SbrPhase` is the SBR noise and sinusoid table position pair a caller can restore at a repeated in-band header.
/// Why:
///     The public decoder API exposes it so `core-rust` can replay a header across a seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export type { SbrPhase } from '../sbr/dec.ts';
/// ```
pub use crate::sbr::dec::SbrPhase;
/// What:
///     `Element` is the decoder's stored element type,
///     re-exported so the test sidecar and sibling modules
///     can name it without reaching into the private `element` module.
/// Why:
///     `Element` is the unit `Decoder::elements` stores,
///     and naming it in one re-export keeps the module tree readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export type { Element } from './element.ts';
/// ```
pub(crate) use element::Element;

/// What:
///     `BitReader` reads bits from an access unit at a bit position.
/// Why:
///     Every syntax walk in this module reads fields through it,
///     and `advance` also asks it for the consumed bit count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `StreamConfig` carries the object type,
///     sample rate,
///     frame length,
///     channel configuration and extension flags.
/// Why:
///     `Decoder` keeps one copy as its immutable configuration and the setup code reads it to choose windows and profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { StreamConfig } from '../config.ts';
/// ```
use crate::config::StreamConfig;
/// What:
///     `DecodedAudio` is the returned sample rate,
///     channel count and interleaved `f32` samples;
///     `Result` is this crate's error-or-value type.
/// Why:
///     The public decode methods return `Result<DecodedAudio>` and their siblings return shorter results with the same error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { DecodedAudio, type Result } from '../lib.ts';
/// ```
use crate::{
    DecodedAudio,
    Result,
};
/// What:
///     `Syntax` is the copy of the stream's object type,
///     sampling-frequency index and frame length
///     that the channel parsers read.
/// Why:
///     Passing this small `Copy` struct to every channel parser avoids threading the whole `StreamConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Syntax } from './channel.ts';
/// ```
use channel::Syntax;
/// What:
///     `OutputConfig` says which element feeds which output channel and in what order;
///     `Tag` identifies one element by type,
///     tag and speaker position.
/// Why:
///     `Decoder` keeps the current output configuration and the discovery list is made of tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { OutputConfig, type Tag } from './layout.ts';
/// ```
use layout::{
    OutputConfig,
    Tag,
};

/// What:
///     `ID_SCE` is the 3-bit syntax element id of a single channel element (for example one mono channel).
/// Why:
///     The frame parser compares each element id against this constant instead of a bare number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_SCE = 0;
/// ```
const ID_SCE: u32 = 0;
/// What:
///     `ID_CPE` is the 3-bit id of a channel pair element,
///     whose two channels share one window and optional stereo tools.
/// Why:
///     Stereo and multichannel streams carry most audio in CPE elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_CPE = 1;
/// ```
const ID_CPE: u32 = 1;
/// What:
///     `ID_CCE` is the 3-bit id of a coupling channel element,
///     whose signal is scaled into other channels.
/// Why:
///     Coupling changes other channels' spectra before or after the transform,
///     so the frame parser must route it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_CCE = 2;
/// ```
const ID_CCE: u32 = 2;
/// What:
///     `ID_LFE` is the 3-bit id of a low-frequency effects element,
///     a single channel below the main band.
/// Why:
///     LFE uses the single-channel path but has its own id for routing and excludes its band parity rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_LFE = 3;
/// ```
const ID_LFE: u32 = 3;
/// What:
///     `ID_DSE` is the 3-bit id of a data stream element that carries non-audio bytes in the frame.
/// Why:
///     The parser skips its payload while counting bits so the next element stays aligned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_DSE = 4;
/// ```
const ID_DSE: u32 = 4;
/// What:
///     `ID_PCE` is the 3-bit id of a program configuration element that describes a custom channel layout.
/// Why:
///     A stream with channel configuration 0 learns its layout from this element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_PCE = 5;
/// ```
const ID_PCE: u32 = 5;
/// What:
///     `ID_FIL` is the 3-bit id of a fill element that carries extension payloads such as SBR.
/// Why:
///     The frame parser routes fill payloads to the extension reader rather than to a channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_FIL = 6;
/// ```
const ID_FIL: u32 = 6;
/// What:
///     `ID_END` is the 3-bit id that marks the end of an AAC access unit.
/// Why:
///     The element loop stops here and the bit reader's position then sizes the consumed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ID_END = 7;
/// ```
const ID_END: u32 = 7;

/// What:
///     `EXT_DYNAMIC_RANGE` is the 4-bit fill-payload type of a dynamic range control extension.
/// Why:
///     The parser must skip the variable-length DRC payload to reach the next fill extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const EXT_DYNAMIC_RANGE = 11;
/// ```
const EXT_DYNAMIC_RANGE: u32 = 11;
/// What:
///     `EXT_SBR_DATA` is the 4-bit fill-payload type of a spectral band replication payload without CRC.
/// Why:
///     This decoder forwards the raw bits to the SBR stage when it meets this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const EXT_SBR_DATA = 13;
/// ```
const EXT_SBR_DATA: u32 = 13;
/// What:
///     `EXT_SBR_DATA_CRC` is the 4-bit fill-payload type of an SBR payload that starts with a CRC byte.
/// Why:
///     SBR needs to know whether the payload includes the CRC byte before reading the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const EXT_SBR_DATA_CRC = 14;
/// ```
const EXT_SBR_DATA_CRC: u32 = 14;

/// What:
///     `Decoder` is the stateful AAC decoder for one elementary stream.
///     It keeps the immutable stream configuration,
///     the shared synthesis windows,
///     the per-element channel state,
///     the current output layout,
///     the noise generator state,
///     and the SBR and partial-frame bookkeeping.
/// Why:
///     AAC frames share overlap history,
///     predictor state and noise state with earlier frames,
///     so a stream needs one persistent object that `decode` or `advance` updates frame by frame.
///     The fields are private to this module's tree,
///     so sibling files implement one method group each while
///     this struct stays the single description of what is remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Decoder {
///   cfg: StreamConfig;
///   syntax: Syntax;
///   windows: Windows;
///   elements: (Element | undefined)[][];
///   partial: boolean;
///   oc: OutputConfig;
///   rng: number;
///   // ...SBR and layout-discovery state...
///   decode(au: Uint8Array, pts: number | null): DecodedAudio { /* ... */ }
///   advance(au: Uint8Array): number { /* ... */ }
/// }
/// ```
pub struct Decoder {
    /// What:
    ///     `cfg: StreamConfig` is the parsed configuration the decoder was built with:
    ///     audio object type,
    ///     sample rate,
    ///     frame length,
    ///     channel configuration,
    ///     PCE,
    ///     and SBR/PS flags.
    /// Why:
    ///     The setup code,
    ///     SBR routing and output-rate calculation all read it,
    ///     and it never changes after construction.
    cfg: StreamConfig,
    /// What:
    ///     `syntax: Syntax` is the compact view of `cfg` that the per-channel parsers accept:
    ///     object type,
    ///     sampling-frequency index and frame length.
    /// Why:
    ///     It is `Copy` and small,
    ///     so passing it to channel parsers avoids borrowing the whole configuration.
    syntax: Syntax,
    /// What:
    ///     `windows: &'static synth::Windows` points at the immutable synthesis window pair for this frame length,
    ///     cached once per transform length so streams share it.
    /// Why:
    ///     Computing a Kaiser-Bessel-derived window on every open dominated setup;
    ///     a `'static` borrow lets every stream reuse the one computed window without owning a copy.
    windows: &'static synth::Windows,
    /// What:
    ///     `ld_sine: Vec<f32>` holds the first half of the long sine window for low-delay transforms (512 or 480 samples).
    /// Why:
    ///     Low-delay streams have a transform length the shared 1024/960 window does not cover,
    ///     and they are rare enough that one small owned vector per such decoder is cheap.
    ld_sine: Vec<f32>,
    /// What:
    ///     `ld_low_overlap: Vec<f32>` holds the short low-overlap sine window (a quarter of the frame) for low-delay transforms.
    /// Why:
    ///     AAC-LD and AAC-ELD overlap only a quarter frame with the previous block,
    ///     so the filterbank needs this second short window beside `ld_sine`.
    ld_low_overlap: Vec<f32>,
    /// What:
    ///     `elements: Vec<Vec<Option<Box<Element>>>>` is a four-by-sixteen table indexed by element type and tag.
    ///     Each slot holds the persistent state of one element instance seen in this stream,
    ///     boxed so the table's entries stay small and moving the table does not move channel buffers.
    /// Why:
    ///     AAC tags are 4-bit (16 possibilities) and types are SCE,
    ///     CPE,
    ///     CCE and LFE (4),
    ///     so a fixed rectangular table finds an element in two index operations without a hash map.
    ///     `Vec<Box<Element>>` is used rather than a flat array because unused slots must stay absent and the
    ///     table is built at run time after the layout is known.
    elements: Vec<Vec<Option<Box<Element>>>>,
    /// What:
    ///     `partial: bool` is true when the previous block failed part-way and may have left elements marked present
    ///     with half-updated state.
    /// Why:
    ///     The next successful frame must clear those stale `present` flags before rendering,
    ///     otherwise it would mix a new window shape with an old TNS layout and index past the spectrum;
    ///     the flag lets `advance` run that cleanup only after a failure.
    partial: bool,
    /// What:
    ///     `oc: OutputConfig` is the current output channel order and element allocation map.
    /// Why:
    ///     Reading a frame routes elements through `oc.tag_to_instance`,
    ///     and collecting output walks `oc.outputs`.
    oc: OutputConfig,
    /// What:
    ///     `chan_config: u8` is the configuration's `channelConfiguration` index,
    ///     with 0 meaning PCE-routed.
    /// Why:
    ///     The routing cascade and the rewind check need the configuration number,
    ///     and a stream may change from 1 to 2 when a mono configuration carries a CPE,
    ///     so it is mutable.
    chan_config: u8,
    /// What:
    ///     `tags_mapped: usize` counts how many elements the current frame has routed so far.
    /// Why:
    ///     The indexed-configuration fallbacks in `get_che` choose a slot based on the arrival order of elements,
    ///     and this counter is reset to zero at the start of every frame.
    tags_mapped: usize,
    /// What:
    ///     `rng: u32` is the linear-congruential generator state used for perceptual noise substitution (PNS).
    /// Why:
    ///     PNS noise bands must reproduce the reference decoder's sequence across frames,
    ///     so the generator state persists in the decoder and resets to `INITIAL_RNG` on open and rewind.
    rng: u32,
    /// What:
    ///     `saw_sbr: bool` records whether any fill element in any frame carried an SBR payload.
    /// Why:
    ///     Implicit HE-AAC is signalled by SBR appearing in the fill elements,
    ///     and `rewind_lc` refuses to reuse a decoder once it has seen SBR.
    saw_sbr: bool,
    /// What:
    ///     `restore_sbr: Option<SbrPhase>` is a caller-supplied SBR table position to use for the next packet only.
    /// Why:
    ///     The MP4 caller replays a repeated in-band header after a seek,
    ///     and the phase must not leak into later packets.
    restore_sbr: Option<SbrPhase>,
    /// What:
    ///     `observed_sbr: Option<SbrPhase>` is the SBR table position observed before synthesis of the last valid
    ///     in-band SBR header in the current packet.
    /// Why:
    ///     The caller learns the phase from uninterrupted playback through this field and replays it later.
    observed_sbr: Option<SbrPhase>,
    /// What:
    ///     `sbr_state: Option<bool>` is whether SBR is explicitly present (`Some(true)`),
    ///     explicitly absent
    ///     (`Some(false)`),
    ///     or not yet signalled (`None`).
    /// Why:
    ///     HE-AAC can be signalled in the configuration,
    ///     in an in-band header,
    ///     or only implicitly by fill payloads;
    ///     the three states decide whether an SBR payload is rebuilt,
    ///     ignored,
    ///     or accepted after the first frame.
    sbr_state: Option<bool>,
    /// What:
    ///     `ps_state: Option<bool>` is whether Parametric Stereo is explicitly on (`Some(true)`),
    ///     explicitly off (`Some(false)`),
    ///     or undecided (`None`).
    /// Why:
    ///     A mono SBR stream may carry implicit PS and output two channels,
    ///     so the output layout is built after this decision and rebuilt if an in-band header first turns PS on.
    ps_state: Option<bool>,
    /// What:
    ///     `locked: bool` becomes true after the first frame with audio has been parsed.
    /// Why:
    ///     An implicit SBR payload that appears for the first time after the first audio frame is ignored,
    ///     matching FFmpeg,
    ///     while one in the very first frame switches the stream to HE-AAC.
    locked: bool,
    /// What:
    ///     `buf: Vec<f32>` is the scratch buffer the inverse MDCT writes its raw time samples into before windowing.
    /// Why:
    ///     Reusing one 2048-sample vector per decoder avoids allocating scratch on every channel and frame.
    buf: Vec<f32>,
    /// What:
    ///     `discovery: Option<Vec<Tag>>` collects element tags in arrival order while a stream with no initial layout
    ///     (raw access units with no configuration,
    ///     or channel configuration 0 without a PCE) has not yet seen a full frame.
    /// Why:
    ///     Once the first frame finishes,
    ///     `discovered_layout` turns this arrival list into speaker positions and the list is cleared;
    ///     keeping `None` afterwards marks the layout as fixed.
    discovery: Option<Vec<Tag>>,
}

/// What:
///     `INITIAL_RNG` is the linear-congruential generator seed used for PNS when a decoder opens or rewinds.
/// Why:
///     The reference decoder starts from this exact state,
///     so noise-coded bands are reproducible sample for sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const INITIAL_RNG = 0x1f2e3d4c;
/// ```
const INITIAL_RNG: u32 = 0x1f2e3d4c;

/// What:
///      holds the public entry points ,
///       and .
///     The other method groups live in sibling files that also write  blocks.
/// Why:
///     Reading these three methods first shows the whole frame lifecycle before any stage detail.
///
/// In TS you'd write (pseudocode):
///
impl Decoder {
    /// What:
    ///     `decode` decodes one access unit and returns its interleaved PCM samples with the presentation timestamp.
    ///     `au` is the compressed packet bytes and `pts` is the caller's timestamp,
    ///     passed through unchanged.
    /// Why:
    ///     This is the main entry point both music players and the MP4 reader call for each packet.
    ///     It throws away the consumed byte count because container readers that need it call `decode_block`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(au: Uint8Array, pts: number | null): DecodedAudio {
    ///   return this.decodeBlock(au, pts)[0];
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] for a malformed access unit and
    /// [`Error::Unsupported`] for a syntax element this decoder does not implement.
    /// The decoder stays usable:
    /// feed the next access unit after an error.
    pub fn decode(
        &mut self,
        au: &[u8],
        pts: Option<i64>,
    ) -> Result<DecodedAudio> {
        // What: `&mut self` lends the decoder for mutation; `&[u8]` lends the packet bytes read-only;
        // `Option<i64>` is `number | null` in TypeScript. `?` returns early on an error, else gives the tuple's first field.
        // Why: Decoding updates overlap, predictor and noise state, so the decoder must be mutable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decodeBlock(au, pts)[0];
        // ```
        return Ok(self.decode_block(au, pts)?.0);
    }

    /// What:
    ///     `decode_block` decodes one access unit and returns both the PCM and the number of compressed bytes it used,
    ///     rounded up to a byte after the `ID_END` marker.
    /// Why:
    ///     Containers that pack several AAC blocks into one frame need to know where the next block starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeBlock(au: Uint8Array, pts: number | null): [DecodedAudio, number] {
    ///   const consumed = this.advance(au);
    ///   return [this.collectOutput(pts), consumed];
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`decode`](Self::decode).
    pub fn decode_block(
        &mut self,
        au: &[u8],
        pts: Option<i64>,
    ) -> Result<(DecodedAudio, usize)> {
        // What: `self.advance(au)?` parses the frame and updates history; `?` propagates a malformed frame before output.
        // Why: The byte count comes from the bit position the parser stopped at, and output is built only after success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const consumed = this.advance(au);
        // return [this.collectOutput(pts), consumed];
        // ```
        let consumed = self.advance(au)?;
        return Ok((self.collect_output(pts), consumed));
    }

    /// What:
    ///     `advance` parses one access unit and updates every buffer,
    ///     predictor and overlap state,
    ///     without allocating or filling the interleaved output vector,
    ///     and returns the consumed byte count.
    /// Why:
    ///     A seek discards the samples of several packets while it primes the filterbank;
    ///     skipping interleaving during those packets saves work that would immediately be dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advance(au: Uint8Array): number {
    ///   const r = new BitReader(au);
    ///   if (this.partial) clearPresent(elements);
    ///   this.partial = true;
    ///   const result = this.cfg.isEr() ? this.decodeErFrame(r) : this.decodeGaFrame(r);
    ///   this.restoreSbr = undefined;
    ///   result.throwOnError();
    ///   this.partial = false;
    ///   return Math.ceil(r.position / 8);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the same packet errors as [`decode`](Self::decode).
    pub fn advance(
        &mut self,
        au: &[u8],
    ) -> Result<usize> {
        // What: `BitReader::new(au)` wraps the borrowed packet in a bit cursor starting at bit zero.
        // Why: Every AAC field is read most-significant-bit first from a continuous bit stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const r = new BitReader(au);
        // ```
        let mut r = BitReader::new(au);
        // `self.observed_sbr = None` clears last packet's observation; only a header in this packet may set it.
        self.observed_sbr = None;
        // Only elements parsed in THIS block may be rendered. A block that
        // fails part-way leaves its elements marked present with half-updated
        // state (e.g. a new long-window ICS beside the previous frame's
        // eight-window TNS); without this, a later block that does not carry
        // them rendered that mix and indexed past the spectrum (fuzz finding).
        // A successful block ends with every flag cleared already, so the walk
        // runs only after a failure.
        if self.partial {
            // What: `iter_mut().flatten().flatten()` walks every present `Box<Element>` in the two-level table.
            // Why: Clearing every `present` flag forces the next frame to decode fresh elements before rendering.
            for el in self.elements.iter_mut().flatten().flatten() {
                // `el.present = false` marks the stale element as absent for this frame.
                el.present = false;
            }
        }
        // Mark the frame as in progress so an error leaves `partial` true for the next call.
        self.partial = true;
        // What: `if self.cfg.is_er()` chooses the error-resilient frame syntax; `&mut r` lends the reader so parsing can advance it.
        // Why: Error-resilient profiles carry a different fixed element order than generic AAC.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.cfg.isEr() ? this.decodeErFrame(r) : this.decodeGaFrame(r);
        // ```
        let result = if self.cfg.is_er() {
            self.decode_er_frame(&mut r)
        } else {
            self.decode_ga_frame(&mut r)
        };
        // A restored SBR phase applies only to the packet that consumed it.
        self.restore_sbr = None;
        // What: `result?` returns the frame error before clearing `partial`; on success execution continues.
        // Why: A failed frame keeps `partial` true so the next call clears half-updated elements.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result.throwOnError();
        // ```
        result?;
        // The frame parsed completely, so no stale elements remain for the next call to clean.
        self.partial = false;
        // What: `r.position()` is the bit index after the last read; `div_ceil(8)` rounds it up to whole bytes.
        // Why: Access units are byte-aligned after `ID_END`, and callers advance their packet cursor by this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.ceil(r.position / 8);
        // ```
        return Ok(r.position().div_ceil(8));
    }
}

/// What:
///     `tests` is the sidecar module holding the decoder-state unit tests.
/// Why:
///     Test code is kept out of the shipped file by the repository rule `rust/tests-in-sidecars`
///     and stays in the file's own `decode` module so it can reach private definitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mod_tests.ts';
/// ```
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
