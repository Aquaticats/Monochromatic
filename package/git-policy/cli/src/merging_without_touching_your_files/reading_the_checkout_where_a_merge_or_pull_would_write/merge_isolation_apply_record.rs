//! What:
//!  What an isolated merge writes before any byte of the checkout changes:
//! the intent record that lets a later command finish or discard this merge,
//! the look at `index.lock` that decides whether it is saved for a later command instead,
//! and the marker phase a crash control arms.
//! Why:
//!   The record must be on disk before Git starts,
//! so a kill at any instant leaves recovery something to read,
//! and the look must come after it,
//! so a merge that saves itself leaves the next command the work of finishing this very merge.
//!  `merge_isolation_apply.rs` writes the merge and moves the checkout,
//! and this is a file of its own so that one stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { transactionId, intent, record, notNow } = await writeTheRecordAndLookAtTheIndex({ session, plan });
//! ```

/// The clock the merge's owner is named with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// A transaction identifier of the record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The platform whose unlink removes the lock.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
/// Removing an index lock a gone process left,
/// on the commit service's proof of disuse.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::{
    remove_if_unowned,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Unheld;
/// Scanning every readable process for a descriptor on that lock.
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::the_bounded_holder_scan_where_only_a_writer_counts;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::look_at_the_index_before_a_merge;
/// Waiting for any program's hold on the index lock before the checkout changes,
/// and what the wait proved.
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
/// Why a merge is saved for a later command instead of applied now.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::WhyTheMergeIsSaved;
/// The dropping of the ref that keeps the person's captured bytes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::drop_capture_ref;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The intent record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    write_merge_intent,
};
/// The one mark of an install running in this worktree.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    InstallGuard,
    TakeOutcome,
    take_install_guard,
};
/// The values an isolated merge passes between its steps,
/// and the ending every early stop of one takes.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    Plan,
    refused,
};
/// One Git command's output.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// The owner of the intent record,
/// and its identifier.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
/// Marker phases for the crash controls.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The record an isolated merge wrote,
/// the transaction it is written under,
/// and why the merge must wait for a later command,
/// or nothing when the index is free;
///  or,
///  when another live merge installs here,
/// the mark's holder and the intent with no record written.
/// Why:
///   Every later step of the merge names the record and the transaction,
/// and a mark another live merge holds is answered by a save beside the checkout,
///  with no record of this merge left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRecordAndTheLockLook = { transactionId: string; intent: MergeIntent; record: string; notNow?: WhyTheMergeIsSaved; guard?: InstallGuard; installingElsewhere?: number };
/// ```
pub(crate) struct TheRecordAndTheLockLook {
    /// The transaction the record and the landed record are written under.
    pub transaction_id: String,
    /// What the record says about this merge.
    pub intent: MergeIntent,
    /// The record's own file.
    pub record: PathBuf,
    /// Why the merge is saved for a later command instead of applied now,
    /// or nothing when nothing holds the lock.
    pub not_now: Option<WhyTheMergeIsSaved>,
    /// The mark of this worktree's install,
    /// held until the install ends;
    /// nothing when another live merge holds it.
    pub guard: Option<InstallGuard>,
    /// The process installing in this worktree,
    /// when another live merge holds the mark;
    /// nothing when this command wrote its record.
    pub installing_elsewhere: Option<i64>,
}

/// What:
///  Why this checkout is not written now:
///  another program holds `index.lock`,
///  or a lock a gone process left is still in the way.
/// Why:
///  The record is written first,
///  so a merge that saves itself leaves the next command the work of finishing this very merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyTheCheckoutIsNotWrittenNow(gitDir: string): WhyTheMergeIsSaved | undefined;
/// ```
fn why_the_checkout_is_not_written_now(git_dir: &Path) -> Option<WhyTheMergeIsSaved> {
    // Git's fast-forward takes `index.lock` before it changes anything and dies when another program holds it. The look names a
    //  dead owner whose lock this command may clear, and a live one it does not wait for: waiting on another agent's command is
    //  what the owner forbids, and the save below is the answer that needs no wait.
    let looked: IndexWait =
        look_at_the_index_before_a_merge(git_dir.join("index").as_path(), &mut std::io::stderr());
    // What: why this command may not write the checkout yet, or nothing when it may; `mut` allows the match to set it.
    // Why:  each lock state carries its own reason into the saved merge's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let why: WhyTheMergeIsSaved | undefined;
    // ```
    let mut why: Option<WhyTheMergeIsSaved> = None;
    match looked {
        IndexWait::NotHeld | IndexWait::Released(_) => {}
        IndexWait::GaveUp(waited_for) => why = Some(WhyTheMergeIsSaved::TheWaitEnded(waited_for)),
        // The look never waits, so a holder it met is one this merge leaves for the next command rather than wait for.
        IndexWait::HeldByAnotherCommand(holder) => {
            why = Some(WhyTheMergeIsSaved::AnotherProgramHoldsIt(holder))
        }
        IndexWait::OwnerGone(_) => {
            // A lock a gone process left is removed on the proof the commit service acts on, so a merge repairs what a commit
            //  repairs (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`, finding 3). A lock that proof does
            //  not cover (it holds content, it stands behind a service's marker, a process has it open) stays where it is.
            let outcome: Unheld = remove_if_unowned(
                &SYSTEM,
                git_dir.join("index").as_path(),
                &the_bounded_holder_scan_where_only_a_writer_counts,
            );
            let gone: bool = matches!(outcome, Unheld::Removed(_))
                || (matches!(outcome, Unheld::Changed)
                    && std::fs::symlink_metadata(git_dir.join("index.lock").as_path()).is_err());
            if !gone {
                why = Some(WhyTheMergeIsSaved::NotTheCommandsToClear);
            }
        }
    }
    return why;
}

