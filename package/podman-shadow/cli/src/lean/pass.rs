//! One pass:
//! the clock,
//! the lock against a second pass,
//! Podman's containers,
//! images and volumes,
//! then the pause
//! processes.

/// What:
/// `use std::fs::File;` imports an open file.
/// Why:
/// The lock of a pass is held on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a file handle
/// ```
use std::fs::File;

/// What:
/// `use std::collections::HashSet;` imports the set of source words that keep named images and volumes.
/// Why:
/// Each checkout's words are added to one set before the judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set<string>
/// ```
use std::collections::HashSet;

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and the owned path types.
/// Why:
/// Folders are lent in and built here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // strings
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use std::time::{Duration, SystemTime, UNIX_EPOCH};` imports the span of the deadline and the wall clock.
/// Why:
/// Ages are counted from the wall clock in seconds since 1970.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now()
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
/// `use monochromatic_old_leftover_removal::clock::{Judgement, keep_everything_note};` imports what the clock rule tells a pass and the sentence for a pass that removes nothing.
/// Why:
/// A clock record that cannot be read stops every removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Judgement, keepEverythingNote } from 'old-leftover-removal';
/// ```
use monochromatic_old_leftover_removal::clock::{
    Judgement,
    keep_everything_note,
};

/// What:
/// `use monochromatic_old_leftover_removal::deadline::Deadline;` imports the bound of the pass.
/// Why:
/// No removal starts after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from 'old-leftover-removal';
/// ```
use monochromatic_old_leftover_removal::deadline::Deadline;

/// What:
/// `use crate::lean::age_bars::GRACE_SECONDS;` imports the seven-day bar.
/// Why:
/// Named images,
/// volumes and stopped containers wait that long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRACE_SECONDS } from './age_bars.ts';
/// ```
use crate::lean::age_bars::GRACE_SECONDS;

/// What:
/// `use crate::lean::clock_of_this_program::judge_the_clock;` imports the clock rule over this program's record.
/// Why:
/// The pass reads it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judgeTheClock } from './clock_of_this_program.ts';
/// ```
use crate::lean::clock_of_this_program::judge_the_clock;

/// What:
/// `use crate::lean::container_references::collect_references;` imports the reader of the words a repository's sources hold.
/// Why:
/// An image or volume the sources name stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectReferences } from './container_references.ts';
/// ```
use crate::lean::container_references::collect_references;

/// What:
/// `use crate::lean::pause_processes::{PauseEnvironment, Scope, end_dead_pause_processes};` imports the step over Podman's pause processes and what it runs on.
/// Why:
/// A pass ends the dead ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PauseEnvironment, endDeadPauseProcesses } from './pause_processes.ts';
/// ```
use crate::lean::pause_processes::{
    PauseEnvironment,
    Scope,
    end_dead_pause_processes,
};

/// What:
/// `use crate::lean::podman_cleanup::{PodmanOutcome, clean_podman, summary_lines};` imports the removal of containers,
/// images and volumes and its summary.
/// Why:
/// This is the step the program is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanPodman, summaryLines } from './podman_cleanup.ts';
/// ```
use crate::lean::podman_cleanup::{
    KeepCause,
    PodmanOutcome,
    clean_podman_with,
    summary_lines,
};

/// What:
/// `use crate::lean::podman_real::{RealPodman, repository_of, why_podman_cannot_be_used};` imports the real Podman and the two questions asked before the pass.
/// Why:
/// Where Podman or the repository is missing,
/// nothing is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RealPodman, repositoryOf, whyPodmanCannotBeUsed } from './podman_real.ts';
/// ```
use crate::lean::podman_real::{
    RealPodman,
    repository_of,
    why_podman_cannot_be_used,
};

/// What:
/// `use crate::remembered_checkouts::{...};` imports the records of checkouts in which podman was called.
/// Why:
/// A pass without `--repository` reads the names from all remembered checkouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forgetCheckout, parentIsThereAndReadable, readRememberedCheckouts } from './remembered_checkouts.ts';
/// ```
use crate::remembered_checkouts::{
    forget_checkout,
    parent_is_there_and_readable,
    read_remembered_checkouts,
};

/// The exit status of a pass that judged everything it lists and failed at nothing.
pub const PASS_RAN: u8 = 0;

/// The exit status of a pass that could not use Podman,
/// found no repository,
/// could not read its clock record,
/// or had a listing or a removal refused.
pub const SOMETHING_FAILED: u8 = 1;

/// The name of the lock file in the state directory.
const LOCK_FILE_NAME: &str = "pass.lock";

