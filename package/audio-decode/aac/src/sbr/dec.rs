//! What:
//!     Spectral Band Replication (SBR) rebuilds the high half of an HE-AAC sound
//!     from the low half that the AAC core already decoded.
//!     The core AAC decoder in this crate produces sound at half the output rate
//!     and only below the middle of the output spectrum,
//!     for example 22.05 kHz of a 44.1 kHz song.
//!     The SBR stream adds a small parameter side stream:
//!     where the high bands start,
//!     how the high bands are copied from low ones,
//!     and one loudness number per band and time slice.
//!     This module turns those parameters into the missing high tones,
//!     so a 44.1 kHz song plays at 44.1 kHz instead of sounding dull and half speed.
//!     Parametric Stereo (PS) is the related extension that turns one such channel into two.
//! Why:
//!     HE-AAC stores about half the data by coding only the lower 11 kHz of a 22.05 kHz signal
//!     plus a few hundred bytes per frame that describe the upper 11 kHz.
//!     The listener hears the full band because the upper half is rebuilt from the lower half,
//!     and the decoder is the part that performs that rebuild.
//!
//! # What SBR does to the sound, in numbers
//!
//!     Take a 44.1 kHz HE-AAC song.
//!     Its AAC core runs at 22.05 kHz and hands this module 1024 time samples per frame,
//!     which is `n = 1024`, so the frame has `nts = n / 64 = 16` SBR time slots.
//!     A filter bank called QMF analysis split the 1024 samples into
//!     32 complex subbands per slot:
//!     each number has a real and an imaginary part,
//!     so magnitude says how loud that band is and phase says where in the wave it sits.
//!     For example a 1 kHz tone at 22.05 kHz input shows up as a large magnitude in QMF band 1,
//!     as the worked example in `qmf.rs` shows.
//!
//!     SBR then fills the empty high subbands, the ones above the crossover band `kx`.
//!     Suppose the header sets `kx = 16` and the patch table says
//!     "high band 20 copies low band 4".
//!     The decoder takes the complex values of low band 4 as they are,
//!     predicts the two previous slots with a small inverse filter so the copied band
//!     keeps the low band's spectral shape instead of a blurred one,
//!     and multiplies the copy by a gain.
//!     If the side stream codes envelope index `q = 2` for that band and time slice,
//!     the linear gain is `2^(2/2 + 6) = 128`,
//!     and `q = 1` would give `2^(1/2 + 6) ≈ 90.5`,
//!     so each index step changes the loudness of the copied band.
//!     Bands with no tonal content get a random noise value of the coded level instead of a copy,
//!     and bands marked with a sinusoid flag get a pure tone added at the band center,
//!     which keeps a whistle or a cymbal edge from sounding smeared.
//!
//!     Finally a 64-band QMF synthesis bank turns the 16 slots of 64 complex subbands
//!     back into 2048 time samples at 44.1 kHz.
//!     The listener hears 2048 samples where the core delivered 1024,
//!     and the upper half of those samples contains the copied and adjusted high bands.
//!
//! # How the files fit together
//!
//!     The work follows the order of the standard (ISO/IEC 14496-3 section 4.6.18).
//!     `dec.rs` holds the shared small types, the constants,
//!     the module list and the `apply` entry point that drives the pipeline for one frame.
//!     `state.rs` holds the per-channel arrays and the element-level state kept between frames.
//!     `work_scratch.rs` holds the scratch arrays reused across frames.
//!     `syntax_bounded_numbers.rs` holds the three casts from bitstream counts to integers.
//!     `huffman.rs` reads the variable-length codes that encode envelope and noise levels.
//!     `sbr_payload_reading.rs` reads the SBR header, its data elements and the PS hook.
//!     `envelope_time_grid.rs` reads the envelope time borders and copies them to a coupled channel.
//!     `envelope_and_noise_levels.rs` reads envelope levels, noise levels, inverse-filter modes
//!     and sinusoid flags.
//!     `frequency_band_tables.rs` builds the master band table,
//!     `patches_and_limiter_bands.rs` builds the copy patches and limiter borders,
//!     and `dequantisation.rs` turns coded indices into linear gains.
//!     `inverse_filter.rs` and its x86-64 twin `inverse_filter_avx.rs`
//!     compute the inverse filter of each low band.
//!     `hf_generation.rs` copies low bands up and applies the inverse filter,
//!     `hf_adjustment.rs` maps parameters onto bands and computes noise, sinusoid and band gains,
//!     and `hf_assembly.rs` writes the adjusted high band and builds the synthesis input.
//!     `dec_tests.rs` holds the tests of these modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function apply(dec: Decoder, el: Element, type: number, n: number, saved?: SbrPhase): SbrPhase | undefined;
//! ```

/// What:
///     `hf_inverse_filter` is the function from `inverse_filter.rs`
///     that predicts each low band's next sample with a two-tap filter.
///     `self::` means "inside this same module folder",
///     like `./inverse_filter.ts` beside the calling file.
/// Why:
///     The `apply` entry point calls it once per channel and frame
///     before copying low bands into high bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hfInverseFilter } from './dec/inverse_filter.ts';
/// ```
use self::inverse_filter::hf_inverse_filter;

