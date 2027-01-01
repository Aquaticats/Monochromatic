//! What:
//!     The 512-tap polyphase synthesis window `D[]` of ISO/IEC 11172-3 Table 3-B.3,
//!     held as [`SYNTH_D`],
//!     a fixed array of 512 `f32` weights,
//!     with its 512 values split into eight files of 64 weights each under `synth_window/`
//!     and copied back into one flat array at compile time.
//!     The decoder's last stage (`decode/synthesis.rs`) multiplies 512 intermediate values by these
//!     weights and sums sixteen of them into each of 32 output audio samples per pass.
//! Why:
//!     A window that fades each old time slice in and out lets successive blocks overlap
//!     without clicks or abrupt edges;
//!     the weights are the standard's own numbers,
//!     so every decoder that plays a stream produces the same samples and the playback comparison holds.
//!
//! # What the window does to the sound
//!
//!     Each pass of the synthesis filterbank turns 32 new subband samples into 64 matrixed values `V[]`
//!     in a 1024-sample circular history and then gathers 512 intermediate values `U[]` from that history.
//!     The window multiplies `W[i] = U[i] * D[i]` for all 512 positions,
//!     and each of the 32 output samples `j` is the sum `S[j] = sum_{i=0..15} W[j + 32*i]`.
//!     In words: every output is a weighted mix of sixteen old time slices;
//!     the weight table makes the newest slices loudest and fades the oldest toward zero,
//!     so the handover from one block to the next is smooth.
//!     A worked example in numbers:
//!     the largest weight is `D[256] = 1.144989`, the middle of the table, and `D[0] = 0.0`;
//!     if `U[256] = 1.0` and all other `U` entries are zero,
//!     then `W[256] = 1.144989` and output sample 0 is `S[0] = W[0 + 32*8] = W[256] = 1.144989`,
//!     while every other output sample is 0;
//!     if instead `U[0] = 1.0` alone, then `W[0] = D[0] = 0.0`, so the oldest slice contributes nothing.
//!     If every `U[i] = 1.0`, sample 0 sums to `1.414276` and sample 16 sums to `0.0`:
//!     the signed weights cancel at the middle output.
//!     The signs change at indices 64, 128, 192, 256, 320, 384 and 448,
//!     which is why the table is split into the eight 64-weight blocks the window loop reads:
//!     `decode/synthesis.rs` loops `i` from 0 to 7 and reads `D[i*64 .. i*64+64]`.
//!
//! # How the code reads the table
//!
//!     The eight modules below each hold one 64-tap block;
//!     [`join_window_blocks`] copies them in index order into [`SYNTH_D`] at compile time,
//!     so callers still read one contiguous `[f32; 512]` array with the same values and layout as before.
//!     The table was previously described as GENERATED; no generator exists in this package,
//!     so the files are source data and the values were checked against another decoder's copy
//!     of the same ISO table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SYNTH_D: Float32Array = joinWindowBlocks([
//!   WINDOW_TAPS_000_TO_063, WINDOW_TAPS_064_TO_127, WINDOW_TAPS_128_TO_191,
//!   WINDOW_TAPS_192_TO_255, WINDOW_TAPS_256_TO_319, WINDOW_TAPS_320_TO_383,
//!   WINDOW_TAPS_384_TO_447, WINDOW_TAPS_448_TO_511,
//! ]);
//! ```

