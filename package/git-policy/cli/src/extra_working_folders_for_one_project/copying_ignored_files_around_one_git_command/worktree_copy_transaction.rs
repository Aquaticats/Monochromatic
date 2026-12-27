//! What:
//!  One destination's journaled installation to an end,
//! and the synchronization of every created worktree.
//!  The journal records the phase,
//! the install log records each batch's claims and creations,
//!  and a finished or failed installation always removes its journal and stage.
//! Why:
//!  A failed installation must not stay pending,
//! because recovery would replay the same failure
//!  before every later command;
//! an interrupted one must resume from exactly what it recorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await completeJournal({ pending, snapshot });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::{
    DestinationClaim,
    Installed,
    install_snapshot,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::InstalledPath;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_log::{
    InstallLog,
    open_install_log,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_recorder::InstallRecorder;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::write_journal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::{
    Journal,
    PendingJournal,
    Phase,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_pending_journal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    WorktreeCopyEntry,
    collect_entry_manifest,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};
// What: `SystemTime` is a moment as the operating system reports one, the shape a claim's own modification time has.
// Why: this file hands the installer the moment this copy was claimed, and no other standard type spells a file time.
use std::time::SystemTime;

/// What:
///  The mutable durable state of one installation:
/// the latest journal,
/// the open log,
/// and every claim and creation so far.
/// Why:
///   The installer reports claims and creations through this state,
/// so each one reaches disk before the next step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JournalState = { pending; log; intended: Set<string>; createdPaths: Set<string> };
/// ```
pub struct TransactionState {
    /// The latest durable journal.
    pub pending: PendingJournal,
    /// The open append-only log of this stage.
    pub log: InstallLog,
    /// Every selected path claimed so far.
    pub intended: BTreeSet<Vec<u8>>,
    /// Every path whose creation has been recorded so far.
    pub created_paths: BTreeSet<Vec<u8>>,
}

impl InstallRecorder for TransactionState {
    /// Records the claims that no earlier record holds,
    /// then remembers them.
    fn record_intents(
        &mut self,
        relative_paths: &[Vec<u8>],
    ) -> Result<(), WorktreeCopyError> {
        let mut unclaimed: Vec<Vec<u8>> = Vec::new();
        for relative_path in relative_paths {
            if !self.intended.contains(relative_path.as_slice()) {
                unclaimed.push(relative_path.clone());
            }
        }
        self.log.append_intents(unclaimed.as_slice())?;
        self.intended.extend(unclaimed);
        return Ok(());
    }

    /// Records the creations no earlier record holds,
    /// then remembers them.
    fn record_creations(
        &mut self,
        entries: &[InstalledPath],
    ) -> Result<(), WorktreeCopyError> {
        let mut unrecorded: Vec<InstalledPath> = Vec::new();
        for entry in entries {
            if !self.created_paths.contains(entry.relative_path.as_slice()) {
                unrecorded.push(entry.clone());
            }
        }
        self.log.append_creations(unrecorded.as_slice())?;
        for entry in unrecorded {
            self.created_paths.insert(entry.relative_path);
        }
        return Ok(());
    }
}

/// What:
///  Persists the installing phase before the destination is touched.
/// Why:
///   Recovery must know the installation had started,
/// so it reads the log instead of discarding the stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beginInstalling(state): Promise<void>;
/// ```
pub fn begin_installing(state: &mut TransactionState) -> Result<(), WorktreeCopyError> {
    if state.pending.journal.phase == Phase::Installing {
        return Ok(());
    }
    let installing: Journal = Journal {
        phase: Phase::Installing,
        ..state.pending.journal.clone()
    };
    write_journal(state.pending.path.as_path(), &installing)?;
    state.pending.journal = installing;
    return Ok(());
}

/// What:
///  Read the stage's manifest and check that it holds every path the journal says was claimed.
/// Why:
///   A claim the stage lacks means the stage is not the one the journal describes,
/// and nothing may be installed from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = collectEntryManifest(stageRoot, selectedRoots); for (const claim of intended) if (!has(entries, claim)) throw ...; return entries;
/// ```
fn stage_entries_holding_intents(
    pending: &PendingJournal,
    stage_root: &Path,
    intended: &BTreeSet<Vec<u8>>,
) -> Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> {
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage_root, pending.journal.selected_roots.as_slice(), &[])?;
    let mut present: BTreeSet<&[u8]> = BTreeSet::new();
    for entry in &entries {
        present.insert(entry.relative_path.as_slice());
    }
    for claim in intended {
        if !present.contains(claim.as_slice()) {
            let message: String = format!(
                "monochromatic-git-policy-cli: worktree-copy journal intent is absent from private stage {}.",
                quote(pending.journal.stage_root.to_string_lossy().as_ref())
            );
            return Err(
                crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::failure_with_cause(
                    message.as_str(),
                    None,
                ),
            );
        }
    }
    return Ok(entries);
}