/// What:
///     `SbrChannel` is the per-channel state struct from `dec/state.rs`,
///     holding one channel's arrays and sequence positions.
/// Why:
///     The helper `phase_positions` accepts a reference to it to copy out the two positions
///     without capturing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannel } from './dec/state.ts';
/// ```
use self::state::SbrChannel;

/// What:
///     `Work` is the struct from `work_scratch.rs` holding the arrays one element reuses while processing a frame:
///     the low-band window,
///     the high-band copy,
///     and the temporary envelope,
///     noise and gain tables.
///     Its siblings are the per-channel `SbrChannel` and the element-level `SbrChannelState`;
///     `Work` is borrowed for the duration of one `apply` call and stored back afterwards.
/// Why:
///     A frame writes the same several thousand floats every time,
///     and keeping one `Work` value per element avoids allocating them per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './dec/work_scratch.ts';
/// ```
use self::work_scratch::Work;

/// What:
///     `qmf_analysis` is the 32-band Quadrature Mirror Filter analysis bank from `qmf.rs`:
///     it turns time samples into complex subbands.
///     Its sibling `qmf_synthesis` is the reverse bank and is imported in the same group below.
/// Why:
///     SBR edits the sound in the subband domain,
///     so the core output must first become subbands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { qmfAnalysis } from '../qmf.ts';
/// ```
use super::qmf::qmf_analysis;

/// What:
///     `qmf_synthesis` is the 64-band (or downsampled 32-band) QMF synthesis bank from `qmf.rs`:
///     it turns complex subbands back into time samples.
/// Why:
///     After SBR fills the high subbands,
///     this bank produces the 2048 (or 1024 downsampled) output samples of the frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { qmfSynthesis } from '../qmf.ts';
/// ```
use super::qmf::qmf_synthesis;

/// What:
///     `TYPE_CPE` is the element type number of a Channel Pair Element,
///     one AAC bitstream block carrying two coupled channels.
///     Its siblings `TYPE_SCE` (single channel) and `TYPE_CCE` (coupling channel)
///     are tested in `sbr_payload_reading.rs`;
///     here only the pair case changes the channel count from one to two.
/// Why:
///     A pair element needs two output channels,
///     while a single element needs one,
///     and the code asks `ty == TYPE_CPE` to choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TYPE_CPE } from '../../decode/layout.ts';
/// ```
use crate::decode::layout::TYPE_CPE;

/// What:
///     `Decoder` is the crate's AAC decoder state passed into `apply`
///     so SBR can read the core sample rate,
///     the extension rate and whether Parametric Stereo is active.
///     Its sibling `Element` is one decoded channel element whose output samples `apply` replaces.
/// Why:
///     The SBR unit has no configuration of its own;
///     it reads the stream configuration from the decoder
///     and rewrites the element's channel buffers in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decoder } from '../../decode/index.ts';
/// ```
use crate::decode::Decoder;

/// What:
///     `Element` is one decoded channel element of the current AAC frame,
///     holding one or two output channel buffers and the optional SBR state and payload.
/// Why:
///     `apply` takes one element,
///     reads its SBR payload and core sample buffers,
///     and writes the SBR-rate samples back into the same buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Element } from '../../decode/index.ts';
/// ```
use crate::decode::Element;

/// What:
///     `dequantisation` is the module file `dec/dequantisation.rs`,
///     holding the functions that turn coded envelope and noise indices into linear gains.
/// Why:
///     The bitstream stores logarithmic indices that save bits;
///     the gain computation needs linear loudness factors,
///     and this module keeps that conversion in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dequantisation from './dec/dequantisation.ts';
/// ```
mod dequantisation;

/// What:
///     `envelope_and_noise_levels` is the module file `dec/envelope_and_noise_levels.rs`,
///     holding the bitstream readers for envelope levels,
///     noise levels,
///     inverse-filter modes and sinusoid flags of one or two channels.
/// Why:
///     These are the parameters that tell SBR how loud each high band should be;
///     reading them lives apart from the time-grid reader so each file stays short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as envelopeAndNoiseLevels from './dec/envelope_and_noise_levels.ts';
/// ```
mod envelope_and_noise_levels;

/// What:
///     `envelope_time_grid` is the module file `dec/envelope_time_grid.rs`,
///     holding the reader of the envelope time borders and their copy to a coupled channel.
/// Why:
///     The time borders say which slots share one loudness parameter;
///     they are read first and then reused for every level read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as envelopeTimeGrid from './dec/envelope_time_grid.ts';
/// ```
mod envelope_time_grid;

/// What:
///     `frequency_band_tables` is the module file `dec/frequency_band_tables.rs`,
///     holding the builders of the master frequency band table and the tables derived from it.
/// Why:
///     Every band index in the payload refers to these computed QMF band borders;
///     building them from the header's start and stop frequency keeps the rest of SBR index-based.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frequencyBandTables from './dec/frequency_band_tables.ts';
/// ```
mod frequency_band_tables;

/// What:
///     `hf_adjustment` is the module file `dec/hf_adjustment.rs`,
///     holding the functions that map coded parameters onto QMF bands
///     and compute the noise,
///     sinusoid and band gains.
/// Why:
///     The high band is not just a copy of the low band;
///     it needs the right loudness,
///     a limiter against sharp jumps,
///     and noise and sinusoids,
///     and this module computes those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hfAdjustment from './dec/hf_adjustment.ts';
/// ```
mod hf_adjustment;