/// What:
///     `Pass` is what a pass is asked to do.
///     `Option<PathBuf>` is a path or nothing (its sibling `PathBuf` is always a path).
/// Why:
///     The command line and the tests both state it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pass = { dryRun: boolean; deadline: number; repository: string; state?: string };
/// ```
#[derive(Clone, Debug)]
pub struct Pass {
    /// Whether nothing is removed and no process is ended.
    pub dry_run: bool,
    /// How long the pass may take.
    pub limit: Duration,
    /// A folder of the repository whose sources name what stays,
    /// in addition to every remembered checkout.
    pub repository: Option<PathBuf>,
    /// Where the clock record and the lock are kept,
    /// if the account names such a place.
    pub state: Option<PathBuf>,
}

/// What:
///     The folder under the state home that holds `clock` and `pass.lock`.
/// Why:
///     It stays named `podman-lean`,
///     the name the old installed program used,
///     so an older installed timer and this subcommand share one clock record and one lock:
///     a new name would start every age anew and let both ask for the same removals at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FOLDER_NAME = 'podman-lean';
/// ```
const STATE_FOLDER_NAME: &str = "podman-lean";

/// What:
///     `state_directory` is `$XDG_STATE_HOME/podman-lean`,
///     or `~/.local/state/podman-lean`,
///     or nothing when neither
///     variable is set.
///     `var_os` reads a variable of the environment;
///     `?` returns nothing at once when it is unset.
/// Why:
///     The clock record and the lock have to be at the same place from one pass to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateDirectory = (): string | undefined
/// ```
pub fn state_directory() -> Option<PathBuf> {
    if let Some(chosen) =
        std::env::var_os("XDG_STATE_HOME").filter(|value| return !value.is_empty())
    {
        return Some(PathBuf::from(chosen).join(STATE_FOLDER_NAME));
    }
    let home: PathBuf =
        PathBuf::from(std::env::var_os("HOME").filter(|value| return !value.is_empty())?);
    return Some(home.join(".local").join("state").join(STATE_FOLDER_NAME));
}

/// What:
///     `lock_the_pass` takes the lock a removing pass holds until it ends:
///     `Ok(Some(file))` holds it,
///     `Ok(None)` means another process holds it,
///     `Err` that it could not be taken.
///     The kernel frees the lock when the file closes,
///     also when the process is killed.
/// Why:
///     A pass from the timer and one a person starts would otherwise both ask for the same removals,
///     and the second
///     would report as failures the things the first had removed.
///     The lock covers one account's pass and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockThePass(state: string): FileHandle | undefined // flock, non-blocking
/// ```
pub fn lock_the_pass(state: &Path) -> Result<Option<File>, String> {
    std::fs::create_dir_all(state).map_err(|error| return error.to_string())?;
    let file: File = File::options()
        .create(true)
        .append(true)
        .open(state.join(LOCK_FILE_NAME))
        .map_err(|error| return error.to_string())?;
    return match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(error)) => Err(error.to_string()),
    };
}

/// What:
///     `run_pass` does the pass,
///     hands each line of its summary to `say` (`&mut dyn FnMut(&str)` is any function,
///     lent,
///     that may change what it holds),
///     and answers its exit status.
///     `u8` is a small whole number (0 to 255),
///     the width an
///     exit status has;
///     its sibling `i32` would allow values the system cuts off.
/// Why:
///     The whole program past its command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPass(pass: Pass, podman: string): number
/// ```
pub fn run_pass(
    pass: &Pass,
    podman_program: &Path,
    pause: &PauseEnvironment,
    say: &mut dyn FnMut(&str),
) -> u8 {
    // What: `_lock` keeps the open file, and so the lock, until this function returns.
    // Why: a dry run changes nothing and takes no lock.
    let mut _lock: Option<File> = None;
    if !pass.dry_run {
        match &pass.state {
            Some(state) => match lock_the_pass(state) {
                Ok(Some(file)) => _lock = Some(file),
                Ok(None) => {
                    say("another pass is running, so this one does nothing");
                    return PASS_RAN;
                }
                Err(reason) => {
                    say(&format!(
                        "the lock of a pass could not be taken in {}: {reason}, so nothing was done",
                        state.display()
                    ));
                    return SOMETHING_FAILED;
                }
            },
            None => say(
                "neither XDG_STATE_HOME nor HOME names a state directory, so this pass holds no lock against another one",
            ),
        }
    }
    // What: `duration_since(UNIX_EPOCH)` is the time since 1970; a clock set before it counts as 0.
    // Why: ages are differences of seconds since 1970.
    let wall: i64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0);
    let clock: Judgement = judge_the_clock(pass.state.as_deref(), wall);
    for line in &clock.lines {
        say(line);
    }
    if clock.keeps_everything {
        say(&keep_everything_note());
        return SOMETHING_FAILED;
    }
    let deadline: Deadline = Deadline::after(pass.limit);
    let status: u8 = leftovers(
        pass,
        podman_program,
        clock.now,
        &pause.proc_root,
        &deadline,
        say,
    );
    let pause_lines: Vec<String> =
        end_dead_pause_processes(pause, &Scope::Every, pass.dry_run, &deadline);
    for line in pause_lines {
        say(&line);
    }
    if deadline.passed() {
        say("the pass's deadline passed: what was not reached waits for the next pass");
    }
    return status;
}

