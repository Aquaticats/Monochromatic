//! What:
//! The commit services of worktrees that no longer exist:
//! the note that says which worktree a service belongs to,
//! the test of whether that worktree or its repository is gone,
//! and the ending of the service of a gone one through the record it left.
//! Why:
//! An instance is named by a hash of its worktree's own Git directory (`service_instance.rs`),
//! and a hash names nothing once the directory is gone:
//! removing a worktree used to leave its service running,
//! and nothing could say whose it was.
//! The service exits only three hours after its last client,
//! and a command that needs one starts it itself (`service_server_start_by_the_wrapper.rs`),
//! so what is left of a removed worktree is a process,
//! an address and a journal.
//! So the command that starts a service writes the Git directory of its worktree beside the address
//! (`<runtime>/monochromatic-git-policy-cli/<instance>.git-dir`,
//! which lives as long as the instance's own files do),
//! and an instance whose note is missing is mapped from the `gitdir=` line of its service journal's records,
//! only when the text hashes to the instance.
//! An instance that maps to nothing is reported and its service is never ended.
//! An instance whose journal is the only thing left of it,
//! with no socket file and no note beside it,
//! has no service that could be running:
//! the survey counts it apart,
//! and the command says the folder a person can look at and clear by hand.
//! The service is ended through the note that names its process and the birth identity that proves the number
//! (`service_ended_through_a_pinned_handle.rs`),
//! never by killing a process by number,
//! and nothing here starts a service.
//! A service that starts and finds its own worktree gone stops its own socket before it serves anything,
//! so a removal that Git ran with the wrapper replaced,
//! or a worktree deleted without Git,
//! takes its service with it at the first connection rather than at the next sweep a person remembers.
//! The journal of an instance whose service was ended goes with it
//! (`remove_journal_of_a_stopped_instance`),
//! because a stopped instance is never served again and its records name a worktree that is gone;
//! a journal that holds a batch no branch shows,
//! a record that was written and not published,
//! a claim watch note naming a repository that still holds the work directory a look reads,
//! or a file this release does not know is kept and named instead of discarded,
//! and so is a journal whose landed batches a client may still read,
//! or whose service is still there:
//! those keep the note and the socket file too,
//! so a later sweep finishes.
//! Two entries that a removal used to keep the journal for carry no work,
//! because their only reader is the removed worktree's own service:
//! the repository the service remembered for its rules warm,
//! and a claim watch note naming the removed worktree or a repository whose work directory is gone
//! (`service_files_of_a_stopped_instance.rs`).
//! A service that stops its own socket never removes its own journal,
//! because it is still one of that journal's writers:
//! its after-commit task and that task's jobs write the note of a repository to look at and the plan of a push to try again,
//! and a write that lands between the listing and the removal would be taken with the whole tree.
//! It keeps the note and the socket file instead,
//! so the sweep that reads the note and the address removes the journal once that is over.
//!
//! A service that asks about its own worktree,
//! and stops its own socket when that worktree is gone,
//! is `service_own_worktree_gone_and_the_stop_of_its_socket.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (worktreeIsGone(await worktreeOf(folders, instance))) await endTheServiceTheNoteNames(folders, instance);
//! removeJournalOfAStoppedInstance(folders, instance, serviceIsGone(folders, instance));
//! ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::service_is_gone;
use std::path::PathBuf;

//region The pieces the survey and the sweep read from their own modules
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::Survey;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::has_units;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::survey;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitWorktree;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_is_gone_for;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_of;

//endregion

/// Tag used for diagnostics from this module.
const TAG: &str = "serviceUnitsOfRemovedWorktrees";
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_files_a_gone_instance_left::forget_stopped_instance;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance::journal_of_the_instance;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance::remove_journal_of_a_stopped_instance;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::JournalAfterStop;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::KeptJournal;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_has_in_flight_push;

/// The record of the unit texts the manager was told about for one instance,
/// which goes with the instance once its service is ended
/// (`the_earlier_releases_unit_files_and_their_markers.rs`;
/// round D2a of the commit service rebuild deletes it with the provisioning that writes it).
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::the_earlier_releases_unit_files_and_their_markers::forget_loaded_unit_texts;

/// What a stop of the services of gone worktrees did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SweepOutcome {
    /// The instances whose service was ended.
    pub stopped: Vec<String>,
    /// The instances whose service could not be ended,
    /// each with the reason.
    pub failed: Vec<(String, String)>,
    /// The journals that stayed after their instance's service was ended,
    /// each with the instance and the entry that kept it.
    pub journals_kept: Vec<(String, KeptJournal)>,
    /// The journals that went with the service of a gone worktree,
    /// each with the instance and the folder that was removed.
    pub journals_removed: Vec<(String, PathBuf)>,
    /// The survey the stop was made from.
    pub survey: Survey,
}

