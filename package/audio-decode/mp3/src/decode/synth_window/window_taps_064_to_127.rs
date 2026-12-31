//! What:
//!     The synthesis window weights D[64] through D[127] in index order,
//!     the 64-tap block that trip i = 1 of the window sum in `decode/synthesis.rs` reads.
//! Why:
//!     It is one of the eight 64-tap blocks of ISO/IEC 11172-3 Table 3-B.3,
//!     kept in its own file to stay under the repository's line limit
//!     and to match the window loop's `d[i * 64 .. i * 64 + 64]` slice for i = 1.
//!     The root `synth_window.rs` explains the table once;
//!     this block's first 32 weights multiply the FIFO span starting at
//!     `(head + 128 * 1) & 0x3C0` and its last 32 multiply the span starting at
//!     `(head + 128 * 1 + 96) & 1023` in the same pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const WINDOW_TAPS_064_TO_127: Float32Array = [/* 64 weights for block 1 */];
//! ```

/// What:
///     `WINDOW_TAPS_064_TO_127: [f32; 64]` holds the 64 `f32` weights D[64] through D[127]
///     in the standard's signed order.
///     `[f32; 64]` is a fixed-size array (siblings `Vec<f32>` on the heap and `&[f32]` a borrowed slice),
///     so its length is known at compile time and the values live in the binary with no allocation.
/// Why:
///     `join_window_blocks` in `synth_window.rs` copies this array into positions 64 to 127 of
///     `SYNTH_D` at compile time,
///     and `decode/synthesis.rs` reads those 64 weights as trip i = 1 of its window loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOW_TAPS_064_TO_127: Float32Array = new Float32Array([/* 64 weights */]);
/// ```
pub(super) const WINDOW_TAPS_064_TO_127: [f32; 64] = [
    0.003250122,
    0.003326416,
    0.003387451,
    0.003433228,
    0.003463745,
    0.003479004,
    0.003479004,
    0.003463745,
    0.003417969,
    0.003372192,
    0.003_280_64,
    0.003173828,
    0.003051758,
    0.002883911,
    0.002700806,
    0.002487183,
    0.002227783,
    0.001937866,
    0.001617432,
    0.001266479,
    0.000869751,
    0.000442505,
    -0.000030518,
    -0.000549316,
    -0.001098633,
    -0.001693726,
    -0.002334595,
    -0.003005981,
    -0.003723145,
    -0.004486084,
    -0.005_294_8,
    -0.006118774,
    -0.007003784,
    -0.007919312,
    -0.008865356,
    -0.009841919,
    -0.010848999,
    -0.011886597,
    -0.012939453,
    -0.014022827,
    -0.015_121_46,
    -0.016235352,
    -0.017349243,
    -0.018463135,
    -0.019577026,
    -0.020690918,
    -0.021_789_55,
    -0.022857666,
    -0.023910522,
    -0.024932861,
    -0.025909424,
    -0.026_840_21,
    -0.027_725_22,
    -0.028533936,
    -0.029281616,
    -0.029937744,
    -0.030532837,
    -0.031_005_86,
    -0.031_387_33,
    -0.031661987,
    -0.031814575,
    -0.031845093,
    -0.031_738_28,
    -0.031_478_88,
];
