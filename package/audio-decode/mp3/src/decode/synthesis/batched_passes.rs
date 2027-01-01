//! What:
//!     The loop that runs one or two channels' 18 synthesis passes side by side on NEON and WebAssembly `simd128`,
//!     mixing four passes at a time.
//! Why:
//!     The NEON and wasm kernels in `aarch64.rs` and `wasm32.rs` each process four lanes and need the same pass order:
//!     passes 0 to 15 in groups of four,
//!     then two single-pass rounds for 16 and 17;
//!     sharing one driver here keeps both architectures' pass advances and ring
//!     bookkeeping identical to the scalar path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function polyphaseBatched<F extends boolean>(time: Float32Array, fifo: Float32Array, head: number, pcm: Float32Array): void;
//! export function polyphaseStereoBatched<F extends boolean>(time: [Float32Array, Float32Array], fifo: [Float32Array, Float32Array], head: number, out: Float32Array): void;
//! ```

/// What:
///     `MaybeUninit` is Rust's wrapper for storage with room for an `f32` that may not hold a value yet.
///     Its siblings `f32` (always initialised) and `Option<f32>` (a value or
///     nothing) differ in that writing through `MaybeUninit` does not drop an old
///     value and the compiler trusts the writer to fill every slot.
/// Why:
///     The batched driver writes each pass's samples straight into the decoder's output buffer,
///     which was never zeroed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: a Float32Array always holds numbers.
/// ```
use std::mem::MaybeUninit;

/// What:
///     `SYNTH_D` is the standard's 512 window weights `D[]` from ISO/IEC 11172-3 Table 3-B.3 as a static `[f32; 512]`.
///     Its sibling is a borrowed `&[f32]` slice or `f64` weights (more precision);
///     the decoder only reads these weights,
///     so the one table in `synth_window.rs` is shared.
/// Why:
///     Both window closures receive the table once here and hand it to the NEON
///     or wasm window kernel for every pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SYNTH_D } from "../synth_window.ts";
/// ```
use crate::decode::synth_window::SYNTH_D;

/// What:
///     The frame layout constants:
///     `GRANULE_LINES` is 576 samples in a granule and `SUBBAND_LINES` is 18 passes per granule.
///     Their siblings are other integer types (`u32`,
///     `i32`);
///     array lengths need `usize` constants,
///     so these are that type.
/// Why:
///     The driver's time arrays and pass loop are sized by these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES, SUBBAND_LINES } from "../../frame.ts";
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

