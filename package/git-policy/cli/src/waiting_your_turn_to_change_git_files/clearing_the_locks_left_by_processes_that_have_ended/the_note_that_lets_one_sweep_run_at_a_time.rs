//! What:
//!  The note beside the folder of lock-holder records:
//!  who sweeps that folder whole now,
//!  and whether such a sweep is due.
//!  A sweep holds the note (an exclusive `flock`) while it runs,
//!  and writes in it that it runs or that it ended.
//! Why:
//!  Every commit service of a repository asks for a sweep,
//!  and one at a time is to read the folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const hold = holdOfTheSweep(commonDir); if (hold && sweepIsDue(commonDir, ...)) { writeNote(commonDir, 'running', stated); }
//! ```

/// Import the name of the file of stated boots.
/// What:
///  `ENDED_BOOTS_FILE` is that file's name below the common Git directory.
/// Why:
///  A newly written statement makes a sweep due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENDED_BOOTS_FILE } from './boots-a-person-says-are-over';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::boots_a_person_says_are_over::ENDED_BOOTS_FILE;
/// Import the read,
/// the write and the open of a plain file.
/// What:
///  All open without waiting and without following a link,
///  and refuse a name that holds anything but a plain file.
///  `open_plain_file_to_hold` changes nothing in the file.
/// Why:
///  The note stands at a fixed name where a pipe or a link must neither stall nor redirect the service,
///  and a sweep takes its hold on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openPlainFileToHold, readPlainText, writePlainFile } from './plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file_to_hold,
    read_plain_text,
    write_plain_file,
};
/// Import the warning line of the service's log.
/// What:
///  `warn` writes what went wrong.
/// Why:
///  A sweep that can take no hold does not run,
///  and nobody watches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './service-timing-log-entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the open file handle.
/// What:
///  `File` owns one open file and closes it when it goes out of scope.
/// Why:
///  A hold lasts as long as the open file it was taken on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is lent,
///  `PathBuf` is owned.
/// Why:
///  The note's path is made from the common directory and lent on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a yes or no that threads share.
/// What:
///  `AtomicBool` is a boolean that several threads may change at once;
///  `Ordering` says how strictly such a change is ordered against other memory.
/// Why:
///  A process says only once that it can take no hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level `let told = false`, since one thread runs the code.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import a length of time and a moment of the wall clock.
/// What:
///  `Duration` is a span,
///  `SystemTime` a moment.
/// Why:
///  They space the sweeps out and decide nothing about any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// The note beside the record folder that says when it was last swept whole.
pub(super) const SWEEP_NOTE_FILE: &str = "cli-git-lock-holders-sweep";

/// The first word of the note while a sweep runs.
pub(super) const RUNNING: &str = "running";

/// The first word of the note once a sweep has met the end of the folder.
pub(super) const DONE: &str = "done";

/// What:
///  Write the note.
/// Why:
///  It only spaces the sweeps out:
///  a note that cannot be written,
///  or is half written,
///  costs a sweep too many or too late and never a record,
///  so nothing is made durable and a failure is passed over.
///  Only the sweep that holds the note writes it.
///  A service of an earlier release takes no hold and goes by the words alone,
///  which is why a running sweep still writes that it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(commonDir, SWEEP_NOTE_FILE), `${state} ${stated}\n`);
/// ```
pub(super) fn write_note(
    common_dir: &Path,
    state: &str,
    stated: u128,
) {
    // What: `let _written =` discards the result on purpose; `format!` builds a text from a template.
    // Why:  See the function's own comment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeFileSync(path, text); } catch {}
    // ```
    let _written: std::io::Result<()> = write_plain_file(
        common_dir.join(SWEEP_NOTE_FILE).as_path(),
        format!("{state} {stated}\n").as_bytes(),
    );
}

/// How long after 1970 the moment `written` is,
/// or nothing for an earlier moment.
fn since_1970(written: SystemTime) -> Option<Duration> {
    return written.duration_since(SystemTime::UNIX_EPOCH).ok();
}

/// The span `since` in nanoseconds.
fn nanoseconds_of(since: Duration) -> u128 {
    return since.as_nanos();
}

/// How long ago the moment `written` was,
/// or nothing for a moment that lies ahead.
fn age_of(written: SystemTime) -> Option<Duration> {
    return written.elapsed().ok();
}

/// The number `word` spells,
/// or nothing.
fn number_of(word: &str) -> Option<u128> {
    return word.parse::<u128>().ok();
}