/// What:
///     `hf_assembly` is the module file `dec/hf_assembly.rs`,
///     holding the function that writes the adjusted high band and the function that builds
///     the 38-slot synthesis input from low and high bands.
/// Why:
///     This is where the copied,
///     adjusted values become the complex array the QMF synthesis bank reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hfAssembly from './dec/hf_assembly.ts';
/// ```
mod hf_assembly;

/// What:
///     `hf_generation` is the module file `dec/hf_generation.rs`,
///     holding the bandwidth smoothing,
///     the low-band history window and the patched high-band copy.
/// Why:
///     Copying a low band into a high band is the core of SBR,
///     and keeping it separate names the stage that makes the raw high band before adjustment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hfGeneration from './dec/hf_generation.ts';
/// ```
mod hf_generation;

/// What:
///     `huffman` is the module file `dec/huffman.rs`,
///     holding the Huffman book type and the ten tables used for envelope and noise levels.
///     A Huffman book maps a variable-length bit pattern to the small integer it stands for.
/// Why:
///     Envelope differences are read millions of times and a lookup table makes each read fast;
///     one module owns that code and the lazy static tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as huffman from './dec/huffman.ts';
/// ```
mod huffman;

/// What:
///     `inverse_filter` is the module file `dec/inverse_filter.rs`,
///     holding the covariance-method inverse filter of each low band and its scalar window sums.
/// Why:
///     Copying a low band to a high band without undoing its tilt gives a blurred high band;
///     this filter is the standard's correction and its scalar sums are the oracle for the SIMD twin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as inverseFilter from './dec/inverse_filter.ts';
/// ```
mod inverse_filter;

/// What:
///     `inverse_filter_avx` is the module file `dec/inverse_filter_avx.rs`,
///     holding the AVX twin of the window sums,
///     compiled only for x86-64 builds with the `simd` feature.
///     AVX is an x86-64 instruction set that computes eight single-precision floats at once.
/// Why:
///     The inverse filter dominates the SBR frame cost on x86-64;
///     the twin runs eight bands per instruction and is tested bit for bit against the scalar sums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Only on x86-64 with SIMD: import * as inverseFilterAvx from './dec/inverse_filter_avx.ts';
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
mod inverse_filter_avx;

/// What:
///     `patches_and_limiter_bands` is the module file `dec/patches_and_limiter_bands.rs`,
///     holding the builder of the high-band copy patches and the builder of the limiter band borders.
/// Why:
///     Patches say which low band feeds each high band,
///     and limiter bands say which groups of high bands share one gain ceiling;
///     both are small tables derived from the master band table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as patchesAndLimiterBands from './dec/patches_and_limiter_bands.ts';
/// ```
mod patches_and_limiter_bands;

/// What:
///     `sbr_payload_reading` is the module file `dec/sbr_payload_reading.rs`,
///     holding the reader of an SBR extension payload:
///     the optional header,
///     the data element of each channel type and the PS extension hook.
/// Why:
///     The payload is the only bitstream input of SBR;
///     one module reads it and leaves the decoded fields in `SbrChannelState`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sbrPayloadReading from './dec/sbr_payload_reading.ts';
/// ```
mod sbr_payload_reading;

/// What:
///     `state` is the module file `dec/state.rs`,
///     holding the per-channel arrays,
///     the element-level state kept across frames and the seek-phase snapshot.
/// Why:
///     SBR is stateful:
///     the QMF history,
///     the previous envelope positions and the previous frame's high band must survive from one frame to the next,
///     and this module defines that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as state from './dec/state.ts';
/// ```
mod state;

/// What:
///     `syntax_bounded_numbers` is the module file `dec/syntax_bounded_numbers.rs`,
///     holding three tiny conversion functions between `usize`,
///     `i64` and `i32`
///     for values the bitstream syntax bounds.
/// Why:
///     The standard writes border and band counts as signed numbers while Rust arrays index with `usize`;
///     these functions concentrate the casts and their safety argument in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as syntaxBoundedNumbers from './dec/syntax_bounded_numbers.ts';
/// ```
mod syntax_bounded_numbers;

/// What:
///     `work_scratch` is the module file `dec/work_scratch.rs`,
///     holding the `Work` struct with the arrays reused across frames by one element.
/// Why:
///     Keeping the scratch buffer in its own module keeps the state definitions readable
///     and makes clear which arrays are temporary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as workScratch from './dec/work_scratch.ts';
/// ```
mod work_scratch;

/// What:
///     `SbrBook` is the Huffman book type from `dec/huffman.rs`,
///     re-exported under its old path so the Parametric Stereo module beside this folder
///     keeps importing `super::dec::SbrBook`.
/// Why:
///     Moving the type into a submodule must not move its import path for `ps.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SbrBook } from './dec/huffman.ts';
/// ```
pub(super) use self::huffman::SbrBook;

