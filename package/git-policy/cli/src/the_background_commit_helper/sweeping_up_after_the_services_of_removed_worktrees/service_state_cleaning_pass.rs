//! What:
//!  The pass that removes what is left of worktrees that are gone from the commit service's state folder,
//!  a bounded number of folders at a time,
//!  judged one by one;
//!  `service_state_cleaning_task.rs` runs it beside a serving service.
//! Why:
//!  The folder holds one journal folder for every worktree a service ever served,
//!  and nothing removed them without a person typing a command.
//!  The specification's section "What the state folder keeps,
//!  and when it goes" states each rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! setInterval(() => cleaningPass(folders, ownInstance, limits, new Date()), BETWEEN_PASSES);
//! ```

/// What:
///  Import the two places a service's files are in,
///  and the answer to which worktree an instance serves.
/// Why:
///   Every folder is judged by its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnitFolders, UnitWorktree, worktreeIsGone, worktreeOf } from '../finding/service_unit_folders';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::{
    UnitFolders,
    UnitWorktree,
    worktree_is_gone,
    worktree_of,
};
/// What:
///  Import the question whether an instance has a socket file or a note.
/// Why:
///   Only such an instance has files in the runtime folder to take away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasUnits } from './service_instances_with_units_and_their_survey';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::has_units;
/// What:
///  Import the judgment of what a journal folder still owes.
/// Why:
///   The sweep a person runs and this pass keep the same things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptEntryOf, Kept, KEPT_LOGGED_FILE } from './service_files_of_a_stopped_instance_journal_entries';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::{
    KEPT_LOGGED_FILE,
    Kept,
    kept_entry_of,
};
/// What:
///  Import the place of the walk over the folders:
///  reading it,
///  writing it and listing what follows it.
/// Why:
///   The pass goes on where the last one ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlace, writePlace, foldersAfter } from './service_state_cleaning_place';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_place::{
    PLACE_FILE,
    Place,
    folders_after,
    read_place,
    write_place,
};
/// What:
///  Import the removal that takes only what was listed.
/// Why:
///   A service that arrives loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listedIn, removeWhatWasListed } from './service_journal_removal_of_what_was_judged';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_journal_removal_of_what_was_judged::{
    listed_in,
    remove_what_was_listed,
};
/// What:
///  Import the question whether a service of an instance runs or is arriving.
/// Why:
///   Its folder is its own while it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServiceIsThere } from '../what_the_commit_service_keeps/service_is_gone_after_a_stop';
/// ```
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::a_service_is_there;
/// What:
///  Import the ending of the retry plans whose repository is gone.
/// Why:
///   Such a push can never be made,
///  so it is settled before the folder is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endPlansOfGoneRepositories } from '../what_the_commit_service_keeps/service_plans_of_a_gone_repository';
/// ```
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_plans_of_a_gone_repository::end_plans_of_gone_repositories;
/// What:
///  Import the removal of a gone instance's socket file and note.
/// Why:
///   They name an instance that has nothing left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forgetStoppedInstance } from '../what_the_commit_service_keeps/service_files_a_gone_instance_left';
/// ```
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_files_a_gone_instance_left::forget_stopped_instance;
/// What:
///  Import the removal of the trimmed finished records and the count that is always kept.
/// Why:
///   A standing worktree's journal loses only what a service's start would remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pruneDone, DONE_RETAINED } from '../landing_commits/service_journal_records_read_from_the_journal';
/// ```
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::{
    DONE_RETAINED,
    prune_done,
};
/// What:
///  Import a reading of the machine's clocks.
/// Why:
///   The age of a finished record is judged by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClaimTime } from '../queued_work_item/claim_time';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
/// What:
///  Import the names of the folders the journals are in.
/// Why:
///   The pass lists them,
///  and keeps its place beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_FOLDER, journalOf } from '../log_lines/service_journal_folder_of_an_instance';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::{
    JOURNAL_FOLDER,
    journal_of,
};
/// What:
///  Import the two writers of the service's log.
/// Why:
///   What is kept and what is removed is said there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, warn } from '../log_lines/service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// What:
///  Import the name the state folder has.
/// Why:
///   Every path of this program's state starts with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_UNIT } from '../names/wrapper_names_old_and_new';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// What:
///  Import the reading of a small file that is certainly a plain file.
/// Why:
///   A named pipe put where a note belongs cannot hold the pass for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText } from '../opening_only_a_plain_file/plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// What:
///  Import Rust's borrowed and owned path types.
/// Why:
///   Folders are lent in and paths are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Import a length of time and a moment of the wall clock.
/// Why:
///   The pass is spaced out by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: numbers of milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  How far one pass goes and how passes are spaced.
///  `usize` is the unsigned integer lists are counted in (siblings `u32`,
///  `u64`).
/// Why:
///   A control runs pass after pass,
///  which the shipped spacing would not allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassLimits = { foldersPerPass: number; betweenPasses: number; betweenRounds: number; unmappedUntouchedFor: number };
/// ```
pub(crate) struct PassLimits {
    /// The most folders one pass judges.
    pub(crate) folders_per_pass: usize,
    /// The least time between two passes of one account.
    pub(crate) between_passes: Duration,
    /// The least time between the end of one walk over every folder and the start of the next.
    pub(crate) between_rounds: Duration,
    /// How long an empty folder that names no worktree has to lie untouched.
    pub(crate) quiet_before_a_folder_without_proof_goes: Duration,
}

