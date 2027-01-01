//! The transform half of the decoder's persistent state and one granule's trip to PCM.
//!
//! What:
//!     After the entropy stage has produced one granule's dequantized stereo spectrum,
//!     this stage turns that spectrum into time samples:
//!     first alias reduction removes the mirrored leakage at the edges between adjacent frequency subbands,
//!     then the hybrid inverse modified discrete cosine transform turns each subband's frequency lines into time samples,
//!     and finally the 32-band polyphase synthesis filterbank turns those subband samples into 576 PCM samples per channel.
//!     Example:
//!     for a stereo granule this appends 1,152 floats to the frame output:
//!     left sample 0,
//!     right sample 0,
//!     left sample 1,
//!     right sample 1,
//!     and so on.
//!     Two pieces of state must survive from one granule to the next:
//!     the IMDCT overlap tail and the synthesis filterbank's circular history buffer.
//!     This structure owns both,
//!     plus one scratch array reused for the IMDCT output.
//!     It also keeps a `twins` shortcut:
//!     when both channels hold the same spectrum and share the same history,
//!     one channel is transformed and its result is written to both speakers.
//! Why:
//!     The decoder's state divides cleanly into an ENTROPY half (the bit reservoir,
//!     side info and Huffman work) and this TRANSFORM half.
//!     Nothing is shared between them,
//!     which is why the two stages can own separate state;
//!     in this repository the shared player calls [`super::frame_decoder::Mp3Decode::decode_frame`],
//!     which runs both stages in one call.
//! Gotcha:
//!     The synthesis history is a ring whose newest position is stored in `synth_head`.
//!     A mono granule advances only channel 0's head,
//!     while a stereo granule advances both;
//!     before a stereo granule runs after a mono stretch,
//!     the second ring is rotated so both rings share the same head.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class TransformState {
//!   imdctOverlap: [Float32Array, Float32Array];
//!   synthFifo: [Float32Array, Float32Array];
//!   synthHead: [number, number];
//!   time: [Float32Array, Float32Array];
//!   above: [Above, Above];
//!   twins: boolean;
//!   granuleToPcm(gi: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum,
//!     channels: number, pcm: number[]): void;
//! }
//! ```

/// What:
///     `MaybeUninit` is a wrapper for a value that may not have been initialized yet.
///     Its sibling `Option<T>` records presence with a tag and `ManuallyDrop<T>` keeps an initialized value without
///     dropping it.
/// Why:
///     The synthesis writes directly into a vector's spare capacity through uninitialized slots;
///     `MaybeUninit<f32>` lets those slots exist before the write without inventing values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Typed arrays always hold initialized numbers; the safe-array equivalent is writing to a preallocated Float32Array.
/// ```
use std::mem::MaybeUninit;

/// What:
///     `GRANULE_LINES` is the fixed 576 spectral lines per granule per channel,
///     `GranuleSideInfo` supplies each channel's window shape to the transform,
///     `GranuleSpectrum` owns the two channels' line arrays,
///     and `SUBBAND_LINES` is the fixed 18 lines per subband.
/// Why:
///     This stage reads one granule's side information and spectrum and writes its time samples;
///     the fixed lengths size the persistent arrays and the live-subband scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, type GranuleSideInfo, type GranuleSpectrum, SUBBAND_LINES } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
    GranuleSpectrum,
    SUBBAND_LINES,
};

/// What:
///     `antialias` reduces the spectral alias at subband edges,
///     `imdct` performs the hybrid inverse transform with overlap-add,
///     and `synthesis` runs the 32-band polyphase filterbank.
/// Why:
///     These three stages run in this exact order on each granule's spectrum and produce the PCM samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { antialias } from './antialias.ts';
/// // import { imdct } from './imdct.ts';
/// // import { synthesis } from './synthesis.ts';
/// ```
use super::{
    antialias,
    imdct,
    synthesis,
};

