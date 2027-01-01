//! The decoder state and the two public entry points that turn one frame into audio or granule work.
//!
//! What:
//!     `Mp3Decode` owns everything a streaming decoder must remember between frames:
//!     the bit reservoir,
//!     the transform history,
//!     the reused granule spectrum,
//!     the per-channel watermark of its zero tail and the last concealment flag.
//!     `decode_frame` runs one frame through the entropy stage and the transform stage per granule
//!     and returns interleaved PCM floats.
//!     `decode_frame_entropy` runs only the entropy stage and returns owned [`GranuleWork`] values
//!     for a caller that wants to hand granules to another thread;
//!     no caller in this repository uses it,
//!     and the shared player calls `decode_frame`.
//!     Example:
//!     an MPEG-1 stereo frame has two granules of 576 lines per channel,
//!     so `decode_frame` returns `2 * 576 * 2 = 2304` floats:
//!     left 0,
//!     right 0,
//!     left 1,
//!     right 1,
//!     and so on.
//! Why:
//!     This file is the boundary the shared music player calls through [`crate::Mp3Decode`].
//!     Keeping the state structure and the two entry points together makes clear which state a frame changes
//!     (the reservoir stays on a refused frame's main data,
//!     the transform history resets only when a decoded frame exceeds the output bound).
//! Gotcha:
//!     A frame whose side information is invalid still feeds its main-data bytes into the reservoir,
//!     because later frames' `main_data_begin` pointers count through those bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Mp3Decode {
//!   reservoir = new Reservoir(); transform = new TransformState();
//!   lastConcealed = false; spectrum = new GranuleSpectrum(); dirty = [0, 0];
//!   decodeFrame(header: FrameHeader, sideInfo: Uint8Array, mainData: Uint8Array): Float32Array;
//!   decodeFrameEntropy(header: FrameHeader, sideInfo: Uint8Array, mainData: Uint8Array): GranuleWork[];
//!   lastFrameConcealed(): boolean;
//! }
//! ```

/// What:
///     `Error` is the crate's decoding-failure enum and `Result<T>` is its result alias.
/// Why:
///     Bad side information and out-of-bound PCM are reported as errors so the caller can drop one frame
///     and keep decoding the stream.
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
///     `GRANULE_LINES` is the fixed 576 spectral lines per granule per channel,
///     `GranuleSideInfo` is one granule's per-channel decode recipe,
///     and `GranuleSpectrum` is the two-channel line array the stages share.
/// Why:
///     The state owns one reusable spectrum,
///     the work record carries one granule's side info and spectrum,
///     and the PCM capacity calculation uses the fixed line count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, type GranuleSideInfo, type GranuleSpectrum } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
};
/// What:
///     `FrameHeader` carries the version,
///     channel mode and sample rate that every frame decode reads.
/// Why:
///     The channel count sizes the output vector and the version decides how many granules the frame has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader } from '../header.ts';
/// ```
use crate::header::FrameHeader;

/// What:
///     `entropy` is the stage-1 loop,
///     `reservoir` owns the carried main-data bytes,
///     and `TransformState` is the stage-2 state this file drives per granule.
/// Why:
///     `decode_frame` lends the transform state and output vector to `entropy`'s granule callback,
///     while `decode_frame_entropy` only needs the entropy stage and the reservoir.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { entropy } from './entropy_stage.ts';
/// // import { Reservoir } from './reservoir.ts';
/// // import { TransformState } from './transform_state.ts';
/// ```
use super::{
    entropy_stage::entropy,
    reservoir,
    transform_state::TransformState,
};

/// What the serial frame path lends to the entropy stage:
/// the transform state,
/// the channel count and the output vector.
///
/// What:
///     `struct PcmSink` groups the three mutable inputs the per-granule callback needs for `decode_frame`.
///     Its fields are borrowed for the duration of the entropy call.
/// Why:
///     Passing one state value and a named function path lets the entropy loop call the transform
///     without a closure that captures those three variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PcmSink = { transform: TransformState; channels: number; pcm: number[] };
/// ```
struct PcmSink<'a> {
    /// The transform state that turns one granule spectrum into PCM.
    transform: &'a mut TransformState,
    /// The number of coded channels in the frame being decoded.
    channels: usize,
    /// The output vector the frame's PCM samples append to.
    pcm: &'a mut Vec<f32>,
}

