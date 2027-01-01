//! Taking over levels from other devices' facts files.

/// Import the trait and entry shape of the cache folder.
use super::traits::{
    AppFolder,
    CacheFolder,
};
/// What:
/// imports `super::types::CacheFileEntry` so takeover can reach the shared types and helpers it names.
use super::types::CacheFileEntry;
/// Import the record types read from another device's file.
use crate::appended_records::{
    FileKind,
    ReadOutcome,
    Record,
    TrackFact,
    parse_file_name,
    read_records,
};
/// Import the in-memory facts and observed files.
use crate::facts_of_a_library::{
    LibraryFacts,
    ObservedFile,
    TakeOverReport,
};
/// Import the I/O result type.
use std::io;

/// What:
/// `TakeOverResult` carries the records taken over and notes to store after they are written.
/// Why:
/// a foreign file is marked taken over only after its records reached the device's own file,
/// so a killed process reads it again instead of losing levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeOverResult = { report: TakeOverReport; pendingNotes: [string, Uint8Array][] };
/// ```
pub(crate) struct TakeOverResult {
    /// The take-over report with records to append to the own file.
    pub(crate) report: TakeOverReport,
    /// App-folder notes that become valid once those records are written.
    pub(crate) pending_notes: Vec<(String, Vec<u8>)>,
}

/// What:
/// `fn note_key(name: &std::ffi::OsStr) -> String` names one foreign file's takeover note.
/// Why:
/// a changed name,
/// size or time decides whether that file is read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteKey = (name) => `takeover-${name}`;
/// ```
fn note_key(name: &std::ffi::OsStr) -> String {
    return format!("takeover-{}", name.to_string_lossy());
}

/// What:
/// `fn encode_seen(size: u64, modified_nanos: i128) -> Vec<u8>` stores the size and time last read.
/// Why:
/// the note is compared with the listing without opening the foreign file again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encodeSeen = (size, modified) => concat(u64le(size), i128le(modified));
/// ```
fn encode_seen(
    size: u64,
    modified_nanos: i128,
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(24);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&modified_nanos.to_le_bytes());
    return out;
}

/// What:
/// `fn decode_seen(bytes: &[u8]) -> Option<(u64, i128)>` parses one takeover note.
/// Why:
/// a damaged note is ignored so the foreign file is read and noted again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeSeen(bytes) { return bytes.length === 24 ? [readU64LE(bytes, 0), readI128LE(bytes, 8)] : undefined; }
/// ```
fn decode_seen(bytes: &[u8]) -> Option<(u64, i128)> {
    if bytes.len() != 24 {
        return None;
    }
    let size: u64 = u64::from_le_bytes(bytes[..8].try_into().ok()?);
    let modified: i128 = i128::from_le_bytes(bytes[8..24].try_into().ok()?);
    return Some((size, modified));
}

/// What:
/// `fn unchanged(app: &dyn AppFolder, key: &str, entry: &CacheFileEntry) -> bool` says whether the note matches the listing.
/// Why:
/// only a file whose name,
/// size or time changed is opened again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unchanged(app, key, entry) { const note = app.readNote(key); const seen = note && decodeSeen(note); return seen !== undefined && seen[0] === entry.size && seen[1] === entry.modified; }
/// ```
fn unchanged(
    app: &dyn AppFolder,
    key: &str,
    entry: &CacheFileEntry,
) -> bool {
    let note = app.read_note(key).unwrap_or_default();
    let Some(bytes) = note else {
        return false;
    };
    let Some((size, modified)) = decode_seen(&bytes) else {
        return false;
    };
    return size == entry.size && modified == entry.modified_nanos;
}

