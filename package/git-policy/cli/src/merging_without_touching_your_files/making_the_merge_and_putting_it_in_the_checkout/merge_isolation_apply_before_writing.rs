//! What:
//!  What the start of an isolated merge's apply does when another live merge holds this worktree's install mark:
//!  it saves this merge beside the checkout and ends the command with status 0,
//!  and otherwise it hands the record and mark on to the writing half.
//! Why:
//!  One merge installs in a worktree at a time
//!  (`merge_install_guard.rs`),
//!  and a merge that meets another live install is saved on a side ref the way any merge that cannot install now is saved
//!  (`SPEC.md`,
//!  "Merges and commits never fail").
//!  This is a file of its own so `merge_isolation_apply.rs` stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = anotherInstallsOrTheRecord({ recorded, session, plan, reference }); // throws Bail.Done when saved
//! ```

/// The mark of an install running in this worktree,
/// its wait,
/// and the holder the wait last saw.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    GuardWait,
    install_guard_holder_pid,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard_waiting::wait_for_the_installing_merge;
/// The save of a merge that met another live merge installing in this worktree.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_save_behind_an_installing_merge::save_behind_an_installing_merge;
/// The record and the lock look the apply's first step answers.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_record::TheRecordAndTheLockLook;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The merge's plan,
/// and the ending it takes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::drop_capture_ref;
/// The merge's ending for a wait that could not be read.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    Plan,
    refused,
};

/// What:
///  Save this merge beside the checkout when another live merge holds the install mark,
///  and otherwise hand the record and mark back for the install to use.
/// Why:
///   The mark is taken before the record is written,
/// so a held mark leaves no record of this merge and the save writes its own;
///  an install that owns the mark keeps it in the record's guard until the apply ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anotherInstallsOrTheRecord({ recorded, session, plan, reference }): TheRecordAndTheLockLook;
/// ```
pub(crate) fn another_installs_or_the_record(
    recorded: TheRecordAndTheLockLook,
    session: &Session,
    plan: &Plan<'_>,
    reference: &str,
) -> Result<TheRecordAndTheLockLook, Bail> {
    let Some(first_holder) = recorded.installing_elsewhere else {
        return Ok(recorded);
    };
    // The other merge installs in this worktree now: wait for it, bounded, and make this round again on the branch it
    //  left when it releases the mark; only a mark still held at the ceiling saves this merge beside the checkout.
    let waited: GuardWait =
        match wait_for_the_installing_merge(plan.git_dir, &mut std::io::stderr()) {
            Ok(found) => found,
            Err(error) => {
                if let Some(capture) = plan.carried {
                    let _dropped =
                        drop_capture_ref(&session.context, plan.git_dir, plan.root, capture, None);
                }
                return Err(refused(
                    2,
                    format!("monochromatic-git-policy-cli: git merge: {error}\n"),
                ));
            }
        };
    match waited {
        GuardWait::Free | GuardWait::Released(_) => {
            // Nothing of this merge is in the checkout and its round starts again: the capture its round kept
            //  before the apply names no record, so its ref goes before the next round keeps its own.
            if let Some(capture) = plan.carried {
                let _dropped =
                    drop_capture_ref(&session.context, plan.git_dir, plan.root, capture, None);
            }
            return Err(Bail::Again(String::from(
                "a merge finished its install in this worktree while this merge waited for it",
            )));
        }
        GuardWait::StillHeld(_) => {
            let holder_pid: i64 = install_guard_holder_pid(plan.git_dir).unwrap_or(first_holder);
            let saved = save_behind_an_installing_merge(
                session,
                plan,
                &recorded.intent,
                reference,
                holder_pid,
            )?;
            return Err(Bail::Done(saved));
        }
    }
}