/// Run one granule's transform and append its PCM samples to the frame output.
///
/// What:
///     `fn write_granule(sink, side, spectrum)` calls `TransformState::granule_to_pcm` with the factored kernel
///     selected and appends the result to `sink.pcm`.
/// Why:
///     `decode_frame` hands this named function path plus a `PcmSink` to `entropy`;
///     the loop then calls it once per granule without a closure capturing the transform and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeGranule(sink: PcmSink, side: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum): void {
///   sink.transform.granuleToPcm(side, spectrum, sink.channels, sink.pcm);
/// }
/// ```
fn write_granule(
    sink: &mut PcmSink<'_>,
    side: &[GranuleSideInfo; 2],
    spectrum: &mut GranuleSpectrum,
) {
    let PcmSink {
        transform,
        channels,
        pcm,
    } = sink;
    // What: run the transform stage for this granule with the factored synthesis kernel.
    // Why: the serial frame path writes samples directly into the frame's PCM vector.
    transform.granule_to_pcm::<true>(side, spectrum, *channels, pcm);
}

/// Copy one finished granule into an owned work record for `decode_frame_entropy`.
///
/// What:
///     `fn collect_granule(out, side, spectrum)` pushes a [`GranuleWork`] cloning the side information and spectrum
///     into `out`.
/// Why:
///     `decode_frame_entropy` hands this named function path plus the output vector to `entropy`;
///     no closure needs to capture the output vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectGranule(out: GranuleWork[], side: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum): void {
///   out.push({ side: clone(side), spectrum: clone(spectrum) });
/// }
/// ```
fn collect_granule(
    out: &mut Vec<GranuleWork>,
    side: &[GranuleSideInfo; 2],
    spectrum: &mut GranuleSpectrum,
) {
    // What: append one owned work record with clones of the side info and spectrum.
    // Why: a caller of `decode_frame_entropy` keeps these records after `entropy` returns and may send them to another thread.
    out.push(GranuleWork {
        side: side.clone(),
        spectrum: spectrum.clone(),
    });
}

/// One granule handed from the entropy stage to the transform stage.
///
/// What:
///     `struct GranuleWork` owns one granule's per-channel side information and its finished dequantized spectrum.
///     Its sibling `&GranuleSpectrum` would borrow the decoder's reusable buffer;
///     this type exists for callers that want owned granules to send to another thread,
///     so it clones the spectrum out of the reusable buffer.
/// Why:
///     `decode_frame_entropy` returns a vector of these records;
///     `decode_frame` avoids building them and hands the buffer straight to the transform instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GranuleWork = { side: [GranuleSideInfo, GranuleSideInfo]; spectrum: GranuleSpectrum };
/// ```
pub struct GranuleWork {
    /// The two channels' side information for this granule.
    ///
    /// What:
    ///     `side: [GranuleSideInfo; 2]` holds one side-information record per channel in a fixed two-element array.
    ///     Its sibling `Vec<GranuleSideInfo>` would allocate and allow a length other than two;
    ///     the format has at most two channels per frame,
    ///     so the array is exact.
    /// Why:
    ///     The transform stage reads each channel's window shape and mixed-block flag from these records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// side: [GranuleSideInfo, GranuleSideInfo];
    /// ```
    pub side: [GranuleSideInfo; 2],
    /// The dequantized spectrum of this granule's two channels.
    ///
    /// What:
    ///     `spectrum: GranuleSpectrum` owns the 576 dequantized lines per channel plus each channel's nonzero count.
    ///     Its sibling `&mut GranuleSpectrum` would borrow the decoder's reusable buffer;
    ///     this record owns its spectrum so it can outlive the call and travel to another thread.
    /// Why:
    ///     The transform stage reads these lines to produce PCM.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spectrum: GranuleSpectrum;
    /// ```
    pub spectrum: GranuleSpectrum,
}