/// What:
///     `polyphase_batched` is the NEON and wasm `simd128` form of the one-channel filterbank:
///     it runs the 18 passes of `batched_passes` over one channel's history and
///     windows each pass with `window_neon` or `window_wasm` into the 576-sample output.
///     `FACTORED` chooses the AArch64 grouped cosine transform on AArch64;
///     `head` is the shared physical ring index and must be a multiple of 64.
/// Why:
///     `polyphase_into` sends AArch64 and wasm SIMD builds here;
///     the closure below turns one pass's channel-state pair into one 32-sample output block,
///     so the shared driver can serve one or two channels.
///
/// # Safety
///     The architecture's SIMD must be available (always true on AArch64, a
///     compile-time feature on wasm);
///     `head` must be a multiple of 64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseBatched<F extends boolean>(time: Float32Array, fifo: Float32Array, head: number, pcm: Float32Array): void {
///   const each = (fs: Float32Array[], head: number, v: number) => window(fs[0], SYNTH_D, head, pcm.subarray(v * 32, v * 32 + 32));
///   batchedPasses<1, F>([time], [fifo], head, each);
/// }
/// ```
pub(super) unsafe fn polyphase_batched<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    /// What:
    ///     `use super::aarch64::window_neon as window;` selects the NEON window
    ///     kernel under the local name `window` on AArch64 builds.
    /// Why:
    ///     The two architectures have the same kernel signature under different module paths;
    ///     choosing the name at compile time lets the closure below stay one piece of code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { windowNeon as window } from "./aarch64.ts";
    /// ```
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::window_neon as window;
    /// What:
    ///     `use super::wasm32::window_wasm as window;` selects the wasm window
    ///     kernel under the same local name on `simd128` wasm builds.
    /// Why:
    ///     Same role as the AArch64 import for the other supported SIMD target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { windowWasm as window } from "./wasm32.ts";
    /// ```
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::window_wasm as window;
    // What:
    //     `d` borrows the 512 window weights once for every pass.
    // Why:
    //     The closure below captures it and passes it to the window kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const d = SYNTH_D;
    // ```
    let d = &SYNTH_D;
    // What:
    //     `each` is the closure the shared driver calls once per pass:
    //     it factors the one-channel state array into `f`, borrows the 32-slot
    //     output block of pass `v` from `pcm`, and calls the architecture's window
    //     kernel with `d` and the passed ring head.
    // Why:
    //     `batched_passes` is generic over the number of channels and only knows
    //     the state array shape;
    //     this closure supplies the one-channel output slice and window call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const each = ([f]: Float32Array[], ringHead: number, v: number): void => {
    //   window(f, d, ringHead, pcm.subarray(v * 32, v * 32 + 32));
    // };
    // ```
    let each = |[f]: [&[f32; 1024]; 1], ring_head: usize, v: usize| {
        // What:
        //     `out` is this pass's uninitialised 32-sample block inside `pcm`.
        // Why:
        //     The window kernel writes all 32 samples, and `first_chunk_mut`
        //     turns the slice into an exact-length reference with an `expect` that
        //     names the 18-block granule shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = pcm.subarray(v * 32, v * 32 + 32);
        // ```
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        // SAFETY: this fn's contract; `ring_head` is a multiple of 64.
        unsafe { window(f, d, ring_head, out) };
    };
    // What:
    //     Call `batched_passes` with one channel (`C = 1`), this granule's `time`,
    //     the single history `fifo`, the ring `head` and the `each` closure.
    // Why:
    //     The driver does the 18 passes and returns after updating the ring in
    //     place; every output block was written by `each`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // batchedPasses<1, F>([time], [fifo], head, each);
    // ```
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<1, FACTORED>([time], [fifo], head, each) };
}

