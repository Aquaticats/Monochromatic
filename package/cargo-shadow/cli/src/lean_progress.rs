//! What:
//! Where each long pass of `cargo-shadow lean run` stopped,
//! kept in this tool's own state directory,
//! so the next run continues after that point instead of starting at the front again.
//! Why:
//! One deadline covers the whole run,
//! and the idle-trees pass alone took longer than it on every run measured (2026-11-09,
//! 2026-11-10),
//! so a pass that always starts at the front reaches only the same first trees and the same first profile
//! directories and starves everything after them
//! (`doc/handover/cargo-shadow-lean-build-folders.md`,
//! section "Open work",
//! and issue 6282).
//! A record that is missing,
//! unreadable or of another shape means "start at the front":
//! a lost position costs one pass over the front of the list,
//! never a failed run.
//! The state directory is `$XDG_STATE_HOME/cargo-shadow` or `$HOME/.local/state/cargo-shadow`,
//! and the file is written by an atomic rename of a name the run made for itself,
//! whose bytes are forced to the disk before that rename,
//! so a run that is killed or a machine that loses power leaves the record it had or the record it wrote
//! and a staging file this version never opens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readProgress(directory: string): Progress
//! export function resumeIndex(keys: string[], after?: string): number
//! ```

/// Files,
/// paths,
/// the descriptor the record files are opened on,
/// and the count that makes each staging name this run's own.
use std::{
    fs,
    io::{
        self,
        Write,
    },
    os::fd::OwnedFd,
    path::{
        Path,
        PathBuf,
    },
    sync::atomic::{
        AtomicU64,
        Ordering,
    },
};

/// The bounded read that waits on nothing and follows no link.
use crate::lean_text::read_unlinked_small_text;

/// Imports `rustix::fs::{Mode, OFlags, open}` for this file:
/// both record files are opened with the flags that make a link and a pipe answer at once.
use rustix::fs::{
    Mode,
    OFlags,
    open,
};

/// The directory under the state home that holds this tool's own records.
pub const STATE_DIRECTORY_NAME: &str = "cargo-shadow";

/// The file a run records where each pass stopped in.
pub const PROGRESS_FILE_NAME: &str = "lean-progress";

/// The staging name versions before this one wrote the record into before one rename replaced the record with it:
/// the record's name and `.new`.
/// A run of one of those that was killed leaves such a file behind,
/// and this version writes the record into a name of its own and neither opens nor removes this one.
pub const RETIRED_STAGING_FILE_NAME: &str = "lean-progress.new";

/// What a staging name a run creates for itself starts with:
/// the name of the record it is staged for and a dot.
const STAGING_SEPARATOR: &str = ".";

/// What a staging name a run creates for itself ends with.
const STAGING_SUFFIX: &str = ".new";

/// How many staging names a save tries before it reports that it could not write the record.
/// Why:
/// A name this run makes is taken only by a file a killed run of this same process left at it,
/// which needs that process id and that count together;
/// one such leftover fails one try,
/// a killed run leaves at most a handful,
/// and eight is more than that and still a bounded number of opens.
const STAGING_TRIES: u32 = 8;

/// The count that makes each staging name this process creates its own.
static STAGING_COUNT: AtomicU64 = AtomicU64::new(0);

/// The first line of the record,
/// so a file of another shape is not read as this one.
pub const HEADER: &str = "cargo-shadow lean progress 1";

/// The tag of the line that names the last tree the idle-trees pass judged.
const TREES_TAG: &str = "trees";

/// The tag of the line that names the last profile directory the units pass judged.
const UNITS_TAG: &str = "units";

/// What:
/// `pub struct Progress` is where the last run stopped in each long pass.
/// Why:
/// The two passes are the ones a deadline cuts,
/// and each needs its own position.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Progress {
    /// The last tree the idle-trees pass judged,
    /// when that pass did not finish its list.
    trees: Option<PathBuf>,
    /// The last profile directory the units pass judged,
    /// when that pass did not finish its list.
    units: Option<PathBuf>,
}

