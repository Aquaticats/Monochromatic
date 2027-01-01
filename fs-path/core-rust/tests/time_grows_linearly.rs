//! What:
//!  Times each path rule at two sizes of its input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the time of the path rules', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// The path rules under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join, normalize, relative } from '@monochromatic-dev/fs-path';
/// ```
use monochromatic_fs_path::{
    basename,
    join,
    normalize,
    relative,
};
/// What:
///  Times work at two sizes of its input,
///  and fails the test when the time grew much faster than the input.
/// Why:
///  A limit in seconds cannot tell a slow program from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// A path of so many folders,
/// each left again by the segment after it.
fn folders_left_again(count: usize) -> String {
    return "/a/..".repeat(count);
}

/// A path of so many folders.
fn folders(count: usize) -> String {
    return "/a".repeat(count);
}

/// A folder followed by so many trailing slashes.
fn folder_then_slashes(count: usize) -> String {
    return format!("/a{}", "/".repeat(count));
}

/// Each rule reads its path once,
/// so twice the path takes about twice the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the time of a path rule grows with its path', () => ...);
/// ```
#[test]
fn the_time_of_a_path_rule_grows_with_its_path() {
    assert_time_grows_linearly(
        "folding",
        10_000,
        folders_left_again,
        |path: &mut String| {
            std::hint::black_box(normalize(path.as_str()));
        },
    );
    assert_time_grows_linearly("joining", 10_000, folders, |path: &mut String| {
        std::hint::black_box(join(&[path.as_str(), path.as_str()]));
    });
    assert_time_grows_linearly(
        "base name",
        10_000,
        folder_then_slashes,
        |path: &mut String| {
            std::hint::black_box(basename(path.as_str()));
        },
    );
    assert_time_grows_linearly(
        "the way between two",
        10_000,
        folders,
        |path: &mut String| {
            std::hint::black_box(relative(path.as_str(), path.as_str()));
        },
    );
}
