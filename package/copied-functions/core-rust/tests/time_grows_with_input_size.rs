//! What:
//!     Times the function scanner over a file of many Rust functions.
//! Why:
//!     The scanner is one pass over each character,
//!     so four times the bytes take about four times as long;
//!     a reader that restarted over the text for every line would grow with its square.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-input-size.unit.test.ts
//! ```

// The measured clock exists on Unix only.
#![cfg(unix)]

/// Import the scanner under test and the two values it takes.
/// What:
///     `functions_in` and `Language` are the public call this test times.
/// Why:
///     The measured work must be the real scanner on a real language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIn, type Language } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Language,
    functions_in,
};
/// Import the measurement helper that fails a test when time grows too fast.
/// What:
///     `assert_time_grows_linearly` times two sizes in turns and compares their ratio.
/// Why:
///     A limit in seconds cannot tell a quadratic reader from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from 'monochromatic-time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box` returns its value while stopping the compiler from dropping work nobody reads.
/// Why:
///     Without it an optimised test could time nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a TS test adds the results to a value it prints.
/// ```
use std::hint::black_box;

/// The first number of functions in the smaller measured file.
const FIRST_FUNCTIONS: usize = 200;

/// The smallest number of code lines the scanner is asked for.
const FIVE_CODE_LINES: usize = 5;

/// What:
///     A measured file and the number of functions the scanner must find in it.
/// Why:
///     Asserting the count inside the timed call proves the whole file was scanned,
///     not just its first bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MeasuredFile = { readonly source: Uint8Array; readonly expected: number };
/// ```
struct MeasuredFile {
    /// The file's bytes.
    source: Vec<u8>,
    /// How many functions the file holds.
    expected: usize,
}

/// What:
///     Builds a Rust file holding `count` functions with five code lines each.
/// Why:
///     Every function is complete and long enough to hash,
///     so the timed call exercises the opening,
///     counting,
///     hashing and closing work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileOfFunctions(count: number): MeasuredFile
/// ```
fn file_of_functions(count: usize) -> MeasuredFile {
    let mut text = String::new();
    for index in 0..count {
        text.push_str("fn function_");
        text.push_str(index.to_string().as_str());
        text.push_str("(value: u32) -> u32 {\n    let first = value + 1;\n    let second = first + 2;\n    let third = second + 3;\n    let fourth = third + 4;\n    let fifth = fourth + 5;\n    return fifth;\n}\n");
    }
    return MeasuredFile {
        source: text.into_bytes(),
        expected: count,
    };
}

/// Test that times one scan over a growing file of functions.
#[test]
fn time_over_a_file_of_functions_grows_with_its_length() {
    assert_time_grows_linearly(
        "a Rust file of functions with five code lines each",
        FIRST_FUNCTIONS,
        file_of_functions,
        |file: &mut MeasuredFile| {
            let found = functions_in(file.source.as_slice(), Language::Rust, FIVE_CODE_LINES);
            assert_eq!(found.len(), file.expected);
            black_box(found);
        },
    );
}
