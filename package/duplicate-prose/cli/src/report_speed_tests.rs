//! What:
//!     Times the grouping of scored pairs at growing sizes.
//! Why:
//!     A report over this repository groups tens of thousands of pairs,
//!     and a grouping that compares every group with every other one would not end in time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report-speed.unit.test.ts
//! ```

/// Import the grouping under test.
/// What:
///     `build_groups` turns scored pairs into ordered groups.
/// Why:
///     Its time is what this file checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGroups } from './reportGrouping.ts';
/// ```
use crate::report_grouping::build_groups;
/// Import the records the grouping takes.
/// What:
///     `ReportPassage` is one passage and `ScoredPair` is two of them with a score.
/// Why:
///     The test makes its own passages and pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPassage, ScoredPair } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportPassage,
    ScoredPair,
};
/// Import the repository's own check of growing time.
/// What:
///     `assert_time_grows_linearly` runs the work at a size and at four times that size
///     and fails when the time grows faster than the input.
/// Why:
///     Absolute times differ between computers,
///     while the growth does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the function that keeps the compiler from leaving the work out.
/// What:
///     `black_box` returns its argument and hides from the compiler that nobody uses it.
/// Why:
///     Unused groups would otherwise never be built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: JavaScript engines need no such hint here.
/// ```
use std::hint::black_box;

/// What:
///     How many passages the smaller run groups.
/// Why:
///     It is large enough to measure and small enough for every test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PASSAGE_COUNT = 400;
/// ```
const FIRST_PASSAGE_COUNT: usize = 400;

/// What:
///     Makes one long chain of passages where only neighbours match.
/// Why:
///     A chain is the hard case:
///     it leaves pairs over for another round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chain(count: number): [ReportPassage[], ScoredPair[]]
/// ```
fn chain(count: usize) -> (Vec<ReportPassage>, Vec<ScoredPair>) {
    let mut passages: Vec<ReportPassage> = Vec::with_capacity(count);
    let mut pairs: Vec<ScoredPair> = Vec::with_capacity(count);
    for index in 0..count {
        passages.push(ReportPassage {
            path: format!("folder{index}/file.md"),
            start_line: 1,
            text: format!("passage {index}"),
            text_sha256: [0u8; 32],
        });
        if index > 0 {
            pairs.push(ScoredPair {
                first: index - 1,
                second: index,
                score: 0.8,
            });
        }
    }
    return (passages, pairs);
}

/// What:
///     Checks four times the pairs take about four times as long to group.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic grouping fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('grouping time grows linearly', () => { ... });
/// ```
#[test]
fn grouping_time_grows_linearly() {
    assert_time_grows_linearly(
        "scored pairs to group for the report",
        FIRST_PASSAGE_COUNT,
        |count: usize| return chain(count),
        |value: &mut (Vec<ReportPassage>, Vec<ScoredPair>)| {
            black_box(build_groups(value.0.as_slice(), value.1.as_slice()));
        },
    );
}
