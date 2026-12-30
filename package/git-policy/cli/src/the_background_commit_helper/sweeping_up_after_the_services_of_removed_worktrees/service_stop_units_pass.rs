//! What:
//!  The pass of the commit service's upkeep that does what
//!  `git monochromatic-git-policy-cli service stop-units-of-removed-worktrees` does:
//!  ends the service of every removed worktree,
//!  removes its journal when the commanded sweep would remove it,
//!  and keeps a journal the commanded sweep would keep.
//! Why:
//!  A removed worktree left its journal,
//!  note and socket behind,
//!  and nobody types the command,
//!  so the leftovers only grew.
//!  The upkeep runs this pass at most once a day,
//!  under an exclusive hold on a note beside the journals,
//!  so two services of the account never run the sweep at the same moment.
//!  The pass changes nothing the commanded sweep keeps:
//!  it calls the same sweep with the same proofs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runTheStopUnitsPassIfDue(folders, now, limits); // true when this call ran the pass
//! ```

/// Import the two folders of an instance's files and the sweep of removed worktrees.
/// What:
///  `UnitFolders` names the runtime and state folders,
///  and `SweepOutcome` and `stop_units_of_gone_worktrees` are the commanded sweep and its answer.
/// Why:
///  The upkeep runs the same sweep and logs what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stopUnitsOfGoneWorktrees } from './service_units_of_removed_worktrees';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::{
    SweepOutcome,
    stop_units_of_gone_worktrees,
};
/// Import the folders type and the wrapper's folder name in the state folder.
/// What:
///  `UnitFolders` holds the runtime and state folders,
///  and `SERVICE_UNIT` is the wrapper's folder name below the state folder.
/// Why:
///  The pass's note stands beside the journals in the wrapper's state folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnitFolders } from '../finding/service_unit_folders';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// Import the private folder maker and the plain-file operations.
/// What:
///  `create_private_directory_all` makes a folder only its account may use,
///  `open_plain_file_to_hold` opens a plain file for an exclusive hold without following a link,
///  `read_plain_text` reads its words,
///  and `write_plain_file` replaces its words without following a link.
/// Why:
///  The note must never be a named pipe or a link,
///  and two services must hold it one at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openPlainFileToHold, readPlainText, writePlainFile } from './plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file_to_hold,
    read_plain_text,
    write_plain_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the service's log writers and the quiet failure recorder.
/// What:
///  `log` writes what happened,
///  `warn` writes what went wrong,
///  and `say_failure_once` writes the same failure once until it changes.
/// Why:
///  The pass writes one line to the service's journal for each pass,
///  and a note that cannot be opened must not write a line on every upkeep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, warn } from '../log_lines/service_timing_log_entry';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_place::say_failure_once;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// Import the open file handle.
/// What:
///  `File` owns one open file and keeps its state until it is dropped.
/// Why:
///  The exclusive hold on the note lasts as long as the open file lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the borrowed and owned path types.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  The note's path is built from the state folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a span of time and a moment of the wall clock.
/// What:
///  `Duration` is a span of time and `SystemTime` is a moment.
/// Why:
///  They space the passes out and date the note's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  The file name of the note that says when the last pass ran.
/// Why:
///  It stands beside the cleaning's place file in the wrapper's state folder,
///  so it belongs to the account and not to one repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASS_NOTE_FILE = 'service-units-sweep';
/// ```
const PASS_NOTE_FILE: &str = "service-units-sweep";

/// What:
///  The first word of the note while a pass runs.
/// Why:
///  A pass killed mid-way leaves this word,
///  and the next service waits before trying again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNING = 'running';
/// ```
const RUNNING: &str = "running";

/// What:
///  The first word of the note once a pass finished.
/// Why:
///  The next pass waits a day after this word's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DONE = 'done';
/// ```
const DONE: &str = "done";