/// What:
///  The validated staged payload a journal describes,
/// rebuilt from its stage.
/// Why:
///   Recovery installs from the stage that exists now,
/// and refuses a stage that lost a claimed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function snapshotFromJournal({ journal, intendedEntries }): Promise<StagedWorktreeSnapshot>;
/// ```
pub fn snapshot_from_journal(
    pending: &PendingJournal,
    intended: &BTreeSet<Vec<u8>>,
) -> Result<StagedSnapshot, WorktreeCopyError> {
    let stage_root: &Path = pending.journal.stage_root.as_path();
    let outcome: Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> =
        stage_entries_holding_intents(pending, stage_root, intended);
    // Every failure here reads as a failed recovery, with its own cause after it.
    let entries: Vec<WorktreeCopyEntry> = match outcome {
        Ok(entries) => entries,
        Err(error) => {
            let message: String = format!(
                "monochromatic-git-policy-cli: could not recover staged ignored state at {}.",
                quote(pending.journal.stage_root.to_string_lossy().as_ref())
            );
            return Err(
                crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::failure_with_cause(
                    message.as_str(),
                    Some(&error.0),
                ),
            );
        }
    };
    return Ok(StagedSnapshot {
        entries,
        selected_roots: pending.journal.selected_roots.clone(),
        source_root: pending.journal.source_root.clone(),
        stage_container: pending.journal.stage_container.clone(),
        stage_root: stage_root.to_path_buf(),
        unreadable: Vec::new(),
        uncopiable: Vec::new(),
        unsettled: Vec::new(),
        other_file_system: Vec::new(),
        mount_table_unreadable: Vec::new(),
    });
}

/// What:
///  The result of one installation attempt.
/// Why:
///   A failed installation is an outcome the caller reports,
/// while a journal fault is an error that keeps the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallationOutcome = { kind: 'installed'; copiedEntries: number } | { kind: 'ended'; failure: WorktreeCopyError };
/// ```
#[derive(Debug)]
pub enum Outcome {
    /// Every selected entry exists,
    /// or the worktree holds it and wrote it after this copy was claimed;
    /// the answer holds the count this transaction created and the entries it kept.
    Installed(Installed),
    /// Installation failed after rollback;
    /// the journal and stage are removed.
    Ended(WorktreeCopyError),
}

/// What:
///  Where the installation gets the snapshot of the stage it installs from:
/// the one just made,
/// or the one rebuilt from the journal.
/// Why:
///   A resumed installation has no snapshot in memory,
/// so it rebuilds one from the stage and checks it holds every path the journal claimed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotSource = { staged: StagedSnapshot } | { fromJournal: PendingJournal }
/// ```
pub enum SnapshotSource<'a> {
    /// The snapshot the staging step just made.
    Staged(&'a StagedSnapshot),
    /// The snapshot rebuilt from the stage that a journal names.
    FromJournal(&'a PendingJournal),
}

impl SnapshotSource<'_> {
    /// The snapshot,
    /// given the paths the journal and the install log say were claimed.
    fn staged_snapshot(
        &self,
        intended: &BTreeSet<Vec<u8>>,
    ) -> Result<StagedSnapshot, WorktreeCopyError> {
        return match self {
            SnapshotSource::Staged(staged) => Ok((*staged).clone()),
            SnapshotSource::FromJournal(pending) => snapshot_from_journal(pending, intended),
        };
    }
}

