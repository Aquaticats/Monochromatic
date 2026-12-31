//! What:
//!     The synthesis window weights D[128] through D[191] in index order,
//!     the 64-tap block that trip i = 2 of the window sum in `decode/synthesis.rs` reads.
//! Why:
//!     It is one of the eight 64-tap blocks of ISO/IEC 11172-3 Table 3-B.3,
//!     kept in its own file to stay under the repository's line limit
//!     and to match the window loop's `d[i * 64 .. i * 64 + 64]` slice for i = 2.
//!     The root `synth_window.rs` explains the table once;
//!     this block's first 32 weights multiply the FIFO span starting at
//!     `(head + 128 * 2) & 0x3C0` and its last 32 multiply the span starting at
//!     `(head + 128 * 2 + 96) & 1023` in the same pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const WINDOW_TAPS_128_TO_191: Float32Array = [/* 64 weights for block 2 */];
//! ```

/// What:
///     `WINDOW_TAPS_128_TO_191: [f32; 64]` holds the 64 `f32` weights D[128] through D[191]
///     in the standard's signed order.
///     `[f32; 64]` is a fixed-size array (siblings `Vec<f32>` on the heap and `&[f32]` a borrowed slice),
///     so its length is known at compile time and the values live in the binary with no allocation.
/// Why:
///     `join_window_blocks` in `synth_window.rs` copies this array into positions 128 to 191 of
///     `SYNTH_D` at compile time,
///     and `decode/synthesis.rs` reads those 64 weights as trip i = 2 of its window loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOW_TAPS_128_TO_191: Float32Array = new Float32Array([/* 64 weights */]);
/// ```
pub(super) const WINDOW_TAPS_128_TO_191: [f32; 64] = [
    0.031082153,
    0.030517578,
    0.029785156,
    0.028884888,
    0.027801514,
    0.026535034,
    0.025_085_45,
    0.023422241,
    0.021575928,
    0.019_531_25,
    0.017_257_69,
    0.014801025,
    0.012115479,
    0.009231567,
    0.006134033,
    0.002822876,
    -0.000686646,
    -0.004394531,
    -0.008_316_04,
    -0.012420654,
    -0.016708374,
    -0.021_179_2,
    -0.025817871,
    -0.030_609_13,
    -0.035_552_98,
    -0.040634155,
    -0.045837402,
    -0.051132202,
    -0.056533813,
    -0.061_996_46,
    -0.067_520_14,
    -0.073_059_08,
    -0.078_628_54,
    -0.084_182_74,
    -0.089_706_42,
    -0.095_169_07,
    -0.100_540_16,
    -0.105_819_7,
    -0.110946655,
    -0.115_921_02,
    -0.120_697_02,
    -0.125_259_4,
    -0.129_562_38,
    -0.133_590_7,
    -0.137_298_58,
    -0.140_670_78,
    -0.143_676_76,
    -0.146_255_5,
    -0.148_422_24,
    -0.150_115_97,
    -0.151_306_15,
    -0.151_962_28,
    -0.152_069_09,
    -0.151_596_07,
    -0.150_497_44,
    -0.148_773_2,
    -0.146_362_3,
    -0.143_264_77,
    -0.139_450_07,
    -0.134_887_7,
    -0.129_577_64,
    -0.123_474_12,
    -0.116_577_15,
    -0.108_856_2,
];