/// What:
///  How long a pass waits between two complete passes,
///  and how long a `running` note whose holder has gone is believed.
/// Why:
///  The work is small when a few leftovers exist and grows with every removed worktree,
///  so once a day keeps it off the path of a person's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StopUnitsPassLimits { betweenPasses: Duration; abandonedRunning: Duration }
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct StopUnitsPassLimits {
    /// The least time between the end of one pass and the start of the next.
    pub(crate) between_passes: Duration,
    /// How long a `running` note is believed before a later service tries the pass again.
    pub(crate) abandoned_running: Duration,
}

/// What:
///  The limits a serving service uses.
/// Why:
///  A day spaces passes out,
///  and ten minutes is the abandoned time the whole-folder lock-holder sweep uses
///  (`the_note_that_lets_one_sweep_run_at_a_time.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_LIMITS = { betweenPasses: 86_400_000, abandonedRunning: 600_000 };
/// ```
pub(crate) const SHIPPED_LIMITS: StopUnitsPassLimits = StopUnitsPassLimits {
    between_passes: Duration::from_secs(24 * 60 * 60),
    abandoned_running: Duration::from_secs(10 * 60),
};

/// What:
///  The note file whose exclusive hold lets one pass run at a time.
/// Why:
///  The sweep looks at every instance of the account,
///  so two services must not run it at the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notePathOf(stateDir: string): string { return join(stateDir, 'monochromatic-git-policy-cli', 'service-units-sweep'); }
/// ```
fn note_path_of(state_dir: &Path) -> PathBuf {
    return state_dir.join(SERVICE_UNIT.current).join(PASS_NOTE_FILE);
}

/// What:
///  The seconds since 1970 of a moment,
///  or zero for a moment before it.
/// Why:
///  A clock before 1970 makes the next pass not due rather than due at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondsOf = (time: Date): number => Math.max(0, Math.floor(time.getTime() / 1000));
/// ```
fn seconds_of(time: SystemTime) -> u64 {
    return match time.duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs(),
        Err(_before_1970) => 0,
    };
}

/// What:
///  Takes the exclusive hold on the note that lets one pass run at a time,
///  or answers nothing while another service holds it.
/// Why:
///  A note that is read and written in steps is not enough for services that look together;
///  the kernel gives the hold to one of them and gives it back when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdOfThePass(note: string): FileHandle | undefined
/// ```
fn hold_of_the_pass(note: &Path) -> Option<File> {
    // What: `match` takes the open file out of `Ok`, or reports the failure and leaves.
    // Why:  a note that cannot be opened or held is not swept around.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let held; try { held = openPlainFileToHold(note); } catch (error) { sayFailureOnce(...); return undefined; }
    // ```
    let held: File = match open_plain_file_to_hold(note) {
        Ok(opened) => opened,
        Err(error) => {
            say_failure_once(
                "stopUnitsPassOpen",
                format!(
                    "the stop-units pass did not run: its note {} could not be opened ({error})",
                    note.display()
                ),
            );
            return None;
        }
    };
    // What: `try_lock` asks for an exclusive hold without waiting.
    //       `WouldBlock` is another open file holding it.
    // Why:  a pass that already runs is left alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tryFlock(held) ? held : undefined;
    // ```
    return match held.try_lock() {
        Ok(()) => Some(held),
        Err(std::fs::TryLockError::WouldBlock) => None,
        Err(std::fs::TryLockError::Error(error)) => {
            say_failure_once(
                "stopUnitsPassHold",
                format!(
                    "the stop-units pass did not run: its note {} could not be held ({error})",
                    note.display()
                ),
            );
            None
        }
    };
}

/// What:
///  The number `word` spells,
///  or nothing when it is not a decimal number.
/// Why:
///  A damaged note's number is no time a pass can be dated from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondsWord = (word: string): number | undefined => /^\d+$/.test(word) ? Number(word) : undefined;
/// ```
fn seconds_word(word: &str) -> Option<u64> {
    return word.parse::<u64>().ok();
}

