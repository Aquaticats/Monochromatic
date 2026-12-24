//! What:
//!  The pass that removes what is left of worktrees that are gone from the commit service's state folder,
//!  a bounded number of folders at a time,
//!  and the task of a serving service that runs it.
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
    state_dir_of_journal,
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
///  Import the folder of the session's runtime files.
/// Why:
///   Without it no one can tell whether a service runs,
///  and then nothing is cleaned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeDirectoryOfThisSession } from '../reaching_the_service/service_host_of_a_worktree';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session;
/// What:
///  Import the length of an instance's name.
/// Why:
///   Only folders named that way are journals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INSTANCE_LENGTH } from '../naming/the_name_a_worktrees_service_instance_answers_to';
/// ```
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::INSTANCE_LENGTH;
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
///  Import a guard that lowers this thread's disk priority until it is dropped.
/// Why:
///   A command a person waits for reads the disk first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoweredIoPriority } from '../making_a_worktree_quickly/idle_io_priority';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::idle_io_priority::LoweredIoPriority;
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
///  Import the start of a task on the service's async runtime.
/// Why:
///   The passes are spaced by a task that only waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an async function called without `await`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
/// What:
///  Import the running of a slow job on the blocking pool.
/// Why:
///   A pass blocks on the disk and leaves a place of the pool free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A worker pool's `run(job)`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget;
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

/// The file beside the journals that holds where the last pass ended.
const PLACE_FILE: &str = "service-cleaning";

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
    pub(crate) unmapped_untouched_for: Duration,
}

/// What:
///  The limits a serving service uses.
///  `from_secs` makes a `Duration` from a count of seconds.
/// Why:
///   Measured 2026-12-24 on a copy of 19,311 folders of one account:
///  see "What the state folder keeps,
///  and when it goes" in the specification for how long a pass of this size takes.
///  A minute between passes keeps the disk's share of them small,
///  and a day between walks is how soon a folder whose worktree is removed by hand is looked at again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_LIMITS: PassLimits = { foldersPerPass: 500, betweenPasses: 60_000, betweenRounds: 86_400_000, unmappedUntouchedFor: 86_400_000 };
/// ```
const SHIPPED_LIMITS: PassLimits = PassLimits {
    folders_per_pass: 500,
    between_passes: Duration::from_secs(60),
    between_rounds: Duration::from_secs(24 * 60 * 60),
    unmapped_untouched_for: Duration::from_secs(24 * 60 * 60),
};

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
///  Where the walk over the folders stands:
///  the last folder judged,
///  and the seconds since 1970 of the last pass and of the last finished walk.
/// Why:
///   Each pass goes on where the one before ended,
///  whichever service ran it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { after: string; passed: number; rounded: number };
/// ```
#[derive(Default)]
struct Place {
    /// The name of the last folder judged,
    /// empty between walks.
    after: String,
    /// When the last pass began.
    passed: u64,
    /// When the last walk over every folder ended.
    rounded: u64,
}

/// What:
///  Reads the place file,
///  and answers an empty place when there is none or it cannot be read.
/// Why:
///   A lost place costs one walk from the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlace(file: string): Place // lines of "key value"
/// ```
fn read_place(file: &Path) -> Place {
    // `let mut` with `::default()`: an empty value that the lines below fill.
    let mut place: Place = Place::default();
    // `let ... else` takes the text when the read worked, and leaves at once when it did not.
    let Ok(text) = read_plain_text(file) else {
        return place;
    };
    for line in text.lines() {
        // `split_once(' ')` cuts at the first space into two borrowed pieces.
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        if key == "after" {
            // `to_owned()` copies the borrowed piece into a string the place keeps.
            place.after = value.to_owned();
        } else if key == "passed" {
            // `parse().unwrap_or(0)`: the number, or 0 for text that is none.
            place.passed = value.parse().unwrap_or(0);
        } else if key == "rounded" {
            place.rounded = value.parse().unwrap_or(0);
        }
    }
    return place;
}