/// Persistent decoder state across frames.
///
/// What:
///     `struct Mp3Decode` owns the bit reservoir,
///     the transform state,
///     the one reused granule spectrum and its dirty watermark,
///     and the last-frame concealment flag.
///     Its sibling `TransformState` holds only the transform half;
///     this structure exists because the public decoder must own both stages and their shared boundary.
/// Why:
///     Streaming decode keeps state from frame to frame:
///     main-data bytes from earlier frames and the overlap/synthesis history both affect the next frame's samples.
///     One owned structure keeps that state alive across calls.
///     It derives `Default` so a new decoder starts from silence and an empty reservoir.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Mp3Decode {
///   reservoir = new Reservoir();
///   transform = new TransformState();
///   lastConcealed = false;
///   spectrum = new GranuleSpectrum();
///   dirty: [number, number] = [0, 0];
/// }
/// ```
#[derive(Default)]
pub struct Mp3Decode {
    /// Carries leftover main-data bytes between frames (`main_data_begin`).
    ///
    /// What:
    ///     `reservoir: reservoir::Reservoir` is the rolling byte buffer that joins saved tail bytes with each frame's
    ///     new main data.
    ///     Its sibling type `Vec<u8>` would expose raw bytes without the 512-byte reach-back rule;
    ///     the named type keeps that rule inside its methods.
    /// Why:
    ///     Frames can borrow up to 511 bytes of main data from earlier frames through `main_data_begin`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reservoir = new Reservoir();
    /// ```
    reservoir: reservoir::Reservoir,
    /// The transform half (IMDCT overlap + synthesis FIFO).
    ///
    /// What:
    ///     `transform: TransformState` owns the overlap tails,
    ///     synthesis rings,
    ///     ring heads,
    ///     scratch time array and twin flag.
    ///     Its sibling `Box<TransformState>` is used by the player when it stores the decoder behind a pointer;
    ///     inside the decoder the value is owned directly to avoid an extra allocation.
    /// Why:
    ///     The transform state carries from granule to granule and must be reset when a frame is refused for amplitude.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transform = new TransformState();
    /// ```
    transform: TransformState,
    /// Every granule of the last frame decoded was silence standing in for
    /// main data that is not there (see [`Self::last_frame_concealed`]).
    ///
    /// What:
    ///     `last_concealed: bool` records whether the most recent successful frame consisted only of concealed silent granules.
    ///     Its sibling `u8` would be a flag with arithmetic;
    ///     a boolean states the two-valued meaning directly.
    /// Why:
    ///     The player uses this to tell a real silent frame from a stream that starts inside missing reservoir data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastConcealed = false;
    /// ```
    last_concealed: bool,
    /// The granule spectrum the entropy stage writes and the transform reads,
    /// reused so a granule does not start by zeroing 4.6 KB (see `entropy`).
    ///
    /// What:
    ///     `spectrum: GranuleSpectrum` is the one reusable 576-line-per-channel buffer that each granule writes and then
    ///     the transform reads.
    ///     Its sibling `Vec<GranuleSpectrum>` would allocate per granule;
    ///     reusing one buffer avoids that allocation and repeated zeroing.
    /// Why:
    ///     A granule's 4.6 KB spectrum is written then consumed immediately;
    ///     the dirty watermark below tracks how much of it needs clearing next time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spectrum = new GranuleSpectrum();
    /// ```
    spectrum: GranuleSpectrum,
    /// Per channel,
    /// the line `spectrum` is +0.0 from:
    /// what the last granule wrote,
    /// and what the transform spread from it,
    /// lies below (see `touched_lines`).
    ///
    /// What:
    ///     `dirty: [usize; 2]` holds one line index per channel above which the reused spectrum is known to be +0.0.
    ///     Its sibling `u32` would need casts for slicing;
    ///     `usize` indexes the fixed line array directly.
    /// Why:
    ///     Each granule clears only the range the previous one touched,
    ///     then updates this watermark from the new granule's coded height.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dirty: [number, number] = [0, 0];
    /// ```
    dirty: [usize; 2],
}

/// The public operations on the streaming decoder.
///
/// What:
///     This block holds `new`,
///     `decode_frame`,
///     `decode_frame_entropy` and `last_frame_concealed`.
///     `decode_frame` is the full pipeline;
///     `decode_frame_entropy` exposes the first stage alone for owned granules,
///     with no caller in this repository;
///     `last_frame_concealed` reports whether the last frame was only concealment silence.
/// Why:
///     All four act on `Mp3Decode`'s persistent state,
///     so they sit beside the one structure that defines that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Mp3Decode.
/// ```
impl Mp3Decode {
    /// Create a fresh decoder with an empty reservoir and silent transform history.
    ///
    /// What:
    ///     `fn new() -> Self` returns `Self::default()`.
    /// Why:
    ///     Callers construct a decoder or replace it after a seek through this name instead of listing its fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newDecoder(): Mp3Decode { return new Mp3Decode(); }
    /// ```
    #[must_use]
    pub fn new() -> Self {
        // What: return the all-default decoder state.
        // Why: a fresh stream starts with no reservoir bytes, silent transform history and a clean spectrum.
        return Self::default();
    }