/// What:
///     `SbrChannelState` is the element-level SBR state type from `dec/state.rs`,
///     the box stored in each AAC element and constructed by `new`.
///     It is re-exported so other decoder modules keep writing `crate::sbr::dec::SbrChannelState`.
/// Why:
///     The decode pipeline owns one `Box<SbrChannelState>` per element through this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SbrChannelState } from './dec/state.ts';
/// ```
pub use self::state::SbrChannelState;

/// What:
///     `SbrPhase` is the small copyable snapshot type from `dec/state.rs`
///     that records the noise and sinusoid sequence positions for restoring a repeated header.
///     It is re-exported publicly so `decode/mod.rs` can expose the snapshot through the decoder.
/// Why:
///     The player's seek restoration stores this value across packets,
///     so its path in this crate must stay `sbr::dec::SbrPhase`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SbrPhase } from './dec/state.ts';
/// ```
pub use self::state::SbrPhase;

/// What:
///     `ENV_ADJ` is the standard's `t_HFAdj`,
///     the delay in QMF time slots
///     between the slot where a high band is generated and the slot where its envelope is adjusted.
///     It is a `usize` (unsigned machine-width index,
///     siblings `u32`,
///     `u64`,
///     `i32`) because it is added to time slots used as array indices.
/// Why:
///     The high-band copy needs two future slots of the low band to sound smooth;
///     generating the copy two slots early and adjusting it later lets both read the same slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENV_ADJ = 2;
/// ```
const ENV_ADJ: usize = 2;

/// What:
///     `Cpx` is a complex number stored as a two-element `f32` array `[real, imaginary]`.
///     `f32` is a 32-bit float (siblings `f64` and integer types);
///     the standard's arithmetic is single precision and the SIMD kernels load eight `f32` lanes,
///     so `f64` would halve the SIMD width and change rounding.
///     A two-element array rather than a struct lets the kernels view consecutive values as floats.
/// Why:
///     Every QMF subband value in SBR is complex,
///     and the same type is shared by every module in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cpx = [number, number]; // [real, imaginary]
/// ```
type Cpx = [f32; 2];

/// What:
///     `phase_positions` copies one channel's noise and sinusoid sequence positions
///     out of its state as a pair of `usize` values.
///     `usize` is the unsigned machine-width integer used for indices (siblings `u32`,
///     `u64`,
///     `i32`);
///     the positions index the 512-entry noise table and the four-entry sinusoid phase pattern.
/// Why:
///     `SbrPhase` stores these two positions per channel,
///     and a named function lets the map call hand over a function instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phasePositions(channel: SbrChannel): [number, number] {
///   return [channel.fIndexNoise, channel.fIndexSine];
/// }
/// ```
fn phase_positions(channel: &SbrChannel) -> (usize, usize) {
    // What:     The tail expression reads the two fields through the shared reference `channel`
    //           and groups them in a tuple; no `;` returns the tuple.
    // Why:      SbrPhase stores exactly this pair per channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [channel.fIndexNoise, channel.fIndexSine];
    // ```
    return (channel.f_indexnoise, channel.f_indexsine);
}

/// What:
///     `new_work` allocates a fresh `Work` scratch struct on the heap.
/// Why:
///     `Option<Box<Work>>::unwrap_or_else` takes a zero-argument function;
///     passing this named function replaces a capture-free closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newWork(): Work {
///   return new Work();
/// }
/// ```
fn new_work() -> Box<Work> {
    // What:     `Box::new(Work::new())` moves the struct built by `Work::new` into a heap box;
    //           no `;` returns the box.
    // Why:      The box is stored in the element state and moved out for one frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Work();
    // ```
    return Box::new(Work::new());
}

/// What:
///     `new_synthesis_inputs` allocates the two 38-slot arrays of 64 complex subbands used as synthesis input,
///     one per output channel,
///     zero-filled.
/// Why:
///     The same allocation is needed whenever an element processes its first frame;
///     a named function replaces a capture-free closure in `unwrap_or_else`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newSynthesisInputs(): Cpx[][][] {
///   const slots = () => Array.from({ length: 38 }, () => Array.from({ length: 64 }, () => [0, 0] as [number, number]));
///   return [slots(), slots()];
/// }
/// ```
fn new_synthesis_inputs() -> Box<[Vec<[Cpx; 64]>; 2]> {
    // What:     The tail expression builds an array of two vectors, each a 38-entry vector of
    //           64 `[0f32, 0f32]` pairs, and boxes the array.
    // Why:      The synthesis bank reads 38 slots of 64 complex bands per channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [zeroSlots(), zeroSlots()];
    // ```
    return Box::new([vec![[[0f32; 2]; 64]; 38], vec![[[0f32; 2]; 64]; 38]]);
}