/// What:
///     `window_taps_000_to_063` holds the synthesis window weights `D[0]` through `D[63]`,
///     the first 64-tap block that trip `i = 0` of the `decode/synthesis.rs` window loop reads.
/// Why:
///     Keeping each 64-tap block in its own file holds every file under the repository's line limit
///     and matches the eight blocks of the window sum one for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_000_TO_063 } from './synth_window/window_taps_000_to_063.ts';
/// ```
mod window_taps_000_to_063;
/// What:
///     `window_taps_064_to_127` holds the synthesis window weights `D[64]` through `D[127]`,
///     the second 64-tap block that trip `i = 1` of the window loop reads.
/// Why:
///     It is the next block in the index order of the standard's table,
///     so the split follows the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_064_TO_127 } from './synth_window/window_taps_064_to_127.ts';
/// ```
mod window_taps_064_to_127;
/// What:
///     `window_taps_128_to_191` holds the synthesis window weights `D[128]` through `D[191]`,
///     the third 64-tap block that trip `i = 2` of the window loop reads.
/// Why:
///     Splitting the table at each 64-tap block keeps the source layout aligned with the loop's slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_128_TO_191 } from './synth_window/window_taps_128_to_191.ts';
/// ```
mod window_taps_128_to_191;
/// What:
///     `window_taps_192_to_255` holds the synthesis window weights `D[192]` through `D[255]`,
///     the fourth 64-tap block that trip `i = 3` of the window loop reads.
/// Why:
///     The block ends just before the table's largest weight at index 256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_192_TO_255 } from './synth_window/window_taps_192_to_255.ts';
/// ```
mod window_taps_192_to_255;
/// What:
///     `window_taps_256_to_319` holds the synthesis window weights `D[256]` through `D[319]`,
///     the fifth 64-tap block that trip `i = 4` of the window loop reads.
/// Why:
///     It starts at the table's largest weight `D[256] = 1.144989` and continues the index order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_256_TO_319 } from './synth_window/window_taps_256_to_319.ts';
/// ```
mod window_taps_256_to_319;
/// What:
///     `window_taps_320_to_383` holds the synthesis window weights `D[320]` through `D[383]`,
///     the sixth 64-tap block that trip `i = 5` of the window loop reads.
/// Why:
///     It keeps the second half of the signed table aligned with the window loop's block boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_320_TO_383 } from './synth_window/window_taps_320_to_383.ts';
/// ```
mod window_taps_320_to_383;
/// What:
///     `window_taps_384_to_447` holds the synthesis window weights `D[384]` through `D[447]`,
///     the seventh 64-tap block that trip `i = 6` of the window loop reads.
/// Why:
///     It is the next-to-last block of the standard's table in loop order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_384_TO_447 } from './synth_window/window_taps_384_to_447.ts';
/// ```
mod window_taps_384_to_447;
/// What:
///     `window_taps_448_to_511` holds the synthesis window weights `D[448]` through `D[511]`,
///     the last 64-tap block that trip `i = 7` of the window loop reads.
/// Why:
///     Its last weights are the tiny positive weights at the far edge of the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW_TAPS_448_TO_511 } from './synth_window/window_taps_448_to_511.ts';
/// ```
mod window_taps_448_to_511;

/// What:
///     `SYNTH_D` is the synthesis window as one fixed array of 512 `f32` weights,
///     indexed `0` through `511` in the standard's order and built at compile time from the eight
///     64-tap block constants by [`join_window_blocks`].
///     `[f32; 512]` is a fixed-size array (siblings `Vec<f32>` on the heap and `&[f32]` a borrowed slice);
///     its length is part of the type so `synthesis.rs` can split it with `as_chunks::<32>()`
///     and the SIMD loaders know every read stays inside 512 entries.
///     `f32` is the decoder's sample precision (sibling `f64` would double the table and change rounding);
///     `static` gives one shared value with one address for the whole program (sibling `const` may be
///     copied into each caller),
///     and `pub` exposes it to the sibling synthesis module.
/// Why:
///     Every decoder pass reads the same immutable weights,
///     and holding them as a flat array lets the scalar and SIMD window loops load four or eight
///     consecutive weights per instruction without any indirection.
///     Example:
///     `SYNTH_D[256]` is `1.144989` and `SYNTH_D[0]` is `0.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SYNTH_D: Float32Array = joinWindowBlocks([
///   WINDOW_TAPS_000_TO_063, WINDOW_TAPS_064_TO_127, WINDOW_TAPS_128_TO_191,
///   WINDOW_TAPS_192_TO_255, WINDOW_TAPS_256_TO_319, WINDOW_TAPS_320_TO_383,
///   WINDOW_TAPS_384_TO_447, WINDOW_TAPS_448_TO_511,
/// ]);
/// ```
pub static SYNTH_D: [f32; 512] = join_window_blocks([
    window_taps_000_to_063::WINDOW_TAPS_000_TO_063,
    window_taps_064_to_127::WINDOW_TAPS_064_TO_127,
    window_taps_128_to_191::WINDOW_TAPS_128_TO_191,
    window_taps_192_to_255::WINDOW_TAPS_192_TO_255,
    window_taps_256_to_319::WINDOW_TAPS_256_TO_319,
    window_taps_320_to_383::WINDOW_TAPS_320_TO_383,
    window_taps_384_to_447::WINDOW_TAPS_384_TO_447,
    window_taps_448_to_511::WINDOW_TAPS_448_TO_511,
]);