/// What:
///  What one pass did.
///  `#[derive(Debug, Default)]` has the compiler write how the value is printed and what an empty one is.
/// Why:
///   The log line and the controls read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pass = { wasDue: boolean; removed: string[]; said: string[] };
/// ```
#[derive(Debug, Default)]
pub(crate) struct Pass {
    /// Whether the time for a pass had come.
    pub(crate) was_due: bool,
    /// The instances whose folders went.
    pub(crate) removed: Vec<String>,
    /// The sentences about folders that stay,
    /// each said for the first time.
    pub(crate) said: Vec<String>,
}

/// What:
///  Says once why a folder stays:
///  the sentence is written into the folder,
///  and a folder that holds the same sentence is said nothing about.
///  `&mut Pass` lends the pass so that it can be added to.
/// Why:
///   A walk a day would otherwise repeat the same line for as long as the folder stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayOnce(journal: string, instance: string, why: string, pass: Pass): void
/// ```
fn say_once(
    journal: &Path,
    instance: &str,
    why: &str,
    pass: &mut Pass,
) {
    // A folder that is not there was removed by another service's pass, so there is nothing to say about it.
    if !journal.is_dir() {
        return;
    }
    let marker: PathBuf = journal.join(KEPT_LOGGED_FILE);
    let sentence: String = format!(
        "the state folder of instance {instance} is kept at {}, because {why}",
        journal.display()
    );
    // `matches!` with a condition is true only when the read worked and the text is the sentence.
    if matches!(read_plain_text(marker.as_path()), Ok(held) if held == sentence) {
        return;
    }
    if let Err(error) = std::fs::write(marker.as_path(), sentence.as_bytes()) {
        warn(
            format!(
                "{} could not be written ({error}), so the next walk says this again",
                marker.display()
            )
            .as_str(),
        );
    }
    warn(sentence.as_str());
    pass.said.push(sentence);
}

/// What:
///  Whether one of the listed entries is directly inside a folder.
/// Why:
///   A folder that holds an entry is not an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAListedEntry = (folder: string, listed: string[]): boolean => listed.some((p) => dirname(p) === folder);
/// ```
fn holds_a_listed_entry(
    folder: &Path,
    listed: &[PathBuf],
) -> bool {
    for other in listed {
        if other.parent() == Some(folder) {
            return true;
        }
    }
    return false;
}

/// What:
///  What the removal asks about before and after it takes a folder:
///  whose folder it is.
///  `<'a>` says the value only borrows,
///  and cannot outlive what it borrows from.
/// Why:
///   The removal takes a named function and one value,
///  and this is the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Owner = { runtimeDir: string; instance: string; gitDir: string | undefined };
/// ```
struct Owner<'a> {
    /// The folder of the session's runtime files.
    runtime_dir: &'a Path,
    /// The instance the folder is named by.
    instance: &'a str,
    /// The Git directory of its worktree,
    /// when the folder maps to one.
    git_dir: Option<&'a Path>,
}

