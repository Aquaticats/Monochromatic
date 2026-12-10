//! What:
//!  Fold the names an earlier release kept in a Git directory into the current names when both exist:
//! logs by adding the earlier
//!  log's bytes to the current log,
//! folders by moving the earlier folder's entries into the current folder.
//! It runs only when no
//!  earlier program that writes them is running,
//! says so once when it waits,
//! and says once when it cannot finish.
//! Why:
//!  Both names exist in a repository where development builds of the renamed wrapper and the installed earlier release ran side
//!  by side,
//! and every command used to print one line per pair.
//! The owner's rules are that a person need not merge folders by
//!  hand and that no user data is discarded;
//! the fold makes the current name hold everything and leaves no earlier name.
//!  The checks that make it safe sit here:
//! the look at the earlier commit service of the Git directory's worktree (processes
//!  only,
//! because a socket whose unit stays active for good writes nothing),
//! then the fold of each name,
//! which loses nothing on
//!  a kill at any instruction (`earlier_log_lines_added_to_current_log.rs`,
//!  `earlier_folder_entries_moved_into_current_folder.rs`).
//! It runs on the command's own path because a forwarded command
//!  replaces the process and a thread would die with it;
//! the cost when no name exists twice is a few `stat` calls per name.
//! What a fold is given and what it says are two sibling files:
//!  `what_a_fold_is_given_and_what_it_answers.rs` and `what_a_fold_says_to_a_person.rs`.//!
//! In TS you'd write (pseudocode):
//! ```ts
//! foldAndTell(gitDir, [DATA_FOLDER, MERGE_INTENT_FOLDER]); // silent after a fold; one line when it waits or fails
//! ```

/// The fold of a folder kept under an earlier name,
/// and how it ended.
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::earlier_folder_entries_moved_into_current_folder::{
    FolderFold,
    fold_folder,
};
/// The fold of a log kept under an earlier name,
/// the steps it reports through and its numbered copies.
use crate::waits_logs_names_and_checksums_used_everywhere::adding_the_lines_of_an_earlier_log_to_the_current_log::earlier_log_lines_added_to_current_log::{
    FoldSteps,
    fold_log,
};
/// The rename that never replaces an existing name.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::rename_noreplace;
use crate::waits_logs_names_and_checksums_used_everywhere::adding_the_lines_of_an_earlier_log_to_the_current_log::the_lines_of_a_log_compared_and_appended::{
    LogFold,
    numbered_copies,
};
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_is_given_and_what_it_answers::FoldReport;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_is_given_and_what_it_answers::FoldSurroundings;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_is_given_and_what_it_answers::KeptKind;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_is_given_and_what_it_answers::KeptName;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_is_given_and_what_it_answers::Outcome;
/// The two lines a fold says,
/// and the switches that say each once in a process.
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::what_a_fold_says_to_a_person::{
    FAILURE_SAID,
    WAIT_SAID,
    failure_line,
    waiting_line,
};
/// The suffix a copy of a moving log takes when its name is taken.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::KEPT_BESIDE_SUFFIX;
/// The pair of spellings of each name the folds above work on.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::RenamedName;
use crate::names_kept_from_the_earlier_release::reading_one_process_command_line_to_find_the_earlier_service::earlier_service_process_look::{
    earlier_service_process_hold,
    effective_user,
};
/// The look at an earlier program of this Git directory,
/// and the ceiling on that look.
use crate::names_kept_from_the_earlier_release::reading_one_process_command_line_to_find_the_earlier_service::earlier_service_process_look_answers::{
    Hold,
    Holding,
    ServiceLook,
};
/// The instance a Git directory belongs to.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// The ceiling on a look at the process table.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PROCESS_LOOK_CEILING;
/// Writing a line to standard error.
use std::io::Write;
/// Paths of the Git directory,
/// its entries and the state folder.
use std::path::{
    Path,
    PathBuf,
};
/// The order a switch's swap takes.
use std::sync::atomic::Ordering;

/// Whether anything exists at a path,
/// a final symbolic link counting as present.
fn present(path: &Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok();
}