/// What:
/// `pub fn state_directory() -> Option<PathBuf>` is this tool's own state directory,
/// from `$XDG_STATE_HOME` or `$HOME/.local/state`,
/// or nothing when neither names one.
/// Why:
/// The position outlives a run and a reboot,
/// and the runtime directory a login owns does not.
/// What it does under test:
/// it answers the directory the test stated,
/// and it refuses the environment when the test stated none,
/// because the environment of a test process names the account's own directory (issue 6854).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateDirectory = (): string | undefined => { const stated = ofThisProcess(); if (stated.kind === 'names') return stated.directory; if (stated.kind === 'none') return undefined; const base = process.env.XDG_STATE_HOME || (process.env.HOME ? join(process.env.HOME, '.local/state') : undefined); return base ? join(base, 'cargo-shadow') : undefined; };
/// ```
pub fn state_directory() -> Option<PathBuf> {
    // What: `stated` is the answer this process's test gave, and this block is not compiled into the tool.
    // Why: a test's verdict must not rest on the account's own directory,
    // and this is the one place this tool's directory is resolved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = ofThisProcess();
    // if (stated.kind === 'names') return stated.directory;
    // if (stated.kind === 'none') return undefined;
    // // 'read-from-the-environment' falls through to the two variables.
    // ```
    #[cfg(test)]
    match crate::test_scratch::stated_state_directory::of_this_process() {
        // What: the test stated a directory of its own, and that directory is the answer.
        // Why: the records a pass writes go into the test's scratch folder and nowhere else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return chosen.clone();
        // ```
        crate::test_scratch::stated_state_directory::Stated::Names(chosen) => {
            return Some(chosen.clone());
        }
        // What: the test stated that this process has no state directory, and nothing is the answer.
        // Why: a pass with no directory prints the lines this arm's test is about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        crate::test_scratch::stated_state_directory::Stated::None => {
            return None;
        }
        // What: the environment is this test's subject, so the two variables below are read as the tool reads them.
        // Why: the resolution is the one thing a stated directory cannot stand for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // falls through
        // ```
        crate::test_scratch::stated_state_directory::Stated::ReadFromTheEnvironment => {}
    }
    if let Some(chosen) = std::env::var_os("XDG_STATE_HOME").filter(is_named) {
        return Some(PathBuf::from(chosen).join(STATE_DIRECTORY_NAME));
    }
    let home: PathBuf = std::env::var_os("HOME")
        .filter(is_named)
        .map(PathBuf::from)?;
    return Some(home.join(".local").join("state").join(STATE_DIRECTORY_NAME));
}

/// What:
/// `fn is_named(value: &std::ffi::OsString) -> bool` says whether an environment value names something.
/// Why:
/// An empty `XDG_STATE_HOME` means the variable is unset rather than that the state belongs at the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNamed = (value: string): boolean => value !== '';
/// ```
fn is_named(value: &std::ffi::OsString) -> bool {
    return !value.is_empty();
}

/// What:
/// `fn escape(text: &str) -> String` is one path as one line,
/// and `fn unescape(text: &str) -> String` is that line back.
/// Why:
/// A path may hold a newline,
/// and the record is one line per position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escape = (text: string): string => text.replaceAll('\\', '\\\\').replaceAll('\n', '\\n');
/// ```
fn escape(text: &str) -> String {
    return text.replace('\\', "\\\\").replace('\n', "\\n");
}