/// What:
///  Whether no service of the instance is there and its worktree is still gone.
/// Why:
///   Either one coming back is somebody using the folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isStillUnused = (o: Owner): boolean => !aServiceIsThere(o) && (o.gitDir === undefined || worktreeIsGone(o.gitDir));
/// ```
fn is_still_unused(owner: &Owner<'_>) -> bool {
    if a_service_is_there(owner.runtime_dir, owner.instance) {
        return false;
    }
    return match owner.git_dir {
        Some(git_dir) => worktree_is_gone(git_dir),
        None => true,
    };
}

/// What:
///  Whether a folder that names no worktree holds only empty directories and has lain untouched.
/// Why:
///   Such a folder holds nothing to lose;
///  the age leaves the folder a service has just made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAnOldEmptyFolder(journal: string, listed: string[], untouchedFor: number, now: number): boolean
/// ```
fn is_an_old_empty_folder(
    journal: &Path,
    listed: &[PathBuf],
    untouched_for: Duration,
    now: SystemTime,
) -> bool {
    for path in listed {
        // A file, or a folder that another listed entry is inside.
        if !path.is_dir() || holds_a_listed_entry(path.as_path(), listed) {
            return false;
        }
    }
    let Ok(found) = std::fs::metadata(journal) else {
        return false;
    };
    let Ok(modified) = found.modified() else {
        return false;
    };
    // `duration_since` answers an error for a time in the future, which is not old.
    return match now.duration_since(modified) {
        Ok(age) => age >= untouched_for,
        Err(_in_the_future) => false,
    };
}