/// What:
/// `pub(crate) fn take_over_other_devices(...) -> io::Result<TakeOverResult>`
/// lists other installations' facts files and reads only those changed since last taken over.
/// Why:
/// another device's levels reach this device's facts without opening any music file,
/// and only for files the caller found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOverOtherDevices(folder, app, installation, facts, present): TakeOverResult { ... }
/// ```
pub(crate) fn take_over_other_devices(
    folder: &dyn CacheFolder,
    app: &dyn AppFolder,
    own_installation: u64,
    facts: &mut LibraryFacts,
    present: &[ObservedFile],
) -> io::Result<TakeOverResult> {
    // What:     Group the exact facts file names of every other installation from the folder listing.
    // Why:      each installation's highest readable file is its current one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byInstallation = new Map<bigint, CacheFileEntry[]>();
    // ```
    let entries: Vec<CacheFileEntry> = folder.list()?;
    let mut by_installation: std::collections::BTreeMap<u64, Vec<(u64, CacheFileEntry)>> =
        std::collections::BTreeMap::new();
    for entry in entries {
        let Some(parsed) = parse_file_name(entry.name.as_os_str()) else {
            continue;
        };
        if parsed.kind != FileKind::Facts || parsed.installation_number == own_installation {
            continue;
        }
        by_installation
            .entry(parsed.installation_number)
            .or_default()
            .push((parsed.file_number, entry));
    }
    let mut all_records: Vec<TrackFact> = Vec::new();
    let mut pending_notes: Vec<(String, Vec<u8>)> = Vec::new();
    for (_installation, mut candidates) in by_installation {
        candidates.sort_by(|left, right| return right.0.cmp(&left.0));
        for (_number, entry) in candidates {
            let key: String = note_key(entry.name.as_os_str());
            if unchanged(app, &key, &entry) {
                break;
            }
            let file = match folder.open_for_read(entry.name.as_os_str()) {
                Ok(file) => file,
                Err(error) => {
                    tracing::warn!(?error, name = %entry.name.to_string_lossy(), "could not open another device's facts file");
                    continue;
                }
            };
            let mut foreign: Vec<TrackFact> = Vec::new();
            let outcome = read_records(file.as_ref(), |record| {
                if let Record::Fact(fact) = record {
                    foreign.push(fact);
                }
            });
            let read_outcome = match outcome {
                Ok(read) => read,
                Err(error) => {
                    tracing::warn!(?error, name = %entry.name.to_string_lossy(), "could not read another device's facts file");
                    continue;
                }
            };
            match read_outcome {
                ReadOutcome::Records(_) => {
                    // What:     Take over only records that recognize a file the caller found.
                    // Why:      no music file is opened and nothing outside the present files is taken.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const report = facts.takeOver(foreign, present);
                    // ```
                    let report: TakeOverReport = facts.take_over(&foreign, present);
                    let note: Vec<u8> = encode_seen(entry.size, entry.modified_nanos);
                    // The note is the caller's to write: a file that adds nothing new may still hold levels
                    // taken by an earlier look, which wait in memory for a write of the own file.
                    all_records.extend(report.records_to_add);
                    pending_notes.push((key, note));
                    break;
                }
                ReadOutcome::NewerVersion {
                    ..
                }
                | ReadOutcome::Unrecognized => {
                    // What:     Leave this file alone and try the previous numbered file.
                    // Why:      a newer or damaged start is not read as this version's records.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // continue;
                    // ```
                    continue;
                }
            }
        }
    }
    all_records.sort_by(|left, right| return left.path.cmp(&right.path));
    return Ok(TakeOverResult {
        report: TakeOverReport {
            records_to_add: all_records,
        },
        pending_notes,
    });
}

/// The library's take-over of other devices' files,
/// and the notes of what it has taken.
impl super::MusicFolderLibrary {
    /// What:
    /// `pub fn take_over(&mut self, present: &[ObservedFile]) -> std::io::Result<TakeOverReport>`
    /// reads other devices' facts files that changed since last taken over and takes what fits `present`.
    /// Why:
    /// another device's levels reach this device's own file without opening any music file;
    /// the taken records are written by the next facts flush.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeOver(present: ObservedFile[]): TakeOverReport { ... }
    /// ```
    pub fn take_over(
        &mut self,
        present: &[ObservedFile],
    ) -> std::io::Result<TakeOverReport> {
        let result: TakeOverResult = take_over_other_devices(
            self.folder.as_ref(),
            self.app.as_ref(),
            self.writer_number,
            &mut self.facts,
            present,
        )?;
        self.pending_facts
            .extend(result.report.records_to_add.iter().cloned());
        for (key, bytes) in result.pending_notes {
            // A later look at the same file replaces its waiting note.
            self.takeover_notes
                .retain(|(waiting, _bytes)| return *waiting != key);
            self.takeover_notes.push((key, bytes));
        }
        // With no record waiting, every level taken from the noted files is in the own file.
        if self.pending_facts.is_empty() {
            self.write_takeover_notes();
        }
        return Ok(result.report);
    }

    /// Note each taken-over file as seen,
    /// so that a later launch does not read it again.
    /// Call only when no taken record waits to be written.
    pub(super) fn write_takeover_notes(&mut self) {
        for (key, bytes) in std::mem::take(&mut self.takeover_notes) {
            if let Err(error) = self.app.write_note(&key, &bytes) {
                tracing::warn!(?error, "could not note a taken-over file");
            }
        }
    }
}