/// What:
///  Write the intent record,
/// then look at `index.lock` and say whether this command may apply the merge now.
/// Why:
///   A record written first is what a later command reads when this one is killed,
/// and a lock another program holds is answered by a save rather than a wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheRecordAndLookAtTheIndex({ session, plan }): Promise<TheRecordAndTheLockLook>; // throws Bail
/// ```
pub(crate) fn write_the_record_and_look_at_the_index(
    session: &Session,
    plan: &Plan<'_>,
) -> Result<TheRecordAndTheLockLook, Bail> {
    let (git_dir, root): (&Path, &Path) = (plan.git_dir, plan.root);
    let (old_oid, new_oid): (&str, &str) = (plan.old_oid, plan.new_oid);
    let target_ref: Option<String> = {
        let named: GitOutput = session.run(&["symbolic-ref", "--quiet", "HEAD"])?;
        if named.succeeded() {
            Some(String::from_utf8_lossy(&named.stdout).trim().to_owned())
        } else {
            None
        }
    };
    let transaction_id: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(Bail::from(error.0)),
    };
    let owner = match current_transaction_owner(transaction_id.as_str(), now_iso().as_str()) {
        Ok(found) => found,
        Err(error) => return Err(Bail::from(error.to_string())),
    };
    let intent: MergeIntent = MergeIntent {
        owner,
        repository_root: root.to_path_buf(),
        target_ref,
        old_oid: String::from(old_oid),
        new_oid: String::from(new_oid),
        side_ref: None,
        carried: plan.carried.cloned(),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    // One merge installs in a worktree at a time: the mark is taken before the record is written, so a merge that
    //  meets a live mark writes nothing and lets its caller save it beside the checkout.
    let guard: InstallGuard = match take_install_guard(git_dir, &intent.owner) {
        Ok(TakeOutcome::Took(taken)) => taken,
        Ok(TakeOutcome::HeldBy(holder_pid)) => {
            return Ok(TheRecordAndTheLockLook {
                transaction_id: String::new(),
                intent,
                record: PathBuf::new(),
                not_now: None,
                guard: None,
                installing_elsewhere: Some(holder_pid),
            });
        }
        Err(error) => {
            if let Some(capture) = plan.carried {
                let _dropped = drop_capture_ref(&session.context, git_dir, root, capture, None);
            }
            return Err(Bail::from(format!(
                "the mark of this merge's install could not be taken: {error}"
            )));
        }
    };
    let record: PathBuf = match write_merge_intent(git_dir, &intent) {
        Ok(written) => written,
        Err(error) => {
            // A capture whose record could not be written names nothing a later command would settle, so it goes; a capture whose
            //  ref stays names itself in the refusal, because nothing else does.
            let kept: String = match plan.carried {
                Some(capture)
                    if !drop_capture_ref(&session.context, git_dir, root, capture, None) =>
                {
                    match capture.reference.as_deref() {
                        Some(kept) => format!(
                            ", and the keep of your edits is still on {quoted_kept}, which nothing removes: `git update-ref -d {operand_kept}` deletes it",
                            quoted_kept =
                                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(kept.as_bytes()),
                            operand_kept =
                                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                                    kept.as_bytes()
                                )
                        ),
                        None => String::new(),
                    }
                }
                _ => String::new(),
            };
            return Err(Bail::from(format!(
                "the merge record could not be written: {error}{kept}"
            )));
        }
    };
    // The bytes the person's paths hold are objects on a ref of their own now, and the record names them; nothing of the
    //  checkout has changed yet, which is the instant a kill leaves the command exactly as it was.
    reach_phase(Phase::MergeCarried)?;
    reach_phase(Phase::MergeIntent)?;
    // What: why the checkout is not written now, from Git's index lock.
    // Why:  the record is written first, so a merge that saves itself leaves the next command the work of finishing this merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = whyTheCheckoutIsNotWrittenNow(gitDir);
    // ```
    let why: Option<WhyTheMergeIsSaved> = why_the_checkout_is_not_written_now(git_dir);
    return Ok(TheRecordAndTheLockLook {
        transaction_id,
        intent,
        record,
        not_now: why,
        guard: Some(guard),
        installing_elsewhere: None,
    });
}

/// What:
///  Reach a marker phase,
/// failing the invocation when the marker variable is malformed.
/// Why:
///   The crash controls arm a phase by environment;
/// a malformed value must not be ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reachTransactionPhase({ phase });
/// ```
pub fn reach_phase(phase: Phase) -> Result<(), Bail> {
    return match reach_transaction_phase(phase, None) {
        Ok(()) => Ok(()),
        Err(error) => Err(refused(
            2,
            format!("monochromatic-git-policy-cli: {error}\n"),
        )),
    };
}
