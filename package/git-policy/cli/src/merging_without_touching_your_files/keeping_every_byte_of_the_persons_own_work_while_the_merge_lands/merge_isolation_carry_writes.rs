//! What:
//!  What a carry writes:
//!  the index records of a batch,
//!  one file's bytes through a private name and a rename,
//!  a symbolic link,
//!  and the bounded wait for `index.lock` that begins the batch.
//!  What one step's index entry and worktree file become is `merge_isolation_carry_write_forms.rs`'s.
//!  Which step of a carry a batch is and the markers it reaches are `merge_isolation_carry_write_batches.rs`,
//!  and the failure that stops a write with the words it leaves are `merge_isolation_carry_write_failures.rs`.
//! Why:
//!   Every write of one step lands as one step of the file system or of the index,
//!  so a kill leaves either what was there or the whole result;
//!  the judgements that decide a step are `merge_isolation_carry_apply.rs`,
//!  which is at its code-line limit,
//!  and the placing of one file,
//!  which refuses to replace what it did not judge,
//!  is `merge_isolation_carry_place.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await writeSteps({ context, root, gitDir, steps, out }); // one update-index call, then one file at a time
//! ```

use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_place::{
    SetAsides,
    place_file_awaiting,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_place_judgement::{
    JudgedFile,
    Placed,
    is_still_the_judged_entry,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::run_bytes_awaiting;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_batches::Batch;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;
/// The words a write that stopped leaves about the copy it kept.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::{
    commands_that_end_the_copy,
    failure_detail,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_forms::{
    FileWrite,
    IndexWrite,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::worktree_path;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The mode an `update-index --index-info` record gives a path it removes.
const REMOVAL_MODE: &str = "0";

/// What the index entry must still hold when a restore writes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum IndexExpectation {
    /// No check.
    Any,
    /// The entry must still name this mode and object.
    Entry(String, String),
    /// The index must still hold no entry at the path.
    Absent,
}

/// One path's writes and what the report says of it.
#[derive(Clone)]
pub(crate) struct Step {
    /// The path the step writes,
    /// from the top of the worktree.
    pub(crate) path: Vec<u8>,
    /// What its index entry becomes.
    pub(crate) index: IndexWrite,
    /// What its worktree file becomes.
    pub(crate) worktree: FileWrite,
    /// What stood at its worktree path when the step was judged,
    /// which the write checks before it replaces anything.
    pub(crate) judged: JudgedFile,
    /// Whether the bytes this step would write stay beside the path instead,
    /// because nothing proves the file standing there is Git's own write.
    pub(crate) keep_the_planned_bytes: bool,
    /// What the index entry must still hold before a restore writes it.
    pub(crate) expected_index: IndexExpectation,
}

/// Which wait for the index lock a step makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockWait = 'before-the-apply' | 'while-finishing';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum LockWait {
    /// The merge's own apply is about to run,
    /// so the wait's words are the merge's own and a dead owner's lock is cleared.
    BeforeTheApply,
    /// A merge that is being finished,
    /// where nothing is written when the lock stays held and the next command tries again.
    WhileFinishing,
}

/// What:
///  The index records that write these entries and remove these paths.
/// Why:
///  One `update-index` call writes every entry,
/// so the index moves between two states in one step and a kill cannot leave half of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexRecords(steps: Step[], width: number): Uint8Array;
/// ```
fn index_records(
    steps: &[Step],
    width: usize,
) -> Vec<u8> {
    let mut records: Vec<u8> = Vec::new();
    for step in steps {
        match &step.index {
            IndexWrite::Leave => continue,
            IndexWrite::Entry(mode, oid) => {
                records.extend_from_slice(format!("{mode} {oid}\t").as_bytes())
            }
            IndexWrite::Remove => records
                .extend_from_slice(format!("{REMOVAL_MODE} {}\t", "0".repeat(width)).as_bytes()),
        }
        records.extend_from_slice(step.path.as_slice());
        records.push(0);
    }
    return records;
}

/// The width of the object name these steps write,
/// from the first step that writes one.
/// Why:
///   A removal record repeats an all-zero object name of the same width,
///  and only an entry's own name knows what that width is.
fn entry_width(step: &Step) -> Option<usize> {
    return match &step.index {
        IndexWrite::Entry(_, oid) => Some(oid.len()),
        IndexWrite::Remove | IndexWrite::Leave => None,
    };
}
/// What:
///  Reach one test marker,
/// or refuse the step when the marker variable is malformed.
/// Why:
///   The write step is the only place the instant between its parts exists,
/// so the marker is reached from inside it.
fn reach_mark(
    phase: Phase,
    occurrence: Option<u64>,
) -> Result<(), CarryFailure> {
    return match crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase(phase, occurrence) {
        Ok(()) => Ok(()),
        Err(error) => Err(CarryFailure::Failed(format!("{error}"))),
    };
}
/// What:
///  Refuse the whole step when any path it is about to write holds something other than what it judged.
/// Why:
///   The index records and the files are separate steps,
///  and a file saved between the judgement and the first of them
///  would be replaced by the branch's content with no notice;
///  reading every identity first means the step writes nothing at all when any path has moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const step of steps) if (!isStillTheJudgedEntry(root, step.path, step.judged)) throw { kind: 'changed', path: step.path };
/// ```
fn every_path_is_the_one_judged(
    root: &Path,
    steps: &[Step],
) -> Result<(), CarryFailure> {
    for step in steps {
        // A step whose worktree write is nothing takes nothing away, so its path is not checked and cannot stop the step.
        if matches!(step.worktree, FileWrite::Leave) {
            continue;
        }
        if !is_still_the_judged_entry(root, step.path.as_slice(), &step.judged) {
            return Err(CarryFailure::Changed(step.path.clone()));
        }
    }
    return Ok(());
}

/// What:
///  Write every planned entry and file,
/// after a bounded wait for `index.lock`.
/// Why:
///   The index is the one thing two commands cannot write at once,
/// so the wait is named and bounded
///  (`MERGE_LOCK_CEILING`,
/// one minute,
/// `wait_ceilings.rs`,
/// which states the measurement it is five times and why a lock held longer is left to the next command),
///  and a lock
///  that outlasts it leaves everything as it was.
///  A lock a process that no longer runs left is cleared first on the commit service's proof of disuse,
/// exactly as the steps that write a merge from its record clear one,
/// so the line this path prints about such a lock is one it keeps
///  (`may_install`,
/// `merge_isolation_recovery_index_lock.rs`).
///  Both Git starts are awaited,
///  because a start enters the runtime and is refused from inside it.
///  A clear checks every worktree path before its index records go,
/// and every batch takes each path aside under a private name
///  before its own bytes are replaced,
/// so a file saved in either window is kept,
///  and the private name of a file a program can still write into is kept and said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeStepsAwaiting({ context, root, gitDir, steps, batch, out }): Promise<StepResult>;
/// ```
pub(crate) async fn write_steps_awaiting<W: std::io::Write + ?Sized>(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    steps: &[Step],
    transaction_id: &str,
    wait: LockWait,
    batch: Batch,
    out: &mut W,
) -> Result<StepResult, CarryFailure> {
    let waited = match wait {
        // The merge's own apply never waits for another program's command: one look names the dead owner whose lock it clears,
        //  and a live one ends the step so the merge is saved for a later finish instead (a cross-vendor audit of alpha.12).
        LockWait::BeforeTheApply => {
            crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::look_at_the_index_before_a_merge(
                git_dir.join("index").as_path(),
                out,
            )
        }
        LockWait::WhileFinishing => {
            crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_while_finishing_a_merge(
                git_dir.join("index").as_path(),
                out,
            )
        }
    };
    if !crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::may_install(git_dir, waited, out) {
        return Err(CarryFailure::IndexHeld(
            git_dir.join("index.lock").display().to_string(),
        ));
    }
    if batch.stops_when_a_path_moved() {
        every_path_is_the_one_judged(root, steps)?;
    }
    let mut effective: Vec<Step> = steps.to_vec();
    let mut index_left: Vec<Vec<u8>> = Vec::new();
    if batch == Batch::Restore {
        for step in &mut effective {
            let matches: bool = match &step.expected_index {
                IndexExpectation::Any => continue,
                IndexExpectation::Entry(mode, oid) => {
                    let current = crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::index_entry_awaiting(context, root, step.path.as_slice())
                        .await
                        .map_err(CarryFailure::Failed)?;
                    current.as_ref().is_some_and(|(found_mode, found_oid)| {
                        return found_mode == mode && found_oid == oid;
                    })
                }
                IndexExpectation::Absent => {
                    let current = crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::index_entry_awaiting(context, root, step.path.as_slice())
                        .await
                        .map_err(CarryFailure::Failed)?;
                    current.is_none()
                }
            };
            if !matches {
                index_left.push(step.path.clone());
                step.index = IndexWrite::Leave;
                step.worktree = FileWrite::Leave;
            }
        }
    }
    let width: usize = effective.iter().find_map(entry_width).unwrap_or(40);
    let records: Vec<u8> = index_records(effective.as_slice(), width);
    if !records.is_empty() {
        let arguments: Vec<OsString> = vec![
            OsString::from("update-index"),
            OsString::from("-z"),
            OsString::from("--index-info"),
        ];
        let written: GitOutput =
            run_bytes_awaiting(context, root, arguments.as_slice(), Some(records))
                .await
                .map_err(CarryFailure::Failed)?;
        if !written.succeeded() {
            let detail: String = written.error_text();
            if detail.contains("index.lock") {
                return Err(CarryFailure::IndexHeld(detail));
            }
            return Err(CarryFailure::Failed(detail));
        }
    }
    if let Some(marks) = batch.marks() {
        reach_mark(marks.index, None)?;
    }
    if batch == Batch::Restore {
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("merge-put-back-index-written");
    }
    let mut wrote_a_file: bool = false;
    let mut written: u64 = 0;
    let mut changed: Vec<Vec<u8>> = index_left;
    for step in &effective {
        if !matches!(step.worktree, FileWrite::Leave) {
            wrote_a_file = true;
        }
        let path: String = String::from_utf8_lossy(step.path.as_slice()).into_owned();
        let location: PathBuf = worktree_path(root, step.path.as_slice());
        // The private names this one path's write may not remove, because a program could still write into them.
        //  A deletion keeps such a name too, which is why the notice below says the write happened and not that a file was
        //  replaced.
        let mut held: Vec<PathBuf> = Vec::new();
        // The private names this write leaves because nothing proves they are Git's own entries, which stay beside the path.
        let mut unproven: Vec<PathBuf> = Vec::new();
        let mut set_asides: SetAsides<'_> = SetAsides {
            held_open: &mut held,
            unproven: &mut unproven,
            keep_the_planned_bytes: step.keep_the_planned_bytes,
        };
        let placed: Placed = match place_file_awaiting(
            context,
            root,
            step.path.as_slice(),
            &step.judged,
            &step.worktree,
            transaction_id,
            &mut set_asides,
        )
        .await
        {
            Ok(found) => found,
            Err(failure) => {
                let _ = out.write_all(
                    format!(
                        "monochromatic-git-policy-cli: {path} could not be written ({}); the bytes this merge carries are kept, and the next \
                         git command in this worktree finishes carrying them.\n",
                        failure_detail(&failure)
                    )
                    .as_bytes(),
                );
                return Err(failure);
            }
        };
        for aside in &held {
            // The copy is recorded, so a later command ends it even when no merge touches this path again.
            keep_the_copy(git_dir, location.as_path(), aside.as_path());
            let _ = out.write_all(
                format!(
                    "monochromatic-git-policy-cli: {path} was written, and the file it held before this merge took it can still be written \
                     by a program that opened it, so it is kept at {}; nothing of the person's was removed. {}, and a later command \
                     removes the copy by itself once {path} holds its bytes again.\n",
                    aside.display(),
                    commands_that_end_the_copy(aside.as_path(), step.path.as_slice())
                )
                .as_bytes(),
            );
        }
        for aside in &unproven {
            // The copy is recorded, so a later command ends it even when no merge touches this path again.
            keep_the_copy(git_dir, location.as_path(), aside.as_path());
            let _ = out.write_all(
                format!(
                    "monochromatic-git-policy-cli: {path} holds bytes nothing proves are the ones Git's update wrote, so this merge \
                     wrote nothing there and left the file as it is; the bytes this merge carries for it are kept at {}, and nothing of \
                     the person's was removed. {}, and a later command removes the copy by itself once {path} holds its bytes again.\n",
                    aside.display(),
                    commands_that_end_the_copy(aside.as_path(), step.path.as_slice())
                )
                .as_bytes(),
            );
        }
        match placed {
            Placed::Written | Placed::Nothing => {}
            Placed::Changed {
                kept,
            } => {
                if let Some(waits) = kept {
                    // The copy holds bytes the merge never had, so it is recorded and named, and a later command ends it.
                    keep_the_copy(git_dir, location.as_path(), waits.as_path());
                    let _ = out.write_all(
                        format!(
                            "monochromatic-git-policy-cli: {path} was written again while this merge ran, and the file it held before that is \
                             kept at {}; nothing was removed. {}, and a later command removes the copy by itself once {path} holds its \
                             bytes again.\n",
                            waits.display(),
                            commands_that_end_the_copy(waits.as_path(), step.path.as_slice())
                        )
                        .as_bytes(),
                    );
                }
                changed.push(step.path.clone());
            }
        }
        if !matches!(step.worktree, FileWrite::Leave) {
            written += 1;
            if let Some(marks) = batch.marks() {
                reach_mark(marks.file, Some(written))?;
            }
        }
    }
    // A file this step wrote carries a new modification time and size, and Git compares those with the index's record of the
    //  file before it updates a path (`read-tree` refuses an entry that is not up to date). The refresh re-reads the record for
    //  every entry whose content still hashes to what the index says, so the next step reads the checkout as it is.
    if wrote_a_file {
        let arguments: Vec<OsString> = vec![
            OsString::from("update-index"),
            OsString::from("-q"),
            OsString::from("--refresh"),
        ];
        let refreshed: GitOutput = run_bytes_awaiting(context, root, arguments.as_slice(), None)
            .await
            .map_err(CarryFailure::Failed)?;
        if !refreshed.succeeded() && refreshed.code != Some(1) {
            return Err(CarryFailure::Failed(refreshed.error_text()));
        }
    }
    return Ok(StepResult {
        changed,
    });
}

/// What one step of writes came to,
/// beside the paths it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepResult = { changed: Uint8Array[] };
/// ```
pub(crate) struct StepResult {
    /// The paths another write took,
    /// whose bytes are the person's and were left alone.
    pub(crate) changed: Vec<Vec<u8>>,
}

/// The words of a kept copy's commands.
#[cfg(test)]
#[path = "merge_isolation_carry_writes_tests.rs"]
mod tests;
