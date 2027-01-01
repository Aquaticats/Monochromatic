//! What:
//!  The intent records a recovery walks:
//!  the records of the merges whose process died,
//!  and the settling of each one nobody owns any more.
//! Why:
//!  A record's owner decides whether it is settled at all,
//! and a probe the account may not make reads as alive,
//!  so recovery never touches a merge that may be live;
//! the walk has a file of its own because that decision,
//! the settles it drives and the lines it writes are not the decision about one record's state
//! (`merge_isolation_recovery.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcomes = await recoverInterruptedMerges({ place, gitDir, stderr });
//! ```

/// The mark of an install whose merge is gone,
/// which recovery clears before the records are walked.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    InstallGuard,
    a_dead_install_guard,
    clear_install_guard,
    dead_install_guard_owner,
    install_guard_holder,
    the_mark_for_a_settle,
};
/// The one job of the blocking pool that reads the records,
/// so a disk that makes a read wait holds no worker of the runtime
/// (`doc/planning/git-policy-cli-full-tokio.md`,
/// "Blocking files,
/// fsync and the runtime's own shutdown").
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// What:
///  The reader that opens a record as a plain file,
///  and the bound it reads to.
/// Why:
///  Opening a pipe for reading waits for a writer that may never come,
///  and this folder's first read runs on the start of every wrapped command,
///  so a pipe at a record's name would hold every command with nothing said (`SPEC.md`,
///  "Every file this wrapper reads from its own record folders is opened as a plain file").
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::owner_liveness;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_claim::claim_or_leave_to_its_finisher;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    list_merge_intents,
    parse_merge_intent,
    waiting_marker,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies_decisions_sweep::sweep_kept_copies_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_settle_awaiting::settle_failed_merge_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records_saved_twice::without_the_records_a_saved_record_replaced;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_notice::recovery_notice;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryAction,
    MergeRecoveryOutcome,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::merge_key_of_a_record;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::OwnerLiveness;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The refusal of a merge record this command cannot read,
///  with the way a person ends it.
/// Why:
///  The first read of this folder runs on the start of every wrapped command in the worktree
///  (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/first_step_of_a_command.rs`),
///  so a name no read passes stops every command in that repository;
///  a line that named the file and no way out left the person holding a repository nothing of it could enter.
///  That is the one thing this package's diagnostics never do:
///  each names what failed,
///  what it found and every way out
///  (`AGENTS.md`,
///  rule `DGT`).
///  Nothing was changed when this answers,
///  because every record is read before any merge is settled,
///  so the line may say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRecordThisCommandCannotRead(record: string, error: Error): Error { const waysForward = error.kind === 'invalid' ? '... remove it, and run the command again.' : '... read that file, or remove it ... and run the command again.'; return new Error(`${readingFailed(record, error)}. Nothing was changed. ${waysForward}`); }
/// ```
fn a_record_this_command_cannot_read(
    record: &Path,
    error: &std::io::Error,
) -> RecoveryError {
    // What: the way out, chosen by what the read found: a name that is no record of this program's, or a file that is one
    //  and could not be read.
    // Why:  a pipe and an oversized file are removed; a file this account may not read is made readable,
    //  and only a name that holds no running merge's record may be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waysForward = notAPlainFile(error) ? 'This program writes every merge record as a small plain file, so nothing at that name is a record of a merge: remove it, and run the command again.' : 'Ways forward: read that file, or remove it if no merge is running in this worktree, and run the command again.';
    // ```
    let ways_forward: &str = match error.kind() {
        std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData => {
            "This program writes every merge record as a small plain file, so nothing at that name is a record of a merge: \
             remove it, and run the command again."
        }
        _ => {
            "Ways forward: read that file, or remove it if no merge is running in this worktree, and run the command again."
        }
    };
    // What: the refusal, whose first clause names the file and what the operating system answered.
    // Why:  a person met the line once per command and needs the file and the step in the same sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Error(`${ioFailure('reading', record, error)}. Nothing was changed. ${waysForward}`);
    // ```
    return RecoveryError(format!(
        "{}. Nothing was changed. {ways_forward}",
        io_failure("reading", record, error)
    ));
}

