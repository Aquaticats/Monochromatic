//! What:
//! How long the parts of a typed command take to find as the command grows.
//! Why:
//! The terminal recorder asks for every command of a recording,
//! and a walk that looks at the whole command again for each part would be felt in a long one.
//! The helper that measures knows Linux and macOS alone,
//! and the recorder runs on Linux.
#![cfg(unix)]

use monochromatic_empty_home as _;

use bash_command_colors::parts_of_command;
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// Options of the shorter command,
/// which is already longer than any command in a recording.
const OPTIONS: usize = 500;

/// A longer command takes longer only by its length.
#[test]
fn a_longer_command_takes_longer_only_by_its_length() {
    assert_time_grows_linearly(
        "the parts of a typed command",
        OPTIONS,
        |options: usize| {
            return format!("git commit{}", " --message 'a note'".repeat(options));
        },
        |command: &mut String| {
            assert!(!parts_of_command(command).is_empty());
        },
    );
}