/// What:
///  Whether the pass is due now,
///  read from the note's first two words.
/// Why:
///  A finished pass waits a day;
///  a pass killed while running waits ten minutes;
///  a damaged or missing note runs one at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passIsDue(note: string, nowSeconds: number, limits: StopUnitsPassLimits): boolean
/// ```
fn pass_is_due(
    note: &Path,
    now_seconds: u64,
    limits: &StopUnitsPassLimits,
) -> bool {
    // What: the note's text, or nothing when it cannot be read as a plain file.
    // Why:  a note that cannot be read says no pass has completed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readPlainText(note); if (!text) return true;
    // ```
    let Ok(text) = read_plain_text(note) else {
        return true;
    };
    // What: an iterator over the note's whitespace-separated words.
    // Why:  the note holds a state word and a number of seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = text.split(/\s+/);
    // ```
    let mut words = text.split_whitespace();
    // What: `let Some(..) else` leaves with due when a word is missing.
    // Why:  a damaged note runs a pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = words.next(); const stated = words.next(); if (!state || !stated) return true;
    // ```
    let Some(state) = words.next() else {
        return true;
    };
    // What: the number the second word spells, or nothing when it is not a number.
    // Why:  a damaged note runs a pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = Number(words.next()); if (!Number.isInteger(stated)) return true;
    // ```
    let Some(stated) = words.next().and_then(seconds_word) else {
        return true;
    };
    // What: a note that lies in the future is taken as old.
    // Why:  only a clock set back makes a pass start early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stated > nowSeconds) return true;
    // ```
    if stated > now_seconds {
        return true;
    }
    // What: `saturating_sub` is the age in seconds without wrapping.
    // Why:  the age decides whether the stated state has waited long enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = nowSeconds - stated;
    // ```
    let age: u64 = now_seconds.saturating_sub(stated);
    // What: `match` picks the waiting time the state word names.
    // Why:  a running pass waits ten minutes and a done pass waits a day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === 'running') return age >= limits.abandonedRunning.asSeconds();
    // if (state === 'done') return age >= limits.betweenPasses.asSeconds();
    // return true;
    // ```
    return match state {
        RUNNING => age >= limits.abandoned_running.as_secs(),
        DONE => age >= limits.between_passes.as_secs(),
        _ => true,
    };
}

/// What:
///  Writes the note's state word and seconds,
///  of its own failure said once,
///  and answers whether the write worked.
/// Why:
///  A pass that cannot keep its note does not run,
///  because every upkeep would otherwise run it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNote(note: string, state: string, seconds: number): boolean
/// ```
fn write_note(
    note: &Path,
    state: &str,
    seconds: u64,
) -> bool {
    // What: the note's text, one line ending in a newline.
    // Why:  the reader takes the state word and the number from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${state} ${seconds}\n`;
    // ```
    let text: String = format!("{state} {seconds}\n");
    // What: `write_plain_file` writes the file without following a link.
    // Why:  the note never becomes a link or a pipe target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writePlainFile(note, text); return true; } catch (error) { sayFailureOnce(...); return false; }
    // ```
    return match write_plain_file(note, text.as_bytes()) {
        Ok(()) => true,
        Err(error) => {
            say_failure_once(
                "stopUnitsPassWrite",
                format!(
                    "the stop-units pass could not write its note {} ({error})",
                    note.display()
                ),
            );
            false
        }
    };
}

/// What:
///  Says in the service's journal what one pass did,
///  in one line.
/// Why:
///  A person reading the journal learns what went without one line for every item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logPassOutcome(outcome: SweepOutcome): void
/// ```
fn log_pass_outcome(outcome: &SweepOutcome) {
    // What: one line with the counts of what went, stayed and failed.
    // Why:  the counts say what went without growing with the number of leftovers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = `the stop-units pass: ended ${outcome.stopped.length} ...`;
    // ```
    let line: String = format!(
        "the stop-units pass: ended {} services of removed worktrees, removed {} journals, kept {} journals, failed to end {} services",
        outcome.stopped.len(),
        outcome.journals_removed.len(),
        outcome.journals_kept.len(),
        outcome.failed.len()
    );
    // What: `if` picks the priority: warning when a service could not be ended, ordinary otherwise.
    // Why:  a failed ending needs a person's eye, and a finished pass does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.failed.length) warn(line); else log(line);
    // ```
    if outcome.failed.is_empty() {
        log(line.as_str());
    } else {
        warn(line.as_str());
    }
}

