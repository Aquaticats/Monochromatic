//! What:
//!  What a commit does about a landed batch's owed index update,
//!  and the stop that ends the command when its repair cannot be made.
//! Why:
//!  The repair returns a reason,
//!  and a commit that would otherwise record the content the landing replaced must not be made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = excludeOrStop(context, capture, indexes, mode, witness);
//! ```

/// The hidden Git capture the commit copied files in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
/// The stop a failed transaction step gives the command.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
/// The private and captured indexes a commit carries.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
/// Which index the transaction mode asks the repair about.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
/// The request context and reply types of one Git start.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// What:
///  What this commit does about a landed batch's owed index update,
/// or the stop that ends the command when the repair it decided on cannot be made.
/// Why:
///   The repair returns a reason,
/// and a commit that would otherwise record the content the landing replaced must not be made:
/// the reason becomes the command's own message.
/// This is the whole of the wiring between two files,
/// so it is asked here rather than inlined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// excludeOrStop(context, capture, indexes, mode, witness)
/// ```
pub fn exclude_or_stop(
    context: &GitContext,
    capture: &InvocationCapture,
    indexes: &CaptureIndexes,
    mode: TransactionMode,
    captured: &crate::the_background_commit_helper::landing_commits::service_land_start::IndexWitness,
) -> Result<(Vec<String>, Option<String>), TransactionStop> {
    let mut note: Option<String> = None;
    let repair: Result<Vec<String>, String> =
        crate::the_background_commit_helper::landing_commits::owed_index_repair::exclude_with_note(
            context,
            capture.layout.repository_root.as_path(),
            capture.layout.git_dir.as_path(),
            capture.layout.real_index_path.as_path(),
            match mode {
                TransactionMode::Index => Some(indexes.commit_index.as_path()),
                TransactionMode::ExplicitPath => None,
            },
            Some(indexes.captured_index.as_path()),
            captured,
            &mut note,
        );
    return match repair {
        Ok(excluded) => Ok((excluded, note)),
        Err(reason) => Err(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::failed(reason)),
    };
}