/// What:
///  The hold that lets one sweep of a repository's records run at a time:
///  an exclusive `flock` on the note,
///  or nothing while another sweep holds it.
///  `Option<File>` is the open,
///  held file or `undefined`;
///  closing the file lets the hold go.
/// Why:
///  A note's words are read and written in two steps,
///  so services that look together all read that no sweep runs.
///  The system gives the hold to one of them and takes it back from a process that ends,
///  so no service waits for a note to grow old.
///  Nobody waits for the hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdOfTheSweep(commonDir: string): FileHandle | undefined
/// ```
pub(super) fn hold_of_the_sweep(common_dir: &Path) -> Option<File> {
    let note: PathBuf = common_dir.join(SWEEP_NOTE_FILE);
    // What: `match` takes the file out of `Ok`, or the reason out of `Err`.
    // Why:  A name that cannot be held is told once and not swept around.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let held; try { held = openPlainFileToHold(note); } catch (error) { sayNoHold(note, error); return undefined; }
    // ```
    let held: File = match open_plain_file_to_hold(note.as_path()) {
        Ok(opened) => opened,
        Err(error) => {
            say_no_hold(note.as_path(), &error);
            return None;
        }
    };
    // What: `try_lock` asks for an exclusive hold without waiting.
    //       `WouldBlock` is "another open file holds it", which also covers another one in this process.
    // Why:  A sweep that runs is left alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tryFlock(held) ? held : undefined;
    // ```
    return match held.try_lock() {
        Ok(()) => Some(held),
        Err(std::fs::TryLockError::WouldBlock) => None,
        Err(std::fs::TryLockError::Error(error)) => {
            say_no_hold(note.as_path(), &error);
            None
        }
    };
}

/// What:
///  Say in the log,
///  once a process,
///  that no hold could be taken on `note`.
///  `&std::io::Error` lends the reason.
/// Why:
///  A service asks every minute and the reason stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayNoHold(note: string, error: Error): void
/// ```
fn say_no_hold(
    note: &Path,
    error: &std::io::Error,
) {
    static TOLD: AtomicBool = AtomicBool::new(false);
    // What: `swap` sets the flag and gives its earlier value in one step; `Relaxed` orders nothing else.
    // Why:  Only the first caller sees `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!told) { told = true; warn(...); }
    // ```
    if !TOLD.swap(true, Ordering::Relaxed) {
        warn(
            format!(
                "the lock-holder records are not swept whole: no hold can be taken on {}: {error}",
                note.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  When the file of stated boots was last written,
///  in nanoseconds since 1970,
///  or zero where there is none.
///  `u128` is a whole number wide enough for that count;
///  `u64` would also do,
///  and `as_nanos` answers `u128`.
/// Why:
///  A sweep is due again as soon as a person has stated another boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statedAt(commonDir: string): bigint
/// ```
pub(super) fn stated_at(common_dir: &Path) -> u128 {
    let Ok(metadata) = std::fs::symlink_metadata(common_dir.join(ENDED_BOOTS_FILE)) else {
        return 0;
    };
    // What: `.and_then` chains a second step that can fail; `.map_or(0, ..)` gives zero for any failure.
    // Why:  A time before 1970 or one the platform cannot give counts as none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return metadata.mtimeNs ?? 0n;
    // ```
    return metadata
        .modified()
        .ok()
        .and_then(since_1970)
        .map_or(0, nanoseconds_of);
}

/// What:
///  Whether a sweep of the records of `common_dir` should start now,
///  asked by the holder of the note.
/// Why:
///  Every service of a repository asks,
///  and one of them sweeping once in `between_sweeps` is enough.
///  A note that says a sweep runs is believed while it is fresher than `abandoned_after`:
///  its writer may be a service of an earlier release,
///  which takes no hold,
///  and either kind of service can end in the middle of a sweep.
///  No clock decides what a record says:
///  a clock set back only makes a sweep start early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepIsDue(commonDir: string, betweenSweeps: number, abandonedAfter: number): boolean
/// ```
pub(super) fn sweep_is_due(
    common_dir: &Path,
    between_sweeps: Duration,
    abandoned_after: Duration,
) -> bool {
    let note = common_dir.join(SWEEP_NOTE_FILE);
    let (Ok(text), Ok(metadata)) = (
        read_plain_text(note.as_path()),
        std::fs::symlink_metadata(note.as_path()),
    ) else {
        return true;
    };
    // What: `.elapsed()` is the time since that moment, an error when the moment lies ahead.
    // Why:  A note from the future is taken as old.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = Date.now() - metadata.mtimeMs; if (age < 0) return true;
    // ```
    let Some(age) = metadata.modified().ok().and_then(age_of) else {
        return true;
    };
    let mut words = text.split_whitespace();
    // What: `match` picks the arm for the first word; `Some(RUNNING)` is "there is a word and it is \`running\`".
    // Why:  A running sweep, a finished one and a damaged note are answered differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === 'running') ...; else if (state === 'done') ...; else return true;
    // ```
    match words.next() {
        Some(RUNNING) => return age >= abandoned_after,
        Some(DONE) => {
            let seen: Option<u128> = words.next().and_then(number_of);
            return age >= between_sweeps || seen != Some(stated_at(common_dir));
        }
        _ => return true,
    }
}
