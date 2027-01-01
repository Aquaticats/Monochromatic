//! What:
//!     Times grouping rerank directions into request tasks at two direction counts in turns
//!     and fails when the time grows much faster than the direction count.
//! Why:
//!     The score command groups every missing direction before its first request;
//!     a quadratic grouping would pass correctness tests and slow a full repository run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoring-speed.unit.test.ts
//! ```

use crate::rerank_api::RERANK_LITE_MODEL;
/// Import the task builder the timed work calls.
/// What:
///     `build_phase_tasks` groups directions under Voyage rerank limits and builds tasks.
/// Why:
///     The speed test times the same grouping work the score command does for every missing direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPhaseTasks } from './scoring_requests.ts';
/// ```
use crate::scoring_index::{
    PlaceIndex,
    PlacePosition,
};
use crate::scoring_requests::build_phase_tasks;
/// Import the model width for the empty vector collection.
/// What:
///     `VOYAGE_VECTOR_WIDTH` is the width every stored vector has.
/// Why:
///     The empty collection must accept the model's width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_VECTOR_WIDTH } from './voyage_api.ts';
/// ```
use crate::voyage_api::VOYAGE_VECTOR_WIDTH;
/// Import the vector collection for the empty index.
/// What:
///     `Vectors::with_capacity(width, 0)` makes an empty collection of the model width.
/// Why:
///     Task building reads only place positions and token estimates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the shared linear growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input,
/// with its measured spread documented beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimizer.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed.
/// Why:
///     A computed task list nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many directions one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_DIRECTION_COUNT = 200;
/// ```
const FIRST_DIRECTION_COUNT: usize = 200;

/// What:
///     The fixed estimated token count of one generated place.
/// Why:
///     Realistic place sizes keep the split checks in the same shape as real runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_ESTIMATED_TOKENS = 60;
/// ```
const PLACE_ESTIMATED_TOKENS: usize = 60;

/// What:
///     Builds an index and one direction per place for the timed grouping.
/// Why:
///     Rebuilding the input inside the builder keeps memory growth out of the timed work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function input(count: number): [PlaceIndex, [number, number][]] { ... }
/// ```
fn input(count: usize) -> (PlaceIndex, Vec<(usize, usize)>) {
    // `Vec::with_capacity` reserves one path and one position per generated place.
    let mut paths: Vec<String> = Vec::with_capacity(count);
    let mut positions: Vec<PlacePosition> = Vec::with_capacity(count);
    let mut directions: Vec<(usize, usize)> = Vec::with_capacity(count);
    for index in 0..count {
        paths.push(format!("file{index}.md"));
        positions.push(PlacePosition {
            path_id: index,
            start_line: 1,
            titles: String::new(),
            paragraph_first_lines: vec![1],
            text: String::new(),
            text_sha256: [0u8; 32],
            estimated_tokens: PLACE_ESTIMATED_TOKENS,
        });
        directions.push((index, (index + 1) % count));
    }
    let index = PlaceIndex {
        never_compared_pairs: Vec::new(),
        paths,
        positions,
        vectors: Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .expect("the model width is nonzero"),
        vector_to_place: Vec::new(),
    };
    return (index, directions);
}

/// What:
///     Checks that grouping directions into rerank tasks grows linearly with the direction count.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic grouping fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('direction grouping time grows linearly', () => {
///   assertTimeGrowsLinearly('directions to group', FIRST_DIRECTION_COUNT, input, (value) => {
///     blackBox(buildPhaseTasks(value[0], value[1], RERANK_LITE_MODEL, ''));
///   });
/// });
/// ```
#[test]
fn direction_grouping_time_grows_linearly() {
    // The helper builds inputs through `input` and times `build_phase_tasks` at four times the count.
    assert_time_grows_linearly(
        "directions to group into rerank requests",
        FIRST_DIRECTION_COUNT,
        |count: usize| return input(count),
        |value: &mut (PlaceIndex, Vec<(usize, usize)>)| {
            // `black_box` forces the task list to be built before the closure returns.
            black_box(build_phase_tasks(
                &value.0,
                value.1.as_slice(),
                RERANK_LITE_MODEL,
                "",
            ));
        },
    );
}
