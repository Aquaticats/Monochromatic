//! What:
//!     Layer I's twelve-block synthesis through the four-lane cosine transform.
//!     A Layer I frame has twelve time slots of 32 band values;
//!     this file runs those twelve blocks through the same cosine matrixing and window sum as the Layer III granule,
//!     in groups of four blocks for the transform and one block at a time for the history and window,
//!     keeping the circular ring head between packets.
//! Why:
//!     Layer I and II code the same 32 subbands directly,
//!     but a Layer I frame is 12 blocks where Layer III's granule is 18 passes,
//!     so it cannot use the granule-shaped entry;
//!     keeping the head between frames means Layer I does not rotate 1,024 history
//!     samples for each channel of every packet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function layer1Blocks(blocks: Float32Array[], fifo: Float32Array, head: { value: number }, pcm: Float32Array, stride: number): void;
//! ```

/// What:
///     `SYNTH_D` is the standard's 512 window weights `D[]` from ISO/IEC 11172-3 Table 3-B.3 as a static `[f32; 512]`.
///     Its sibling is a borrowed `&[f32]` slice or `f64` weights (more precision);
///     the decoder only reads these weights,
///     so the one table in `synth_window.rs` is shared.
/// Why:
///     `layer1_window` multiplies history rows by these weights for every block of every Layer I frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SYNTH_D } from "../synth_window.ts";
/// ```
use crate::decode::synth_window::SYNTH_D;

/// What:
///     `SUBBANDS` is 32,
///     the number of frequency bands in one block.
///     Its siblings are the loop variable types (`usize` for array lengths,
///     `u32`
///     for stream counts);
///     array lengths in Rust need `usize` constants,
///     and this is that constant.
/// Why:
///     The block array,
///     the scratch rows and the PCM indices are all sized or offset by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SUBBANDS } from "../../frame.ts";
/// ```
use crate::frame::SUBBANDS;

/// What:
///     `dct32` is the sibling module holding the four-lane 32-point cosine transform `dct32::layer1`.
/// Why:
///     Layer I feeds it four time-major blocks at once and gets four rows of 32 matrixing sums;
///     the transform lives in `dct32.rs` because Layer III's batched AArch64 path
///     uses the same four-lane transform too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dct32 from "./dct32.ts";
/// ```
use super::dct32;

