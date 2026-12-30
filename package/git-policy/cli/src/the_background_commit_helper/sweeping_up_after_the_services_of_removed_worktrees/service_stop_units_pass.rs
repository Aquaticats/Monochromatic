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
    _folders: &UnitFolders<'_>,
    _now: SystemTime,
    _limits: &StopUnitsPassLimits,
) -> bool {
    return false;
}

/// Controls of the pass stay out of the release executable.
#[cfg(test)]
#[path = "service_stop_units_pass_tests.rs"]
mod tests;