/// The transform half of the decoder's persistent state.
///
/// What:
///     `struct TransformState` owns the overlap tail,
///     the synthesis ring buffers,
///     their shared head position,
///     the scratch time array and the twin-channel shortcut flag.
///     Its sibling [`super::frame_decoder::Mp3Decode`] owns the entropy reservoir and the reused spectrum;
///     the two exist as separate structures so each stage owns only the state it changes.
/// Why:
///     Split out from [`super::frame_decoder::Mp3Decode`] because the decoder's state divides cleanly in two:
///     the bit reservoir belongs to the ENTROPY stage (frame sync,
///     Huffman,
///     scalefactors and requantize),
///     while the IMDCT overlap and synthesis FIFO belong to the TRANSFORM stage.
///     Nothing is shared,
///     which is why the two stages can own separate state and why their files are separate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TransformState {
///   imdctOverlap: [Float32Array, Float32Array] = [new Float32Array(576), new Float32Array(576)];
///   synthFifo: [Float32Array, Float32Array] = [new Float32Array(1024), new Float32Array(1024)];
///   synthHead: [number, number] = [0, 0];
///   time: [Float32Array, Float32Array] = [new Float32Array(576), new Float32Array(576)];
///   above: [Above, Above]; twins = false;
/// }
/// ```
pub struct TransformState {
    /// Previous granule's IMDCT tail for overlap-add,
    /// `[channel][line]`.
    ///
    /// What:
    ///     `imdct_overlap: [[f32; 576]; 2]` holds each channel's 576-sample tail from the previous granule.
    ///     The siblings are a growable `Vec<[f32; 576]>` and a borrowed slice;
    ///     the channel count is fixed at two,
    ///     so inline arrays avoid allocation.
    /// Why:
    ///     Every IMDCT granule overlaps the previous granule's tail by half its window,
    ///     so those tail samples must survive across frames to make the new time samples continuous.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// imdctOverlap: [Float32Array, Float32Array] = [new Float32Array(576), new Float32Array(576)];
    /// ```
    imdct_overlap: [[f32; GRANULE_LINES]; 2],
    /// Synthesis filterbank FIFO `V[]`,
    /// `[channel][1024]`,
    /// a ring.
    ///
    /// What:
    ///     `synth_fifo: [[f32; 1024]; 2]` stores each channel's 1024-sample synthesis history as a ring buffer.
    ///     Its siblings are a `Vec<f32>` per channel and a plain non-circular array;
    ///     the ring lets the next granule reuse old samples without shifting thousands of values.
    /// Why:
    ///     The polyphase synthesis filterbank sums the current subband output with up to 1024 previous samples;
    ///     that history must persist across granules and frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// synthFifo: [Float32Array, Float32Array] = [new Float32Array(1024), new Float32Array(1024)];
    /// ```
    synth_fifo: [[f32; 1024]; 2],
    /// Where each ring's newest slot is.
    ///
    /// What:
    ///     `synth_head: [usize; 2]` stores one head index per channel into its 1024-slot ring.
    ///     The siblings `u32` and `i32` would need casts to index the ring;
    ///     `usize` matches array indexing.
    /// Why:
    ///     The two advance together while a stream is stereo,
    ///     while mono granules advance only the first.
    ///     Keeping both lets a later stereo granule detect and repair a mismatch after a mono stretch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// synthHead: [number, number] = [0, 0];
    /// ```
    synth_head: [usize; 2],
    /// IMDCT output for the synthesis stage,
    /// `[channel][line]`.
    /// Scratch,
    /// not state:
    /// `hybrid_into` writes all 576 lines before synthesis reads them,
    /// so it is reused rather than returned as a fresh zeroed array per granule.
    ///
    /// What:
    ///     `time: [[f32; 576]; 2]` is a scratch array holding one granule's IMDCT time samples per channel.
    ///     Its siblings are a returned `Vec<f32>` and a context-local stack array;
    ///     keeping it in the state avoids allocating or moving it every granule.
    /// Why:
    ///     `hybrid_into` writes all 576 lines before the synthesis stage reads them,
    ///     so a reused buffer is never read stale and costs no per-granule zeroing or allocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time: [Float32Array, Float32Array] = [new Float32Array(576), new Float32Array(576)];
    /// ```
    time: [[f32; GRANULE_LINES]; 2],
    /// What is known of the silent top of each `imdct_overlap` and `time`.
    ///
    /// What:
    ///     `above: [imdct::Above; 2]` stores each channel's record of which high lines are known to be silent,
    ///     so the IMDCT can skip work above the last nonzero line.
    ///     Its type comes from the `imdct` module and is copied per channel;
    ///     the sibling `Vec<imdct::Above>` would allocate for a fixed pair.
    /// Why:
    ///     Most granules have no energy near line 575;
    ///     carrying what is known about the silent top lets the transform skip those lines without changing samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// above: [Above, Above];
    /// ```
    above: [imdct::Above; 2],
    /// The second channel's overlap,
    /// ring and head are the first's,
    /// which alone are kept up to date:
    /// both channels have had the same spectra for a while.
    ///
    /// What:
    ///     `twins: bool` is true while the second channel's transform state is a copy of the first's
    ///     and both channels have the same spectra.
    ///     Its sibling `u8` would waste bits and invite arithmetic;
    ///     a boolean names the two states clearly.
    /// Why:
    ///     When both speakers carry the same signal,
    ///     transforming one channel and copying its samples to both halves the transform work with identical output.
    ///     A flag makes the stale second-channel history safe to restore when the spectra differ again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// twins = false;
    /// ```
    twins: bool,
}

