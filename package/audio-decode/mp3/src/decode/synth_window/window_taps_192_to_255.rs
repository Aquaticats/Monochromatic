//! What:
//!     The synthesis window weights D[192] through D[255] in index order,
//!     the 64-tap block that trip i = 3 of the window sum in `decode/synthesis.rs` reads.
//! Why:
//!     It is one of the eight 64-tap blocks of ISO/IEC 11172-3 Table 3-B.3,
//!     kept in its own file to stay under the repository's line limit
//!     and to match the window loop's `d[i * 64 .. i * 64 + 64]` slice for i = 3.
//!     The root `synth_window.rs` explains the table once;
//!     this block's first 32 weights multiply the FIFO span starting at
//!     `(head + 128 * 3) & 0x3C0` and its last 32 multiply the span starting at
//!     `(head + 128 * 3 + 96) & 1023` in the same pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const WINDOW_TAPS_192_TO_255: Float32Array = [/* 64 weights for block 3 */];
//! ```

/// What:
///     `WINDOW_TAPS_192_TO_255: [f32; 64]` holds the 64 `f32` weights D[192] through D[255]
///     in the standard's signed order.
///     `[f32; 64]` is a fixed-size array (siblings `Vec<f32>` on the heap and `&[f32]` a borrowed slice),
///     so its length is known at compile time and the values live in the binary with no allocation.
/// Why:
///     `join_window_blocks` in `synth_window.rs` copies this array into positions 192 to 255 of
///     `SYNTH_D` at compile time,
///     and `decode/synthesis.rs` reads those 64 weights as trip i = 3 of its window loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOW_TAPS_192_TO_255: Float32Array = new Float32Array([/* 64 weights */]);
/// ```
pub(super) const WINDOW_TAPS_192_TO_255: [f32; 64] = [
    0.100_311_28,
    0.090927124,
    0.080_688_48,
    0.069_595_34,
    0.057617188,
    0.044784546,
    0.031082153,
    0.016_510_01,
    0.001068115,
    -0.015228271,
    -0.032_379_15,
    -0.050354004,
    -0.069_168_09,
    -0.088775635,
    -0.109_161_38,
    -0.130_310_06,
    -0.152_206_42,
    -0.174_789_43,
    -0.198_059_08,
    -0.221_984_86,
    -0.246_505_74,
    -0.271_591_2,
    -0.297_210_7,
    -0.323_318_48,
    -0.349_868_77,
    -0.376_800_54,
    -0.404_083_25,
    -0.431_655_88,
    -0.459_472_66,
    -0.487_472_53,
    -0.515_609_74,
    -0.543_823_24,
    -0.572_036_74,
    -0.600_219_7,
    -0.628_295_9,
    -0.656_219_5,
    -0.683_914_2,
    -0.711_318_97,
    -0.738_372_8,
    -0.765_029_9,
    -0.791_214,
    -0.816_864,
    -0.841_949_46,
    -0.866_363_5,
    -0.890_090_94,
    -0.913_055_4,
    -0.935_195_9,
    -0.956_481_93,
    -0.976_852_4,
    -0.996_246_34,
    -1.014_617_9,
    -1.031_936_6,
    -1.048_156_7,
    -1.063_217_2,
    -1.077_117_9,
    -1.089_782_7,
    -1.101_211_5,
    -1.111_373_9,
    -1.120_224,
    -1.127_746_6,
    -1.133_926_4,
    -1.138_763_4,
    -1.142_211_9,
    -1.144_287_1,
];