/// What:
///     `const fn join_window_blocks(blocks: [[f32; 64]; 8]) -> [f32; 512]` copies the eight 64-float blocks,
///     given as a two-dimensional fixed array `[[f32; 64]; 8]`,
///     into one 512-float array in block order:
///     positions `64 * block + tap` receive `blocks[block][tap]`.
///     `const fn` means the compiler evaluates this at compile time,
///     so no work happens when the program runs;
///     `usize` loop counters are the unsigned machine-width integers (siblings `u32`,
///     `u64`,
///     `i32`) because they index arrays.
/// Why:
///     The source table lives in eight files under the line limit,
///     while the decoder needs one contiguous `SYNTH_D`;
///     this join keeps both without a runtime copy or a heap allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinWindowBlocks(blocks: Float32Array[]): Float32Array {
///   const all = new Float32Array(512);
///   let block = 0;
///   while (block < 8) {
///     let tap = 0;
///     while (tap < 64) { all[block * 64 + tap] = blocks[block][tap]; tap += 1; }
///     block += 1;
///   }
///   return all;
/// }
/// ```
const fn join_window_blocks(blocks: [[f32; 64]; 8]) -> [f32; 512] {
    // What:     `let mut all = [0.0; 512];` creates the destination array of 512 floats,
    //           all zero, with the repeat syntax `[0.0; 512]`; `mut` lets the loops assign slots.
    // Why:      The result array must exist before copying, and zero is a valid initial fill for a const fn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = new Float32Array(512);
    // ```
    let mut all = [0.0; 512];
    // What:     `let mut block = 0;` starts the outer counter at zero; `usize` is the array index type.
    // Why:      Eight blocks are copied in order, one outer loop iteration each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let block = 0;
    // ```
    let mut block = 0;
    // What:     `while block < 8` repeats while the outer counter has not reached the eight blocks.
    // Why:      A `while` loop is what a `const fn` uses to walk the blocks without iterator state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (block < 8) {
    // ```
    while block < 8 {
        // What:     `let mut tap = 0;` resets the inner counter to copy the 64 slots of this block.
        // Why:      Each block has the same 64-tap length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   let tap = 0;
        // ```
        let mut tap = 0;
        // What:     `while tap < 64` repeats the copy for all 64 weights of the current block.
        // Why:      The standard's block size is 64 weights.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   while (tap < 64) {
        // ```
        while tap < 64 {
            // What:     `all[block * 64 + tap] = blocks[block][tap];` computes this weight's flat
            //           index as `block * 64 + tap` and copies the float from the block array into it.
            // Why:      This preserves the original 512-entry index order exactly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     all[block * 64 + tap] = blocks[block][tap];
            // ```
            all[block * 64 + tap] = blocks[block][tap];
            // What:     `tap += 1;` advances the inner counter to the next tap.
            // Why:      The inner loop copies the block from index 0 to index 63.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     tap += 1;
            // ```
            tap += 1;
        }
        // What:     `block += 1;` advances the outer counter to the next 64-tap block.
        // Why:      The outer loop finishes after block 7, filling all 512 entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   block += 1;
        // ```
        block += 1;
    }
    // What:     `return all` hands the filled 512-float array to `SYNTH_D`'s initializer;
    //           `return` is explicit because this crate's lint policy forbids implicit tail returns.
    // Why:      The static's value is this compile-time-computed array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return all;
    // ```
    return all;
}