/// The default initial transform state:
/// silence in both channels and both rings at head zero.
///
/// What:
///     `impl Default for TransformState` creates the all-zero state:
///     zeroed overlap tails and rings,
///     head 0 in both channels,
///     zeroed scratch time samples and the twin flag off.
///     All of these are `f32` arrays because the decoder's sample precision is 32-bit float.
/// Why:
///     `Mp3Decode` derives `Default`,
///     and a new decoder or a reset after an out-of-range frame needs silent history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultTransformState(): TransformState { return new TransformState(); }
/// ```
impl Default for TransformState {
    /// Build the all-zero default transform state.
    ///
    /// What:
    ///     `fn default() -> Self` returns a `TransformState` with every sample at 0.0 and no twins.
    /// Why:
    ///     A fresh decoder starts with no previous granule and no synthesis history,
    ///     which is silence in every stored slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): TransformState { return new TransformState(); }
    /// ```
    fn default() -> Self {
        // What: return a state filled with zero arrays and default flags.
        // Why: silence is the only safe starting history for both the overlap and the synthesis ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { imdctOverlap: [[], []], synthFifo: [[], []], synthHead: [0, 0], time: [[], []], above: ..., twins: false };
        // ```
        return Self {
            imdct_overlap: [[0.0; GRANULE_LINES]; 2],
            synth_fifo: [[0.0; 1024]; 2],
            synth_head: [0; 2],
            time: [[0.0; GRANULE_LINES]; 2],
            above: Default::default(),
            twins: false,
        };
    }
}

/// The operations of the transform half.
///
/// What:
///     This block holds `new` and `granule_to_pcm`,
///     the two entry points other modules call.
///     `new` builds a fresh silent state and `granule_to_pcm` runs one granule through alias reduction,
///     hybrid IMDCT and polyphase synthesis.
/// Why:
///     Both methods mutate or create `TransformState`;
///     keeping them beside the struct groups the stage's public interface with its state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class TransformState.
/// ```
impl TransformState {
    /// Create a fresh transform state with silent history.
    ///
    /// What:
    ///     `fn new() -> Self` returns `Self::default()`,
    ///     the zeroed transform state.
    /// Why:
    ///     The sidecar tests `decode_tests.rs::channel_count_changes_keep_both_synthesis_rings_aligned`
    ///     and `silent_tops_of_any_height_give_the_same_samples` construct a fresh transform state
    ///     through this name;
    ///     it exists only in test builds,
    ///     while production uses `TransformState::default`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newTransformState(): TransformState { return defaultTransformState(); }
    /// ```
    #[cfg(test)]
    #[must_use]
    pub fn new() -> Self {
        // What: return the default all-zero state.
        // Why: a fresh transform starts without previous overlap or synthesis history.
        return Self::default();
    }