/// What:
///     `batched_passes` is the shared 18-pass loop for `C` channels on NEON or wasm `simd128`:
///     it runs the cosine matrixing four passes at a time for passes 0 to 15 and
///     one pass at a time for passes 16 and 17,
///     then for each pass advances `head` by 64,
///     expands every channel's new 64-value slot into its history ring and calls `window(fifo, head, pass)`.
///     `FACTORED` on AArch64 runs the grouped FFmpeg transform via `dct32::four`,
///     using a final overlapping group for passes 16 and 17 so no read passes the end of the granule;
///     only the two new rows advance the history.
/// Why:
///     Four-pass kernels do four times the arithmetic per cosine load;
///     a fifth four-pass group would compute four passes to keep two,
///     so the last two use the single-pass kernel (or the overlapping grouped transform on AArch64).
///     Keeping this loop generic in `C` lets one channel and two channels share all the pass and ring bookkeeping.
///
/// # Safety
///     The architecture's SIMD must be available;
///     `head` must be a multiple of 64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function batchedPasses<C extends 1 | 2, F extends boolean>(
///   time: Float32Array[], fifo: Float32Array[], head: number, window: (fs: Float32Array[], head: number, v: number) => void,
/// ): void;
/// ```
#[allow(clippy::inline_always)]
#[inline(always)]
unsafe fn batched_passes<const C: usize, const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; C],
    mut fifo: [&mut [f32; 1024]; C],
    mut head: usize,
    mut window: impl FnMut([&[f32; 1024]; C], usize, usize),
) {
    /// What:
    ///     `use super::aarch64::{...};` imports the NEON kernels and names them `expand`,
    ///     `matrixing1` and `matrixing4` for AArch64 builds.
    /// Why:
    ///     The loop below names one set of kernels;
    ///     both architectures' kernels have the same signatures under different module paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { expandGNeon as expand, matrixing1Neon as matrixing1, matrixing4Neon as matrixing4 } from "./aarch64.ts";
    /// ```
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::{
        expand_g_neon as expand,
        matrixing1_neon as matrixing1,
        matrixing4_neon as matrixing4,
    };
    /// What:
    ///     `use super::wasm32::{...};` imports the same three kernels from the wasm
    ///     module under the same names on `simd128` wasm builds.
    /// Why:
    ///     Same selection role for WebAssembly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { expandGWasm as expand, matrixing1Wasm as matrixing1, matrixing4Wasm as matrixing4 } from "./wasm32.ts";
    /// ```
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::{
        expand_g_wasm as expand,
        matrixing1_wasm as matrixing1,
        matrixing4_wasm as matrixing4,
    };
    // What:
    //     `step(v, g)` is the closure that finishes one pass:
    //     it advances `head` back 64 positions (masked to 0x3C0),
    //     borrows every channel's new 64-value history slot from the ring and
    //     expands `g[channel]` (that pass's 32 sums) into it,
    //     then calls `window` with the histories, the new head and pass index `v`.
    // Why:
    //     Every pass does exactly this ring advance and expansion regardless of
    //     which matrixing kernel produced its sums;
    //     one closure keeps the two paths (factored and ordinary) from repeating
    //     the ring arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = (v: number, g: Float32Array[][]): void => {
    //   head = (head + 1024 - 64) & 0x3c0;
    //   for (let c = 0; c < C; c++) expand(g[c], fifo[c].subarray(head, head + 64));
    //   window(fifo, head, v);
    // };
    // ```
    let mut step = |v: usize, g: [&[f32; 32]; C]| {
        head = (head + 1024 - 64) & 0x3C0;
        // What:
        //     `fifo.iter_mut().zip(g)` walks each channel's history alongside its
        //     new pass sums `gc`.
        // Why:
        //     The loop treats one and two channels uniformly, since `C` fixes the
        //     array length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let c = 0; c < C; c++) { const f = fifo[c], gc = g[c]; ... }
        // ```
        for (f, gc) in fifo.iter_mut().zip(g) {
            // What:
            //     `slot` borrows this channel's new 64-value slot at `head` as an
            //     exact-length mutable array.
            // Why:
            //     `expand` takes `&mut [f32; 64]` and writes all 64 history values;
            //     the mask keeps `head + 64 <= 1024`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slot = f.subarray(head, head + 64);
            // ```
            let slot: &mut [f32; 64] = (&mut f[head..head + 64])
                .try_into()
                .expect("head is a multiple of 64 below 1024");
            // SAFETY: this fn's contract.
            unsafe { expand(gc, slot) };
        }
        // What:
        //     Call the caller's `window` closure with a read-only view of every
        //     channel's history, the new ring head and the pass index `v`.
        // Why:
        //     `window` consumes the state right after each pass, matching the
        //     scalar order where windowing follows the matrixing of the same pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // window(fifo, head, v);
        // ```
        window(fifo.each_ref().map(|f| return &**f), head, v);
    };
    // What:
    //     `g` is the scratch buffer for `C` channels' four-pass matrixing results:
    //     `g[channel][row][m]` holds the 32 sums for row 0 to 3.
    // Why:
    //     The four-pass kernels write four rows of 32 values per channel;
    //     one buffer is reused for every group, with each row expanded by `step`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const g = Array.from({ length: C }, () => Array.from({ length: 4 }, () => new Float32Array(32)));
    // ```
    let mut g = [[[0f32; 32]; 4]; C];
    // What:
    //     On AArch64 when `FACTORED` is true, run the grouped FFmpeg transform for
    //     every `from` in 0, 4, 8, 12, 16:
    //     `offset` is `from` clamped to `SUBBAND_LINES - 4` so the last group
    //     starts at 14 and covers passes 14 to 17 without reading past the granule,
    //     `dct32::four` fills `g` for all channels at that offset,
    //     and only rows `from - offset .. 4` (2 and 3 for the last group, 0 to 3
    //     otherwise) become new passes advanced by `step`.
    // Why:
    //     The grouped transform changes only rounding (within one signed 16-bit
    //     sample step) and is the fast path on AArch64;
    //     the overlapping final group computes passes 14 and 15 again but does not
    //     step them a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetAarch64 && FACTORED) {
    //   for (let from = 0; from < 18; from += 4) {
    //     const offset = Math.min(from, 14);
    //     for (let c = 0; c < C; c++) dct32Four(time[c], offset, g[c]);
    //     for (let row = from - offset; row < 4; row++) step(offset + row, g.map(gc => gc[row]));
    //   }
    //   return;
    // }
    // ```
    #[cfg(target_arch = "aarch64")]
    if FACTORED {
        // A final overlapping group supplies the last two time steps without
        // reading past the granule. Only its two new rows advance the FIFO.
        for from in (0..SUBBAND_LINES).step_by(4) {
            let offset = from.min(SUBBAND_LINES - 4);
            // What:
            //     For each channel `t`, run the four-pass grouped cosine transform
            //     at `offset` into `g`.
            // Why:
            //     All channels of a group are computed at the same time positions;
            //     `t` and `gc` travel together through `zip`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let c = 0; c < C; c++) dct32Four(time[c], offset, g[c]);
            // ```
            for (t, gc) in time.iter().zip(&mut g) {
                super::dct32::four::<std::arch::aarch64::float32x4_t>(t, offset, gc);
            }
            // What:
            //     For each new row (`from - offset .. 4`) of this group, call `step`
            //     with that row of every channel.
            // Why:
            //     The last group starts at 14 while `from` is 16, so its first two
            //     rows are passes already stepped and only rows 2 and 3 advance the
            //     ring.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let row = from - offset; row < 4; row++) step(offset + row, g.map(gc => gc[row]));
            // ```
            for row in from - offset..4 {
                step(offset + row, g.each_ref().map(|gc| return &gc[row]));
            }
        }
        // What:
        //     Return after the factored path has stepped all 18 passes.
        // Why:
        //     The ordinary loops below must not run a second time when the grouped
        //     transform handled the granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:
    //     The ordinary four-pass loop: `from` runs 0, 4, 8, 12 for passes 0 to 15.
    //     For each group, `matrixing4` fills every channel's four rows, then `step`
    //     advances each of the four passes in order.
    // Why:
    //     This is the four-at-a-time path on wasm and on AArch64 without the
    //     factored transform; each group covers exactly four passes and every pass
    //     is stepped once in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let from = 0; from < 16; from += 4) {
    //   for (let c = 0; c < C; c++) matrixing4(time[c], from, g[c]);
    //   for (let j = 0; j < 4; j++) step(from + j, g.map(gc => gc[j]));
    // }
    // ```
    for from in (0..16).step_by(4) {
        // What:
        //     Run the four-pass matrixing for each channel at passes `from..from+4`.
        // Why:
        //     One cosine row load serves four passes' samples, and `from + 4 <= 16`
        //     keeps the time reads inside the granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let c = 0; c < C; c++) matrixing4(time[c], from, g[c]);
        // ```
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `from + 4 <= 16`.
            unsafe { matrixing4(t, from, gc) };
        }
        // What:
        //     Advance the ring and window each of the four passes in order `from`
        //     to `from + 3`.
        // Why:
        //     Each pass's sums are a row of `g`; the pass order matters for the
        //     history ring the next window reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < 4; j++) step(from + j, g.map(gc => gc[j]));
        // ```
        for j in 0..4 {
            step(from + j, g.each_ref().map(|gc| return &gc[j]));
        }
    }
    // What:
    //     The single-pass tail: `v` runs 16 and 17, `matrixing1` fills each
    //     channel's row 0, and `step` advances that one pass.
    // Why:
    //     A fifth four-pass group would compute two extra passes to keep two;
    //     handling the last two with the one-pass kernel finishes the 18-pass
    //     granule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 16; v < 18; v++) {
    //   for (let c = 0; c < C; c++) matrixing1(time[c], v, g[c][0]);
    //   step(v, g.map(gc => gc[0]));
    // }
    // ```
    for v in 16..SUBBAND_LINES {
        // What:
        //     Run the one-pass matrixing for each channel at pass `v` into row 0 of
        //     its scratch buffer.
        // Why:
        //     `matrixing1` computes all 32 sums for a single pass, and `v < 18`
        //     keeps the time reads inside the granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let c = 0; c < C; c++) matrixing1(time[c], v, g[c][0]);
        // ```
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `v < 18`.
            unsafe { matrixing1(t, v, &mut gc[0]) };
        }
        // What:
        //     Advance the ring and window this one pass for every channel.
        // Why:
        //     This is the last step of the pass and leaves the history ready for
        //     the next pass or granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // step(v, g.map(gc => gc[0]));
        // ```
        step(v, g.each_ref().map(|gc| return &gc[0]));
    }
}