/// What:
///  Ends the service of one instance through the note that names its process,
///  and answers that it is gone.
/// Why:
///   The note is the one record that says which process serves the instance,
/// and its birth identity is what keeps a reused process number from being taken for it
/// (`service_ended_through_a_pinned_handle.rs`).
///  A service the note does not name,
///  and one that is still there after the note's process ended,
///  are answered as a refusal:
/// the caller keeps the note,
///  the socket file and the journal for a later sweep,
/// and the person is told the service was not ended instead of being told it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopUnits(folders, instance) { if (!endTheServiceTheNoteNames(socketDirectory, instance)) throw new Error('no note names a process this command could end'); if (!serviceIsGone(folders.runtimeDir, instance)) throw new Error('a service still answers at its address'); }
/// ```
pub fn stop_units(
    folders: &UnitFolders<'_>,
    instance: &str,
) -> Result<(), String> {
    // The folder the instance's note and address stand in.
    let socket_directory: PathBuf = folders.runtime_dir.join(SOCKET_DIRECTORY);
    // What: The ending of the process the note names, answered as taken or as already gone.
    // Why:  a note that names no process of this program, and one whose process could not be proven, end nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = endTheServiceTheNoteNames(socketDirectory, instance);
    // ```
    let ended: bool =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::end_the_service_the_note_names(
            socket_directory.as_path(),
            instance,
        );
    if !ended {
        return Err(String::from(
            "no note of this instance names a process this command could end, so nothing was ended",
        ));
    }
    // What: Whether nothing of the instance is there any more, read at most `SERVICE_GONE_AFTER_A_STOP`.
    // Why:  the signal is taken before the process ends, and a service that outlasts the wait keeps its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!serviceIsGone(folders.runtimeDir, instance)) throw new Error('a service still answers at its address');
    // ```
    if !service_is_gone(folders.runtime_dir, instance) {
        return Err(String::from(
            "a service still answers at this instance's address, and no note of it names a process this command could end",
        ));
    }
    return Ok(());
}

/// What:
///  Forgets every file that says an instance has a service,
/// once that service is ended:
/// its note,
///  its socket file and the record of the unit texts the manager was told about.
/// Why:
///   The record says what the manager read for an instance whose units no longer exist,
/// and a worktree that is gone never comes back at that Git directory,
/// so nothing will ask the manager about it again
/// (`the_earlier_releases_unit_files_and_their_markers.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetTheInstance(folders, instance); // note, socket file and record
/// ```
fn forget_the_instance(
    folders: &UnitFolders<'_>,
    instance: &str,
) {
    forget_stopped_instance(folders.runtime_dir, instance);
    forget_loaded_unit_texts(folders.runtime_dir, instance);
}

/// What:
///  Ends the service of one instance whose worktree the survey named gone,
///  and says whether it acted.
/// Why:
///   A survey is a look taken earlier:
/// between it and this call a worktree can be made again at the same Git directory,
/// and its instance is then the same instance with a live service,
/// so whether the worktree is gone is asked again here and nothing is done when it is not
/// (the review of `b896c60d97`,
///  finding 4).
/// An instance with no socket file and no note beside its journal has no service that could be running,
/// so nothing is ended and the journal is decided on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopUnitsOfAGoneWorktree(folders, instance) { const gitDir = worktreeOf(folders, instance); if (gitDir === undefined || !worktreeIsGone(gitDir)) return false; if (!hasUnits(folders, instance)) return false; stopUnits(folders, instance); return true; }
/// ```
pub fn stop_units_of_a_gone_worktree(
    folders: &UnitFolders<'_>,
    instance: &str,
) -> Result<bool, String> {
    // What: The Git directory the instance maps to, or nothing when nothing names it.
    // Why:  an instance that maps to nothing is reported and its service is never ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mapped = worktreeOf(folders, instance);
    // ```
    let mapped: UnitWorktree = worktree_of(folders, instance);
    let UnitWorktree::Known(git_dir) = mapped else {
        return Ok(false);
    };
    // What: Whether that directory is certainly gone, asked at this instant and not at the survey's.
    // Why:  a worktree made again is a live worktree's service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!worktreeIsGone(gitDir)) return false;
    // ```
    if !worktree_is_gone_for(folders, instance, git_dir.as_path()) {
        return Ok(false);
    }
    if !has_units(folders, instance) {
        return Ok(false);
    }
    // What: A push still in flight in the worktree's service keeps that service alive after the worktree is gone.
    // Why:  Ending the service cuts the Git LFS upload and the Git push that follows it, so the commit never reaches the remote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const common = commonDirOf(gitDir); if (snapshotHasInFlightPush(common, instance)) return false;
    // ```
    let common_dir: PathBuf = match git_dir.parent() {
        Some(worktrees) if worktrees.file_name() == Some(std::ffi::OsStr::new("worktrees")) => {
            worktrees
                .parent()
                .unwrap_or(git_dir.as_path())
                .to_path_buf()
        }
        _ => git_dir.clone(),
    };
    if snapshot_has_in_flight_push(common_dir.as_path(), instance) {
        return Ok(false);
    }
    stop_units(folders, instance)?;
    return Ok(true);
}

