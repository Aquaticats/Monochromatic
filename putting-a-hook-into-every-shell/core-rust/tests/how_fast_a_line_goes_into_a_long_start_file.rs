//! What:
//! How long the line of a tool takes to go into a long start file and out of it again.
//! Why:
//! Start files grow over years,
//! and every command of `init` reads all four of them.
//! A walk that looks at the whole file again for each line would be felt there first.
//! The helper that measures knows Linux and macOS alone,
//! and the walk is the same code on Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('how fast a line goes into a long start file', () => {});
//! ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
/// The tool,
/// the shells and the functions that change the text of a start file.
/// Why:
/// They are what is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addTheLine, removeTheLine, Shell, Tool } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    changing_a_start_file::{
        add_the_line,
        remove_the_line,
    },
    the_shells::Shell,
};

/// What:
/// Times work at two sizes of its input,
/// and fails the test when the time grew much faster than the input.
/// Why:
/// A limit in seconds cannot tell a slow walk from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// The lines of the shorter file,
/// which is already longer than any start file a person writes.
const LINES: usize = 5_000;

/// A longer file takes longer only by its length,
/// and taking the line out gives the same text back.
#[test]
fn a_longer_start_file_takes_longer_only_by_its_length() {
    let tool: Tool = Tool::new(
        "sample-tool",
        "# Loads the hook of sample-tool. To change that, type: sample-tool init",
        "sample-tool init",
        &Shell::ALL,
    );
    assert_time_grows_linearly(
        "a line that goes into a start file and out again",
        LINES,
        |lines: usize| {
            return "alias something='a program with some words' # as people write it\n"
                .repeat(lines);
        },
        |text: &mut String| {
            let with_it: String = add_the_line(&tool, Shell::Bash, text);
            let without_it: String = remove_the_line(&tool, Shell::Bash, &with_it);
            assert_ne!(with_it, *text);
            assert_eq!(without_it, *text);
        },
    );
}