    /// Decode one frame's side-info + main-data into interleaved PCM samples.
    ///
    /// What:
    ///     `fn decode_frame(header, side_info_bytes, frame_main_data) -> Result<Vec<f32>>` runs one complete MP3 frame
    ///     through side-information parsing,
    ///     reservoir assembly,
    ///     Huffman and requantization,
    ///     joint stereo,
    ///     alias reduction,
    ///     hybrid IMDCT and polyphase synthesis,
    ///     returning the frame's interleaved PCM floats.
    ///     Example:
    ///     an MPEG-1 mono frame returns `2 * 576 = 1152` floats;
    ///     an MPEG-1 stereo frame returns `2 * 2 * 576 = 2304` floats.
    /// Why:
    ///     This is the entry point the shared music player calls for each MP3 frame.
    ///     Running each granule straight from entropy into transform avoids allocating and copying a work record per granule.
    ///
    /// # Errors
    /// Whatever [`decode_frame_entropy`](Self::decode_frame_entropy) returns
    /// (a frame whose side information is invalid),
    /// and [`Error::InvalidData`](crate::Error::InvalidData) for a frame that
    /// decodes beyond [`MAX_OUTPUT_AMPLITUDE`](crate::MAX_OUTPUT_AMPLITUDE).
    /// Such a frame is to be dropped;
    /// the decoder stays usable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeFrame(header: FrameHeader, sideInfoBytes: Uint8Array, frameMainData: Uint8Array): Float32Array
    /// ```
    pub fn decode_frame(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<f32>> {
        // What: read how many channels this frame codes.
        // Why: output length and the per-granule transform both need the channel count.
        let channels = header.channel_mode.channels();
        // What: allocate the output vector with room for every granule's samples.
        // Why: reserving the exact capacity lets the transform write directly into spare slots without reallocation.
        let mut pcm = Vec::with_capacity(header.version.granules() * GRANULE_LINES * channels);
        // Each granule goes from the entropy stage straight into the transform
        // stage, by reference. The serial path used to collect the frame's
        // granules into a `Vec<GranuleWork>` first -- an allocation per frame,
        // and every granule's spectrum (4.6 KB) copied in and copied out again.
        // The two stages own disjoint state, so running them per granule rather
        // than per frame changes nothing they compute.
        // What: destructure the decoder state into mutable borrows of its fields.
        // Why: `entropy` borrows the reservoir and spectrum while the callback borrows the transform and output.
        let Self {
            reservoir,
            transform,
            last_concealed,
            spectrum,
            dirty,
        } = self;
        // What: clear the previous frame's concealment flag before attempting this frame.
        // Why: a refused frame must report `false` even if the previous frame was concealed.
        *last_concealed = false;
        // What: run the entropy loop and hand each finished granule to the transform stage by reference.
        // Why: this is the serial frame path;
        // `granule_to_pcm::<true>` writes the granule's PCM directly into `pcm`.
        // In TS you'd write (pseudocode):
        // ```ts
        // lastConcealed = entropy(reservoir, [spectrum, dirty], header, sideInfoBytes, frameMainData,
        //   (side, s) => transform.granuleToPcm(side, s, channels, pcm));
        // ```
        let mut sink = PcmSink {
            transform,
            channels,
            pcm: &mut pcm,
        };
        *last_concealed = entropy(
            reservoir,
            (spectrum, dirty),
            header,
            side_info_bytes,
            frame_main_data,
            &mut sink,
            write_granule,
        )?;
        // The backstop for damage that is still valid syntax: see
        // `MAX_OUTPUT_AMPLITUDE`. The transform memory holds the same garbage,
        // so it goes too; the reservoir is the entropy stage's and stays.
        // What: check that every decoded sample is finite and within the output bound.
        // Why: a frame that decodes beyond the bound is dropped and its transform memory cleared,
        // while the reservoir remains usable for later valid frames.
        if !crate::within_output_bound(&pcm) {
            // What: reset the transform history to silence.
            // Why: the history holds the same out-of-bound garbage, so the next frame must not overlap it.
            *transform = TransformState::default();
            // What: clear the concealment flag on this refused frame.
            // Why: the caller sees an error and `last_frame_concealed` must report false.
            *last_concealed = false;
            // What: return an invalid-data error naming the amplitude backstop.
            // Why: the caller drops this frame but may keep using the decoder.
            return Err(Error::invalid(
                "mp3 frame: decodes beyond MAX_OUTPUT_AMPLITUDE",
            ));
        }
        // What: return the frame's interleaved PCM samples wrapped in the success variant.
        // Why: the caller plays or stores these samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pcm;
        // ```
        return Ok(pcm);
    }

    /// Stage 1 (entropy):
    /// side info → reservoir → Huffman → scalefactors → requantize → joint stereo,
    /// producing one [`GranuleWork`] per granule.
    ///
    /// What:
    ///     `fn decode_frame_entropy` runs only the entropy half of a frame and returns owned [`GranuleWork`] records,
    ///     one per granule.
    ///     Each record owns a clone of the granule's side information and dequantized spectrum.
    /// Why:
    ///     A caller could hand its owned granules to another thread ahead of the transform stage;
    ///     no caller in this repository uses this method.
    ///     This function touches only the bit reservoir,
    ///     never the IMDCT overlap or synthesis FIFO,
    ///     which is what makes it safe to run on its own thread ahead of stage 2.
    ///
    /// # Errors
    /// [`Error::InvalidData`](crate::Error::InvalidData) when the side information
    /// is malformed (see [`sideinfo::parse`]).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeFrameEntropy(header: FrameHeader, sideInfoBytes: Uint8Array, frameMainData: Uint8Array): GranuleWork[]
    /// ```
    pub fn decode_frame_entropy(
        &mut self,
        header: &FrameHeader,
        side_info_bytes: &[u8],
        frame_main_data: &[u8],
    ) -> Result<Vec<GranuleWork>> {
        // This entry point exists for a caller that wants OWNED granules to send to another
        // thread; no caller in this repository uses it.
        // What: allocate one work slot capacity per granule in this frame.
        // Why: the callback pushes one owned record per granule and returns them as a vector.
        let mut out = Vec::with_capacity(header.version.granules());
        // What: clear the previous concealment flag before attempting this frame.
        // Why: a refused frame must report false even after a concealed frame.
        self.last_concealed = false;
        // What: run the entropy loop over the reservoir, spectrum and dirty watermark, collecting owned work records.
        // Why: this is the owned-granule entry point;
        // each granule's side info and spectrum are cloned because the records outlive the call.
        // In TS you'd write (pseudocode):
        // ```ts
        // self.lastConcealed = entropy(self.reservoir, [self.spectrum, self.dirty], header,
        //   sideInfoBytes, frameMainData, (side, s) => out.push({ side: clone(side), spectrum: clone(s) }));
        // ```
        self.last_concealed = entropy(
            &mut self.reservoir,
            (&mut self.spectrum, &mut self.dirty),
            header,
            side_info_bytes,
            frame_main_data,
            &mut out,
            collect_granule,
        )?;
        // What: return the vector of owned granule work records.
        // Why: the caller can send each record to another thread for the transform stage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return Ok(out);
    }

    /// Whether every granule of the frame the last successful [`decode_frame`](Self::decode_frame) (or
    /// [`decode_frame_entropy`](Self::decode_frame_entropy)) returned is
    /// silence standing in for main data that is not there.
    ///
    /// What:
    ///     `fn last_frame_concealed(&self) -> bool` returns the flag recorded by the most recent successful frame decode.
    ///     It is true when that frame reached back into a bit reservoir the decoder never saw,
    ///     because the stream was cut ahead of it or frames before it were lost,
    ///     so none of its audio could be decoded and silence stood in for it.
    ///     It is `false` after a refused frame.
    /// Why:
    ///     The caller needs to tell a stream that is genuinely silent from a damaged stream whose first frames could not be decoded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastFrameConcealed(): boolean { return this.lastConcealed; }
    /// ```
    #[must_use]
    pub fn last_frame_concealed(&self) -> bool {
        // What: return the stored concealment flag.
        // Why: the caller checks whether any frame contains real audio.
        return self.last_concealed;
    }
}