/// What:
///  Runs the stop-units sweep when a pass is due,
///  or does nothing when one is not due or another service holds the note.
///  Answers whether this call ran the pass.
/// Why:
///  The upkeep calls it after every landed commit,
///  and the note keeps it to one pass a day for the whole account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheStopUnitsPassIfDue(folders: UnitFolders, now: Date, limits: StopUnitsPassLimits): boolean
/// ```
pub(crate) fn run_the_stop_units_pass_if_due(
    folders: &UnitFolders<'_>,
    now: SystemTime,
    limits: &StopUnitsPassLimits,
) -> bool {
    // What: `let Some(..) else` leaves when the account's state folder is unknown.
    // Why:  the note and the journals both stand under that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = folders.stateDir; if (!state) return false;
    // ```
    let Some(state) = folders.state_dir else {
        return false;
    };
    // What: the wrapper's own folder below the state folder.
    // Why:  the pass's note stands beside the cleaning's place and the journals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperState = join(state, SERVICE_UNIT);
    // ```
    let wrapper_state: PathBuf = state.join(SERVICE_UNIT.current);
    // What: makes the folder when it is not there.
    // Why:  the note cannot be written under a folder that does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirPrivate(wrapperState, { recursive: true });
    // ```
    if let Err(error) = create_private_directory_all(wrapper_state.as_path()) {
        say_failure_once(
            "stopUnitsPassFolder",
            format!(
                "the stop-units pass did not run: its folder {} could not be made ({error})",
                wrapper_state.display()
            ),
        );
        return false;
    }
    // What: the note file's path under the state folder.
    // Why:  the hold and the state words live in that one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = notePathOf(state);
    // ```
    let note: PathBuf = note_path_of(state);
    // What: takes the exclusive hold on the note, or nothing when another service has it.
    // Why:  two services must not run the account-wide sweep at the same moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hold = holdOfThePass(note); if (!hold) return false;
    // ```
    let Some(hold) = hold_of_the_pass(note.as_path()) else {
        return false;
    };
    // What: the moment of this pass counted in seconds since 1970.
    // Why:  the note's number is written in those seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = secondsOf(now);
    // ```
    let seconds: u64 = seconds_of(now);
    // What: leaves when the note says the pass is not due.
    // Why:  a finished pass waits a day, and a killed pass waits its abandoned time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!passIsDue(note, seconds, limits)) return false;
    // ```
    if !pass_is_due(note.as_path(), seconds, limits) {
        let _unlocked: std::io::Result<()> = hold.unlock();
        return false;
    }
    // What: writes `running` before doing any work.
    // Why:  another service that finds the hold free after a kill waits instead of repeating it at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!writeNote(note, RUNNING, seconds)) return false;
    // ```
    if !write_note(note.as_path(), RUNNING, seconds) {
        let _unlocked: std::io::Result<()> = hold.unlock();
        return false;
    }
    // What: the sweep the person's command runs, with the same proofs.
    // Why:  what the command keeps the upkeep keeps too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = stopUnitsOfGoneWorktrees(folders);
    // ```
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(folders);
    // What: says in the journal what this pass did.
    // Why:  a person can read what went without one line per item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // logPassOutcome(outcome);
    // ```
    log_pass_outcome(&outcome);
    // What: writes `done` with this pass's time.
    // Why:  the next pass waits a day after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeNote(note, DONE, seconds);
    // ```
    let _written: bool = write_note(note.as_path(), DONE, seconds);
    // What: gives up the exclusive hold before answering.
    // Why:  a later pass of another service can run once this one ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hold.unlock();
    // ```
    let _unlocked: std::io::Result<()> = hold.unlock();
    return true;
}

/// Controls of the pass stay out of the release executable.
#[cfg(test)]
#[path = "service_stop_units_pass_tests.rs"]
mod tests;