/// What:
/// `fn unescape(text: &str) -> String` reverses `escape`.
/// Why:
/// Only the two sequences `escape` writes are undone;
/// anything else stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescape = (text: string): string => text.replace(/\\(\\|n)/g, (_all, one: string) => (one === 'n' ? '\n' : '\\'));
/// ```
fn unescape(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match characters.next() {
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    return out;
}

/// What:
/// `pub fn resume_index(keys: &[PathBuf], after: Option<&Path>) -> usize` is the first index of a sorted list whose key is
/// after the recorded one,
/// and zero when there is no record.
/// Why:
/// The list changes between runs,
/// so the position is a key and not a count:
/// a key that is gone still orders the list,
/// and a key past the end means the next run starts the pass again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const resumeIndex = (keys: string[], after?: string): number => after === undefined ? 0 : keys.findIndex((key) => key > after) === -1 ? keys.length : keys.findIndex((key) => key > after);
/// ```
pub fn resume_index(
    keys: &[PathBuf],
    after: Option<&Path>,
) -> usize {
    let Some(recorded) = after else { return 0 };
    let mut start: usize = 0;
    while start < keys.len() && keys[start].as_path() <= recorded {
        start += 1;
    }
    return start;
}

/// What a read of the record found.
struct ReadRecord {
    /// What the record says,
    /// when it could be read.
    progress: Progress,
    /// Why it could not,
    /// when it could not.
    failure: Option<String>,
}

/// The mode of the record files:
/// this user alone reads and writes them,
/// because they name this user's own directories.
const RECORD_MODE: u32 = 0o600;

/// The most bytes of the record that are read.
/// Why:
/// A record is a header and two escaped paths,
/// a path on Linux is at most 4096 bytes (`PATH_MAX`),
/// and escaping one at most doubles it,
/// so a record is under 16 KiB and this limit is four times the largest one this version writes.
/// A file longer than it is not a record,
/// and a device at the record's name never reaches its end,
/// so reading stops at the limit rather than at an end that may never come.
const RECORD_READ_LIMIT: usize = 64 * 1024;

/// What:
/// `fn read_record(path: &Path) -> ReadRecord` reads the positions,
/// or says why it could not.
/// Why:
/// A missing file is the ordinary first run and stays silent;
/// a file of another shape or one that cannot be read is said once,
/// and the run starts at the front.
/// The record is read as a regular file and never through a link:
/// its name is fixed inside this tool's own state directory,
/// so a link at it names a file this run never wrote,
/// and a pipe or a device at it is not a record.
/// The read waits on nothing and stops at the length no record exceeds,
/// so a record left behind cannot hold the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecord(path: string): { progress: Progress; failure?: string }
/// ```
fn read_record(path: &Path) -> ReadRecord {
    let text: String = match read_unlinked_small_text(path, RECORD_READ_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return ReadRecord {
                progress: Progress::default(),
                failure: None,
            };
        }
        Err(error) => {
            return ReadRecord {
                progress: Progress::default(),
                failure: Some(format!("{}: {error}", path.display())),
            };
        }
    };
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return ReadRecord {
            progress: Progress::default(),
            failure: Some(format!(
                "{}: not a record this version reads",
                path.display()
            )),
        };
    }
    let mut progress: Progress = Progress::default();
    for line in lines {
        let Some((tag, value)) = line.split_once(' ') else {
            continue;
        };
        let found: PathBuf = PathBuf::from(unescape(value));
        if tag == TREES_TAG {
            progress.trees = Some(found);
        } else if tag == UNITS_TAG {
            progress.units = Some(found);
        }
    }
    return ReadRecord {
        progress,
        failure: None,
    };
}

/// What:
/// `pub fn read(directory: &Path) -> (Progress, Vec<String>)` is the recorded position,
/// with one line for each thing about it that could not be used.
/// Why:
/// The caller says those lines and carries on:
/// a lost record means the pass starts at the front,
/// never that the run fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function read(directory: string): [Progress, string[]]
/// ```
pub fn read(directory: &Path) -> (Progress, Vec<String>) {
    let record = read_record(&directory.join(PROGRESS_FILE_NAME));
    let mut notes: Vec<String> = Vec::new();
    if let Some(failure) = record.failure {
        notes.push(format!(
            "lean progress: {failure}, so every pass starts at the front"
        ));
    }
    return (record.progress, notes);
}

/// What the two long passes are,
/// for the record of where each stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LongPass {
    /// The idle-trees pass.
    Trees,
    /// The units pass.
    Units,
}