    /// FACTORED selects the AArch64 fast path.
    /// The original bitwise reference stays selectable by the oracle tests in `decode_tests.rs`,
    /// which call this method with `FACTORED = false`.
    /// Stage 2 for one granule:
    /// alias reduction → hybrid IMDCT → polyphase synthesis,
    /// appending interleaved PCM.
    /// Sequential per channel (the overlap
    /// and FIFO carry across granules),
    /// so granules must run in order;
    /// a pipeline could parallelise across stages rather than across granules.
    ///
    /// What:
    ///     `fn granule_to_pcm<FACTORED>(gi, spectrum, channels, pcm)` runs one granule through the three transform passes
    ///     and appends its interleaved PCM samples to `pcm`.
    ///     `FACTORED` chooses the factored AArch64 synthesis path (true) or the bitwise reference path (false);
    ///     the reference path remains available so tests can compare both kernels.
    ///     Example:
    ///     in stereo,
    ///     a new granule's 576 samples per channel are appended as 1,152 floats in alternating left/right order.
    /// Why:
    ///     The overlap tail and synthesis ring carry from granule to granule,
    ///     so granules run sequentially per channel;
    ///     so granules run in order and a pipeline could parallelise across stages instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// granuleToPcm(gi: [GranuleSideInfo, GranuleSideInfo], spectrum: GranuleSpectrum,
    ///   channels: number, pcm: number[]): void
    /// ```
    pub fn granule_to_pcm<const FACTORED: bool>(
        &mut self,
        gi: &[GranuleSideInfo; 2],
        spectrum: &mut GranuleSpectrum,
        channels: usize,
        pcm: &mut Vec<f32>,
    ) {
        // What: destructure the state into mutable borrows of each field.
        // Why: the body updates several fields together and borrows them by name.
        let Self {
            imdct_overlap,
            synth_fifo,
            synth_head: [h0, h1],
            time,
            above,
            twins,
        } = self;
        // The same spectrum in both channels: one signal, played by both speakers.
        // From equal states it gives equal samples and equal states.
        // What: borrow both channel line arrays as `l` and `r`.
        // Why: the equality test and the per-channel loops read these two arrays.
        let [l, r] = &spectrum.lines;
        // What: decide whether both channels are identical in spectrum and window shape.
        // Why: only then can one channel's transform stand in for both speakers;
        // the three window fields affect the IMDCT, so different window shapes forbid sharing.
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = channels === 2 && gi[0].windowSwitching === gi[1].windowSwitching
        //   && gi[0].blockType === gi[1].blockType && gi[0].mixedBlock === gi[1].mixedBlock
        //   && alike(l, r);
        // ```
        let same = channels == 2
            && gi[0].window_switching == gi[1].window_switching
            && gi[0].block_type == gi[1].block_type
            && gi[0].mixed_block == gi[1].mixed_block
            && crate::alike(l, r);
        // What: if the channels just became identical and the twin shortcut was off,
        // test whether their stored histories are also identical.
        // Why: equal spectra still give different samples when the previous overlap or synthesis history differs.
        if same && !*twins {
            // What: enable the twin shortcut exactly when both channels' heads, overlap tails and synthesis rings match.
            // Why: from equal states, transforming one channel produces the same samples and state for both.
            *twins = *h0 == *h1
                && crate::alike(&imdct_overlap[0], &imdct_overlap[1])
                && crate::alike(&synth_fifo[0], &synth_fifo[1]);
        } else if *twins && !same {
            // What: copy channel 0's state into channel 1 when the channels stop being identical.
            // Why: channel 1's history is stale while the twin shortcut was active,
            // so restore the shared state before computing it independently again.
            imdct_overlap[1] = imdct_overlap[0];
            time[1] = time[0];
            above[1] = above[0];
            synth_fifo[1] = synth_fifo[0];
            *h1 = *h0;
            *twins = false;
        }
        // What: run alias reduction and the hybrid IMDCT for one channel when twins are active,
        // or for every coded channel otherwise.
        // Why: identical twin channels share one transform and skip the second channel's work.
        for ch in 0..if *twins { 1 } else { channels } {
            // What: borrow this channel's spectrum lines for in-place alias reduction.
            // Why: alias reduction changes the lines before the IMDCT reads them.
            let lines = &mut spectrum.lines[ch];
            // What: find the first silent subband and reduce aliasing only on the live prefix.
            // Why: subbands above the last nonzero line are +0.0 and contribute nothing,
            // so skipping them leaves the samples unchanged and saves work.
            let live = antialias::reduce_live(&gi[ch], lines, live_subbands(lines));
            // What: run the hybrid IMDCT from this channel's reduced lines,
            // updating its overlap tail and writing time samples into `time[ch]`.
            // Why: the inverse transform turns frequency lines into subband time samples for the synthesis filterbank.
            imdct::hybrid_into(
                &gi[ch],
                &spectrum.lines[ch],
                live,
                &mut imdct_overlap[ch],
                &mut time[ch],
                &mut above[ch],
            );
        }
        // What: borrow both channels' time-sample arrays for the synthesis step.
        // Why: stereo synthesis reads both channels together and writes interleaved samples.
        let [t0, t1] = &*time;
        // What: branch on whether this granule has two channels or one.
        // Why: stereo writes interleaved pairs and runs one combined synthesis pass while mono writes one channel.
        if channels == 2 {
            // D12: both channels' synthesis in one pass, written interleaved
            // straight into the frame's PCM (no per-channel copy, no per-sample
            // push).
            // What: reserve room for one stereo granule's 2 * 576 samples in the output vector.
            // Why: the synthesis writes directly into spare capacity instead of pushing samples one by one.
            pcm.reserve(2 * GRANULE_LINES);
            // What: borrow the first 1,152 spare slots as uninitialized output slots.
            // Why: the synthesis writes every slot and then the vector length advances to include them;
            // the `else` guards the impossible case where reserve did not provide the room.
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one stereo granule was just reserved
            };
            // What: borrow both synthesis ring buffers as `f0` and `f1`.
            // Why: the synthesis updates each channel's ring in place.
            let [f0, f1] = synth_fifo;
            // What: take the one-channel fast path when both channels are twins.
            // Why: transforming one channel and duplicating each sample into both interleaved slots halves the work.
            if *twins {
                // What: allocate one channel's 576 uninitialized time slots.
                // Why: the synthesis writes this single channel's result once before the loop copies it to both speakers.
                let mut one = [MaybeUninit::uninit(); GRANULE_LINES];
                // What: run the polyphase synthesis for channel 0 into `one`, borrowing channel 0's ring.
                // Why: in twin mode channel 1's ring is stale and this one result stands for both.
                synthesis::polyphase_into::<FACTORED>(t0, f0, *h0, &mut one);
                // What: view the output slots as 576 frames of two interleaved samples.
                // Why: each frame receives the same sample in left and right slots.
                let out_slots: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES] = out;
                // What: pair each stereo frame with the one channel's sample and fill both slots.
                // Why: this writes both speakers without a second synthesis pass.
                for (frame, sample) in out_slots.as_chunks_mut::<2>().0.iter_mut().zip(one) {
                    // What: copy the sample into the frame's left and right slots.
                    // Why: both speakers play the same mono signal.
                    frame.fill(sample);
                }
                // What: advance channel 0's ring head by one granule's worth of samples.
                // Why: channel 1's head will be restored from channel 0 when the twin shortcut ends.
                *h0 = synthesis::head_after(*h0);
                // SAFETY: `out` was the first 1,152 spare slots, so they are within the
                // capacity; `polyphase_into` wrote every one of `one`, and the loop two
                // of them from each.
                // What: tell the output vector that its first 1,152 spare slots are now initialized samples.
                // Why: this commits the written samples without reallocating or copying.
                unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
                // What: return from `granule_to_pcm` after the twin stereo path.
                // Why: all samples and state updates for this granule are done.
                return;
            }
            // What: check whether the two synthesis ring heads disagree after a mono stretch.
            // Why: stereo synthesis expects both rings to share one head position.
            if h0 != h1 {
                // The stream was mono for a while: line the second ring up.
                // What: rotate channel 1's ring so its newest sample lands where channel 0's head points.
                // Why: rotation makes both rings read the same relative history from one shared head.
                f1.rotate_left((*h1 + 1024 - *h0) & 1023);
            }
            // What: run the combined stereo polyphase synthesis into the interleaved output slots.
            // Why: one pass reads both channels and writes left/right pairs directly.
            synthesis::polyphase_stereo_into::<FACTORED>([t0, t1], [f0, f1], *h0, out);
            // What: advance the shared ring head by one granule.
            // Why: both rings used the same head and now advance together.
            *h0 = synthesis::head_after(*h0);
            // What: keep channel 1's head equal to channel 0's.
            // Why: both rings now share one head position.
            *h1 = *h0;
            // SAFETY: `out` was the first 1,152 spare slots, so they are within the
            // capacity, and `polyphase_stereo_into` wrote every one of them.
            // What: mark the first 1,152 output slots as initialized.
            // Why: this publishes the stereo samples to the output vector.
            unsafe { pcm.set_len(pcm.len() + 2 * GRANULE_LINES) };
        } else {
            // What: reserve room for one mono granule's 576 samples in the output vector.
            // Why: mono synthesis writes directly into spare capacity.
            pcm.reserve(GRANULE_LINES);
            // What: borrow the first 576 spare slots as uninitialized output slots.
            // Why: the synthesis writes every slot before the length advances.
            let Some(out) = pcm.spare_capacity_mut().first_chunk_mut() else {
                return; // unreachable: room for one mono granule was just reserved
            };
            // What: run the mono polyphase synthesis into the output slots, borrowing channel 0's ring.
            // Why: a mono granule has one channel and advances only the first ring head.
            synthesis::polyphase_into::<FACTORED>(t0, &mut synth_fifo[0], *h0, out);
            // What: advance channel 0's ring head by one granule.
            // Why: the next granule's history starts where this one's output ended.
            *h0 = synthesis::head_after(*h0);
            // SAFETY: `out` was the first 576 spare slots, so they are within the
            // capacity, and `polyphase_into` wrote every one of them.
            // What: mark the first 576 output slots as initialized.
            // Why: this publishes the mono samples to the output vector.
            unsafe { pcm.set_len(pcm.len() + GRANULE_LINES) };
        }
    }
}

