//! Levels kept on this computer until the music folder has them
//!
//! A quit does not wait for a drive,
//! and the process ends whatever the worker still holds.
//! So each batch of measured levels is also written below the app's own folder,
//! on the thread that saves the session,
//! and deleted after a write of the folder that worked.
//! What is found at the next opening is recorded and written into the folder then.
//!
//! A kept record names its track by the hash of its path below the opened folder,
//! as the session file does,
//! so no file name stands readable on this computer.
//! It is applied to a file a look of the folder found with the same size and time,
//! and to nothing else.
//!
//! One file per process,
//! opening and write of the folder,
//! so two copies of the player write no file together.

/// Imports what one record of the facts file holds.
/// What:
///     `truepeak_core::appended_records` is the shared format of the folder's own files:
///     `TrackFact` is one track's record,
///     `Record` the choice of kinds,
///     and the three functions write and read a file of them.
/// Why:
///     The format already checks each record when it is read,
///     so a file cut off by the end of the process gives the records before the cut.
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///     appendRecords,
///     readRecords,
///     writeNewFileUnforced,
///     Record,
///     TrackFact,
/// } from "truepeak-core";
/// ```
use truepeak_core::appended_records::{
    Record,
    TrackFact,
    append_records,
    read_records,
    write_new_file_unforced,
};
/// Imports the identity of the measuring code.
/// What:
///     `CacheIdentity` names the versions that made a level.
/// Why:
///     A level of an older version is measured again,
///     not written.
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "truepeak-core";
/// ```
use truepeak_core::CacheIdentity;
/// Imports a measured level.
/// What:
///     `Decision` is the gain,
///     the peak and the length of one measured track.
/// Why:
///     It is what is kept.
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision } from "truepeak-core";
/// ```
use truepeak_core::Decision;
/// Imports a file as a walk sees it.
/// What:
///     `ObservedFile` is a path below the opened folder,
///     a size and a time.
/// Why:
///     A level belongs to these.
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservedFile } from "truepeak-core";
/// ```
use truepeak_core::facts_of_a_library::ObservedFile;
/// Imports the session record for its saving thread.
/// What:
///     `Session` is the app's saved state;
///     its `on_the_saving_thread` runs a job after the jobs handed over before it.
/// Why:
///     The caller never waits for a disk,
///     and a quit already waits shortly for that thread.
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from "../session";
/// ```
use crate::session::Session;
/// Imports the path types.
/// What:
///     `Path` is a lent path and `PathBuf` an owned one.
/// Why:
///     The functions read lent paths and keep their own.
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder below the app's own folder that holds the kept levels.
const KEPT_FOLDER: &str = "levels-not-yet-in-the-folder";