/// What:
/// `pub(crate) fn save_staged(directory: &Path, file_name: &str, text: &str) -> Result<(), String>` writes one of this tool's
/// records,
/// replacing what was there in one rename.
/// Why:
/// Three records are written this way
/// (the progress of the long passes,
/// the moment the age rule counts from,
/// and the mount points a pass has seen),
/// so the one careful write is written once:
/// a record is staged in a name this run made for itself and created,
/// so no link and no other name of a file is written through,
/// its bytes are on the disk before the rename that publishes it,
/// and a run killed while writing leaves either the old record or the new one and never half of either,
/// even when the machine loses power between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saveStaged = (directory: string, fileName: string, text: string): void => { mkdirSync(directory, { recursive: true }); for (let attempt = 0; attempt < STAGING_TRIES; attempt += 1) { const staging = stagingName(directory, fileName); try { writeStaging(staging, text); } catch (error) { if (error.code === 'EEXIST') continue; throw error; } renameSync(staging, join(directory, fileName)); return; } throw new Error('no name this run made was free to stage the record under'); };
/// ```
pub(crate) fn save_staged(
    directory: &Path,
    file_name: &str,
    text: &str,
) -> Result<(), String> {
    if let Err(error) = fs::create_dir_all(directory) {
        return Err(format!("{}: {error}", directory.display()));
    }
    // What: `removed` is every staging file a process that is gone left in this directory, taken away before this pass stages
    // its own.
    // Why: a pass that is killed between its open and its rename leaves half a record on the disk for ever, and this is the one
    // place that knows the directory and the record names a staging file is made of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = removeTheStagingFilesOfProcessesThatAreGone(directory)
    // ```
    let removed: Vec<String> = remove_the_staging_files_of_processes_that_are_gone(directory);
    // What: `removed` is dropped here, because the pass's own summary is written by its caller and a staging file is not a fact
    // about any pass this one weighed.
    // Why: the removal is housekeeping of this tool's own state directory, and the README says what it does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void removed
    // ```
    drop(removed);
    let path: PathBuf = directory.join(file_name);
    for _try in 0..STAGING_TRIES {
        let staging: PathBuf = staging_name(directory, file_name);
        match write_staging(&staging, text) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("{}: {error}", staging.display())),
        }
        return match fs::rename(&staging, &path) {
            Ok(()) => Ok(()),
            // What: `Err(error)` is the failure branch, and the two statements below take the staging file away before the
            // reason is answered.
            // Why: a rename that failed leaves the file this process created, the record keeps the bytes it had, and a staging
            // file of a write that failed is one more file on the disk for every failed write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (error) { try { unlinkSync(staging) } catch {}; return `${path}: ${error}` }
            // ```
            Err(error) => {
                // What: `fs::remove_file(&staging)` takes the staging file away, and its answer is dropped.
                // Why: the rename's failure is the one this call reports.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { unlinkSync(staging) } catch {}
                // ```
                let _gone: Result<(), io::Error> = fs::remove_file(&staging);
                Err(format!("{}: {error}", path.display()))
            }
        };
    }
    return Err(format!(
        "{}: no name this run made was free to stage the record under",
        directory.display()
    ));
}

/// What:
/// `fn staging_name(directory: &Path, file_name: &str) -> PathBuf` is a name under the state directory that this run has not
/// used before,
/// made from the name of the record it stages.
/// Why:
/// A name this run made up cannot be an entry that was already there,
/// so the open that creates it never writes into a file that existed before the run,
/// which one check followed by a separate open cannot promise:
/// between the two,
/// another program can put a second name for one of the user's files at the name that was checked,
/// and the open would then truncate the file through that other name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stagingName = (directory: string, fileName: string): string => join(directory, `${fileName}.${process.pid}-${count++}.new`);
/// ```
fn staging_name(
    directory: &Path,
    file_name: &str,
) -> PathBuf {
    let count: u64 = STAGING_COUNT.fetch_add(1, Ordering::Relaxed);
    return directory.join(format!(
        "{file_name}{STAGING_SEPARATOR}{}-{count}{STAGING_SUFFIX}",
        std::process::id()
    ));
}

/// The names of the records a pass writes through a staging name of its own.
/// Why:
/// A staging file left behind is named after one of these and the process that staged it,
/// and a name that begins with something else is another program's file, which no pass removes.
const THE_RECORDS_A_PASS_STAGES: [&str; 4] = [
    PROGRESS_FILE_NAME,
    crate::lean_clock::CLOCK_RECORD_FILE_NAME,
    crate::lean_age_record::ACCESS_RECORD_FILE_NAME,
    crate::lean_mounts::MOUNT_RECORD_FILE_NAME,
];

