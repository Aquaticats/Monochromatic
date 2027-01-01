//! What:
//!     The synthesis window weights D[0] through D[63] in index order,
//!     the 64-tap block that trip i = 0 of the window sum in `decode/synthesis.rs` reads.
//! Why:
//!     It is one of the eight 64-tap blocks of ISO/IEC 11172-3 Table 3-B.3,
//!     kept in its own file to stay under the repository's line limit
//!     and to match the window loop's `d[i * 64 .. i * 64 + 64]` slice for i = 0.
//!     The root `synth_window.rs` explains the table once;
//!     this block's first 32 weights multiply the FIFO span starting at
//!     `(head + 128 * 0) & 0x3C0` and its last 32 multiply the span starting at
//!     `(head + 128 * 0 + 96) & 1023` in the same pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const WINDOW_TAPS_000_TO_063: Float32Array = [/* 64 weights for block 0 */];
//! ```

/// What:
///     `WINDOW_TAPS_000_TO_063: [f32; 64]` holds the 64 `f32` weights D[0] through D[63]
///     in the standard's signed order.
///     `[f32; 64]` is a fixed-size array (siblings `Vec<f32>` on the heap and `&[f32]` a borrowed slice),
///     so its length is known at compile time and the values live in the binary with no allocation.
/// Why:
///     `join_window_blocks` in `synth_window.rs` copies this array into positions 0 to 63 of
///     `SYNTH_D` at compile time,
///     and `decode/synthesis.rs` reads those 64 weights as trip i = 0 of its window loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOW_TAPS_000_TO_063: Float32Array = new Float32Array([/* 64 weights */]);
/// ```
pub(super) const WINDOW_TAPS_000_TO_063: [f32; 64] = [
    0.000000000,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000015259,
    -0.000030518,
    -0.000030518,
    -0.000030518,
    -0.000030518,
    -0.000045776,
    -0.000045776,
    -0.000061035,
    -0.000061035,
    -0.000076294,
    -0.000076294,
    -0.000091553,
    -0.000106812,
    -0.000106812,
    -0.000122070,
    -0.000137329,
    -0.000152588,
    -0.000167847,
    -0.000198364,
    -0.000213623,
    -0.000244141,
    -0.000259399,
    -0.000289917,
    -0.000320435,
    -0.000366211,
    -0.000396729,
    -0.000442505,
    -0.000473022,
    -0.000534058,
    -0.000579834,
    -0.000625610,
    -0.000686646,
    -0.000747681,
    -0.000808716,
    -0.000885010,
    -0.000961304,
    -0.001037598,
    -0.001113892,
    -0.001205444,
    -0.001296997,
    -0.001_388_55,
    -0.001480103,
    -0.001586914,
    -0.001693726,
    -0.001785278,
    -0.001907349,
    -0.002_014_16,
    -0.002120972,
    -0.002243042,
    -0.002349854,
    -0.002456665,
    -0.002578735,
    -0.002685547,
    -0.002792358,
    -0.002_899_17,
    -0.002990723,
    -0.003082275,
    -0.003173828,
];