/// What:
///  Whether the worktree's Git directory holds an intent record that recovery must look at:
/// one whose owner is dead,
/// or one that cannot be read.
/// Why:
///   The common case needs one failed directory read and no lock.
///  A record of a merge that still runs is not recovered,
/// so a nested command does not touch its ancestor's merge.
///  A mark whose merge was killed before it wrote its record is the one state a record walk would never look at,
///  and every command would wait its ceiling for a merge that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await listMergeIntents(gitDir)).some((record) => !isLive(record)) || await aDeadInstallGuard(gitDir)
/// ```
pub fn merge_intents_to_recover(git_dir: &Path) -> Result<bool, RecoveryError> {
    if a_dead_install_guard(git_dir)? {
        return Ok(true);
    }
    for record in list_merge_intents(git_dir)? {
        let bytes: Vec<u8> = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(a_record_this_command_cannot_read(record.as_path(), &error)),
        };
        let Some(intent) = parse_merge_intent(bytes.as_slice()) else {
            return Ok(true);
        };
        if owner_liveness(&intent, record.as_path())? == OwnerLiveness::Dead {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Whether any record the recovery read is one whose owner is gone.
/// Why:
///  Only such a record is settled,
///  so a command that reads none takes no mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aDeadOwnersRecordIsAmong = (planned) => planned.some(([, , liveness]) => liveness === 'dead');
/// ```
fn a_dead_owners_record_is_among(planned: &[(PathBuf, MergeIntent, OwnerLiveness)]) -> bool {
    for (_, _, liveness) in planned {
        if *liveness == OwnerLiveness::Dead {
            return true;
        }
    }
    return false;
}

/// What:
///  What one record's recovery answers,
///  from the record and what was done with it.
/// Why:
///  A record settled and one removed unsettled answer in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theOutcomeOf = (record, intent, action) => ({ record, action, ...intent });
/// ```
fn the_outcome_of(
    record: PathBuf,
    intent: &MergeIntent,
    action: MergeRecoveryAction,
) -> MergeRecoveryOutcome {
    return MergeRecoveryOutcome {
        record,
        action,
        target_ref: intent.target_ref.clone(),
        old_oid: intent.old_oid.clone(),
        new_oid: intent.new_oid.clone(),
        side_ref: intent.side_ref.clone(),
        carried: intent.carried.is_some(),
    };
}

/// What:
///  Recover every intent record whose owner is dead.
/// Why:
///   A record whose owner still runs is left alone,
/// so recovery does not race a live merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recoverInterruptedMerges({ place, gitDir }): Promise<MergeRecoveryOutcome[]>;
/// ```
pub fn recover_interrupted_merges(
    place: &RecoveryPlace,
    git_dir: &Path,
    out: &mut dyn Write,
) -> Result<Vec<MergeRecoveryOutcome>, RecoveryError> {
    return match run_on_runtime(recover_interrupted_merges_awaiting(place, git_dir, out)) {
        Ok(found) => found,
        Err(refusal) => Err(RecoveryError(format!("{refusal}"))),
    };
}

/// What:
///  The same recovery of every intent record whose owner is dead,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   Each record is settled through Git,
/// and a synchronous start registers the step's pipes by entering the runtime,
///  which is refused from inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recoverInterruptedMerges({ place, gitDir, stderr }): Promise<MergeRecoveryOutcome[]>;
/// ```
pub async fn recover_interrupted_merges_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    git_dir: &Path,
    out: &mut W,
) -> Result<Vec<MergeRecoveryOutcome>, RecoveryError> {
    let mut outcomes: Vec<MergeRecoveryOutcome> = Vec::new();
    // The mark of an install whose merge is gone holds nothing: its merge is found by its record, and a merge killed
    //  before it wrote one leaves nothing else that names it. It goes first, so the wait below never takes it for an
    //  install that still runs (`merge_install_guard.rs`).
    if let Some(dead) = dead_install_guard_owner(git_dir)? {
        clear_install_guard(git_dir, &dead)?;
    }
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_claim::sweep_claims_without_records(git_dir)?;
    // What: a live merge is installing its result in this worktree, so no record is settled here.
    // Why:  the live merge owns the checkout until its install ends, and a second settle would read the
    //       installing merge's own files and index as another merge's partial work and call it interrupted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (await installGuardHolder(gitDir) !== undefined) return [];
    // ```
    if install_guard_holder(git_dir)?.is_some() {
        return Ok(Vec::new());
    }
    // Every record is read and its owner judged before any is settled, so a record of another namespace older than the patience
    //  stops the command with nothing changed (owner, 2026-11-04, "Refuse and name it (Recommended)"; sol-1 round 3, P1 C).
    // Listing the records and reading each record's bytes are file calls that can wait on a disk, so one job of the blocking
    //  pool makes them all before the first record is judged.
    let records_of: PathBuf = git_dir.to_path_buf();
    let read: Result<
        Result<Vec<(PathBuf, Vec<u8>)>, RecoveryError>,
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError,
    > = run_blocking_job_within_the_budget(move || {
        let mut kept: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        for record in list_merge_intents(records_of.as_path())? {
            let bytes: Vec<u8> = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
                Ok(found) => found,
                // A record a merge removed after the listing is one this command has nothing to settle.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(a_record_this_command_cannot_read(record.as_path(), &error));
                }
            };
            kept.push((record, bytes));
        }
        return Ok(kept);
    })
    .await;
    let records: Vec<(PathBuf, Vec<u8>)> = match read {
        Ok(Ok(found)) => found,
        Ok(Err(failure)) => return Err(failure),
        // A folder the pool never read is no evidence that no merge was interrupted, so a record is never dropped from the walk.
        Err(refused) => {
            return Err(RecoveryError(format!(
                "the merge records could not be read: {refused}"
            )));
        }
    };
    let mut planned: Vec<(PathBuf, MergeIntent, OwnerLiveness)> = Vec::new();
    for (record, bytes) in records {
        let Some(intent) = parse_merge_intent(bytes.as_slice()) else {
            return Err(RecoveryError(format!(
                "The merge record {} is malformed. It was left in place; if no merge is running in this worktree, \
                 remove it, and check the branch and `git status` before merging again.",
                record.display()
            )));
        };
        let liveness: OwnerLiveness = owner_liveness(&intent, record.as_path())?;
        planned.push((record, intent, liveness));
    }
    // A copy a merge kept beside a path is decided before any merge's paths are judged: a copy the person's file holds again, or
    //  one an unfinished merge names, must be in its place before those paths are read (`merge_isolation_kept_copies.rs`).
    // The owners are judged first because a copy names its merge: one that merge still runs is that merge's to finish, and a
    //  command beside it that put the copy back would make Git refuse the checkout the merge is in the middle of making.
    let mut running: Vec<String> = Vec::new();
    for (record, _, liveness) in &planned {
        if *liveness != OwnerLiveness::Alive {
            continue;
        }
        running.push(merge_key_of_a_record(record.as_path()));
    }
    // A control reaches here to write the state a merge that started after this scan leaves, which is the one thing the sweep
    //  has to read the records again for.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("recovery-owners-planned");
    if !planned.is_empty()
        && let Err(error) = reach_transaction_phase(Phase::MergeRecoveryPlanned, None)
    {
        return Err(RecoveryError(format!("{error}")));
    }
    sweep_kept_copies_awaiting(place, running.as_slice(), out).await;
    // What: the worktree's one install mark, held while the records of dead merges are settled.
    // Why:  two commands that both read one dead record would both write the merge: one then reported it unfinished
    //       while the other landed it, or both reported that they finished it. The mark that keeps two installs apart keeps
    //       two settles apart too, and the command that does not get it goes on as beside an installing merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (planned.some(isDead)) { guard = takeInstallGuard(gitDir); if (!guard) return []; }
    // ```
    let _settling: Option<InstallGuard> = match a_dead_owners_record_is_among(planned.as_slice()) {
        false => None,
        true => match the_mark_for_a_settle(git_dir)? {
            Some(guard) => Some(guard),
            None => return Ok(Vec::new()),
        },
    };
    // A merge with two records is settled from the saved one alone.
    let (to_settle, replaced) = without_the_records_a_saved_record_replaced(planned)?;
    // A record that went that way is answered as one that was discarded, which says nothing to the person.
    for (record, intent, _) in replaced {
        outcomes.push(the_outcome_of(
            record,
            &intent,
            MergeRecoveryAction::Discarded,
        ));
    }
    for (record, mut intent, liveness) in to_settle {
        // A record another command settled between the reading and the mark is gone, and settling it again would report
        //  that merge a second time.
        if liveness == OwnerLiveness::Dead && !record.exists() {
            continue;
        }
        // What: this finisher's claim on the dead record, or nothing when another live finisher holds it.
        // Why:  a finisher's pass over saved merges and another command's recovery can read one dead record together,
        //       and each would make or install the merge again; one claim on the record lets one of them work.
        let _claim: Option<crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_claim::RecordClaim> = match liveness {
            OwnerLiveness::Alive => None,
            OwnerLiveness::Dead => match claim_or_leave_to_its_finisher(record.as_path())? {
                Some(held) => Some(held),
                None => continue,
            },
        };
        // A finisher that held the claim before this one may have rewritten the record, so its bytes are read again
        //  under the claim, and a record that is gone is skipped.
        if liveness == OwnerLiveness::Dead {
            intent = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
                Ok(bytes) => match parse_merge_intent(bytes.as_slice()) {
                    Some(fresh) => fresh,
                    None => {
                        return Err(RecoveryError(format!(
                            "The merge record {} is malformed. It was left in place; if no merge is running in this worktree, \
                             remove it, and check the branch and `git status` before merging again.",
                            record.display()
                        )));
                    }
                },
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(a_record_this_command_cannot_read(record.as_path(), &error));
                }
            };
        }
        // A record the pass over saved merges left waiting for a cause that can go away stays for the next command,
        //  so recovery does not end it now.
        if liveness == OwnerLiveness::Dead && waiting_marker(record.as_path()).exists() {
            debug(
                "recoverInterruptedMerges",
                format!(
                    "the record {} still waits, so it is left for the next command",
                    record.display()
                )
                .as_str(),
            );
            continue;
        }
        let action: MergeRecoveryAction = if liveness == OwnerLiveness::Alive {
            debug(
                "recoverInterruptedMerges",
                format!("the owner of {} still runs", record.display()).as_str(),
            );
            MergeRecoveryAction::OwnerActive
        } else {
            match settle_failed_merge_awaiting(place, record.as_path(), &intent, out).await {
                Ok(settled) => settled,
                // A merge that wrote nothing of itself in this command stops no command: a saved merge on a side ref says where
                //  it waits and goes on, and a record without a side ref goes on the same way, because nothing it names is in the
                //  checkout from this command. A begun merge's refusal still stops the command, because the checkout may hold its files.
                Err(refusal) if !refusal.began => {
                    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
                    let _noted = match intent.side_ref.as_deref() {
                        Some(side_ref) => out.write_all(
                            format!(
                                "monochromatic-git-policy-cli: the merge saved on {side_ref} was not finished, and nothing of it is in the \
                                 checkout; this command goes on. {}\n",
                                refusal.error.0
                            )
                            .as_bytes(),
                        ),
                        None => out.write_all(
                            format!(
                                "monochromatic-git-policy-cli: the merge for {target} was not finished and this command wrote nothing of it; \
                                 this command goes on. {}\n",
                                refusal.error.0
                            )
                            .as_bytes(),
                        ),
                    };
                    MergeRecoveryAction::DeferredRefused
                }
                Err(refusal) => {
                    // Part of the merge is in the index or the worktree, so the command must not go on reading the checkout.
                    let side_ref: &str = intent.side_ref.as_deref().unwrap_or("its record");
                    let target: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
                    // The refusal's own sentence ends with a period, and this one follows it inside a sentence of its own, so
                    //  the period it already carries is not written twice.
                    let said: &str = refusal
                        .error
                        .0
                        .strip_suffix('.')
                        .unwrap_or(refusal.error.0.as_str());
                    return Err(RecoveryError(format!(
                        "A merge saved on {side_ref} for {target} is partly installed in this worktree: {said}. Nothing more was changed \
                         and the record {} was kept; check `git status` and `git stash list` before you commit anything.",
                        record.display()
                    )));
                }
            }
        };
        let outcome: MergeRecoveryOutcome = the_outcome_of(record, &intent, action);
        if let Some(line) = recovery_notice(&outcome) {
            // A closed terminal is not a reason to stop the command the person asked for.
            let _noted = out.write_all(line.as_bytes());
        }
        outcomes.push(outcome);
    }
    return Ok(outcomes);
}
