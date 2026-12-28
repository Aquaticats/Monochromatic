//! What:
//!  Keeping a merge on a side ref before its install is put back,
//!  and what the record and the side ref say before the first byte returns.
//! Why:
//!  A record without a side ref that is put back has nothing that keeps its merge commit,
//!  so the next command would drop it and the merge would be lost.
//!  The putting back itself is `merge_isolation_recovery_put_back.rs`,
//!  and it calls this file's save and line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const saved = saveMergeBeforePutBack({ place, root, intent }); // { sideRef, lock, intent }
//! ```

/// The intent record and the functions that write it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    replace_merge_intent,
};
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// What recovery answers when a step refuses.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRefusal,
    partly_installed,
};
/// Nothing waits for a lock;
/// this refuses.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// Keeping a saved merge's commit on a side ref.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_keep_a_saved_merge_on_a_side_ref::keep_on_a_side_ref;
/// Reading the reference lock that can refuse the branch write.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::reference_lock_that_can_refuse_write;
/// Real Git and its environment.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// Borrowed and owned paths,
/// and an owned OS string.
use std::path::{
    Path,
    PathBuf,
};
use std::ffi::OsString;

/// What the record and the side ref say before the first byte is put back.
pub(crate) struct SavedForPutBack {
    /// The side ref that keeps the merge commit.
    pub(crate) side_ref: String,
    /// The reference lock that refused the branch write.
    pub(crate) lock: PathBuf,
    /// The record as it now stands,
    /// with the side ref.
    pub(crate) intent: MergeIntent,
}

/// What:
///  Keep a typed merge that has no side ref on one,
///  and rewrite its record with it,
///  before the first byte of its install is put back.
/// Why:
///  A record without a side ref that is put back has nothing that keeps its merge commit,
///  so the next command would drop it and the merge would be lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saveMergeBeforePutBack({ place, root, intent }): SavedForPutBack;
/// ```
pub(crate) fn save_merge_before_put_back(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
) -> Result<SavedForPutBack, MergeRefusal> {
    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    let mut saved: MergeIntent = intent.clone();
    let side_ref: String = match intent.side_ref.clone() {
        Some(found) => found,
        None => {
            let session: Session = Session {
                context: GitContext {
                    global_prefix: vec![OsString::from("-C"), root.as_os_str().to_owned()],
                    ..place.git.clone()
                },
            };
            let Some(name): Option<String> = keep_on_a_side_ref(&session, intent.new_oid.as_str())
            else {
                return Err(MergeRefusal {
                    error: RecoveryError(format!(
                        "The merge of {target} in {} could not be kept on a side ref before its install was put back, so nothing \
                         of it was put back and the record {} was kept. Check the reference locks and the repository for writing, \
                         then run any git command again.",
                        root.display(),
                        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path(place.git_dir.as_path(), intent.owner.transaction_id.as_str()).display()
                    )),
                    began: true,
                });
            };
            saved.side_ref = Some(name.clone());
            saved.saved_behind_index_lock = true;
            if let Err(error) = replace_merge_intent(place.git_dir.as_path(), &saved) {
                return Err(MergeRefusal {
                    error: RecoveryError(format!(
                        "The merge of {target} in {} was kept on {name}, but its record could not be rewritten: {error}. Nothing was \
                         put back and the record was kept.",
                        root.display()
                    )),
                    began: true,
                });
            }
            name
        }
    };
    let lock: PathBuf = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::reference_lock_that_can_refuse_write(place, target)
        .unwrap_or_else(|| {
            if target == "HEAD" {
                return place.git_dir.join("HEAD.lock");
            }
            return place.common_dir.join(format!("{target}.lock"));
        });
    return Ok(SavedForPutBack {
        side_ref,
        lock,
        intent: saved,
    });
}
