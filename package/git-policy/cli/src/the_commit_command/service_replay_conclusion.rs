//! What:
//!  The refusal of a conclusion whose operation another command ended while the commit was prepared.
//! Why:
//!   A commit that concludes a merge,
//! a cherry-pick or a revert is made again on the branch as it is now only over the state it was prepared over:
//!  another command that concluded or abandoned the operation leaves nothing to conclude,
//!  and an ordinary commit of the same tree is not what the person asked for
//!  (`service_replay.rs`,
//!  `Captured::conclusion`).
//!  The comparison is split from the replay so neither file passes its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await theSameConclusion({ context, cwd, capture, expected, branch });
//! ```

use crate::commit::commit_transaction::{
    TransactionStop,
    failed,
};
use crate::running_the_real_git_program::starting_git_and_describing_a_run::what_a_git_run_asks_and_answers::GitContext;
use std::path::Path;

/// What:
///  Refuses a conclusion the branch moved under when the operation it concluded is no longer the same one.
/// Why:
///   A conclusion's parents come from the state the worktree holds,
/// and another command that concluded or abandoned the operation leaves nothing this commit could conclude;
/// making an ordinary commit of the same tree would be a commit the person never asked for.
/// The comparison is against what the preparation saw,
/// never against a reading taken now
/// (`Captured::conclusion`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await theSameConclusion({ context, cwd, capture, expected, branch });
/// ```
///
/// # Errors
///
/// `TransactionStop::Message` naming the operation and what to run,
/// or naming the read that failed.
pub(crate) fn the_same_conclusion(
    context: &GitContext,
    cwd: &Path,
    capture: &crate::commit::capture_invocation::InvocationCapture,
    expected: &str,
    branch: &str,
) -> Result<(), TransactionStop> {
    let now: String = crate::commit::conclusion_copy::conclusion_state_text(
        context,
        cwd,
        capture.layout.git_dir.as_path(),
        capture.layout.ref_format,
    )
    .map_err(the_state_read_failure)?;
    if now == expected {
        return Ok(());
    }
    let failure: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::ClientFailure =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::ClientFailure::ConclusionStateChanged {
            branch: branch.to_string(),
        };
    return Err(crate::commit::commit_transaction::client_stop(failure));
}

/// The failure of reading the conclusion state,
/// as the stop that names what could not be read.
pub(crate) fn the_state_read_failure(
    error: crate::running_the_real_git_program::starting_git_and_describing_a_run::what_a_git_run_asks_and_answers::GitFailure
) -> TransactionStop {
    return failed(format!(
        "reading the state of the merge, cherry-pick or revert this commit concludes failed: {error}"
    ));
}