/// What:
///     `polyphase_stereo_batched` is the NEON and wasm `simd128` two-channel SIMD body called by `polyphase_stereo_into` in `synthesis.rs`:
///     it runs both channels' passes through `batched_passes` and windows them
///     together with `window2_neon` or `window2_wasm`,
///     which loads each window row once for both channels and writes the interleaved 64-sample block per pass.
///     `FACTORED` selects the AArch64 grouped cosine transform;
///     `head` is the shared ring index,
///     a multiple of 64.
/// Why:
///     A stereo granule shares the pass loop and the window loads between its two channels;
///     the closure below supplies the two-channel output block and interleaved window kernel to the shared driver.
///
/// # Safety
///     The architecture's SIMD must be available;
///     `head` must be a multiple of 64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseStereoBatched<F extends boolean>(time: [Float32Array, Float32Array], fifo: [Float32Array, Float32Array], head: number, out: Float32Array): void {
///   const each = (fs: Float32Array[], head: number, v: number) => window2(fs[0], fs[1], SYNTH_D, head, out.subarray(v * 64, v * 64 + 64));
///   batchedPasses<2, F>(time, fifo, head, each);
/// }
/// ```
pub(super) unsafe fn polyphase_stereo_batched<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    /// What:
    ///     `use super::aarch64::window2_neon as window2;` selects the NEON two-channel window on AArch64 builds.
    /// Why:
    ///     The interleaving window kernel differs only by architecture module path,
    ///     so one local name serves the closure below.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { window2Neon as window2 } from "./aarch64.ts";
    /// ```
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::window2_neon as window2;
    /// What:
    ///     `use super::wasm32::window2_wasm as window2;` selects the wasm two-channel window on `simd128` wasm builds.
    /// Why:
    ///     Same role for WebAssembly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { window2Wasm as window2 } from "./wasm32.ts";
    /// ```
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::window2_wasm as window2;
    // What:
    //     `d` borrows the shared 512 window weights for both channels.
    // Why:
    //     The closure captures it once and passes it to `window2` on every pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const d = SYNTH_D;
    // ```
    let d = &SYNTH_D;
    // What:
    //     `each` is the closure the shared driver calls once per pass for two
    //     channels: it factors the state array into `f0` and `f1`, borrows the
    //     64-slot interleaved output block of pass `v` from `out`, and calls the
    //     architecture's two-channel window kernel.
    // Why:
    //     `batched_passes<2>` only knows the two-history array shape;
    //     this closure supplies the interleaved window call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const each = ([f0, f1]: Float32Array[], ringHead: number, v: number): void => {
    //   window2(f0, f1, d, ringHead, out.subarray(v * 64, v * 64 + 64));
    // };
    // ```
    let each = |[f0, f1]: [&[f32; 1024]; 2], ring_head: usize, v: usize| {
        // What:
        //     `o` is this pass's uninitialised 64-slot interleaved output block
        //     (32 left/right pairs) inside `out`.
        // Why:
        //     `window2` writes all 64 interleaved samples;
        //     `first_chunk_mut` gives it a fixed-length reference with an `expect`
        //     naming the granule's 18-block shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const o = out.subarray(v * 64, v * 64 + 64);
        // ```
        let o: &mut [MaybeUninit<f32>; 64] = out[v * 64..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 64");
        // SAFETY: this fn's contract; `ring_head` is a multiple of 64.
        unsafe { window2(f0, f1, d, ring_head, o) };
    };
    // What:
    //     Call `batched_passes` with two channels (`C = 2`), both channels' time
    //     arrays, histories, the shared ring `head` and the two-channel closure.
    // Why:
    //     The driver advances both rings together and calls the closure once per
    //     pass, writing each interleaved block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // batchedPasses<2, F>(time, fifo, head, each);
    // ```
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<2, FACTORED>(time, fifo, head, each) };
}

/// What:
///     `tests` is the sidecar test module `batched_passes_tests.rs` beside this file.
///     It checks the NEON and `simd128` matrixing and window kernels against the
///     scalar arithmetic and the batched synthesis against the scalar body.
/// Why:
///     The tests stay out of this module so the pass loop reads without fixtures,
///     and the repository's sidecar rule requires them in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./batched_passes_tests.ts"; // only in the test runner
/// ```
#[cfg(test)]
#[path = "batched_passes_tests.rs"]
mod tests;