/// The subband from which up every line is +0.0.
///
/// What:
///     `fn live_subbands(lines) -> usize` scans the 32 subbands from the top down and stops at the first subband that
///     contains any bit pattern other than all zero bits.
///     It returns the count of subbands below that point,
///     which is the number of subbands containing live data.
///     Example:
///     if subbands 0 through 9 have nonzero lines and subbands 10 through 31 are all +0.0,
///     it returns 10.
///     The check compares raw bits,
///     so `-0.0` counts as nonzero while `+0.0` counts as silent.
/// Why:
///     Most high-frequency subbands are silent in quiet music;
///     alias reduction and the transform can skip the silent tail with identical output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liveSubbands(lines: Float32Array): number {
///   let high = 32;
///   while (high > 0 && subbandBits(lines, high - 1) === 0) high--;
///   return high;
/// }
/// ```
fn live_subbands(lines: &[f32; GRANULE_LINES]) -> usize {
    // What: split the 576 lines into 32 chunks of 18 lines each.
    // Why: alias reduction and the IMDCT work subband by subband.
    let (subbands, _) = lines.as_chunks::<SUBBAND_LINES>();
    // What: start with all 32 subbands considered live.
    // Why: the loop below removes the silent ones from the top down.
    let mut live = subbands.len();
    // What: keep walking down while the topmost remaining subband is all +0.0.
    // Why: only a contiguous silent tail can be skipped without touching any live subband.
    while live > 0 {
        // What: OR together the raw bit patterns of every line in this subband.
        // Why: the OR is zero only when every line is exactly +0.0;
        // `-0.0` has a sign bit and therefore counts as nonzero.
        let mut any = 0u32;
        // What: visit every line of the subband at `live - 1`.
        // Why: each line contributes its bit pattern to the silence test.
        for x in subbands[live - 1].iter() {
            // What: mix this line's bits into the accumulator.
            // Why: one nonzero bit makes the subband live.
            any |= x.to_bits();
        }
        // What: stop as soon as this subband has any nonzero bit.
        // Why: subbands below it may be live or silent but the silent tail ends here.
        if any != 0 {
            break;
        }
        // What: drop this silent subband from the live count.
        // Why: the transform and alias reduction may skip it.
        live -= 1;
    }
    // What: return the number of live subbands from the bottom.
    // Why: callers use it as the prefix length the transform must process.
    return live;
}