/// What:
///     `leftovers` is the step over containers,
///     images and volumes,
///     printing what it did.
/// Why:
///     It is the part that needs Podman and a repository;
///     the pause processes need neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftovers(pass: Pass, podman: string, now: number, deadline: Deadline): number
/// ```
fn leftovers(
    pass: &Pass,
    podman_program: &Path,
    now: i64,
    proc_root: &Path,
    deadline: &Deadline,
    say: &mut dyn FnMut(&str),
) -> u8 {
    if let Some(reason) = why_podman_cannot_be_used(podman_program) {
        say(&format!(
            "podman: it cannot be used, so no container, image or volume was judged: {reason}"
        ));
        return SOMETHING_FAILED;
    }
    let mut checkouts: Vec<PathBuf> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    if let Some(repository) = &pass.repository {
        match repository_of(repository) {
            Ok(found) => {
                if !checkouts.contains(&found) {
                    checkouts.push(found);
                }
            }
            Err(reason) => {
                say(&format!(
                    "podman: no repository was found at {}, so nothing was judged; give --repository a folder of the repository whose sources name the images and volumes to keep ({reason})",
                    repository.display()
                ));
                return SOMETHING_FAILED;
            }
        }
    }
    if let Some(state) = &pass.state {
        match read_remembered_checkouts(state) {
            Ok(records) => {
                for recorded in records {
                    match std::fs::symlink_metadata(&recorded.folder) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                            if parent_is_there_and_readable(&recorded.folder) {
                                let _ = forget_checkout(&recorded.record);
                            } else {
                                unreadable.push(format!("{}: {error}", recorded.folder.display()));
                            }
                        }
                        Err(error) => {
                            unreadable.push(format!("{}: {error}", recorded.folder.display()));
                        }
                        Ok(_) => {
                            if !checkouts.contains(&recorded.folder) {
                                checkouts.push(recorded.folder);
                            }
                        }
                    }
                }
            }
            Err(reason) => unreadable.push(reason),
        }
    }
    let mut references: HashSet<String> = HashSet::new();
    let mut checkouts_read: usize = 0;
    for checkout in checkouts {
        match collect_references(&checkout, deadline) {
            Ok(Some(words)) => {
                references.extend(words);
                checkouts_read += 1;
            }
            Ok(None) => {
                say(
                    "podman: the deadline passed while reading the sources for named tags, so nothing was judged",
                );
                return PASS_RAN;
            }
            Err(reason) => unreadable.push(reason),
        }
    }
    let keep_all_named: Option<KeepCause> = if !unreadable.is_empty() {
        for reason in &unreadable {
            say(&format!(
                "podman: a remembered checkout could not be read, so nothing with a name goes in this pass: {reason}"
            ));
        }
        Some(KeepCause::CheckoutUnreadable)
    } else if checkouts_read == 0 {
        Some(KeepCause::NoCheckoutRemembered)
    } else {
        None
    };
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman_with(
        // What: `running_with_proc_root` is the real Podman that asks whether a build runs of the process table under this
        // folder.
        // Why: it is the table the pause step reads, `/proc` outside a test.
        &RealPodman::running_with_proc_root(podman_program, proc_root),
        &references,
        keep_all_named,
        GRACE_SECONDS,
        now,
        pass.dry_run,
        deadline,
        &mut log,
    );
    for line in summary_lines(&outcome, pass.dry_run) {
        say(&line);
    }
    if outcome.failures.is_empty() {
        return PASS_RAN;
    }
    return SOMETHING_FAILED;
}

/// The tests of a pass.
#[cfg(test)]
#[path = "pass_tests.rs"]
mod pass_tests;
