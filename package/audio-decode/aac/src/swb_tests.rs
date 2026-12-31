//! What:
//!     The unit tests for `src/swb.rs`,
//!     in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the source file stays the decoder code alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('swb', () => { /* tests */ });
//! ```
/// What:
///     `use super::*` imports every public name of the file into the test module.
/// Why:
///      The tests call the items exactly as the decoder does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as module from './module.ts';
/// ```
use super::*;

/// What:
///     `check(table, end)` asserts that a band table starts at 0,
///     ends at the transform length `end`,
///     and increases strictly.
/// Why:
///     Every band must own at least one coefficient and the last band must reach the transform length,
///     or the scalefactor loop would index outside the spectrum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function check(table: number[], end: number): void { /* asserts */ }
/// ```
fn check(
    table: &[u16],
    end: u16,
) {
    // What:     The first offset must be 0, the last must equal `end`, and each step must be positive.
    // Why:      A table that skipped a coefficient or stopped early would leave part of the spectrum unscaled.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table[0]).toBe(0);
    // ```
    assert_eq!(table[0], 0, "must start at 0");
    assert_eq!(
        *table.last().expect("table has entries"),
        end,
        "must end at {end}"
    );
    assert!(
        table.windows(2).all(|w| return w[1] > w[0]),
        "offsets must be strictly increasing"
    );
}

/// What:
///     Runs `check` over every sampling-frequency index for the long-window tables with the 1024 endpoint.
/// Why:
///     One malformed row would only bite a stream of that rate,
///     so every index is checked instead of only 48 kHz.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('all long tables are well formed', () => { /* 0..12 */ });
/// ```
#[test]
fn all_long_tables_well_formed() {
    for fs in 0u8..=12 {
        check(swb_offsets(true, fs), 1024);
    }
}

/// What:
///     Runs `check` over every sampling-frequency index for the short-window tables with the 128 endpoint.
/// Why:
///     Short windows use separate rows from long windows,
///     and each one must still start at 0 and end at 128.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('all short tables are well formed', () => { /* 0..12 */ });
/// ```
#[test]
fn all_short_tables_well_formed() {
    for fs in 0u8..=12 {
        check(swb_offsets(false, fs), 128);
    }
}

/// What:
///     Checks the band count of five sample rows against the numbers the code comments name for 48,
///     32,
///     16 and 8 kHz.
/// Why:
///     A row with the right endpoints can still merge two bands;
///     comparing the count catches a changed row that stayed monotonic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('known band counts', () => { /* assert lengths */ });
/// ```
#[test]
fn known_band_counts() {
    // What:     `swb_offsets(...).len() - 1` is the band count `num_swb`, compared with the documented values (49 for 48 kHz long, 14 for 48 kHz short).
    // Why:      The endpoint check alone cannot tell 49 bands from 50 of the same width.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(swbOffsets(true, 3).length - 1).toBe(49);
    // ```
    // num_swb = len - 1, against the spec's documented counts.
    assert_eq!(swb_offsets(true, 3).len() - 1, 49); // 48 kHz long
    assert_eq!(swb_offsets(true, 5).len() - 1, 51); // 32 kHz long
    assert_eq!(swb_offsets(true, 11).len() - 1, 40); // 8 kHz long
    assert_eq!(swb_offsets(false, 3).len() - 1, 14); // 48 kHz short
    assert_eq!(swb_offsets(false, 8).len() - 1, 15); // 16 kHz short
}
