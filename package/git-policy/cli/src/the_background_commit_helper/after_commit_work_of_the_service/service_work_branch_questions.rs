//! What:
//!  The two questions the service's push asks a branch before it sends anything:
//! whether the branch exists,
//! and which commit it names.
//! Why:
//!  Both start Git,
//!  which a task of the runtime may only do awaited,
//!  and the handler that asks them is at the package line limit,
//!  so the questions sit in a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const exists = await branchExists(git, item.branchRef); const tip = await branchTip(git, item.branchRef);
//! ```

use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// What:
///  The failure of a Git query that could not be run to an answer.
/// Why:
///  Both questions hand it to their caller instead of reading it as a branch answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SingleFlightError } from './one_push_attempt_and_its_failure';
/// ```
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;

/// What:
///  The same question,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The question starts Git,
/// and the synchronous query enters the runtime and is refused from there.
/// The arguments and the reading of the exit status are the synchronous face's.
/// `Ok(Some(true))` and `Ok(Some(false))` are Git's answers,
/// `Ok(None)` is a status the question does not read as either,
/// and `Err` carries the failure of the query itself so the caller can say Git could not be asked and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await branchExistsOnTheRuntime(git, item.branch_ref);
/// ```
pub(crate) async fn branch_exists_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Option<bool>, SingleFlightError> {
    let asked = crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::run_query_awaiting(
        git,
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv(&[
            "rev-parse",
            "--verify",
            "--quiet",
            branch_ref,
        ]),
    )
    .await?;
    return match asked.code {
        Some(0) => Ok(Some(true)),
        Some(1) => Ok(Some(false)),
        _ => Ok(None),
    };
}

/// What:
///  The commit a branch reference names,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The question starts Git,
/// and the synchronous query enters the runtime and is refused from there.
/// A reference that names no commit is the answer `Ok(None)`,
/// which is what a branch that was deleted reads as,
/// and `Err` carries the failure of the query itself so the caller can say Git could not be asked and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tip = await branchTipOnTheRuntime(git, item.branchRef);
/// ```
pub(crate) async fn branch_tip_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Option<String>, SingleFlightError> {
    let asked: String = format!("{branch_ref}^{{commit}}");
    let answer = crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::run_query_awaiting(
        git,
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv(&[
            "rev-parse",
            "--verify",
            "--quiet",
            asked.as_str(),
        ]),
    )
    .await?;
    if answer.code != Some(0) {
        return Ok(None);
    }
    let named: String = String::from_utf8_lossy(answer.stdout.as_slice())
        .trim()
        .to_owned();
    return Ok((!named.is_empty()).then_some(named));
}
