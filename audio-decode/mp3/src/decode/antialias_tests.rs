//! What:
//!     Tests for the cross-subband alias-reduction butterflies:
//!     one test checks that the orthogonal rotations keep the total energy of a long block,
//!     and one test checks that pure short blocks are left untouched.
//! Why:
//!     The butterfly weights are derived from the ISO Table B.9 coefficients,
//!     and a wrong sign or wrong distance order would still look plausible in the code;
//!     the energy check and the short-block skip test pin the two properties a reader can check
//!     without a full decoder fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './antialias_tests.ts'; // only in the test runner
//! ```

use super::*;

/// What:
///     `butterfly_preserves_energy_long_block` fills lines 10 through 25 of one subband boundary with
///     a ramp and runs the long-block alias reduction,
///     then checks that the sum of squares before and after differs by less than `1e-2`.
///     The siblings of an exact equality check are a per-sample comparison and an energy check;
///     energy is the property an orthogonal rotation must preserve even though individual samples change,
///     and the tolerance covers the rounding of `f32` sums.
/// Why:
///     Every butterfly is a rotation matrix,
///     so if `cs` and `ca` came from the wrong formula or the wrong lane pairing,
///     the total energy would drift instead of staying near the original.
///     For example,
///     a pair `(1, 0)` becomes `(0.85749, -0.51450)` and `0.85749^2 + 0.51450^2 = 1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('butterfly preserves energy in a long block', () => {
///   const lines = new Float32Array(576);
///   for (let i = 10; i < 26; i++) lines[i] = i * 0.1;
///   const before = sum(lines.map(v => v * v));
///   reduce(defaultGranuleSideInfo(), lines);
///   const after = sum(lines.map(v => v * v));
///   expect(Math.abs(before - after)).toBeLessThan(1e-2);
/// });
/// ```
#[test]
fn butterfly_preserves_energy_long_block() {
    // What:
    //     `let mut lines = [0f32; GRANULE_LINES];` allocates a 576-float spectrum for one granule,
    //     all zero, and `for (i, line) in lines.iter_mut().enumerate().take(26).skip(10)`
    //     walks spectral lines 10 through 25 and sets each to `i as f32 * 0.1`.
    // Why:
    //     That range straddles the first subband boundary at line 18,
    //     giving both the below and above sides of the first butterfly nonzero values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = new Float32Array(576);
    // for (let i = 10; i < 26; i++) lines[i] = i * 0.1;
    // ```
    let mut lines = [0f32; GRANULE_LINES];
    for (i, line) in lines.iter_mut().enumerate().take(26).skip(10) {
        *line = i as f32 * 0.1;
    }
    // What:
    //     `let before: f32 = lines.iter().map(|v| return v * v).sum();` sums the squares of every
    //     line before alias reduction,
    //     using `.map` with an explicit return and `.sum()` to reduce the iterator to one `f32`.
    // Why:
    //     The energy of the spectrum is the quantity the orthogonal butterflies should preserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = lines.reduce((s, v) => s + v * v, 0);
    // ```
    let before: f32 = lines.iter().map(|v| return v * v).sum();
    // What:
    //     `reduce(&GranuleSideInfo::default(), &mut lines);` runs alias reduction for a long block
    //     (the default block type is Long),
    //     borrowing `lines` mutably so every butterfly writes back in place.
    // Why:
    //     This is the shipping alias-reduction entry called on a whole long block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reduce(defaultGranuleSideInfo(), lines);
    // ```
    reduce(&GranuleSideInfo::default(), &mut lines); // long block
    // What:
    //     `let after: f32 = lines.iter().map(|v| return v * v).sum();` computes the same sum after
    //     the butterflies.
    // Why:
    //     Comparing `after` with `before` checks the rotation preserved total energy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = lines.reduce((s, v) => s + v * v, 0);
    // ```
    let after: f32 = lines.iter().map(|v| return v * v).sum();
    // What:
    //     `assert!((before - after).abs() < 1e-2, "before {before} after {after}");` asserts the
    //     difference is below the test tolerance and prints both sums on failure.
    //     The message string uses `{before}` and `{after}` interpolation.
    // Why:
    //     Orthogonal rotations conserve energy up to float rounding,
    //     so a larger drift means the weights or lane pairing are wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Math.abs(before - after)).toBeLessThan(1e-2);
    // ```
    // Orthogonal rotations conserve energy.
    assert!(
        (before - after).abs() < 1e-2,
        "before {before} after {after}"
    );
}

/// What:
///     `short_block_is_skipped` fills line 17 with `1.0` and line 18 with `2.0`,
///     saves a copy of the spectrum,
///     calls `reduce` with a pure short granule,
///     and asserts that the spectrum is unchanged.
/// Why:
///     Pure short blocks do not apply alias reduction,
///     because their transform windows differ;
///     a stray rotation across the subband boundary would change the decoded transient.
///     Lines 17 and 18 are the nearest pair on either side of the first boundary,
///     so any butterfly would show up immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('short block is skipped', () => {
///   const lines = new Float32Array(576);
///   lines[17] = 1; lines[18] = 2;
///   const snapshot = lines.slice();
///   reduce({ windowSwitching: true, blockType: BlockType.Short, mixedBlock: false }, lines);
///   expect(lines).toEqual(snapshot);
/// });
/// ```
#[test]
fn short_block_is_skipped() {
    // What:
    //     `let mut lines = [0f32; GRANULE_LINES];` allocates a zeroed spectrum,
    //     then `lines[17] = 1.0;` and `lines[18] = 2.0;` place values on both sides of the first
    //     subband edge.
    // Why:
    //     Those two adjacent lines form the first butterfly pair at distance 0 from the boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = new Float32Array(576);
    // lines[17] = 1;
    // lines[18] = 2;
    // ```
    let mut lines = [0f32; GRANULE_LINES];
    lines[17] = 1.0;
    lines[18] = 2.0;
    // What:
    //     `let snapshot = lines;` copies the whole `[f32; 576]` array by value because fixed arrays
    //     implement `Copy`.
    // Why:
    //     The test compares the reduced spectrum against this unchanged copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = lines.slice();
    // ```
    let snapshot = lines;
    // What:
    //     `let gi = GranuleSideInfo { window_switching: true, block_type: BlockType::Short, mixed_block: false, ..Default::default() };`
    //     builds a granule with a pure short block and fills every other field from its default.
    //     The `..Default::default()` syntax takes the remaining fields from a default value.
    // Why:
    //     This is the side-information shape of a pure short block,
    //     which must take the no-alias-reduction path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gi = { ...defaultGranuleSideInfo(), windowSwitching: true, blockType: BlockType.Short, mixedBlock: false };
    // ```
    let gi = GranuleSideInfo {
        window_switching: true,
        block_type: BlockType::Short,
        mixed_block: false,
        ..Default::default()
    };
    // What:
    //     `reduce(&gi, &mut lines);` calls alias reduction with the short-block side information.
    // Why:
    //     It should leave `lines` exactly as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reduce(gi, lines);
    // ```
    reduce(&gi, &mut lines);
    // What:
    //     `assert_eq!(lines, snapshot, "pure short blocks must not be alias-reduced");` checks that
    //     every float of the spectrum still equals the saved copy and prints the message on failure.
    // Why:
    //     Any nonzero butterfly change would fail this equality.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lines).toEqual(snapshot);
    // ```
    assert_eq!(
        lines, snapshot,
        "pure short blocks must not be alias-reduced"
    );
}
