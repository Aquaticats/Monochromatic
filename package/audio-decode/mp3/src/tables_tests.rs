//! What:
//!     Sidecar tests for `tables.rs`:
//!     check the scalefactor-band boundaries are
//!     strictly increasing and cover the whole granule.
//! Why:
//!     They stay out of the shipped file by the repository's sidecar rule and still
//!     reach the tables through `super::*`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SFB_OFFSET_LONG_V1, SFB_OFFSET_SHORT_V1 } from './tables.ts';
//! ```

use super::*;

/// What:
///     Checks every MPEG-1 long block band table starts at line 0,
///     ends at 576,
///     and its offsets strictly increase;
///     checks the short tables start at 0,
///     end at 192
///     (one of three windows),
///     and strictly increase.
/// Why:
///     A missing or duplicated boundary would give a band zero width or overlap the next band,
///     changing which spectral lines share a volume and producing an audible click or wrong level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of SFB_OFFSET_LONG_V1) {
///   expect(row[0]).toBe(0);
///   expect(row.at(-1)).toBe(576);
///   expect(strictlyIncreasing(row)).toBe(true);
/// }
/// ```
#[test]
fn sfb_offsets_monotonic_and_complete() {
    for row in &SFB_OFFSET_LONG_V1 {
        assert_eq!(row[0], 0);
        assert_eq!(
            *row.last().unwrap(),
            576,
            "long bands must cover all 576 lines"
        );
        assert!(
            row.windows(2).all(|w| return w[0] < w[1]),
            "long sfb strictly increasing"
        );
    }
    for row in &SFB_OFFSET_SHORT_V1 {
        assert_eq!(row[0], 0);
        assert_eq!(*row.last().unwrap(), 192, "short window spans 576/3 lines");
        assert!(
            row.windows(2).all(|w| return w[0] < w[1]),
            "short sfb strictly increasing"
        );
    }
}
