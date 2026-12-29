//! What:
//!  The refusal of an automatic reconcile when the push destination is a branch name the branch does not follow
//!  and its history does not show it ever had that remote branch,
//!  for the reconcile run's step.
//! Why:
//!  The run's step stays under the line limit while the decision and its words stay in the module that owns the check.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = await anotherNameRefusal(reconciling, wording, local);
//! ```

/// Import the reconcile run's state the refusal reads.
use super::auto_push_reconcile_run_state::Reconciling;
/// Import the diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the standing question and the notice for a foreign branch of the destination name.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_another_name::{
    ReconcileStanding,
    foreign_branch_notice,
    standing_awaiting,
};
/// Import the words of the reconcile run,
/// which give the failure prefix.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Wording;
/// Import the tag and the failed-attempt constructor of the reconcile.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    unpublished,
};
/// Import the attempt type and the error a stopped query answers with.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};

/// What:
///  The failed attempt a reconcile run ends with when the branch is pushed to a branch name it does not follow
///  and nothing shows it had that remote branch,
///  or nothing when the run may go on.
/// Why:
///  Only an automatic push is held to this rule;
///  an explicit push keeps its own reconcile,
///  and a branch that follows the destination or is known to have had it reconciles as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = await anotherNameRefusal(reconciling, wording, local);
/// ```
pub(crate) async fn another_name_refusal(
    reconciling: &Reconciling,
    wording: &Wording,
    local: &str,
) -> Result<Option<PushAttempt>, SingleFlightError> {
    if reconciling.plan.explicit {
        return Ok(None);
    }
    let Some(branch_ref) = reconciling.plan.branch_ref.as_deref() else {
        return Ok(None);
    };
    let destination = &reconciling.plan.destination;
    return match standing_awaiting(&reconciling.git, branch_ref, destination, local).await? {
        ReconcileStanding::FollowsDestination | ReconcileStanding::KnownToHaveHad => Ok(None),
        ReconcileStanding::Foreign => {
            debug(
                TAG,
                "the remote branch has a name this branch does not follow and was not known to have had; no reconcile",
            );
            let notice: String = foreign_branch_notice(branch_ref, destination);
            return Ok(Some(unpublished(
                wording.failed_prefix.as_str(),
                reconciling.previous.as_str(),
                reconciling.rejected.exit_code,
                notice.as_str(),
            )));
        }
    };
}