/// What:
///     `Kept` is one file of kept levels that the next write of the folder that works makes needless.
///     `Option<u64>` is a number of bytes or nothing.
/// Why:
///     A file another process may still append to is deleted only when it is as long as when it was read.
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kept = {
///     path: string;
///     readLength?: number;
/// };
/// ```
pub(super) struct Kept {
    /// The file.
    path: PathBuf,
    /// How long it was when read,
    /// or `None` for a file whose every record this worker was sent.
    read_length: Option<u64>,
}

/// Methods of one kept file.
impl Kept {
    /// What:
    ///     `fn sent(path: PathBuf) -> Kept` names a file of this process whose records the worker was all sent.
    /// Why:
    ///     Such a file is deleted whatever its length.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const sent = (path: string): Kept => ({ path });
    /// ```
    pub(super) fn sent(path: PathBuf) -> Kept {
        return Kept { path, read_length: None };
    }
}

/// What:
///     `OwedLevels` writes the files of one opening of one folder.
///     `std::cell::Cell<T>` is a value that may be changed through a shared reference,
///     on one thread at a time.
/// Why:
///     The handle's request methods take `&self`,
///     and they count the files and note whether the present one holds anything.
/// In TS you'd write (pseudocode):
/// ```ts
/// class OwedLevels {
///     segment = 0;
///     used = false;
/// }
/// ```
pub(super) struct OwedLevels {
    /// Where the files of this opened folder lie.
    folder: PathBuf,
    /// The start of this opening's file names.
    own: String,
    /// The number of the present file.
    segment: std::cell::Cell<u64>,
    /// Whether the present file was handed a record.
    used: std::cell::Cell<bool>,
}

/// What:
///     `fn kept_folder(app_folder: &Path, opened_folder: &Path) -> PathBuf` names the folder of one music folder.
///     `as_encoded_bytes` lends the path's bytes.
/// Why:
///     Levels of one music folder are never written into another.
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptFolder = (app: string, opened: string) => join(app, KEPT_FOLDER, hash(opened));
/// ```
pub(super) fn kept_folder(app_folder: &Path, opened_folder: &Path) -> PathBuf {
    let name: String = crate::session::hash_of_a_track(opened_folder.as_os_str().as_encoded_bytes());
    return app_folder.join(KEPT_FOLDER).join(name);
}

/// What:
///     `fn write_at_the_end(path: &Path, records: &[Record]) -> std::io::Result<()>` does the writing of `append`
///     and hands its failure back.
///     `&[..]` is a lent list.
/// Why:
///     Each step may fail,
///     and one place logs whichever did.
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtTheEnd(path: string, records: Record[]): void
/// ```
fn write_at_the_end(path: &Path, records: &[Record]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
    if file.metadata()?.len() == 0 {
        return write_new_file_unforced(&file, records);
    }
    return append_records(&file, records);
}

/// What:
///     `fn last_written(path: &PathBuf) -> Option<std::time::SystemTime>` is when a file was last written,
///     or nothing when the system does not say.
/// Why:
///     The files of kept levels are read in that order.
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastWritten = (path: string): Date | undefined => statSync(path).mtime;
/// ```
fn last_written(path: &PathBuf) -> Option<std::time::SystemTime> {
    // `let .. else` leaves at once when there is no answer; `ok()` turns a failure into none.
    let Ok(about) = std::fs::metadata(path) else {
        return None;
    };
    return about.modified().ok();
}

/// What:
///     `fn length_of(path: &Path) -> Option<u64>` is a file's length in bytes,
///     or nothing when there is no such file.
/// Why:
///     A file that grew since it was read is not deleted.
/// In TS you'd write (pseudocode):
/// ```ts
/// const lengthOf = (path: string): number | undefined => statSync(path, { throwIfNoEntry: false })?.size;
/// ```
fn length_of(path: &Path) -> Option<u64> {
    let Ok(about) = std::fs::metadata(path) else {
        return None;
    };
    return Some(about.len());
}

/// What:
///     `fn append(path: PathBuf, records: Vec<Record>)` writes the records at the end of the file,
///     which it makes when there is none.
///     `?` leaves with the error at once.
/// Why:
///     A failure is only logged:
///     the levels are then measured again if the folder does not get them.
/// In TS you'd write (pseudocode):
/// ```ts
/// function append(path: string, records: Record[]): void
/// ```
fn append(path: PathBuf, records: Vec<Record>) {
    let written: std::io::Result<()> = write_at_the_end(&path, &records);
    if let Err(error) = written {
        tracing::warn!(?error, path = %path.display(), "could not keep measured levels on this computer");
    }
}

/// What:
///     `fn records_of(files: &[(ObservedFile, Decision)], identity: CacheIdentity) -> Vec<Record>` turns levels into
///     the records of a facts file.
/// Why:
///     The batch of a measurement and the gathering of old files write the same records.
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordsOf = (files: [ObservedFile, Decision][], identity: CacheIdentity): Record[] => files.map(toRecord);
/// ```
fn records_of(files: &[(ObservedFile, Decision)], identity: CacheIdentity) -> Vec<Record> {
    let mut records: Vec<Record> = Vec::with_capacity(files.len());
    for (file, decision) in files {
        records.push(Record::Fact(TrackFact {
            path: file.path.clone(),
            size: file.size,
            time_nanos: file.time_nanos,
            duration_secs: Some(decision.duration_secs),
            gain: Some(decision.gain),
            measured_peak: Some(decision.measured_peak),
            decision_kind: Some(decision.kind),
            measured_by: Some(identity),
            content_id: None,
            gone_since_day: None,
        }));
    }
    return records;
}

/// Methods of the writer of kept levels.
impl OwedLevels {
    /// What:
    ///     `fn new(app_folder: &Path, opened_folder: &Path) -> OwedLevels` names this opening's files.
    ///     `format!` builds a text,
    ///     here of the process number and the time.
    /// Why:
    ///     No other opening,
    ///     in this process or another,
    ///     gets the same names.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new OwedLevels(appFolder, openedFolder)
    /// ```
    pub(super) fn new(app_folder: &Path, opened_folder: &Path) -> OwedLevels {
        let now: u64 = crate::controller_listening_state::now_ns_u64();
        return OwedLevels {
            folder: kept_folder(app_folder, opened_folder),
            own: format!("{}-{now}", std::process::id()),
            segment: std::cell::Cell::new(0),
            used: std::cell::Cell::new(false),
        };
    }

    /// The present file of this opening.
    fn present(&self) -> PathBuf {
        return self.folder.join(format!("{}-{}", self.own, self.segment.get()));
    }

    /// What:
    ///     `fn keep(&self, files: &[(ObservedFile, Decision)], identity: CacheIdentity)` hands a copy of the batch to
    ///     the saving thread.
    ///     `&[..]` is a lent list.
    /// Why:
    ///     The batch is on this computer whatever the drive then does.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keep(files: [ObservedFile, Decision][], identity: CacheIdentity): void
    /// ```
    pub(super) fn keep(&self, files: &[(ObservedFile, Decision)], identity: CacheIdentity) {
        // Each path is replaced by its hash before anything is written.
        let mut hashed: Vec<(ObservedFile, Decision)> = Vec::with_capacity(files.len());
        for (file, decision) in files {
            let path: Vec<u8> = crate::session::hash_of_a_track(&file.path).into_bytes();
            hashed.push((ObservedFile { path, size: file.size, time_nanos: file.time_nanos }, *decision));
        }
        let records: Vec<Record> = records_of(&hashed, identity);
        self.used.set(true);
        let path: PathBuf = self.present();
        Session::on_the_saving_thread(move || append(path, records));
    }

    /// What:
    ///     `fn close_present(&self) -> Option<PathBuf>` ends the present file and names it,
    ///     or gives nothing when it was handed no record.
    /// Why:
    ///     The request to write the folder carries the name,
    ///     so only what was sent before that request is deleted after it.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closePresent(): string | undefined
    /// ```
    pub(super) fn close_present(&self) -> Option<PathBuf> {
        if !self.used.replace(false) {
            return None;
        }
        let path: PathBuf = self.present();
        self.segment.set(self.segment.get() + 1);
        return Some(path);
    }
}

/// What:
///     `fn read_kept(folder: &Path, identity: CacheIdentity) -> (Vec<Kept>, Vec<(ObservedFile, Decision)>)`
///     reads every file of one music folder.
///     The pair in parentheses is two results at once.
///     `BTreeMap<K, V>` is a map kept in the order of its keys.
/// Why:
///     An opening records what an earlier end of the player left.
///     A level of another version of the measuring code is left out,
///     and of two levels of one file the one written later counts.
/// In TS you'd write (pseudocode):
/// ```ts
/// function readKept(folder: string, identity: CacheIdentity): [Kept[], [ObservedFile, Decision][]]
/// ```
pub(super) fn read_kept(folder: &Path, identity: CacheIdentity) -> (Vec<Kept>, Vec<(ObservedFile, Decision)>) {
    let mut kept: Vec<Kept> = Vec::new();
    let mut levels: std::collections::BTreeMap<Vec<u8>, (ObservedFile, Decision)> = std::collections::BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(folder) else {
        return (kept, Vec::new());
    };
    // The files in the order they were last written, so a later level of a file replaces an earlier one.
    // `sort_by_key` orders the list by what the function gives for each path.
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        paths.push(entry.path());
    }
    paths.sort_by_key(last_written);
    for path in paths {
        // The length is taken before the reading, so a record appended meanwhile keeps the file.
        let Ok(opened) = std::fs::File::open(&path) else {
            continue;
        };
        let Ok(about) = opened.metadata() else {
            continue;
        };
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "read_records hands each record to a callback, which here fills the levels of this call"
            )
        )]
        let read = read_records(&opened, |record| {
            let Record::Fact(fact) = record else {
                return;
            };
            if fact.measured_by != Some(identity) {
                return;
            }
            let (Some(gain), Some(measured_peak), Some(kind)) = (fact.gain, fact.measured_peak, fact.decision_kind)
            else {
                return;
            };
            let decision = Decision { gain, kind, measured_peak, duration_secs: fact.duration_secs.unwrap_or(0.0) };
            let file = ObservedFile { path: fact.path.clone(), size: fact.size, time_nanos: fact.time_nanos };
            levels.insert(fact.path, (file, decision));
        });
        if let Err(error) = read {
            tracing::warn!(?error, path = %path.display(), "could not read levels kept on this computer");
            continue;
        }
        kept.push(Kept { path, read_length: Some(about.len()) });
    }
    return (kept, levels.into_values().collect());
}

