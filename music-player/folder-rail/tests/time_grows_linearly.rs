//! What:
//!  Times building the folder rail over a growing library,
//!  at one size and at four times that size,
//!  and fails when the time grows much faster than the names.
//! Why:
//!  a library holds a hundred thousand folders,
//!  and building their rail runs when the picker is made ready;
//!  a pass that repeated work for each folder would pass every correctness test
//!  and only slow down on the largest library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

/// Import the rail builder the timed work calls.
/// What:
///     `rail_for` turns a list of folder names into the rail's writing-system sections and cells.
/// Why:
///     This is the work a person waits for when a large folder list is prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { railFor } from 'folder-rail';
/// ```
use folder_rail::rail_for;
/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input;
///     `package/time-growth-with-input-size/core-rust/README.md` records its measured spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed,
/// so the timed work is not removed as unused.
/// Why:
///     A rail nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     The first folder count the measurement starts from.
/// Why:
///     The shared measurement doubles a size that runs faster than 250 microseconds,
///     and a small release build can make a rail this size quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FOLDERS = 1_000;
/// ```
const FIRST_FOLDERS: usize = 1_000;

/// What:
///     The first letters of the invented names,
///     spanning Latin with accents,
///     kana,
///     Hangul,
///     Cyrillic and the catch-all.
/// Why:
///     a real library mixes scripts and accents,
///     and the timed work must include every section and the folding rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEMS = ['É', 'e', 'あ', '漢', '한', 'Ж', '1', 'Ø'];
/// ```
const STEMS: [&str; 8] = ["É", "e", "あ", "漢", "한", "Ж", "1", "Ø"];

/// What:
///     `names_of(count)` builds `count` invented folder names spread over the stems.
/// Why:
///     each size must exercise the script sections and accented folding,
///     and the names are made outside the timed closure by the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOf(count: number): string[] {
///   return Array.from({ length: count }, (_, at) => `${STEMS[at % STEMS.length]} folder ${at}`);
/// }
/// ```
fn names_of(count: usize) -> Vec<String> {
    // What:
    // `Vec::with_capacity(count)` allocates room for every name before the loop.
    // Why:
    // the builder makes the input at the larger size and should not grow its buffer repeatedly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = new Array(count);
    // ```
    let mut names: Vec<String> = Vec::with_capacity(count);
    for at in 0..count {
        // What:
        // `STEMS[at % STEMS.len()]` picks the stem in turn.
        // Why:
        // every script and folding case appears many times at both sizes.
        let stem: &str = STEMS[at % STEMS.len()];
        names.push(format!("{stem} folder {at}"));
    }
    return names;
}

/// What:
///     `#[test]` marks a test that times the rail build over one growing library.
/// Why:
///     a rail build that repeated work for each folder would grow with the square of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('builds the folder rail in time that grows with the names', () => { ... });
/// ```
#[test]
fn time_growth_of_the_rail_build_is_linear() {
    assert_time_grows_linearly(
        "a folder rail built from names spread over Latin, kana, Han, Hangul, Cyrillic and the catch-all",
        FIRST_FOLDERS,
        names_of,
        |names: &mut Vec<String>| {
            // What:
            // `rail_for(names)` builds the sections and cells from the borrowed names.
            // Why:
            // this is the work the timed closure measures.
            let sections = rail_for(names);
            // What:
            // `black_box(sections)` keeps the built rail observed so the optimiser cannot remove it.
            // Why:
            // the result is not otherwise used by the test.
            black_box(sections);
        },
    );
}