/// What:
///     `layer1_window` computes one block of 32 windowed outputs for Layer I from the 1,024-value history `fifo`,
///     the ring head `head` and the 512 window weights `D`,
///     using four consecutive output samples per vector lane.
/// Why:
///     Layer I writes one 32-sample block per time slot into its PCM;
///     the same 16-tap sum as `window_scalar` is expressed in the crate's
///     `Four` trait so one function serves both x86-64's four-lane SSE and AArch64's four-lane NEON.
///
/// # Safety
///     The trait's four-lane operations are the target's baseline SIMD;
///     `fifo` is 1,024 values, `SYNTH_D` is 512 values and the head is a multiple
///     of 64, so `rows[at]`, `rows[(at + 3) & 31]` and both window rows are inside
///     their arrays.
///
/// # An example in numbers
///     `tap` 0 takes the history row at `head / 32` and the row three rows
///     further around the ring (the second 32-value half of the same 128-value
///     span), and multiplies them by window rows 0 and 1;
///     with the newest 64 history values zero except one sample, the output block
///     shows the corresponding window weight in the same sample position, exactly
///     as `window_scalar` does for Layer III.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layer1Window(fifo: Float32Array, head: number, output: Float32Array): void { /* 8 vector lanes of 4 outputs */ }
/// ```
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[inline]
fn layer1_window<F: crate::lanes::Four>(
    fifo: &[f32; 1024],
    head: usize,
    output: &mut [f32; 32],
) {
    // What:
    //     `rows` views the 1,024-float history as 32 rows of 32 samples;
    //     `windows` views the 512 window weights as 16 rows of 32 weights.
    // Why:
    //     The window sum reads whole 32-sample rows at a time;
    //     fixed-size chunk views let the indexing below stay inside the arrays
    //     without a bounds check per sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = chunk32(fifo); // 32 x 32 floats
    // const windows = chunk32(SYNTH_D); // 16 x 32 floats
    // ```
    let rows = fifo.as_chunks::<32>().0;
    let windows = SYNTH_D.as_chunks::<32>().0;
    // What:
    //     `sums` holds eight four-lane accumulators covering the 32 output
    //     samples, all starting at zero.
    // Why:
    //     Four consecutive output samples fit one lane group,
    //     so eight loads and stores cover the whole 32-sample block;
    //     each lane accumulates its own sample's 16 products.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sums = Array.from({ length: 8 }, () => all(0.0)); // 8 x 4 lanes
    // ```
    let mut sums = [F::all(0.0); 8];
    // What:
    //     `tap` walks the 8 tap pairs (16 window taps total), each pair feeding
    //     every output sample with one term from `rows[at]` and one from
    //     `rows[(at + 3) & 31]`.
    // Why:
    //     The 512 window weights are grouped in 8 pairs of 32-value rows per pass;
    //     the history row index `at = (head / 32 + tap * 4) & 31` advances four
    //     rows (128 values) per tap pair with wraparound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let tap = 0; tap < 8; tap++) { ... }
    // ```
    for tap in 0..8 {
        // What:
        //     `at` is the row index of the newest history value for this tap pair,
        //     `a` and `b` are the four-sample chunk views of the two history rows,
        //     and `first`/`second` are the two window row views.
        // Why:
        //     `head` is a multiple of 64 so `head / 32` is an even row index;
        //     adding `tap * 4` and masking with 31 walks the ring in 128-value steps,
        //     and the second row is three rows later (96 values) because the
        //     standard's `U` block takes offsets 0 and 96 of each 128-value span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = (Math.trunc(head / 32) + tap * 4) & 31;
        // const a = chunk4(rows[at]), b = chunk4(rows[(at + 3) & 31]);
        // const first = chunk4(windows[2 * tap]), second = chunk4(windows[2 * tap + 1]);
        // ```
        let at = (head / 32 + tap * 4) & 31;
        let a = rows[at].as_chunks::<4>().0;
        let b = rows[(at + 3) & 31].as_chunks::<4>().0;
        let first = windows[2 * tap].as_chunks::<4>().0;
        let second = windows[2 * tap + 1].as_chunks::<4>().0;
        // What:
        //     `lane` walks the eight four-sample groups of the output block.
        // Why:
        //     Each group loads four consecutive history samples and four window
        //     weights from each row and updates its accumulator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let lane = 0; lane < 8; lane++) { ... }
        // ```
        for lane in 0..8 {
            // What:
            //     `x` is the element-wise product of history chunk `a[lane]` and
            //     window chunk `first[lane]`;
            //     `y` is the product of `b[lane]` and `second[lane]`;
            //     `sums[lane]` adds `x` and then `y` to its running sum.
            // Why:
            //     `F::load` loads four floats and `.mul`/`.add` do four-lane
            //     arithmetic, matching `window_scalar`'s two products per tap and
            //     its order (`a` before `b`) so the result is bit-identical.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const x = mul(load4(a[lane]), load4(first[lane]));
            // const y = mul(load4(b[lane]), load4(second[lane]));
            // sums[lane] = add(add(sums[lane], x), y);
            // ```
            let x = F::load(&a[lane]).mul(F::load(&first[lane]));
            let y = F::load(&b[lane]).mul(F::load(&second[lane]));
            sums[lane] = sums[lane].add(x).add(y);
        }
    }
    // What:
    //     For each four-sample output chunk, store the accumulator's four lanes
    //     into it.
    // Why:
    //     The eight accumulators hold the 32 outputs; zipping output chunks with
    //     `sums` writes them in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let lane = 0; lane < 8; lane++) store4(output, lane * 4, sums[lane]);
    // ```
    for (samples, value) in output.as_chunks_mut::<4>().0.iter_mut().zip(sums) {
        value.store(samples);
    }
}