/// What:
///     `fn gather_kept(folder: &Path, identity: CacheIdentity) -> (Vec<Kept>, Vec<(ObservedFile, Decision)>)`
///     reads as `read_kept` and,
///     when there is more than one file,
///     writes their levels into one and forgets them.
/// Why:
///     A folder that never takes a write would otherwise gain files at each start without end.
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatherKept(folder: string, identity: CacheIdentity): [Kept[], [ObservedFile, Decision][]]
/// ```
pub(super) fn gather_kept(folder: &Path, identity: CacheIdentity) -> (Vec<Kept>, Vec<(ObservedFile, Decision)>) {
    let (kept, levels) = read_kept(folder, identity);
    if kept.len() < 2 {
        return (kept, levels);
    }
    let now: u64 = crate::controller_listening_state::now_ns_u64();
    let one: PathBuf = folder.join(format!("gathered-{}-{now}", std::process::id()));
    let records: Vec<Record> = records_of(&levels, identity);
    // `clone` copies the name, which the saving thread keeps.
    let written: PathBuf = one.clone();
    Session::on_the_saving_thread(move || append(written, records));
    forget(kept);
    return (vec![Kept::sent(one)], levels);
}

/// What:
///     `fn forget(kept: Vec<Kept>)` deletes the files the folder now has the records of,
///     on the saving thread.
/// Why:
///     After the appends handed over before it,
///     so no late append makes a deleted file again.
/// In TS you'd write (pseudocode):
/// ```ts
/// function forget(kept: Kept[]): void
/// ```
pub(super) fn forget(kept: Vec<Kept>) {
    if kept.is_empty() {
        return;
    }
    Session::on_the_saving_thread(move || {
        for one in kept {
            let now: Option<u64> = length_of(&one.path);
            if now.is_none() || (one.read_length.is_some() && one.read_length != now) {
                continue;
            }
            if let Err(error) = std::fs::remove_file(&one.path) {
                tracing::warn!(?error, path = %one.path.display(), "could not delete levels the folder now has");
            }
        }
    });
}

/// Tests of what is read back and what is deleted.
#[cfg(test)]
#[path = "levels_not_yet_in_the_folder_tests.rs"]
mod tests;