/// What:
///  Runs one journaled installation:
/// opens the log,
/// seeds the claims,
/// installs,
/// and reports the latest journal.
/// Why:
///   Resumption and first attempts share this path,
/// so an interrupted run's records are always honored;
/// `claim_moment` is the instant this copy claimed its stage,
/// which the installation reads to keep an entry the worktree wrote after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installRecorded({ pending, snapshot, claimMoment }): Promise<{ latest; result }>;
/// ```
fn install_recorded(
    pending: PendingJournal,
    snapshot: &SnapshotSource<'_>,
    ceiling: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling,
    claim_moment: Option<SystemTime>,
    keep_existing_differences: bool,
) -> Result<(PendingJournal, Outcome), WorktreeCopyError> {
    let opened = open_install_log(pending.journal.stage_container.as_path())?;
    let mut intended: BTreeSet<Vec<u8>> =
        pending.journal.intended_entries.iter().cloned().collect();
    intended.extend(opened.recorded.intended.iter().cloned());
    let mut created_paths: BTreeSet<Vec<u8>> = BTreeSet::new();
    for entry in &pending.journal.created_entries {
        created_paths.insert(entry.relative_path.clone());
    }
    for entry in &opened.recorded.created {
        created_paths.insert(entry.relative_path.clone());
    }
    let mut prior: Vec<InstalledPath> = pending.journal.created_entries.clone();
    prior.extend(opened.recorded.created.iter().cloned());
    let staged: StagedSnapshot = snapshot.staged_snapshot(&intended)?;
    let mut state: TransactionState = TransactionState {
        pending,
        log: opened.log,
        intended,
        created_paths,
    };
    begin_installing(&mut state)?;
    let claimed: BTreeSet<Vec<u8>> = state
        .intended
        .union(&state.created_paths)
        .cloned()
        .collect();
    let destination: PathBuf = state.pending.journal.destination_root.clone();
    // The last moment before the first entry: every entry is written through this path, and the registration the stage
    // was made for is the only destination this copy may fill. A check earlier in the command cannot cover a destination
    // that another command moved and made again since.
    if let Some(bound) = crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::stage_binding(
        state.pending.journal.stage_container.as_path(),
    )? && crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
        bound.destination.as_path(),
    ) != Some(bound.destination_id)
    {
        let message: String = format!(
            "monochromatic-git-policy-cli: the ignored state for {} was not installed: the worktree is no longer the registration the copy was made for ({}). Nothing in it was changed; `git worktree list` shows what is registered there now.",
            quote(destination.to_string_lossy().as_ref()),
            bound.admin.display()
        );
        return Err(
            crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::failure_with_cause(
                message.as_str(),
                None,
            ),
        );
    }
    // The record that names this worktree as one whose ignored state is not yet whole goes before the first entry:
    // a kill at any instruction after it leaves the promise that files are missing, and the installation that
    // completes removes it. A worktree whose identity cannot be read is not named: nothing could prove the record
    // still describes it later.
    let destination_identity: Option<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId> =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            destination.as_path(),
        );
    if let Some(identity) = destination_identity {
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled(
            state.pending.path.as_path(),
            destination.as_path(),
            identity,
            state.pending.journal.source_root.as_path(),
            state.pending.owner_token().as_deref(),
        )?;
    }
    let claim: DestinationClaim<'_> = DestinationClaim {
        intended: &claimed,
        moment: claim_moment,
        keep_existing_differences,
    };
    let result: Result<Installed, WorktreeCopyError> = install_snapshot(
        staged.stage_root.as_path(),
        destination.as_path(),
        staged.entries.as_slice(),
        claim,
        prior.as_slice(),
        &mut state,
        ceiling,
    );
    // A finished installation keeps nothing of that promise, and a removal that fails leaves the journal so the
    // next command installs nothing twice and tries the removal again. An installation that ended names what ended it, so
    // every later command says which entry differs or which step failed, not only that something is missing.
    if let Some(identity) = destination_identity {
        match result.as_ref() {
            Ok(_) => crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::forget_unfilled(
                state.pending.path.as_path(),
            )?,
            Err(failure) => {
                crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled_with_answer(
                    state.pending.path.as_path(),
                    destination.as_path(),
                    identity,
                    state.pending.journal.source_root.as_path(),
                    state.pending.owner_token().as_deref(),
                    failure.0.as_str(),
                    // What: the answer an installation that failed records.
                    // Why: the stage was whole before this step ran, so a second attempt would pay for the whole stage
                    // again and stop at the same reason; only a failure while staging is one a later command may retry.
                    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt::Never,
                )?;
            }
        }
    }
    let TransactionState {
        pending: latest,
        ..
    } = state;
    // `match` turns an installation failure into an outcome, and leaves journal faults as errors.
    match result {
        Ok(copied) => return Ok((latest, Outcome::Installed(copied))),
        Err(error) => return Ok((latest, Outcome::Ended(error))),
    }
}

/// What:
///  Completes one journaled installation and removes its journal and stage,
/// whatever the installation's outcome.
/// Why:
///   Only a journal that cannot be read or written stays behind,
/// for inspection.
/// `claim_moment` is the instant this copy claimed its stage,
/// read from its claim file before that claim was released,
/// and nothing where no claim names the stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function completeJournal({ pending, snapshot, claimMoment }): Promise<InstallationOutcome>;
/// ```
pub fn complete_journal(
    pending: PendingJournal,
    snapshot: &SnapshotSource<'_>,
    ceiling: &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling,
    claim_moment: Option<SystemTime>,
    keep_existing_differences: bool,
) -> Result<Outcome, WorktreeCopyError> {
    let started: std::time::Instant = std::time::Instant::now();
    let (latest, outcome) = install_recorded(
        pending,
        snapshot,
        ceiling,
        claim_moment,
        keep_existing_differences,
    )?;
    let recorded: std::time::Duration = started.elapsed();
    remove_pending_journal(&latest)?;
    debug(
        "worktreeCopyTransaction",
        format!(
            "completed: install {} ms, stage and journal removal {} ms",
            recorded.as_millis(),
            (started.elapsed() - recorded).as_millis()
        )
        .as_str(),
    );
    return Ok(outcome);
}

/// Transaction controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_transaction_tests.rs"]
mod tests;
