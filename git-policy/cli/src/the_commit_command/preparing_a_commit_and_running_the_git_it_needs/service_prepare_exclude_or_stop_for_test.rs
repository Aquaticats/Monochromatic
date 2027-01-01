//! What:
//!  The staging step of a preparation,
//!  reachable for a control that asks it directly.
//! Why:
//!  The step decides whether a path in conflict stops the commit or is excluded from it,
//!  and that answer is what its controls assert;
//!  it lives beside the preparation it belongs to,
//!  in a file of its own so the preparation stays inside the line bound
//!  (`AGENTS.md`,
//! MXL).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = excludeOrStop(context, capture, indexes, mode, captured);
//! ```

/// The captured invocation and the private indexes it built.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
/// The step itself,
/// which the landing's owed-index update owns.
use crate::the_background_commit_helper::landing_commits::owed_index_exclude_or_stop::exclude_or_stop;
use crate::the_background_commit_helper::landing_commits::service_land_start::IndexWitness;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;

/// What:
///  The staging step of the preparation at `capture`,
///  for a control to ask on its own.
/// Why:
///   A control that checks which paths a conflicted commit excludes
///  needs that step without a whole commit through the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// excludeOrStop(context, capture, indexes, mode, captured)
/// ```
pub(crate) fn exclude_or_stop_for_test(
    context: &GitContext,
    capture: &InvocationCapture,
    indexes: &CaptureIndexes,
    mode: TransactionMode,
    captured: &IndexWitness,
) -> Result<(Vec<String>, Option<String>), TransactionStop> {
    return exclude_or_stop(context, capture, indexes, mode, captured);
}