/// What:
///     `layer1_blocks` synthesizes one Layer I frame for one channel:
///     twelve 32-band blocks become 12 times 32 PCM samples,
///     written into `pcm` with the given `stride` (1 contiguous,
///     2 interleaved stereo).
///     `fifo` is the persistent 1,024-value history ring and `head` its carried ring index,
///     updated in place.
/// Why:
///     The Layer I/II decoder in `layer12.rs` calls this on x86-64 and AArch64 in `synthesize_blocks`;
///     keeping the ring head between frames avoids rotating 1,024 samples per channel per packet,
///     and processing four blocks at a time lets the four-lane cosine transform run at full width.
///
/// # Panics
///     The `expect` requires a 64-float run at `head`, which holds because `head`
///     stays a multiple of 64 below 1,024; the PCM copies assume the caller's
///     output buffer holds `12 * 32 * stride` slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layer1Blocks(blocks: Float32Array[], fifo: Float32Array, head: { value: number }, pcm: Float32Array, stride: number): void;
/// ```
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn layer1_blocks(
    blocks: &[[f32; SUBBANDS]; 12],
    fifo: &mut [f32; 1024],
    head: &mut usize,
    pcm: &mut [f32],
    stride: usize,
) {
    /// What:
    ///     `Simd` is this target's four-lane SIMD register type:
    ///     `__m128` on x86-64 (four SSE floats) and `float32x4_t` on AArch64 (four NEON floats).
    ///     Its siblings are the eight-lane `__m256` type on x86-64 and scalar `[f32; 4]` arrays;
    ///     the cosine transform here runs four blocks at a time,
    ///     so the four-lane type matches its width on both targets.
    /// Why:
    ///     `dct32::layer1` and `layer1_window` are generic over the four-lane trait
    ///     and need the concrete register type named once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Simd = Float32Array; // four floats
    /// ```
    #[cfg(target_arch = "x86_64")]
    type Simd = std::arch::x86_64::__m128;
    /// What:
    ///     `Simd` is the AArch64 four-lane NEON register type.
    /// Why:
    ///     Same role as the x86-64 alias on AArch64.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Simd = Float32Array;
    /// ```
    #[cfg(target_arch = "aarch64")]
    type Simd = std::arch::aarch64::float32x4_t;
    // What:
    //     `rows` is the scratch buffer for four blocks' 32 matrixing sums each.
    // Why:
    //     `dct32::layer1` fills four rows (one per block in a group), and each
    //     row then expands into one history slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = Array.from({ length: 4 }, () => new Float32Array(32));
    // ```
    let mut rows = [[0.0; 32]; 4];
    // What:
    //     `output` is the reusable 32-sample buffer for one block's window sum.
    // Why:
    //     `layer1_window` writes a fixed 32-sample block;
    //     one array is filled and copied for each of the twelve phases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = new Float32Array(32);
    // ```
    let mut output = [0.0; 32];
    // What:
    //     `group` walks the three groups of four blocks in the twelve-block
    //     frame, with `values` the four blocks of the group.
    // Why:
    //     The four-lane cosine transform processes four time-major blocks at once;
    //     twelve blocks divide into three groups with nothing left over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let group = 0; group < 3; group++) { const values = blocks.slice(group * 4, group * 4 + 4); ... }
    // ```
    for (group, values) in blocks.as_chunks::<4>().0.iter().enumerate() {
        // What:
        //     Run the four-lane cosine transform on the four blocks into `rows`.
        // Why:
        //     It produces each block's 32 sums `G[m]` in one call, the same matrixing
        //     as the scalar path but grouped four blocks at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dct32Layer1(values, rows);
        // ```
        dct32::layer1::<Simd>(values, &mut rows);
        // What:
        //     `phase` walks the four rows (blocks) of this group; `row` is that
        //     block's 32 sums `G`.
        // Why:
        //     Each block still advances the ring and windows one block at a time, in
        //     time order across the frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let phase = 0; phase < 4; phase++) { const row = rows[phase]; ... }
        // ```
        for (phase, row) in rows.iter().enumerate() {
            // What:
            //     Advance the carried ring head back by 64 positions and mask it to
            //     1,023.
            // Why:
            //     Each block pushes 64 new history values at the head, exactly as
            //     Layer III's passes do; keeping `head` in the caller's variable
            //     means no rotation between frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // head.value = (head.value + 1024 - 64) & 1023;
            // ```
            *head = (*head + 1024 - 64) & 1023;
            // What:
            //     `slot` borrows the new 64-float history slot starting at `head`.
            // Why:
            //     The expansion below writes all 64 values;
            //     `first_chunk_mut` gives an exact slice with an `expect` naming the
            //     head's alignment invariant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slot = fifo.subarray(head.value, head.value + 64);
            // ```
            let slot: &mut [f32; 64] = fifo[*head..].first_chunk_mut().expect("aligned FIFO slot");
            // Expand straight into the FIFO in three contiguous runs. The
            // center is identically positive zero. The reversed run includes
            // minus row[0], the first entry of the following forward run.
            // What:
            //     Copy `row[16..32]` into `slot[0..16]` and write `+0.0` at
            //     `slot[16]`.
            // Why:
            //     This is the first half of `expand_g`'s map: history values 0 to 15
            //     copy sums 16 to 31, and index 16 is the constant zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // slot.set(row.subarray(16, 32), 0);
            // slot[16] = 0.0;
            // ```
            slot[..16].copy_from_slice(&row[16..]);
            slot[16] = 0.0;
            // What:
            //     Fill `slot[17..49]` with the negation of `row` in reverse order
            //     (`row[31]` down to `row[0]`).
            // Why:
            //     History values 17..48 are the descending negated sums; the reversed
            //     run includes `-row[0]`, which the next loop writes again as the
            //     first entry of the forward run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 32; i++) slot[17 + i] = -row[31 - i];
            // ```
            for (to, &value) in slot[17..49].iter_mut().zip(row.iter().rev()) {
                *to = -value;
            }
            // What:
            //     Fill `slot[48..64]` with the negation of `row[0..16]`.
            // Why:
            //     History values 48..63 are the negated forward sums; writing from
            //     slot 48 overwrites the shared entry 48 with the same value and
            //     completes `expand_g`'s map.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 16; i++) slot[48 + i] = -row[i];
            // ```
            for (to, &value) in slot[48..].iter_mut().zip(&row[..16]) {
                *to = -value;
            }
            // What:
            //     Compute this block's 32 windowed outputs from `fifo` at `head` into
            //     `output`.
            // Why:
            //     The window sum reads the newest 16 slices of the ring, including
            //     the slot just expanded; `layer1_window` runs it four samples per
            //     lane.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // layer1Window(fifo, head.value, output);
            // ```
            layer1_window::<Simd>(fifo, *head, &mut output);
            // What:
            //     `at` is the PCM slot index of this block's first sample.
            // Why:
            //     Four blocks per group times three groups times 32 samples gives 384
            //     samples; this is block `group * 4 + phase`'s starting offset.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = (group * 4 + phase) * 32;
            // ```
            let at = (group * 4 + phase) * SUBBANDS;
            // What:
            //     If the stride is 1, copy the 32 contiguous samples into
            //     `pcm[at..at + 32]`; otherwise write each sample to
            //     `pcm[(at + i) * stride]`.
            // Why:
            //     `stride` 1 is mono; `stride` 2 is one channel of an interleaved
            //     stereo frame whose slice starts at that channel's first slot,
            //     matching `polyphase_blocks`'s layout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stride === 1) pcm.set(output, at);
            // else for (let i = 0; i < 32; i++) pcm[(at + i) * stride] = output[i];
            // ```
            if stride == 1 {
                pcm[at..at + SUBBANDS].copy_from_slice(&output);
            } else {
                // What:
                //     For interleaved output, write each of the 32 samples at its
                //     strided position.
                // Why:
                //     The stereo decoder passes `pcm[ch..]` with stride 2, so relative
                //     index `(at + i) * 2` lands on this channel's slot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < 32; i++) pcm[(at + i) * stride] = output[i];
                // ```
                for (i, sample) in output.iter().enumerate() {
                    pcm[(at + i) * stride] = *sample;
                }
            }
        }
    }
}

/// What:
///     `tests` is the sidecar test module `layer_one_tests.rs` beside this file.
///     It checks Layer I's factored output against the direct filter bank
///     (`polyphase_blocks`) for mono and interleaved stereo over many frames.
/// Why:
///     The tests stay out of this module so the Layer I synthesis reads without fixtures,
///     and the repository's sidecar rule requires them in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./layer_one_tests.ts"; // only in the test runner
/// ```
#[cfg(test)]
#[path = "layer_one_tests.rs"]
mod tests;