/// Whether a kept name needs folding:
/// both names exist,
/// or a fold of a log was interrupted and left its moved log or journal.
fn needs_fold(
    directory: &Path,
    kept: KeptName,
) -> bool {
    let earlier: bool = present(directory.join(kept.name.earlier).as_path());
    let current: bool = present(directory.join(kept.name.current).as_path());
    return match kept.kind {
        KeptKind::Folder => earlier && current,
        KeptKind::Log => {
            let leftovers: bool = present(
                directory
                    .join(format!(
                        "{}{}",
                        kept.name.current,
                        crate::waits_logs_names_and_checksums_used_everywhere::adding_the_lines_of_an_earlier_log_to_the_current_log::earlier_log_lines_added_to_current_log::WAITING_SUFFIX
                    ))
                    .as_path(),
            ) || present(
                directory
                    .join(format!(
                        "{}{}",
                        kept.name.current,
                        crate::waits_logs_names_and_checksums_used_everywhere::adding_the_lines_of_an_earlier_log_to_the_current_log::earlier_log_lines_added_to_current_log::JOURNAL_SUFFIX
                    ))
                    .as_path(),
            );
            (earlier && current) || leftovers
        }
    };
}

/// What:
///  Keep the numbered older copies of an earlier rotating log beside the current ones:
/// each `<earlier>.<number>` goes to
///  `<current>.<number>`,
/// or beside it with the suffix when that name is taken.
/// Why:
///   The audit log's older copies name saved files still on disk,
/// so none is left under a name nothing reads and none replaces
///  another.
/// Each is one rename that never replaces;
/// a copy whose both target names are taken stays where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const copy of numberedCopies(parent, earlier)) await renameNoReplace(copy, current + number) ?? renameNoReplace(copy, current + number + suffix)
/// ```
fn keep_numbered_copies(
    directory: &Path,
    name: RenamedName,
) -> std::io::Result<()> {
    for copy in numbered_copies(directory, name.earlier) {
        let Some(found) = copy.file_name() else {
            continue;
        };
        let file_name: String = found.to_string_lossy().into_owned();
        let Some(number) = file_name.strip_prefix(format!("{}.", name.earlier).as_str()) else {
            continue;
        };
        let target: PathBuf = directory.join(format!("{}.{number}", name.current));
        match rename_noreplace(copy.as_path(), target.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let beside: PathBuf =
                    directory.join(format!("{}.{number}{KEPT_BESIDE_SUFFIX}", name.current));
                match rename_noreplace(copy.as_path(), beside.as_path()) {
                    Ok(()) => {}
                    Err(second) if second.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(second) => return Err(second),
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    return Ok(());
}

/// Fold one kept name.
fn fold_one(
    directory: &Path,
    kept: KeptName,
    steps: &mut dyn FoldSteps,
) -> Outcome {
    match kept.kind {
        KeptKind::Folder => match fold_folder(directory, kept.name, steps) {
            Ok(FolderFold::Nothing) => return Outcome::Nothing,
            Ok(FolderFold::Folded {
                ..
            }) => return Outcome::Folded,
            Ok(FolderFold::Left {
                kept: stayed,
            }) => return Outcome::Left(stayed),
            Ok(FolderFold::NotRemoved {
                reason,
            }) => {
                return Outcome::Failed(format!(
                    "every entry moved, but the emptied earlier folder could not be removed: {reason}"
                ));
            }
            Ok(FolderFold::Stopped(step)) => return Outcome::Stopped(step),
            Err(error) => return Outcome::Failed(error.to_string()),
        },
        KeptKind::Log => {
            let folded: Result<LogFold, std::io::Error> = fold_log(directory, kept.name, steps);
            let copies: std::io::Result<()> = keep_numbered_copies(directory, kept.name);
            return match (folded, copies) {
                (Err(error), _) | (_, Err(error)) => Outcome::Failed(error.to_string()),
                (Ok(LogFold::Nothing), Ok(())) => Outcome::Nothing,
                (Ok(LogFold::Folded), Ok(())) => Outcome::Folded,
                (Ok(LogFold::Busy), Ok(())) => Outcome::Busy,
                (Ok(LogFold::LeftForALaterCommand), Ok(())) => Outcome::LeftForALaterCommand,
                (Ok(LogFold::Stopped(step)), Ok(())) => Outcome::Stopped(step),
            };
        }
    }
}

/// The reason a look held a fold back,
/// without the program behind it.
fn reason_of(holding: Holding) -> Hold {
    return holding.because;
}

/// What:
///  The look at the earlier commit service of the worktree whose Git directory this is,
///  processes only.
/// Why:
///   The look recognises an earlier helper by the journal it was started for,
/// so it is given the two folders of this worktree from the surroundings the caller filled:
/// the one below the earlier journals folder,
///  named by the worktree's instance,
/// and the shared one above every instance's own,
/// and nothing when the caller knows no state folder.
fn earlier_program_hold(
    directory: &Path,
    surroundings: &FoldSurroundings,
) -> Option<Hold> {
    let instance: String = instance_of(directory);
    let journals: Vec<PathBuf> = match surroundings.earlier_journals_folder.as_deref() {
        // The instance folder an earlier helper of this worktree was started for, and the folder it stands in.
        Some(folder) => vec![folder.join(instance.as_str()), folder.to_path_buf()],
        None => Vec::new(),
    };
    let look: ServiceLook = ServiceLook {
        instance,
        journals,
        own_pid: std::process::id(),
        own_user: effective_user(),
        ceiling: PROCESS_LOOK_CEILING,
    };
    return earlier_service_process_hold(look, surroundings.proc_root.as_path()).map(reason_of);
}

/// What:
///  Fold every kept name of `names` that exists twice in `directory`,
/// unless an earlier program may be writing.
/// Why:
///   The look runs only when something exists twice,
/// so a repository with nothing to fold pays only the `stat` calls.
///   `steps` lets a control stop the fold at a step,
/// as a kill would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldKeptNames(directory: string, names: KeptName[], surroundings: FoldSurroundings, steps: FoldSteps): FoldReport;
/// ```
pub fn fold_kept_names(
    directory: &Path,
    names: &[KeptName],
    surroundings: &FoldSurroundings,
    steps: &mut dyn FoldSteps,
) -> FoldReport {
    let mut wanted: Vec<KeptName> = Vec::new();
    for kept in names.iter().copied() {
        if needs_fold(directory, kept) {
            wanted.push(kept);
        }
    }
    if wanted.is_empty() {
        return FoldReport {
            held: None,
            outcomes: Vec::new(),
        };
    }
    if let Some(hold) = earlier_program_hold(directory, surroundings) {
        return FoldReport {
            held: Some(hold),
            outcomes: Vec::new(),
        };
    }
    let mut outcomes: Vec<(RenamedName, Outcome)> = Vec::new();
    for kept in wanted {
        let outcome: Outcome = fold_one(directory, kept, steps);
        let stopped: bool = matches!(outcome, Outcome::Stopped(_));
        outcomes.push((kept.name, outcome));
        if stopped {
            break;
        }
    }
    return FoldReport {
        held: None,
        outcomes,
    };
}

/// What:
///  The fold of one Git directory's kept names,
/// with the surroundings and steps given,
/// and its one line to standard error.
/// Why:
///   The surroundings name the process table and the state folder the look reads,
/// and a control must give its own:
/// a fold that reads the host's processes and services takes a different decision
///  depending on what else runs on the machine
/// (four controls of `kept_names_in_the_git_directories` deferred a fold because the
///  look met this host's own services on 2026-11-08).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// foldKeptNamesAndTell(directory, names, { procRoot: fixtureProc, stateDir: null }, steps);
/// ```
pub fn fold_kept_names_and_tell(
    directory: &Path,
    names: &[KeptName],
    surroundings: &FoldSurroundings,
    steps: &mut dyn FoldSteps,
) {
    let report: FoldReport = fold_kept_names(directory, names, surroundings, steps);
    if let Some(hold) = report.held
        && !WAIT_SAID.swap(true, Ordering::Relaxed)
    {
        let _written = std::io::stderr().write_all(waiting_line(directory, hold).as_bytes());
    }
    for (name, outcome) in &report.outcomes {
        if let Some(line) = failure_line(directory, *name, outcome)
            && !FAILURE_SAID.swap(true, Ordering::Relaxed)
        {
            let _written = std::io::stderr().write_all(line.as_bytes());
        }
    }
}

#[cfg(test)]
#[path = "earlier_names_folded_into_current_tests.rs"]
mod tests;