/// What:
///  Whether one of the listed entries is a file.
/// Why:
///   A folder that maps to no worktree and holds a record is said once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAFile = (listed: string[]): boolean => listed.some((p) => statSync(p).isFile());
/// ```
fn holds_a_file(listed: &[PathBuf]) -> bool {
    for path in listed {
        if path.is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///  Judges one folder and removes it,
///  trims it or leaves it.
/// Why:
///   One function so that each folder is judged alone and a fault in one stops no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanOne(folders: UnitFolders, instance: string, limits: PassLimits, now: Date, pass: Pass): void
/// ```
fn clean_one(
    folders: &UnitFolders<'_>,
    journal: &Path,
    instance: &str,
    limits: &PassLimits,
    now: SystemTime,
    pass: &mut Pass,
) {
    // A service that runs or arrives writes into its folder, so nothing about it is decided.
    if a_service_is_there(folders.runtime_dir, instance) {
        return;
    }
    let mapped: UnitWorktree = worktree_of(folders, instance);
    // `if let ... = &mapped` runs only for a known worktree, and borrows its path.
    if let UnitWorktree::Known(git_dir) = &mapped
        && !worktree_is_gone(git_dir.as_path())
    {
        // Standing, or out of reach for now: only finished records no client can ask about go.
        let _pruned: usize = prune_done(journal, DONE_RETAINED, &ClaimTime::read());
        // A Git directory that is not there and is not proven gone keeps its folder, which the log says.
        if matches!(std::fs::symlink_metadata(git_dir), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        {
            say_once(journal, instance, format!("its Git directory {} is missing and nothing proves it deleted: the folder above it may be where a drive that is not mounted goes", git_dir.display()).as_str(), pass);
        }
        return;
    }
    if matches!(mapped, UnitWorktree::Known(_)) {
        let ended: Vec<String> = end_plans_of_gone_repositories(journal);
        if !ended.is_empty() {
            // `join(", ")` as in TS.
            log(format!("the pushes of instance {instance} end without another try, because their repository is gone: {}", ended.join(", ")).as_str());
        }
    }
    // The list is taken before the judgment, so what is written after it is never removed.
    let listed: Vec<PathBuf> = match listed_in(journal) {
        Ok(listed) => listed,
        Err(reason) => {
            say_once(journal, instance, reason.as_str(), pass);
            return;
        }
    };
    if matches!(mapped, UnitWorktree::Unmapped) {
        if !is_an_old_empty_folder(
            journal,
            listed.as_slice(),
            limits.quiet_before_a_folder_without_proof_goes,
            now,
        ) {
            // A young empty folder says nothing; one that holds a file cannot be matched and stays.
            if holds_a_file(listed.as_slice()) {
                say_once(
                    journal,
                    instance,
                    "it cannot be matched to a worktree and holds records; look at it and remove it yourself if nothing in it is wanted",
                    pass,
                );
            }
            return;
        }
    } else {
        match kept_entry_of(journal, &ClaimTime::read()) {
            Ok(None) => {}
            // `Kept::Read` is a record a client may still read: the folder waits without a word.
            Ok(Some(Kept::Read(_, _))) => return,
            Ok(Some(Kept::Work(entry, reason))) => {
                say_once(
                    journal,
                    instance,
                    format!("it holds {entry}, {reason}").as_str(),
                    pass,
                );
                return;
            }
            Err(reason) => {
                say_once(journal, instance, reason.as_str(), pass);
                return;
            }
        }
    }
    // `match ... => Some(..)` / `None`: the Git directory when the folder maps to one.
    let owner: Owner<'_> = Owner {
        runtime_dir: folders.runtime_dir,
        instance,
        git_dir: match &mapped {
            UnitWorktree::Known(git_dir) => Some(git_dir.as_path()),
            UnitWorktree::Unmapped => None,
        },
    };
    match remove_what_was_listed(journal, listed.as_slice(), &owner, is_still_unused) {
        Ok(true) => {
            if has_units(folders, instance) {
                forget_stopped_instance(folders.runtime_dir, instance);
            }
            pass.removed.push(instance.to_owned());
        }
        Ok(false) => {}
        Err(reason) => say_once(journal, instance, reason.as_str(), pass),
    }
}

/// What:
///  One pass:
///  when one is due,
///  judges the next folders after the place the last pass ended,
///  at most `folders_per_pass` of them.
///  `Option<&str>` is a borrowed string or nothing.
/// Why:
///   A pass that is not due reads one small file and does nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleaningPass(folders: UnitFolders, ownInstance: string | undefined, limits: PassLimits, now: Date): Pass
/// ```
pub(crate) fn cleaning_pass(
    folders: &UnitFolders<'_>,
    own_instance: Option<&str>,
    limits: &PassLimits,
    now: SystemTime,
) -> Pass {
    let mut pass: Pass = Pass::default();
    let Some(state) = folders.state_dir else {
        return pass;
    };
    let wrapper_state: PathBuf = state.join(SERVICE_UNIT.current);
    let place_file: PathBuf = wrapper_state.join(PLACE_FILE);
    let mut place: Place = read_place(place_file.as_path());
    // A clock before 1970 reads as 0, which makes no pass due.
    let seconds: u64 = match now.duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs(),
        Err(_before_1970) => 0,
    };
    // `saturating_sub` stops at 0 instead of wrapping when the clock stepped back.
    if seconds.saturating_sub(place.passed) < limits.between_passes.as_secs() {
        return pass;
    }
    if place.after.is_empty()
        && seconds.saturating_sub(place.rounded) < limits.between_rounds.as_secs()
    {
        return pass;
    }
    // The turn is written before the work, so another service that looks now leaves this stretch alone.
    place.passed = seconds;
    if !write_place(place_file.as_path(), &place) {
        return pass;
    }
    pass.was_due = true;
    let names: Vec<String> = folders_after(
        wrapper_state.join(JOURNAL_FOLDER).as_path(),
        place.after.as_str(),
    );
    let taken: usize = names.len().min(limits.folders_per_pass);
    // `&names[..taken]` is a borrowed view of the first `taken` entries.
    for instance in &names[..taken] {
        if own_instance == Some(instance.as_str()) {
            continue;
        }
        clean_one(
            folders,
            journal_of(wrapper_state.as_path(), instance).as_path(),
            instance,
            limits,
            now,
            &mut pass,
        );
    }
    if taken == names.len() {
        place.after = String::new();
        place.rounded = seconds;
    } else {
        place.after = names[taken - 1].clone();
    }
    let _kept: bool = write_place(place_file.as_path(), &place);
    return pass;
}

/// Controls of the pass stay out of the release executable.
#[cfg(test)]
#[path = "service_state_cleaning_pass_tests.rs"]
mod tests;
