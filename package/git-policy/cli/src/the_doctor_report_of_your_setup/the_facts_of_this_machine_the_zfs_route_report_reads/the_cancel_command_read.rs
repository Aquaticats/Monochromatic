//! What:
//!  The word and usage line this build accepts for cancelling a removal.
//! Why:
//!  The report must describe the command the person can run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const command = theCancelCommand();
//! ```

/// The cancel command's word and its usage line.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::cancel_command_checks::CancelCommandFacts;
/// The command's own grammar,
/// which is the one fact its line reads.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    usage,
};

/// What:
///  Read the command directly from the build's own grammar.
/// Why:
///  A second usage string can drift from the parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = { word: CANCEL_COMMAND_WORD, usageLine: usage().split('\n')[0] };
/// ```
pub(crate) fn the_cancel_command() -> CancelCommandFacts {
    return CancelCommandFacts {
        word: String::from(CANCEL_COMMAND_WORD),
        usage_line: String::from(usage().lines().next().unwrap_or(CANCEL_COMMAND_WORD)),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_cancel_command_read_tests.rs"]
mod tests;
