//! What:
//!  Compare the reported cancellation command with this build's parser.
//! Why:
//!  The person cancelling a removal needs a command this build accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkCancelCommand(theCancelCommand()).kind).toBe('pass');
//! ```

/// The report's reading of the command.
use super::the_cancel_command;
/// The command's check and the outcome it returns.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    cancel_command_checks::CancelCommandFacts,
    cancel_command_checks::check_cancel_command,
    check_outcome::CheckOutcome,
};

/// What:
///  The cancel command answers the word the build carries and the first line of its own usage,
///  so its check passes on a build that has the command.
/// Why:
///  The line's only fact is the built command,
///  and a value that stated another word would report a command nobody ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkCancelCommand(cancel).kind).toBe('pass');
/// ```
#[test]
fn the_cancel_command_answers_its_own_grammar() {
    let cancel: CancelCommandFacts = the_cancel_command();
    assert_eq!(
        cancel.word,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CANCEL_COMMAND_WORD
    );
    let usage: String = crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::usage();
    assert_eq!(
        cancel.usage_line,
        usage.lines().next().expect("the usage has a line")
    );
    let answer: CheckOutcome = check_cancel_command(&cancel);
    assert!(
        matches!(answer, CheckOutcome::Pass { .. }),
        "a build that carries the command passes: {answer:?}"
    );
}
