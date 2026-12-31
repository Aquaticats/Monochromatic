//! What:
//!     Spot tests for the requantization multiplier tables against FFmpeg's float MPEG audio decoder:
//!     the 3-step and 9-step grouped multipliers,
//!     the 2-bit Layer I multiplier,
//!     and the full-scale and zero-level results of the integer unscale functions.
//! Why:
//!     These constants are the reference arithmetic all sample requantization builds on;
//!     a one-unit difference here would shift decoded audio.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('requantization_tables', () => { it('matches the FFmpeg float build', ...); });
//! ```

/// What:
///     `L1_MULT` and `L2_MULT` are the two multiplier tables built in the parent module:
///     the ungrouped table and the grouped 3/5/9-step table.
/// Why:
///     The test reads specific entries to pin their rounding to FFmpeg's literal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { L1_MULT, L2_MULT } from './requantization_tables.ts';
/// ```
use super::{
    L1_MULT,
    L2_MULT,
};

/// What:
///     `l1_unscale` and `l2_unscale_group` are the integer requantization functions from the
///     subband requantization module:
///     the ungrouped Layer I form and the grouped test-only form.
/// Why:
///     The test calls them at full scale,
///     at a mid-tread zero and at grouped 9 steps
///     to check the table values against the unscale results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { l1Unscale, l2UnscaleGroup } from './subband_sample_requantization.ts';
/// ```
use crate::layer12::subband_sample_requantization::{
    l1_unscale,
    l2_unscale_group,
};

/// What:
///     `multiplier_tables_match_ffmpeg_float_build` asserts seven known results:
///     `L2_MULT[0][0] == 11184811` (round(4/3 * 2^23)),
///     `L2_MULT[2][0] == 3728270` (round(4/9 * 2^23)),
///     `L1_MULT[0][0] == 22369620` (2 bits,
///     times 2.0),
///     `l1_unscale(15, 0xFFFF, 0)` within 1,024 of `1 << 24` (about 2.0 in Q23),
///     and `l1_unscale(3, 7, 10) == 0` and `l2_unscale_group(9, 4, 0) == 0` for mid-tread zeros.
/// Why:
///     These values come from FFmpeg's float decoder tables and formulas;
///     the test catches a changed mantissa literal,
///     a wrong rounding step or a broken unscale shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('multiplier tables match ffmpeg float build', () => {
///   expect(L2_MULT[0][0]).toBe(11184811);
///   // ... other spot values and zero levels
/// });
/// ```
#[test]
fn multiplier_tables_match_ffmpeg_float_build() {
    // What: These three `assert_eq!` calls check the grouped 3-step and 9-step entries at
    // scalefactor fraction 0, and the ungrouped 2-bit entry at fraction 0.
    // Why: They pin the three rounding results the table builders must produce.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertEqual(L2_MULT[0][0], 11184811); assertEqual(L2_MULT[2][0], 3728270);
    // assertEqual(L1_MULT[0][0], 22369620);
    // ```
    // Spot values: 3-step grouping at k = 0 is round(4/3 * 2^23).
    assert_eq!(L2_MULT[0][0], 11184811);
    assert_eq!(L2_MULT[2][0], 3728270);
    // Layer I, 2-bit samples: norm = 4 * 2^23 / 3 = 11184810, times 2.0.
    assert_eq!(L1_MULT[0][0], 22369620);
    // What: `top = l1_unscale(15, 0xFFFF, 0)` is the largest 16-bit mantissa at scalefactor 0;
    // the assertion allows it to be within 1,024 of `1 << 24` (2.0 * 2^23), the multiplier's rounding.
    // Why: Full scale should land near 2.0 in Q23, catching a wrong norm or shift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = l1Unscale(15, 0xffff, 0);
    // expect(Math.abs(top - (1 << 24))).toBeLessThan(1024);
    // ```
    // Full scale: the largest 16-bit mantissa at scalefactor 0 is 2.0
    // (2^24 in Q23), to within the multiplier's rounding.
    let top = l1_unscale(15, 0xFFFF, 0);
    assert!((top - (1 << 24)).abs() < 1024, "{top}");
    // What: `l1_unscale(3, 7, 10)` and `l2_unscale_group(9, 4, 0)` must both return 0.
    // Why: The zero level of each quantizer must requantize to exactly zero, not a rounding error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(l1Unscale(3, 7, 10)).toBe(0); expect(l2UnscaleGroup(9, 4, 0)).toBe(0);
    // ```
    // A mid-tread zero stays zero.
    assert_eq!(l1_unscale(3, 7, 10), 0);
    assert_eq!(l2_unscale_group(9, 4, 0), 0);
}