/// What:
/// `pub(crate) fn remove_the_staging_files_of_processes_that_are_gone(directory: &Path) -> Vec<String>` removes every staging
/// file of a record this tool writes whose process is not there any more,
/// and answers the names it removed.
/// Why:
/// A pass that is killed between its open of the staging name and the rename that publishes the record leaves that file,
/// and nothing reads a staging name:
/// the file it left holds half a record and stays on the disk for ever,
/// which on a full disk is one more file for every failed pass (L-1 of the second-pass read of `0.1.5-alpha.30`).
/// What it may not remove:
/// a file a process is still writing.
/// Another copy of this tool,
/// or another pass of this one,
/// names its staging file after its own process number and creates that name with `O_EXCL`,
/// and the name exists from that open to the rename that publishes the record,
/// so a writer's file is always a name whose number the kernel has.
/// What it leaves:
/// a staging file whose number a live process has taken since the writer died,
/// which is left for ever, because nothing here can tell a process that took a number from one that kept it;
/// the retired `lean-progress.new`,
/// which an older version staged the record under and which this version neither opens nor removes;
/// and one window this check cannot close.
/// Between the kernel's answer about a number and the removal there is a moment,
/// and a number the kernel gives out inside that moment belongs to a new process when the file goes.
/// That process cannot be writing the file the removal reaches:
/// a staging file is a name its writer created with `O_EXCL`,
/// so a process that did not create this name never opens it,
/// and a writer whose own name went under it answers a failed rename,
/// which it reports as a record it could not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removeTheStagingFilesOfProcessesThatAreGone = (directory: string): string[] => { const removed: string[] = []; for (const entry of readdirSync(directory, { withFileTypes: true })) { const writer = stagingFileProcess(entry.name); if (writer === undefined) continue; if (aProcessWithThisNumberIsRunning(writer)) continue; unlinkSync(join(directory, entry.name)); removed.push(entry.name) } return removed }
/// ```
pub(crate) fn remove_the_staging_files_of_processes_that_are_gone(directory: &Path) -> Vec<String> {
    // What: `removed` is the name of every staging file this call took away.
    // Why: the caller says nothing about them today, and a value is what a later caller can say a line about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: string[] = []
    // ```
    let mut removed: Vec<String> = Vec::new();
    // What: `fs::read_dir(directory)` lists the state directory, and `let Ok(..) else` carries on with no file removed when it
    // cannot be listed.
    // Why: a directory this pass cannot read is not a state that fails the run,
    // and the records themselves say what a pass could not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries; try { entries = readdirSync(directory) } catch { return removed }
    // ```
    let Ok(entries) = fs::read_dir(directory) else {
        return removed;
    };
    for entry in entries {
        // What: `entry` is one directory entry, and a listing that failed for it is skipped.
        // Why: one unreadable entry must not stop the others from being judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found; try { found = entry } catch { continue }
        // ```
        let Ok(found) = entry else {
            continue;
        };
        // What: `name` is the entry's own name as text.
        // Why: the process number is read out of the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = found.name
        // ```
        let name: String = found.file_name().to_string_lossy().to_string();
        // What: `writer` is the process number a staging name carries, and nothing when this name is not one.
        // Why: every other file in the state directory is left exactly where it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writer = stagingFileProcess(name); if (writer === undefined) continue
        // ```
        let Some(writer) = staging_file_process(&name) else {
            continue;
        };
        if a_process_with_this_number_is_running(writer) {
            continue;
        }
        // What: `fs::remove_file` takes the entry away, and its answer says whether it went.
        // Why: a file that could not be removed is left and no line is printed about it, as for every other file of the state
        // directory this pass could not read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unlinkSync(found.path) !== undefined) removed.push(name)
        // ```
        if fs::remove_file(found.path()).is_ok() {
            removed.push(name);
        }
    }
    return removed;
}