/// What:
///  Writes the place beside its name and renames it over the file,
///  and answers whether that worked.
/// Why:
///   A reader never sees half a place,
///  and a pass that cannot keep its place does not run,
///  because every pass would then judge the same folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePlace(file: string, place: Place): boolean // writeFileSync + renameSync
/// ```
fn write_place(
    file: &Path,
    place: &Place,
) -> bool {
    // `std::process::id()` is this process's number, so two services never write one staging file.
    let staging: PathBuf = file.with_extension(format!("new-{}", std::process::id()));
    let text: String = format!("after {}\npassed {}\nrounded {}\n", place.after, place.passed, place.rounded);
    // `and_then` renames only when the write worked.
    let written: std::io::Result<()> =
        std::fs::write(staging.as_path(), text).and_then(|()| return std::fs::rename(staging.as_path(), file));
    if let Err(error) = written {
        warn(format!("the state folders are not cleaned, because the place of the cleaning cannot be written to {} ({error})", file.display()).as_str());
        return false;
    }
    return true;
}

/// What:
///  The names of the journal folders after one name,
///  in the order of their names.
/// Why:
///   An order that does not change between passes is what lets a pass go on where the last ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersAfter = (journals: string, after: string): string[] => readdirSync(journals).filter((n) => isInstance(n) && n > after).sort();
/// ```
fn folders_after(
    journals: &Path,
    after: &str,
) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(journals) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    // `flatten()` skips the entries that could not be read.
    for entry in listing.flatten() {
        // `into_string()` answers the name only when it is text, which an instance's name always is.
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.len() == INSTANCE_LENGTH && name.as_str() > after {
            names.push(name);
        }
    }
    names.sort();
    return names;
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
    let marker: PathBuf = journal.join(KEPT_LOGGED_FILE);
    let sentence: String = format!("the state folder of instance {instance} is kept at {}, because {why}", journal.display());
    // `is_ok_and` is true only when the read worked and the text is the sentence.
    if read_plain_text(marker.as_path()).is_ok_and(|held| return held == sentence) {
        return;
    }
    if let Err(error) = std::fs::write(marker.as_path(), sentence.as_bytes()) {
        warn(format!("{} could not be written ({error}), so the next walk says this again", marker.display()).as_str());
    }
    warn(sentence.as_str());
    pass.said.push(sentence);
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
        // `.iter().any(...)` is `some`: a file, or a folder that another listed entry is inside.
        let holds_something: bool = !path.is_dir()
            || listed.iter().any(|other| return other.parent() == Some(path.as_path()));
        if holds_something {
            return false;
        }
    }
    let Ok(modified) = std::fs::metadata(journal).and_then(|found| return found.modified()) else {
        return false;
    };
    // `duration_since` answers an error for a time in the future, which is not old.
    return now.duration_since(modified).is_ok_and(|age| return age >= untouched_for);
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
        if std::fs::symlink_metadata(git_dir).is_err_and(|error| return error.kind() == std::io::ErrorKind::NotFound) {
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
        if !is_an_old_empty_folder(journal, listed.as_slice(), limits.unmapped_untouched_for, now) {
            // A young empty folder says nothing; one that holds a file cannot be matched and stays.
            if listed.iter().any(|path| return path.is_file()) {
                say_once(journal, instance, "it cannot be matched to a worktree and holds records; look at it and remove it yourself if nothing in it is wanted", pass);
            }
            return;
        }
    } else {
        match kept_entry_of(journal, &ClaimTime::read()) {
            Ok(None) => {}
            // `Kept::Read` is a record a client may still read: the folder waits without a word.
            Ok(Some(Kept::Read(_, _))) => return,
            Ok(Some(Kept::Work(entry, reason))) => {
                say_once(journal, instance, format!("it holds {entry}, {reason}").as_str(), pass);
                return;
            }
            Err(reason) => {
                say_once(journal, instance, reason.as_str(), pass);
                return;
            }
        }
    }
    // What: A closure, `|| ...`, is an arrow function that captures what it names.
    // Why:  The removal asks it again after the folder is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stillUnused = () => !aServiceIsThere(runtime, instance) && (!known || worktreeIsGone(gitDir));
    // ```
    let still_unused = || {
        if a_service_is_there(folders.runtime_dir, instance) {
            return false;
        }
        return match &mapped {
            UnitWorktree::Known(git_dir) => worktree_is_gone(git_dir.as_path()),
            UnitWorktree::Unmapped => true,
        };
    };
    match remove_what_was_listed(journal, listed.as_slice(), &still_unused) {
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
    let seconds: u64 = now.duration_since(UNIX_EPOCH).map_or(0, |since| return since.as_secs());
    // `saturating_sub` stops at 0 instead of wrapping when the clock stepped back.
    if seconds.saturating_sub(place.passed) < limits.between_passes.as_secs() {
        return pass;
    }
    if place.after.is_empty() && seconds.saturating_sub(place.rounded) < limits.between_rounds.as_secs() {
        return pass;
    }
    // The turn is written before the work, so another service that looks now leaves this stretch alone.
    place.passed = seconds;
    if !write_place(place_file.as_path(), &place) {
        return pass;
    }
    pass.was_due = true;
    let names: Vec<String> = folders_after(wrapper_state.join(JOURNAL_FOLDER).as_path(), place.after.as_str());
    let taken: usize = names.len().min(limits.folders_per_pass);
    // `&names[..taken]` is a borrowed view of the first `taken` entries.
    for instance in &names[..taken] {
        if own_instance == Some(instance.as_str()) {
            continue;
        }
        clean_one(folders, journal_of(wrapper_state.as_path(), instance).as_path(), instance, limits, now, &mut pass);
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

/// What:
///  Starts the task that runs a pass every so often for as long as this service runs.
/// Why:
///   No command waits for it:
///  it starts after the first interval,
///  and each pass is a slow job that reads the disk at idle priority.
///  A process that ends takes the task with it,
///  and every step it takes is safe to cut short.
///  A service started by hand with a journal of another shape,
///  or with no runtime folder,
///  cleans nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startCleaningBesideTheService(journal: string, instance: string): void // a task with a timer
/// ```
pub(crate) fn start_cleaning_beside_the_service(
    journal: &Path,
    instance: &str,
) {
    let Some(state) = state_dir_of_journal(journal, instance) else {
        return;
    };
    let Some(runtime_dir) = runtime_directory_of_this_session() else {
        return;
    };
    let own: String = instance.to_owned();
    // What: `spawn_on_runtime(async move { ... })` starts a task on the service's async runtime, as calling an async
    //       function without awaiting it; `move` hands the task the values it names.
    // Why:  Between two passes the task only waits, which holds no thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void (async () => { for (;;) { await sleep(betweenPasses); await inWorker(aQuietPass); } })();
    // ```
    let started = spawn_on_runtime(async move {
        loop {
            // `.await` waits for the timer without blocking a thread.
            tokio::time::sleep(SHIPPED_LIMITS.between_passes).await;
            // `.clone()` copies the paths, so the job owns its own and the loop keeps these.
            let runtime_of_pass: PathBuf = runtime_dir.clone();
            let state_of_pass: PathBuf = state.clone();
            let own_of_pass: String = own.clone();
            // What: The pass is a job of the blocking pool, among the slow jobs that leave one place of it free.
            // Why:  It blocks on the disk, and a push a person waits for never queues behind it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runASlowJob(() => aQuietPass(runtimeDir, stateDir, own));
            // ```
            let ran = run_a_slow_job_within_the_budget(move || {
                a_quiet_pass(runtime_of_pass.as_path(), state_of_pass.as_path(), own_of_pass.as_str());
            })
            .await;
            // `if let Err(error)` runs only when the job did not finish.
            if let Err(error) = ran {
                warn(format!("a pass over the state folders did not finish: {error}").as_str());
            }
        }
    });
    // `is_none`: the runtime could not take the task.
    if started.is_none() {
        warn("the state folders are not cleaned by this service: no task could be started");
    }
}

/// What:
///  One shipped pass at idle disk priority,
///  with one log line when it removed anything.
/// Why:
///   The priority is the thread's,
///  so it is lowered inside the job and restored when the guard is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aQuietPass(runtimeDir: string, stateDir: string, own: string): void
/// ```
fn a_quiet_pass(
    runtime_dir: &Path,
    state_dir: &Path,
    own: &str,
) {
    let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir,
        state_dir: Some(state_dir),
    };
    let pass: Pass = cleaning_pass(&folders, Some(own), &SHIPPED_LIMITS, SystemTime::now());
    if !pass.removed.is_empty() {
        log(format!("removed the state folders of {} gone worktrees", pass.removed.len()).as_str());
    }
}

/// Controls of the pass stay out of the release executable.
#[cfg(test)]
#[path = "service_state_cleaning_pass_tests.rs"]
mod tests;
