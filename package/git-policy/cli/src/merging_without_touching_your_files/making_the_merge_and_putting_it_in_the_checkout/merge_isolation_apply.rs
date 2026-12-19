//! What:
//!  The writing half of an isolated merge:
//! the clear of the person's paths,
//! Git's own two-way update that puts the merge in the checkout,
//! the carry of their work after it,
//! and the report the command ends with.
//! Why:
//!  `merge_isolation.rs` decides and loops over rounds,
//! and one round is `merge_isolation_round.rs`;
//! the steps that move the checkout are a file of their own that they import and that imports nothing from them.
//!  The record written before any byte changes,
//! the look at `index.lock`,
//! the merge commit and the lines that name the files the word pass merged are files of their own as well,
//! so each file here stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await apply(input, session, plan); // merge --ff-only, then the carry
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The refusal findings.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::failure_text;
/// The words a merge that could not be finished now prints,
/// which its own file holds so this one stays inside the code-line limit.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::{
    WhyTheMergeIsSaved,
    a_refused_cleanup,
};
/// The carry of a merge that landed,
/// its lines,
/// and what a branch that moved under it does about them.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_apply_moved::{
    CarryEnding,
    carry_and_settle,
};
/// What a merge wrote before any byte of the checkout changed,
/// and the marker phase a crash control arms.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_record::{
    TheRecordAndTheLockLook,
    daily_update_lock_path,
    reach_phase,
    write_the_record_and_look_at_the_index,
};
/// The save of a merge that met the index lock for a later command,
/// kept in a file of its own so this one stays inside the code-line limit.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_apply_save::{
    WhatHeldTheCheckout,
    save_behind_an_open_merge,
    save_for_a_later_finish,
};
/// What the start of the apply does when another live merge holds this worktree's install mark.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_apply_before_writing::another_installs_or_the_record;
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_apply_stops::{
    a_clear_that_met_newer_bytes,
    the_end_of_a_failed_step,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_apply_clear_and_restore::clear;
/// What Git's own update left at each path,
/// and the read of it.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::{
    LandedFile,
    landed_of,
    write_landed_record,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::changes_between;
/// The person's own work in the paths the merge changes:
/// the clear before Git's update,
/// the carry after it,
/// and the ref that keeps their bytes.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::drop_capture_ref;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_writes::LockWait;
/// The raw differences between the two commits of the merge.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The intent record,
/// and its removing once the merge has ended.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    remove_merge_intent,
};
/// Recovery of records.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    IsolatedMergeInput,
    Plan,
    TAG,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// The marker phases a crash control arms.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