/// What:
/// `fn staging_file_process(name: &str) -> Option<u32>` is the process number of the pass that staged this name,
/// and nothing when the name is not one of this tool's staging names.
/// Why:
/// The name is `<record>.<process>-<count>.new`,
/// so the count follows the last `-` and the process number follows the last `.` before it,
/// and a name of any other shape is a file this pass did not make and may not remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stagingFileProcess = (name: string): number | undefined => { if (!name.endsWith('.new')) return undefined; const stem = name.slice(0, -4); const dash = stem.lastIndexOf('-'); if (dash === -1) return undefined; const count = stem.slice(dash + 1); if (!/^[0-9]+$/.test(count)) return undefined; const dot = stem.lastIndexOf('.'); if (dot === -1) return undefined; if (!THE_RECORDS_A_PASS_STAGES.includes(stem.slice(0, dot))) return undefined; const number = Number(stem.slice(dot + 1, dash)); return Number.isInteger(number) ? number : undefined }
/// ```
fn staging_file_process(name: &str) -> Option<u32> {
    // What: `without_suffix` is the name with `.new` taken off. `?` is the propagation operator: when the value before it is the
    // absent variant of `Option`, the function returns that absence at once, which is `None` here.
    // Why: every staging name ends with that suffix, so a name that does not is another program's file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutSuffix = name.endsWith('.new') ? name.slice(0, -4) : undefined; if (withoutSuffix === undefined) return undefined
    // ```
    let without_suffix: &str = name.strip_suffix(STAGING_SUFFIX)?;
    // What: `stem` and `count` are the name split at its last hyphen, or the absence the `?` passes on when there is no hyphen.
    // Why: the count is the last field of the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = withoutSuffix.lastIndexOf('-'); if (at === -1) return undefined; const stem = withoutSuffix.slice(0, at); const count = withoutSuffix.slice(at + 1)
    // ```
    let (stem, count): (&str, &str) = without_suffix.rsplit_once('-')?;
    // What: a count that is empty or holds a character that is not a digit is not this tool's name.
    // Why: a name a person made up must not be read as a staging file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count.length === 0 || ![...count].every((c) => c >= '0' && c <= '9')) return undefined
    // ```
    if count.is_empty()
        || !count.bytes().all(|byte| {
            return byte.is_ascii_digit();
        })
    {
        return None;
    }
    // What: `record` and `number` are what is left split at its last dot, or the absence the `?` passes on when there is none.
    // Why: the process number is the last field before the count, and the part before it names the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dot = stem.lastIndexOf('.'); if (dot === -1) return undefined; const record = stem.slice(0, dot); const number = stem.slice(dot + 1)
    // ```
    let (record, number): (&str, &str) = stem.rsplit_once(STAGING_SEPARATOR)?;
    // What: `THE_RECORDS_A_PASS_STAGES.contains(&record)` is whether the part before the number is one of this tool's records.
    // Why: a staging file of another program is that program's, and this pass removes only files it could have written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!THE_RECORDS_A_PASS_STAGES.includes(record)) return None
    // ```
    if !THE_RECORDS_A_PASS_STAGES.contains(&record) {
        return None;
    }
    // What: `number.parse::<u32>()` is the process number as a number, and `.ok()` answers nothing when it is not one.
    // Why: the number is handed to the check of whether that process is running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(number)
    // ```
    return number.parse::<u32>().ok();
}

/// What:
/// `fn a_process_with_this_number_is_running(number: u32) -> bool` asks the kernel whether it has a process by that number.
/// Why:
/// `/proc/<number>` exists for exactly the processes the kernel has,
/// so a number with no entry there is a process that cannot be holding a staging file open.
/// What it cannot tell:
/// a number a live process took after the writer died,
/// which answers as running and leaves the file for ever in the safe direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProcessWithThisNumberIsRunning = (number: number): boolean => existsSync(`/proc/${number}`)
/// ```
fn a_process_with_this_number_is_running(number: u32) -> bool {
    // What: `Path::new("/proc").join(number.to_string())` is that process's own folder, and `.exists()` asks the file system.
    // Why: the folder is there for every process the kernel has and gone for every number it does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return existsSync(`/proc/${number}`)
    // ```
    return Path::new("/proc").join(number.to_string()).exists();
}

/// What:
/// `fn write_staging(staging: &Path, text: &str) -> std::io::Result<()>` creates the staging file with the record,
/// forces its bytes to the disk,
/// and leaves it there for the rename.
/// Why:
/// The open creates the file and cannot open one that is already there,
/// so nothing this run writes can reach the bytes of a file another name holds:
/// the name is new,
/// and a failure to create it is reported rather than written through.
/// The bytes are on the disk before the rename gives them the record's name,
/// because a crash between the two would otherwise leave a line cut short at the name the next pass reads,
/// which withholds that pass until a person sees it.
/// A name that cannot be created is reported and the run carries on without a position:
/// a lost position costs one pass from the front,
/// never the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeStaging = (staging: string, text: string): void => { writeFileSync(staging, text, { flag: 'wx', mode: 0o600 }); fsyncSync(openSync(staging, 'r')); };
/// ```
fn write_staging(
    staging: &Path,
    text: &str,
) -> io::Result<()> {
    let flags: OFlags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
    let opened: OwnedFd =
        open(staging, flags, Mode::from_raw_mode(RECORD_MODE)).map_err(io::Error::from)?;
    let mut file: fs::File = fs::File::from(opened);
    // What: `kept` is the answer of the write and the sync together, taken as one value so that a failure of either passes
    // through the arm below.
    // Why: this process created the file and nobody else knows its name,
    // so this process is the only thing that can take it away when it does not become the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let kept: Error | undefined; try { writeAll(file, text); syncAll(file) } catch (error) { kept = error }
    // ```
    if let Err(error) = write_the_bytes_and_sync(&mut file, text) {
        // What: `drop(file)` closes the descriptor, so the name is free of this process before it is removed.
        // Why: a file that is unlinked while it is open is a name another pass would look for and not find.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // close(file)
        // ```
        drop(file);
        // What: `fs::remove_file(staging)` takes the file this process created away, and its answer is dropped with `let _`.
        // Why: the write has already failed, and a removal that failed too is a second failure to report in place of the first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { unlinkSync(staging) } catch {}
        // ```
        let _gone: Result<(), io::Error> = fs::remove_file(staging);
        return Err(error);
    }
    return Ok(());
}

