//! What:
//!  The merge a command saves when another merge is already installing in the same worktree:
//!  its commit on a side ref,
//!  the record that names it and the ref the person typed,
//!  and the line the person reads.
//! Why:
//!  One merge installs in a worktree at a time
//!  (`merge_install_guard.rs`):
//!  a merge that reaches its install while another live merge holds the mark cannot write its own checkout update beside
//!  that one,
//!  so it is saved the way a merge that cannot install now always is,
//!  on a side ref,
//!  with a record the next git command finishes,
//!  and exits 0 (`SPEC.md`,
//!  "Merges and commits never fail").
//!  Nothing of this merge is in the checkout and its worktree still holds the person's own bytes,
//!  so the record keeps no capture:
//!  putting an older capture back after the other merge lands would write over it,
//!  and the command that makes the typed branch again on the head that merge left already judges the files before it writes.
//!  This is a file of its own so `merge_isolation_apply_save.rs` stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const saved = await saveBehindAnInstallingMerge({ session, plan, intent, reference, holderPid });
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// A transaction identifier of the record that names the save.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The mark's own path for a line that could not save the merge.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::install_guard_path;
/// The words a saved merge prints,
/// and the line for a save that could not be made.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::{
    a_deferred_save_behind_a_merge,
    a_merge_behind_an_install_that_could_not_be_saved,
};
/// The dropping of the ref that kept the person's captured bytes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::drop_capture_ref;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The ref the person typed,
/// which the next command resolves again.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_save_records_the_ref_that_was_typed::the_ref_the_person_typed;
/// The intent record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    write_merge_intent,
};
/// The save's side ref,
/// from the file that already keeps merges there.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_keep_a_saved_merge_on_a_side_ref::keep_on_a_side_ref;
/// The command's own ending.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    Plan,
    TAG,
    refused,
};
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;

/// What:
///  Save a merge that met another live merge installing in the same worktree:
/// keep its commit on a side ref,
/// record that the checkout is still to be finished,
/// say so,
///  and end with status 0.
/// Why:
///   Two installs beside each other leave an index neither merge commit explains
///  (issue 6983).
/// A merge that meets a live mark is kept as a merge that met a live `index.lock` is kept:
/// its commit on a side ref,
/// a record that names it,
/// and the next command in this worktree finishes it.
///  The person's own bytes are still in the worktree,
///  so the record names no capture and the capture's ref goes.
///  The ref the person typed is kept,
///  so the next command merges that branch again on the head the other merge made where it can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function saveBehindAnInstallingMerge({ session, plan, intent, reference, holderPid }): Promise<IsolatedMerge>;
/// ```
pub(crate) fn save_behind_an_installing_merge(
    session: &Session,
    plan: &Plan<'_>,
    intent: &MergeIntent,
    reference: &str,
    holder_pid: i64,
) -> Result<IsolatedMerge, Bail> {
    let guard: PathBuf = install_guard_path(plan.git_dir);
    let mut later: MergeIntent = intent.clone();
    later.owner.transaction_id = match random_uuid() {
        Ok(id) => id,
        Err(error) => {
            if let Some(capture) = plan.carried {
                let _dropped: bool =
                    drop_capture_ref(&session.context, plan.git_dir, plan.root, capture, None);
            }
            return Err(Bail::from(error.0));
        }
    };
    // Nothing of this merge is in the checkout, and the worktree still holds the person's bytes: a capture restored after
    //  the other merge lands would write older bytes over it, so the record names none and its ref goes.
    if let Some(capture) = plan.carried {
        let _dropped: bool =
            drop_capture_ref(&session.context, plan.git_dir, plan.root, capture, None);
    }
    later.carried = None;
    later.typed_ref = the_ref_the_person_typed(session, reference);
    // Behind an installing merge the saved merge keeps the commit that was typed, as a merge saved behind a held index does;
    // a pull has no typed branch name and resolves it from the saved merge's second parent.
    later.saved_behind_index_lock = true;
    let Some(side_ref) = keep_on_a_side_ref(session, plan.new_oid) else {
        return Err(refused(
            2,
            a_merge_behind_an_install_that_could_not_be_saved(
                reference,
                holder_pid,
                guard.as_path(),
                "no side reference keeps its commit",
            ),
        ));
    };
    later.side_ref = Some(side_ref.clone());
    if let Err(error) = write_merge_intent(plan.git_dir, &later) {
        debug(
            TAG,
            format!("the save of the merge could not be recorded: {error}").as_str(),
        );
        let detail: String = format!(
            "its commit is kept on {side_ref}, and the record that would finish it later could not be written ({error})"
        );
        return Err(refused(
            2,
            a_merge_behind_an_install_that_could_not_be_saved(
                reference,
                holder_pid,
                guard.as_path(),
                detail.as_str(),
            ),
        ));
    }
    debug(
        TAG,
        format!(
            "the merge is saved on {side_ref} because the merge of process {holder_pid} is installing in this worktree"
        )
        .as_str(),
    );
    return Ok(IsolatedMerge::Finished {
        code: 0,
        stdout: String::new(),
        stderr: a_deferred_save_behind_a_merge(reference, holder_pid, side_ref.as_str()),
    });
}