/// What:
///  Whether the note of an instance names this very process.
/// Why:
///  A sweep that runs inside a commit service must not end that service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itself = readNote(pidNote(socketDirectory, instance))?.pid === process.pid;
/// ```
fn is_the_service_that_sweeps(
    folders: &UnitFolders<'_>,
    instance: &str,
) -> bool {
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        folders.runtime_dir.join(SOCKET_DIRECTORY).as_path(),
        instance,
    );
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::read(note.as_path())
        .is_some_and(|service| return u32::try_from(service.pid) == Ok(std::process::id()));
}

/// What:
/// Ends the service of every instance whose worktree is gone,
/// and removes the note,
/// the socket file and the claim file of each one that was ended,
/// and its journal when it holds nothing a person may still want and nothing of the service is left.
/// Why:
///   An instance that maps to nothing,
/// or whose worktree is still there,
/// is never asked about.
/// An instance whose socket file and note are both gone has no service that could be running,
/// so only its journal is decided:
/// that is how the journal of a removal which kept one,
/// and left no file that named the instance but the journal itself,
/// is cleared here.
/// A refused ending keeps its note,
/// so the next sweep tries the instance again,
/// and so does a journal kept for a client that may still read it,
/// or for a service that outlasted `SERVICE_GONE_AFTER_A_STOP`.
/// A journal that was removed is named with its folder in the outcome,
/// so the command a person ran says where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stopped, failed, survey } = stopUnitsOfGoneWorktrees(folders);
/// ```
pub fn stop_units_of_gone_worktrees(folders: &UnitFolders<'_>) -> SweepOutcome {
    // The instances the files sort into gone, unmapped, and a journal alone.
    let surveyed: Survey = survey(folders);
    // What this sweep did, which starts as the survey it was made from.
    let mut outcome: SweepOutcome = SweepOutcome {
        survey: surveyed.clone(),
        ..SweepOutcome::default()
    };
    for instance in &surveyed.gone {
        // The upkeep runs this sweep inside a service whose own worktree can go meanwhile.
        // Why: that service ends by itself, and a pass that ended it would leave the rest of the list undone.
        if is_the_service_that_sweeps(folders, instance.as_str()) {
            continue;
        }
        match stop_units_of_a_gone_worktree(folders, instance) {
            // The service of this instance was ended.
            Ok(true) => outcome.stopped.push(instance.clone()),
            // The worktree is there again, or no service of it could exist: the journal is decided below.
            Ok(false) => {}
            Err(reason) => {
                warn(
                    TAG,
                    format!("the service of {instance} was not ended: {reason}").as_str(),
                );
                outcome.failed.push((instance.clone(), reason));
                continue;
            }
        }
        // What: Whether nothing of the instance is there, asked once more before its journal is decided.
        // Why:  the ending is a signal taken before the process is gone,
        //       and only an instance that is gone may lose the journal it wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quiet = serviceIsGone(folders.runtimeDir, instance);
        // ```
        let quiet: bool = service_is_gone(folders.runtime_dir, instance.as_str());
        match remove_journal_of_a_stopped_instance(folders.state_dir, instance.as_str(), quiet) {
            Some(JournalAfterStop::HoldsWork(kept)) => {
                forget_the_instance(folders, instance.as_str());
                outcome.journals_kept.push((instance.clone(), kept));
            }
            // The journal is kept for the clients that may still read it, or for a service that is still going:
            //  the note and the socket file stay, so the next sweep finds the instance and finishes.
            Some(JournalAfterStop::StillRead(_)) => {}
            Some(JournalAfterStop::Removed) => {
                // Named before the folder goes, so the line a person reads says where it was.
                if let Some(journal) = journal_of_the_instance(folders.state_dir, instance.as_str())
                {
                    outcome.journals_removed.push((instance.clone(), journal));
                }
                forget_the_instance(folders, instance.as_str());
            }
            None => forget_the_instance(folders, instance.as_str()),
        }
    }
    return outcome;
}

/// Service controls stay out of the release executable.
#[cfg(test)]
#[path = "service_units_of_removed_worktrees_tests.rs"]
mod tests;