/// What:
/// `fn write_the_bytes_and_sync(file: &mut fs::File, text: &str) -> std::io::Result<()>` is the two calls that put a staged
/// record's bytes on the disk.
/// Why:
/// The staging file's whole content is written and forced to the disk before anything gives it the record's name,
/// and the caller removes the file when either call fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeTheBytesAndSync = (file: FileHandle, text: string): void => { writeAllSync(file, text); fsyncSync(file) }
/// ```
fn write_the_bytes_and_sync(
    file: &mut fs::File,
    text: &str,
) -> io::Result<()> {
    // What: `file.write_all(text.as_bytes())` writes the record's bytes through the descriptor the open made.
    // Why: the bytes are still in the kernel's page cache until the next call answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAllSync(file, Buffer.from(text, 'utf8'))
    // ```
    file.write_all(text.as_bytes())?;
    // What: `file.sync_all()` asks the kernel to put this file's bytes and its own metadata on the disk, and answers when they are
    // there; `?` hands its failure to the caller as the write's failure.
    // Why: the rename that follows is what gives the record its name, and without this call the name could stand over bytes the disk
    // never received; a record cut short at that name is the state in which every pass withholds everything until a person removes
    // the file (see `lean_clock`).
    // Gotcha: this is `fsync(2)`, not a flush of the program's own buffers, and it makes the file durable without making the rename
    // itself durable; a later `fsync` of the directory is a separate call that nothing here makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fsyncSync(fileFd); // returns only when the kernel says the bytes are on the disk
    // ```
    file.sync_all()?;
    return Ok(());
}

/// What:
/// `pub struct Progress`'s methods.
impl Progress {
    /// Where the given pass continues after,
    /// when its last run did not finish.
    pub fn after(
        &self,
        pass: LongPass,
    ) -> Option<&Path> {
        return match pass {
            LongPass::Trees => self.trees.as_deref(),
            LongPass::Units => self.units.as_deref(),
        };
    }

    /// Records where the given pass stopped,
    /// or that it finished its list and the next run starts at the front.
    pub fn set(
        &mut self,
        pass: LongPass,
        after: Option<PathBuf>,
    ) {
        match pass {
            LongPass::Trees => self.trees = after,
            LongPass::Units => self.units = after,
        }
    }

    /// What:
    /// `pub fn save(&self, directory: &Path) -> Result<(), String>` writes the record,
    /// replacing what was there in one rename.
    /// Why:
    /// A run killed while writing leaves either the old record or the new one,
    /// never half of either,
    /// and a key that cannot be written exactly is left out rather than written wrong.
    /// The record is written into a name this run made for itself and creates,
    /// so no link and no other name of a file is written through,
    /// and no open waits on a pipe:
    /// a save cannot put this text into a file of the user's or hold the run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const save = (directory: string, progress: Progress): void  // throws
    /// ```
    pub fn save(
        &self,
        directory: &Path,
    ) -> Result<(), String> {
        if let Err(error) = fs::create_dir_all(directory) {
            return Err(format!("{}: {error}", directory.display()));
        }
        let mut text: String = format!("{HEADER}\n");
        // A path that is not valid UTF-8 cannot be written exactly, and a lossy copy would name a different place,
        // so that key is left out and the next run starts that pass at the front.
        if let Some(trees) = self.trees.as_deref().and_then(Path::to_str) {
            text.push_str(&format!("{TREES_TAG} {}\n", escape(trees)));
        }
        if let Some(units) = self.units.as_deref().and_then(Path::to_str) {
            text.push_str(&format!("{UNITS_TAG} {}\n", escape(units)));
        }
        return save_staged(directory, PROGRESS_FILE_NAME, &text);
    }
}

/// The tests of the record of where a pass stopped.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_progress_tests.rs"]
mod lean_progress_tests;