/// Where Git's words about the wrapper's own fast-forward go now that the run carries no `--quiet`.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_streams;
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Record the intent,
/// let Git move the checkout to the merge commit,
/// and report.
/// Why:
///   Git's fast-forward is the two-way update that keeps every other staged entry and unstaged change,
/// refuses an untracked file in the way,
/// and moves the branch only after the checkout is updated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function apply({ session, shape, locations, commits }): Promise<IsolatedMerge>;
/// ```
pub fn apply(
    input: &IsolatedMergeInput<'_>,
    session: &Session,
    plan: &Plan<'_>,
) -> Result<IsolatedMerge, Bail> {
    let (git_dir, root): (&Path, &Path) = (plan.git_dir, plan.root);
    let (old_oid, new_oid): (&str, &str) = (plan.old_oid, plan.new_oid);
    let shape: &MergeShape = plan.shape;
    let reference: String = shape.reference.to_string_lossy().into_owned();
    // The record names the person's own bytes and the branch this merge is made on, and it is written before any byte of the
    //  checkout changes; the look at the lock then decides whether that record is what a later command finishes or what this
    //  command does now.
    let recorded: TheRecordAndTheLockLook = write_the_record_and_look_at_the_index(session, plan)?;
    let under_guard: TheRecordAndTheLockLook =
        another_installs_or_the_record(recorded, session, plan, reference.as_str())?;
    let (transaction_id, intent, record, not_now): (
        String,
        MergeIntent,
        PathBuf,
        Option<WhyTheMergeIsSaved>,
    ) = (
        under_guard.transaction_id,
        under_guard.intent,
        under_guard.record,
        under_guard.not_now,
    );
    let _guard = under_guard.guard;
    if let Some(reason) = not_now {
        // The owner's answer for a live foreign `index.lock` (`SPEC.md`, "Merges and commits never fail"): the merge saves its
        //  result on a side ref, exits 0, and the next command finishes the checkout when the lock is free.
        // Nothing of the clear has run at this instant, so the files hold the person's own bytes where they were.
        // What: the daily update's run lock path, named only when that lock was the reason.
        // Why:  the line names the lock that held the checkout and is no `index.lock`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dailyUpdateLock = dailyUpdateLockPath(root);
        // ```
        let daily_update_lock: PathBuf = daily_update_lock_path(root);
        // What: what held the checkout, worded for the line the save prints.
        // Why:  the daily update lock and an index lock are different files and different ways out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = reason.kind === 'the-daily-update-holds-its-run-lock' ? { kind: 'the-daily-update-lock', lock: dailyUpdateLock, pid: reason.pid } : { kind: 'the-index-lock', why: reason };
        // ```
        let held: WhatHeldTheCheckout<'_> = match &reason {
            WhyTheMergeIsSaved::TheDailyUpdateHoldsItsRunLock(pid) => {
                WhatHeldTheCheckout::TheDailyUpdateLock {
                    lock: daily_update_lock.as_path(),
                    pid: *pid,
                }
            }
            _ => WhatHeldTheCheckout::TheIndexLock(&reason),
        };
        return save_for_a_later_finish(
            session,
            plan,
            &intent,
            record.as_path(),
            reference.as_str(),
            held,
            false,
        );
    }
    // The merge another command left open outlasted this merge's wait for it, so this merge's result is finished beside the
    //  checkout: saved on a side ref where a save comes.
    if let Some(open) = plan.an_open_merge {
        return save_behind_an_open_merge(
            session,
            plan,
            &intent,
            record.as_path(),
            reference.as_str(),
            open,
        );
    }
    let place: RecoveryPlace = RecoveryPlace::settling(&session.context, git_dir, root);
    let changes: Vec<Change> = if plan.carried.is_some() {
        match changes_between(&session.context, root, old_oid, new_oid) {
            Ok(found) => found,
            Err(reason) => {
                return the_end_of_a_failed_step(
                    session,
                    plan,
                    &intent,
                    record.as_path(),
                    reference.as_str(),
                    reason.as_str(),
                    false,
                    false,
                    2,
                    b"",
                );
            }
        }
    } else {
        Vec::new()
    };
    // Git's two-way update refuses a path that holds anything but the branch's content, so the person's paths are put back to
    //  the branch before it runs. Their bytes are the objects the record names, so nothing of theirs is lost by it; a path written
    //  after the capture stops the clear with nothing written, and the round is made again on the newer bytes.
    if let Some(capture) = plan.carried
        && let Err(failure) = clear(
            &session.context,
            root,
            git_dir,
            changes.as_slice(),
            capture,
            transaction_id.as_str(),
            LockWait::BeforeTheApply,
            &mut std::io::stderr(),
        )
    {
        // A path holding bytes newer than the capture is the person's, so the clear wrote nothing to it, the capture goes back
        //  where it can, and the merge is made again on what the file holds now instead of being refused for a save.
        if matches!(failure, CarryFailure::Foreign(_) | CarryFailure::Changed(_)) {
            return Err(a_clear_that_met_newer_bytes(
                &place,
                record.as_path(),
                &intent,
                reference.as_str(),
                &failure,
            ));
        }
        // A lock another program took after the look means nothing of the clear was written, so the merge is saved for a later
        //  finish rather than made to wait, refused, or tried again in a round that would meet the same lock.
        if matches!(failure, CarryFailure::IndexHeld(_)) {
            return save_for_a_later_finish(
                session,
                plan,
                &intent,
                record.as_path(),
                reference.as_str(),
                WhatHeldTheCheckout::TheIndexLock(&WhyTheMergeIsSaved::AnotherProgramTookIt),
                false,
            );
        }
        let detail: String = failure_text(&failure);
        return the_end_of_a_failed_step(
            session,
            plan,
            &intent,
            record.as_path(),
            reference.as_str(),
            detail.as_str(),
            false,
            false,
            2,
            b"",
        );
    }
    if plan.carried.is_some() {
        reach_phase(Phase::MergeCleared)?;
    }
    let mut overlay: Vec<(OsString, OsString)> = input.overlay.to_vec();
    overlay.push((
        OsString::from("GIT_REFLOG_ACTION"),
        OsString::from(format!("merge {reference}")),
    ));
    let mover: Session = Session {
        context: GitContext {
            overlay,
            ..session.context.clone()
        },
    };
    // A start failure is handled like a refusal: the record settles whatever Git began.
    let moved: GitOutput = match mover.run(&["merge", "--ff-only", "--no-edit", new_oid]) {
        Ok(output) => output,
        Err(reason) => GitOutput {
            code: None,
            stdout: Vec::new(),
            stderr: reason.into_bytes(),
        },
    };
    if !moved.succeeded() {
        let detail: String = moved.error_text();
        let lock_taken: bool = detail.contains("index.lock");
        return the_end_of_a_failed_step(
            session,
            plan,
            &intent,
            record.as_path(),
            reference.as_str(),
            detail.as_str(),
            lock_taken,
            // This step runs after the clear, so with a capture the paths the merge changes were put back to the branch.
            plan.carried.is_some(),
            moved.code.unwrap_or(2),
            moved.stderr.as_slice(),
        );
    }
    // The file the file system hands out at every path Git just wrote, read before the marker a control pauses at: a save that
    //  arrives afterwards is a different entry, so the carry after the merge never replaces it with the person's older layer.
    let mut written_paths: Vec<Vec<u8>> = Vec::with_capacity(changes.len());
    for change in &changes {
        written_paths.push(change.path.clone());
    }
    let landed_paths: Vec<LandedFile> = landed_of(root, written_paths.as_slice());
    let landed: &[LandedFile] = landed_paths.as_slice();
    // What Git wrote is recorded beside the merge's record, so a command that is killed from here to the end of the carry
    //  reads the same entries this command read, and a save that arrives after the kill is never read as the merge's own file.
    write_landed_record(git_dir, transaction_id.as_str(), landed);
    reach_phase(Phase::MergeApplied)?;
    // The merge's own paths hold the merge now, and the person's two layers are merged with it: an edit away from the merge's
    //  lines comes back where it was, a staged edit stays staged, and an edit of the merge's own lines keeps both sides between
    //  markers. A carry that cannot write the index says where the bytes are and exits 0, and the next command finishes it.
    let mut report_stderr: String = String::new();
    let mut carry_finished: bool = true;
    if plan.carried.is_some() {
        let ending: CarryEnding = carry_and_settle(
            session,
            plan,
            reference.as_str(),
            &intent,
            changes.as_slice(),
            landed,
            transaction_id.as_str(),
        );
        report_stderr.push_str(ending.lines.as_str());
        carry_finished = ending.finished;
        if carry_finished {
            reach_phase(Phase::MergeCarriedBack)?;
        }
    }
    if carry_finished {
        // The record's carry has ended, and that is written beside the record before the capture's ref is decided: a kill
        //  between the two steps then leaves a record whose next settle needs nothing from the objects and drops a ref that is
        //  dropped already or still there (`merge_isolation_journal.rs`, `mark_carry_finished`).
        let finish_recorded: bool = match plan.carried {
            Some(_) => {
                match crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::mark_carry_finished(record.as_path()) {
                    Ok(()) => true,
                    Err(error) => {
                        debug(TAG, format!("the finish of the merge's carried work could not be recorded: {error}").as_str());
                        false
                    }
                }
            }
            None => true,
        };
        // The record was the last thing that named the capture, so its bytes are in the checkout and the ref goes first: a
        //  deletion another command's lock blocked keeps the record, and the next command's recovery retries it instead of the
        //  name being left for a person to clean up (a cross-vendor audit of alpha.12). A finish that could not be recorded
        //  keeps both, so the next command does both again rather than dropping the name this one could not vouch for.
        let gone: bool = match plan.carried {
            Some(capture) if finish_recorded => drop_capture_ref(
                &session.context,
                git_dir,
                root,
                capture,
                Some(record.as_path()),
            ),
            Some(_) => false,
            None => true,
        };
        if gone {
            if let Err(error) = remove_merge_intent(record.as_path()) {
                debug(
                    TAG,
                    format!("the merge record could not be removed: {error}").as_str(),
                );
            }
        } else {
            report_stderr.push_str(a_refused_cleanup(record.as_path()).as_str());
        }
    }
    // The fast-forward carries no `--quiet`, and what Git says of it ("Updating a..b", "Fast-forward", its diffstat) is about
    //  the wrapper's own step, not about the merge the person asked for. The person's streams carry exactly what native Git's
    //  merge prints (the wrapper's lines below), so what Git wrote to standard output about the step is kept in the journal. What
    //  it wrote to standard error (a warning) still reaches the person, as it did before the option was dropped.
    record_streams(
        &["merge", "--ff-only", "--no-edit", new_oid],
        &moved.stdout,
        &[],
    );
    let mut stdout: String = String::new();
    if !shape.quiet {
        // What: the summary native Git prints, `Fast-forward` for a saved fast-forward and the merge strategy's line otherwise.
        // Why:  a fast-forward saved while the daily update ran is applied here without a merge commit, and its line must say so.
        if plan.fast_forward {
            stdout.push_str("Fast-forward\n");
        } else {
            stdout.push_str("Merge made by the 'ort' strategy.\n");
        }
        if shape.stat.unwrap_or(plan.config.stat)
            && let Ok(stat) = session.run(&["diff", "--stat", "--summary", old_oid, new_oid])
        {
            stdout.push_str(String::from_utf8_lossy(&stat.stdout).as_ref());
        }
    }
    let mut stderr: String = String::from_utf8_lossy(&moved.stderr).into_owned();
    stderr.push_str(report_stderr.as_str());
    return Ok(IsolatedMerge::Finished {
        code: 0,
        stdout,
        stderr,
    });
}

/// Apply controls stay out of the release executable.
#[cfg(test)]
#[path = "merge_isolation_apply_tests.rs"]
mod tests;
