// Monochromatic: use the factored DCT on AArch64 for decoded frames.
//! MP3 decode pipeline:
//! how one block of sound becomes samples a speaker can play.
//!
//! What:
//!     One MP3 frame carries one or two granules.
//!     Each granule carries up to 576 frequency lines per channel.
//!     The decoder moves each granule through these stages in order:
//!     first [`sideinfo`] reads the recipe the frame sends about itself (how many bits belong to each granule,
//!     which Huffman tables to use,
//!     which window shape to apply,
//!     and how far back into earlier frames its bytes start).
//!     Next [`reservoir`] joins the bytes saved from earlier frames with this frame's bytes,
//!     because MP3 main data is not aligned to frame boundaries:
//!     a frame can say its bits start up to 511 bytes before its own block.
//!     Then [`scalefactors`] and [`huffman`] read the band gains and the quantized integers,
//!     and [`requantize`] undoes the quantizer's rounding:
//!     `xr = sign(is) * |is|^(4/3) * 2^(0.25 * gain) * 2^(-band_scalefactor)`.
//!     Example:
//!     an integer coefficient 8 with `gain = 22` and `scalefactor = 3` at the half step gives `q = 22 - 2 * 3 = 16`,
//!     `2^(16 / 4) = 16`,
//!     `8^(4/3) = 16`,
//!     and a line of `256 * sign`.
//!     For short blocks the same stage reorders scalefactor-band order into interleaved subband order.
//!     Next [`stereo`] splits middle and side back into left and right,
//!     `L = (M + S) / sqrt(2)` and `R = (M - S) / sqrt(2)`,
//!     or reconstructs intensity-coded high bands from the left channel with per-band panning gains.
//!     Finally [`transform_state`] runs alias reduction,
//!     [`imdct`] (the hybrid inverse transform with overlap-add),
//!     and [`synthesis`] (the 32-band polyphase filterbank) to produce 576 time samples per channel per granule.
//!     In stereo those append as interleaved left,
//!     right pairs;
//!     in mono they append as one channel.
//! Why:
//!     Each stage has one job and one file,
//!     so a reader can follow the block from the bits the encoder saved to the samples the speaker plays.
//!     State that persists across frames lives on [`Mp3Decode`]:
//!     the bit reservoir,
//!     the per-channel IMDCT overlap,
//!     and the synthesis filterbank FIFO.
//!     The ISA selection ([`isa`]) decides which vector kernels run,
//!     and the tests live in sidecar files beside the code they cover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // decodeFrame(header, sideInfoBytes, frameMainData): Float32Array
//! // header -> parseSideInfo -> assembleReservoir -> scalefactors + huffman -> requantize
//! // -> undoJointStereo -> antialias -> hybridImdct -> polyphaseSynthesis -> PCM
//! ```