/// What:
///     `apply` runs one frame of SBR on one AAC element after the core's inverse transform:
///     it reads the optional SBR payload,
///     filters the core samples into 32 subbands,
///     copies and adjusts the high subbands,
///     applies Parametric Stereo when the stream uses it,
///     and synthesizes the element's output buffers at the SBR rate.
///     `n` is the core frame length in samples (1024 for a standard frame),
///     `ty` is the element type byte (`TYPE_CPE` for a stereo pair),
///     and `saved` is an optional phase snapshot from the player's seek restoration.
///     The return value is the new phase snapshot when a validated header was read,
///     else `None`.
/// Why:
///     The decode pipeline calls one entry point per element per frame,
///     and the whole SBR stage order lives here so a reader can follow the pipeline in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply(dec: Decoder, el: Element, ty: number, n: number, saved?: SbrPhase): SbrPhase | undefined
/// ```
pub fn apply(
    dec: &Decoder,
    el: &mut Element,
    ty: u8,
    n: usize,
    saved: Option<SbrPhase>,
) -> Option<SbrPhase> {
    // What:     `n / 64` is the number of SBR time slots in the frame:
    //           each slot spans 64 core samples, so a 1024-sample frame gives 16 slots.
    //           `usize` is the index type used by every array below.
    // Why:      The slot count is the length the SBR loops read in `w`, `y` and `x`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nts = Math.floor(n / 64);
    // ```
    let nts = n / 64;
    // What:     `dec.stream_config().sample_rate` reads the AAC core's sample rate
    //           (for example 22050 for a 44.1 kHz HE-AAC song).
    // Why:      The QMF analysis samples are at the core rate; the SBR sample rate is twice that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const coreRate = dec.streamConfig().sampleRate;
    // ```
    let core_rate = dec.stream_config().sample_rate;
    // What:     `dec.sbr_ext_rate()` returns the stream's SBR output rate
    //           (twice the core rate, or equal to it when the stream asks for downsampled SBR).
    // Why:      Comparing it with the rate the payload stated decides whether the synthesis
    //           output is half length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extRate = dec.sbrExtRate();
    // ```
    let ext_rate = dec.sbr_ext_rate();
    // What:     `dec.ps_on()` reports whether the stream's configuration enables Parametric Stereo.
    // Why:      PS needs the second output channel and the subband copy path below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const psOn = dec.psOn();
    // ```
    let ps_on = dec.ps_on();
    // What:     The first branch allocates the element's boxed SBR state on first use;
    //           the `let ... else` then borrows it mutably as `sbr` (`&mut Box<SbrChannelState>`).
    //           `let ... else` is Rust's early-exit binding:
    //           the `else` block must diverge, here with `unreachable!`.
    //           `Box` is an owning pointer to a heap value (siblings `Rc` and an inline value);
    //           the heap keeps the element struct small and the state has one owner, the element.
    // Why:      A stream without SBR never calls this function, and a stream with SBR allocates
    //           its state once and reuses it every frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!el.sbr) el.sbr = new SbrChannelState(ty);
    // const sbr = el.sbr;
    // ```
    if el.sbr.is_none() {
        el.sbr = Some(Box::new(SbrChannelState::new(ty)));
    }
    let Some(sbr) = el.sbr.as_mut() else {
        unreachable!("SBR state was just created");
    };
    // What:     `el.sbr_payload.take()` takes the optional `(payload, bits, crc)` tuple out of
    //           the element, leaving `None` for the next frame; `if let Some(...)` destructures it.
    //           `sbr.decode_extension(...)` reads the payload and answers whether it was a valid header.
    //           `&payload` and `&[u8]` borrow the bytes without copying.
    // Why:      The payload is consumed by this frame only;
    //           whether it carried a valid header controls the seek-phase snapshot below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let header = false;
    // if (el.sbrPayload) {
    //   const { payload, bits, crc } = el.sbrPayload;
    //   el.sbrPayload = undefined;
    //   header = sbr.decodeExtension(payload, bits, crc, ty, nts, psOn, 2 * coreRate);
    // }
    // ```
    let mut header = false;
    if let Some((payload, bits, crc)) = el.sbr_payload.take() {
        header = sbr.decode_extension(&payload, bits, crc, ty, nts, ps_on, 2 * core_rate);
    }
    // What:     `ext_rate < sbr.sample_rate` compares the stream's extension rate with the rate
    //           the SBR payload itself stated; true means downsampled SBR, whose synthesis output is
    //           `n` samples instead of `2 * n`.
    // Why:      A stream may signal a lower output rate than twice the core rate;
    //           the synthesis call below needs to know the output length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const downsampled = extRate < sbr.sampleRate;
    // ```
    let downsampled = ext_rate < sbr.sample_rate;
    // What:     `nch` is the number of SBR channels: 2 for a Channel Pair Element,
    //           otherwise 1. `if ty == TYPE_CPE { 2 } else { 1 }` is a ternary expression.
    // Why:      Every per-channel loop below runs once or twice according to the element type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nch = ty === TYPE_CPE ? 2 : 1;
    // ```
    let nch = if ty == TYPE_CPE { 2 } else { 1 };
    // What:     `ty != sbr.id_aac` checks whether this frame's element type differs from the
    //           type the SBR state was built for; `turnoff` resets the state to pure upsampling.
    // Why:      Reusing one state for a different channel layout would mix two streams' parameters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ty !== sbr.idAac) sbr.turnoff();
    // ```
    if ty != sbr.id_aac {
        sbr.turnoff();
    }
    // What:     This checks `sbr.start && !sbr.ready_for_dequant`:
    //           an SBR stream is started but the payload did not provide fresh data to dequantise,
    //           so `turnoff` falls back to upsampling for this frame.
    // Why:      A missing SBR payload in the middle of a stream must not leave stale parameters
    //           playing as if they were current.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sbr.start && !sbr.readyForDequant) sbr.turnoff();
    // ```
    if sbr.start && !sbr.ready_for_dequant {
        sbr.turnoff();
    }
    // What:     `!sbr.kx_and_m_pushed` means the current frame's payload did not push the previous
    //           crossover band `kx` and high-band width `m` into slot `[0]`;
    //           the code copies slot `[1]` into `[0]` so both arrays hold the previous frame's values.
    //           In the other branch it clears the push flag for the next frame.
    // Why:      The low-band window from the previous frame needs the previous crossover,
    //           and the two-element arrays hold "previous" in index 0 and "current" in index 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sbr.kxAndMPushed) { sbr.kx[0] = sbr.kx[1]; sbr.m[0] = sbr.m[1]; }
    // else { sbr.kxAndMPushed = false; }
    // ```
    if !sbr.kx_and_m_pushed {
        sbr.kx[0] = sbr.kx[1];
        sbr.m[0] = sbr.m[1];
    } else {
        sbr.kx_and_m_pushed = false;
    }
    // What:     This comment marks the Monochromatic change:
    //           the phase snapshot is taken only when an SBR stream has started and this frame
    //           read a valid header that rebuilt the frequency tables.
    // Why:      The player repeats seeks by restoring the noise and sinusoid positions only from
    //           such a validated header; every other packet keeps the ordinary upstream behaviour.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Monochromatic: only restore a validated header that rebuilt the frequency tables.
    // ```
    // What:     `sbr.start && header` is true when SBR is active and this frame had a valid header;
    //           the `if`/`else` expression then yields `Some(SbrPhase)` or `None`,
    //           the two variants of `Option`.
    //           The snapshot holds the spectrum and both channels' positions.
    // Why:      The caller (`decode/mod.rs`) records this snapshot so a later replayed header can
    //           restart the noise and sinusoid sequences at the same index as uninterrupted playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = sbr.start && header
    //   ? { spectrum: sbr.spectrum, positions: sbr.data.map(c => [c.fIndexNoise, c.fIndexSine] as [number, number]) }
    //   : undefined;
    // ```
    let observed = if sbr.start && header {
        // What:     `if let Some(phase) = saved` runs only when a snapshot was passed in;
        //           the inner `if` requires `sbr.reset` and an equal spectrum.
        //           When both hold, each channel's noise and sinusoid indices are restored from it.
        // Why:      A new decoder starts those sequences at zero,
        //           so restoring them from a repeated, matching header makes a seek sound the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (saved && sbr.reset && saved.spectrum === sbr.spectrum) {
        //   for (let c = 0; c < 2; c++) {
        //     sbr.data[c].fIndexNoise = saved.positions[c][0];
        //     sbr.data[c].fIndexSine = saved.positions[c][1];
        //   }
        // }
        // ```
        if let Some(phase) = saved
            && sbr.reset
            && phase.spectrum == sbr.spectrum
        {
            for (channel, (noise, sine)) in sbr.data.iter_mut().zip(phase.positions) {
                channel.f_indexnoise = noise;
                channel.f_indexsine = sine;
            }
        }
        // What:     This builds the `SbrPhase` value with the current spectrum and each channel's
        //           `(f_indexnoise, f_indexsine)` pair. `each_ref()` borrows both channels;
        //           `.map(phase_positions)` calls the named helper on each.
        //           The whole expression is wrapped in `Some(...)` to answer "a snapshot exists".
        // Why:      The snapshot must describe the state after restoration,
        //           so the player can store the sequence positions to repeat them on another seek.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   spectrum: sbr.spectrum,
        //   positions: [0, 1].map(i => phasePositions(sbr.data[i])),
        // };
        // ```
        Some(SbrPhase {
            spectrum: sbr.spectrum,
            positions: sbr.data.each_ref().map(phase_positions),
        })
    } else {
        // What:     `None` is the absent variant of `Option<SbrPhase>`.
        // Why:      No validated header means no snapshot to report to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined;
        // ```
        None
    };
    // What:     When SBR is started, `dequant` turns the coded envelope and noise indices into
    //           linear gains for this frame, then `ready_for_dequant` is cleared so one payload
    //           is dequantised only once.
    // Why:      Every later stage reads the linear gain arrays,
    //           and dequantising twice would waste work and could use stale indices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sbr.start) { sbr.dequant(ty); sbr.readyForDequant = false; }
    // ```
    if sbr.start {
        sbr.dequant(ty);
        sbr.ready_for_dequant = false;
    }
    // What:     `sbr.wk.take()` moves the optional boxed `Work` out of the state (leaving `None`),
    //           and `unwrap_or_else` calls the named `new_work` only when the slot was empty.
    //           `Box::new` inside `new_work` puts the large scratch struct on the heap.
    // Why:      `apply` borrows the state and the scratch separately,
    //           so the scratch is taken out for the loop and stored back at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wk = sbr.wk ??= newWork(); sbr.wk = undefined;
    // ```
    let mut wk = sbr.wk.take().unwrap_or_else(new_work);
    // What:     The same take-and-default for the synthesis input `xs`, using the named
    //           `new_synthesis_inputs`: an array of two 38-slot arrays of 64 complex subbands.
    // Why:      The synthesis input is written every frame but allocated once per element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let xs = sbr.xs ??= newSynthesisInputs(); sbr.xs = undefined;
    // ```
    let mut xs = sbr.xs.take().unwrap_or_else(new_synthesis_inputs);
    // What:     `for ch in 0..nch` loops over the element's one or two channels.
    // Why:      Each channel has its own QMF history, payload fields and output buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let ch = 0; ch < nch; ch++) {
    // ```
    for ch in 0..nch {
        // What:     `yp` is the current synthesis slot index of this channel, either 0 or 1;
        //           the two-slot `y` buffer alternates which entry is the current frame.
        // Why:      `qmf_analysis` writes this frame's slots into `w[yp]`
        //           while the previous frame's slots stay in `w[1 - yp]`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const yp = sbr.data[ch].ypos;
        // ```
        let yp = sbr.data[ch].ypos;
        // What:     A block scope borrows channel `ch` mutably as `d` for one call:
        //           `qmf_analysis` reads the core output slice `&el.ch[ch].output[..n]` (first `n` samples),
        //           and writes the analysis history `ana_buf` and the 32-band subbands `d.w[yp]`.
        //           `&mut` is an exclusive borrow, `&` a shared one.
        // Why:      The analysis bank needs to append this frame's samples to the channel history
        //           and produce the subbands SBR will edit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // {
        //   const d = sbr.data[ch];
        //   qmfAnalysis(el.ch[ch].output.slice(0, n), d.anaBuf, d.w[yp], nts);
        // }
        // ```
        {
            let d = &mut sbr.data[ch];
            qmf_analysis(&el.ch[ch].output[..n], &mut d.ana_buf, &mut d.w[yp], nts);
        }
        // What:     `lf_gen` builds `wk.x_low` from this frame's slots plus 8 slots of the previous
        //           frame; then `ypos ^= 1` flips the channel's current slot between 0 and 1.
        // Why:      The high band copies low bands from the previous slots too;
        //           flipping the slot index makes the frame just analysed the previous one next time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sbr.lfGen(wk, ch, yp, nts);
        // sbr.data[ch].ypos ^= 1;
        // ```
        sbr.lf_gen(&mut wk, ch, yp, nts);
        sbr.data[ch].ypos ^= 1;
        // What:     `if sbr.start` enters the high-band stages only while SBR is switched on;
        //           otherwise the frame is pure upsampling and the low bands pass through.
        // Why:      A stream can turn SBR off mid-stream, and its missing high bands then stay zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sbr.start) {
        // ```
        if sbr.start {
            // What:     `hf_inverse_filter` computes the two-tap prediction coefficients `alpha0`
            //           and `alpha1` for every low band below the crossover `sbr.k[0]`.
            //           Its second argument is `band_count`, the number of low bands.
            // Why:      `hf_gen` uses these coefficients to flatten each copied band's spectrum.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hfInverseFilter(wk.xLow, sbr.k[0], wk.alpha0, wk.alpha1);
            // ```
            hf_inverse_filter(&wk.x_low, sbr.k[0], &mut wk.alpha0, &mut wk.alpha1);
            // What:     `chirp` smooths the inverse-filter bandwidth array `bw_array` for channel `ch`,
            //           damping sudden changes in how strongly each band is filtered.
            // Why:      Bandwidth values come from 2-bit codes that can jump;
            //           smoothing keeps the high band from flickering between frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sbr.chirp(ch);
            // ```
            sbr.chirp(ch);
            // What:     This condition runs the high-band stages only when the channel has envelopes
            //           (`bs_num_env > 0`) and `hf_gen` succeeds (returns false for invalid patches).
            // Why:      Without time borders there is nothing to fill;
            //           an invalid patch layout must leave the band zero rather than read out of range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sbr.data[ch].bsNumEnv > 0 && sbr.hfGen(wk, ch)) {
            // ```
            if sbr.data[ch].bs_num_env > 0 && sbr.hf_gen(&mut wk, ch) {
                // What:     `mapping` spreads the coded envelope, noise and sinusoid parameters from
                //           their bands onto every QMF band; on failure it returns false and SBR turns off.
                // Why:      The gain stage indexes by QMF band `m`, while the payload used its own band
                //           numbers, and this maps one onto the other.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (sbr.mapping(wk, ch)) {
                // ```
                if sbr.mapping(&mut wk, ch) {
                    // What:     The three calls in order:
                    //           `env_estimate` measures the current high-band energy `e_curr`,
                    //           `gain_calc` turns target and current energy into gains and noise scales,
                    //           and `hf_assemble` writes the scaled high band and adds noise and sinusoids.
                    // Why:      This is the adjustment chain described in the module overview,
                    //           and each step reads what the previous one wrote into `wk`.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // sbr.envEstimate(wk, ch);
                    // sbr.gainCalc(wk, ch);
                    // sbr.hfAssemble(wk, ch);
                    // ```
                    sbr.env_estimate(&mut wk, ch);
                    sbr.gain_calc(&mut wk, ch);
                    sbr.hf_assemble(&wk, ch);
                } else {
                    // What:     `turnoff` puts the whole element into pure upsampling mode.
                    // Why:      Invalid band parameters turn SBR off for this and following frames.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // } else { sbr.turnoff(); }
                    // ```
                    sbr.turnoff();
                }
            }
        }
        // What:     `x_gen` fills `xs[ch]`, the 38-slot synthesis input array,
        //           from the low-band window and the adjusted high band of this and the previous frame.
        // Why:      The QMF synthesis bank below reads this array and nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sbr.xGen(wk, ch, nts, xs[ch]);
        // ```
        sbr.x_gen(&wk, ch, nts, &mut xs[ch]);
    }
    // What:     `sbr.wk = Some(wk)` puts the boxed scratch back into the element state;
    //           the `Box` is moved, not copied.
    // Why:      The next frame takes it out again, so the allocation survives across frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sbr.wk = wk;
    // ```
    sbr.wk = Some(wk);
    // What:     `out_ch` starts as the element's channel count `nch`
    //           and becomes 2 when Parametric Stereo is on, because PS turns a mono channel into two.
    // Why:      The synthesis loop below produces output for `out_ch` channels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outCh = nch;
    // ```
    let mut out_ch = nch;
    // What:     `if ps_on` runs the Parametric Stereo block when the stream requests it.
    // Why:      PS works on the stereo pair of subband arrays `x0` and `x1` before synthesis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (psOn) {
    // ```
    if ps_on {
        // What:     The comment explains the asymmetry:
        //           PS writes every band of every synthesized slot of the right channel without
        //           reading it, so copying left into right is needed only before PS has started.
        // Why:      Avoiding the copy once PS runs saves a per-frame memory pass;
        //           before PS starts, the right channel must still sound as the left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // PS writes every band of every synthesized slot of the right channel ...
        // ```
        // What:     `top` is the highest band that PS must process: the crossover `kx[1]`
        //           plus the high-band width `m[1]`, both current-frame values.
        //           `[x0, x1]` destructures the two elements of `xs` as mutable references
        //           (`&mut *xs` re-borrows the boxed array).
        // Why:      PS mixes only the low bands up to the crossover, plus whatever high bands exist;
        //           passing `top` tells it where the active bands end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = sbr.kx[1] + sbr.m[1];
        // const [x0, x1] = xs;
        // ```
        let top = sbr.kx[1] + sbr.m[1];
        let [x0, x1] = &mut *xs;
        // What:     `sbr.ps.as_mut()` borrows the optional PS state mutably as `Option<&mut Box<PsState>>`;
        //           `match` then chooses between the started PS state and every other case.
        //           `Some(ps) if ps.started()` calls `ps.apply(x0, x1, top)`;
        //           `Some(_) | None` copies the left subbands into the right with `copy_from_slice`.
        // Why:      PS can be configured but not yet started by a payload,
        //           and a mono core in that state plays as dual mono until PS starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ps = sbr.ps;
        // if (ps && ps.started()) ps.apply(x0, x1, top); else x1.set(x0);
        // ```
        match sbr.ps.as_mut() {
            Some(ps) if ps.started() => ps.apply(x0, x1, top),
            Some(_) | None => x1.copy_from_slice(x0),
        }
        // What:     `out_ch = 2` tells the synthesis loop to produce two channels.
        // Why:      A mono HE-AAC v2 element with PS writes stereo output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outCh = 2;
        // ```
        out_ch = 2;
    }
    // What:     `outn = if downsampled { n } else { 2 * n }` is the number of output samples
    //           per channel: the core length `n` for downsampled SBR, else twice it.
    // Why:      The synthesis call writes exactly this many samples back into the element buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outn = downsampled ? n : 2 * n;
    // ```
    let outn = if downsampled { n } else { 2 * n };
    // What:     `xs.iter().enumerate().take(out_ch)` walks the synthesis input arrays of the output
    //           channels with their index `ch`; `x` is one channel's 38 slots of 64 subbands.
    //           `&mut el.ch[ch].output[..outn]` borrows the first `outn` samples of the output buffer.
    // Why:      Each channel's QMF synthesis filters read its own subbands and history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let ch = 0; ch < outCh; ch++) {
    //   qmfSynthesis(el.ch[ch].output.subarray(0, outn), xs[ch], sbr.data[ch].synV, nts, downsampled);
    // }
    // ```
    for (ch, x) in xs.iter().enumerate().take(out_ch) {
        qmf_synthesis(
            &mut el.ch[ch].output[..outn],
            x,
            &mut sbr.data[ch].syn_v,
            nts,
            downsampled,
        );
    }
    // What:     `sbr.xs = Some(xs)` stores the synthesis input arrays back into the element state.
    // Why:      They are reused by the next frame instead of allocating new vectors each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sbr.xs = xs;
    // ```
    sbr.xs = Some(xs);
    // What:     The tail expression returns `observed`, the `Option<SbrPhase>` snapshot computed
    //           earlier; no `;` means this is the function's return value.
    // Why:      The decoder records it for seek restoration and gets `None` for packets that did not
    //           carry a validated header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return observed;
    // ```
    return observed;
}

/// What:
///     `tests` is the sidecar test module `dec_tests.rs` beside this file,
///     holding the AVX-oracle test and the Huffman prefix-completeness test.
/// Why:
///     The tests stay out of this file so the pipeline reads without test code,
///     and the repository requires tests in sidecar files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './dec_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "dec_tests.rs"]
mod tests;