/// What:
///     `antialias` reduces the mirrored spectral leakage at the edges between adjacent frequency subbands.
/// Why:
///     The encoder splits the spectrum into subbands with overlapping analysis filters;
///     alias reduction undoes the known overlap before the inverse transform.
pub mod antialias;
/// What:
///     `codebooks` holds the Huffman codebook tables and their lookup structures.
/// Why:
///     The Huffman stage decodes coded integers from these books,
///     and keeping them in their own module keeps the decoding loop readable.
pub mod codebooks;
/// What:
///     `huffman` reads the frame's coded coefficients and dequantizes them into spectrum lines.
/// Why:
///     It is the entropy stage's bit-level decoder,
///     shared by long and short blocks and fusing requantization where that saves a pass.
pub mod huffman;
/// What:
///     `imdct` performs the hybrid inverse modified discrete cosine transform with overlap-add.
/// Why:
///     It turns each subband's frequency lines into subband time samples,
///     carrying the overlap tail from one granule to the next.
pub mod imdct;
/// What:
///     `isa` answers which instruction-set kernels the CPU can run and whether the shipping path uses them.
/// Why:
///     The scalar and vector kernels produce identical samples;
///     one cached capability answer keeps that choice out of every hot loop.
pub mod isa;
/// What:
///     `requantize` turns Huffman integers into dequantized frequency lines and reorders short blocks.
/// Why:
///     This is the stage that undoes the encoder's quantization law and applies the band scales.
pub mod requantize;
/// What:
///     `reservoir` holds the main-data bytes carried from earlier frames and joins them with the current frame's bytes.
/// Why:
///     MP3 frames may start their main data up to 511 bytes before their own block.
pub mod reservoir;
/// What:
///     `scalefactors` reads the per-band scalefactor integers for MPEG-1 and MPEG-2/2.5 layouts.
/// Why:
///     The values choose each band's requantization step and also carry intensity panning positions.
pub mod scalefactors;
/// What:
///     `sideinfo` parses the frame's side-information block into [`crate::frame::SideInfo`].
/// Why:
///     It supplies the bit budgets,
///     table choices,
///     gains,
///     window shapes and `scfsi` reuse flags for the frame.
pub mod sideinfo;
/// What:
///     `stereo` undoes mid/side and intensity joint stereo into independent left and right spectra.
/// Why:
///     The transform stage expects two independent channels per speaker.
pub mod stereo;
/// What:
///     `synth_window` holds the 512-tap synthesis window table.
/// Why:
///     The polyphase synthesis filterbank reads its weights from this shared table.
pub mod synth_window;
/// What:
///     `synthesis` is the 32-band polyphase synthesis filterbank that turns subband samples into PCM.
/// Why:
///     It is the last stage before the speaker,
///     summing the current subband output with the ring history from earlier granules.
pub mod synthesis;

/// What:
///     `entropy_stage` holds the free function that runs the frame's entropy half and its dirty-watermark helper.
/// Why:
///     Keeping it separate from the decoder structure lets a caller lend the reservoir while holding the transform
///     state,
///     and groups the first half of the pipeline in one file.
mod entropy_stage;
/// What:
///     `frame_decoder` holds [`Mp3Decode`],
///     the streaming decoder state,
///     and its frame entry points.
/// Why:
///     The player calls those entry points directly through the crate's public re-export.
mod frame_decoder;
/// What:
///     `transform_state` holds the persistent transform state and one granule's path to PCM.
/// Why:
///     Its fields and methods are the second half of the decoder's state,
///     separate from the entropy half.
mod transform_state;

/// What:
///     Re-export `GranuleWork` and `Mp3Decode` at the decode module root,
///     so paths that imported them from here before the split still resolve.
/// Why:
///     Other modules and the crate root import these names through `decode::`,
///     and moving the definitions into their own file must not change those paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { GranuleWork, Mp3Decode } from './frame_decoder.ts';
/// ```
pub use frame_decoder::{
    /// What:
    ///     `GranuleWork` is one granule's owned side information and dequantized spectrum.
    /// Why:
    ///     The pipeline entry point returns it and callers outside this module name it through this re-export.
    GranuleWork,
    /// What:
    ///     `Mp3Decode` is the streaming decoder that owns both stages' persistent state.
    /// Why:
    ///     The crate root re-exports it as the public [`crate::Mp3Decode`] type.
    Mp3Decode,
};
/// What:
///     Re-export `TransformState` at the decode module root.
/// Why:
///     It was public here before the split and tests refer to it through this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { TransformState } from './transform_state.ts';
/// ```
pub use transform_state::TransformState;

/// What:
///     `test_inputs` holds deterministic hostile values and bit comparisons shared by the SIMD oracle tests.
/// Why:
///     Several kernel tests need the same edge cases;
///     one test-only module keeps the generators in one place.
#[cfg(test)]
pub(crate) mod test_inputs;

/// What:
///     `decode_tests` is the sidecar file holding the transform-state oracle tests.
/// Why:
///     Keeping tests out of this small module file leaves the pipeline overview readable.
#[cfg(test)]
#[path = "decode_tests.rs"]
mod decode_tests;
