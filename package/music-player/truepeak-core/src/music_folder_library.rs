//! One library's cache in the music folder (behind `service`).
//!
//! What:
//! `MusicFolderLibrary` joins the appended-record format and the library facts into one
//! object each app drives through a small folder trait:
//! opening the device's own two files,
//! taking over other devices' changed files,
//! applying a folder look and measured levels,
//! and writing them in batches with a note before and after each write.
//! Why:
//! desktop and Android share one set of rules for when a write counts,
//! when a new number is taken,
//! and what is kept when a folder cannot be written,
//! while each app only implements the folder operations its platform offers.

/// Public data shapes of the music-folder library.
pub mod types;
/// The two small interfaces the shared logic reaches the outside through.
pub mod traits;
/// Position notes,
/// their verdict,
/// and last-record reads.
pub mod state;
/// Opening the own two files of one installation.
pub mod opening;
/// Writing one own file with notes,
/// rewrites,
/// and failures.
pub mod writing;
/// Choosing the next file number and deleting older files.
pub mod rewrite_files;
/// Read-only queries over the library facts and listening state.
pub mod queries;
/// Taking over other devices' changed facts files.
pub mod takeover;

/// Re-exports the public data shapes.
/// What:
///     `CacheFileEntry`,
/// `Measurement`,
/// `WriteFailure`,
/// `OpenAnswer`,
/// `FlushResult` and
/// `ListeningFlushResult` are the module's public values.
/// Why:
///     Apps construct and return these shapes at the module's public boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { CacheFileEntry, Measurement, WriteFailure, OpenAnswer, FlushResult, ListeningFlushResult } from "./types";
/// ```
pub use self::types::{
    CacheFileEntry,
    FlushResult,
    ListeningFlushResult,
    Measurement,
    OpenAnswer,
    WriteFailure,
};

/// Re-exports the two folder traits.
/// What:
///     `CacheFolder` and `AppFolder` are the interfaces each app implements.
/// Why:
///     Desktop implements them on paths and Android on its folder grant and private files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { CacheFolder, AppFolder } from "./traits";
/// ```
pub use self::traits::{
    AppFolder,
    CacheFolder,
};

/// Import the appended-record types the library reads and writes.
use crate::appended_records::{
    ListeningState,
    Record,
    TrackFact,
};
/// Import the in-memory facts and their public shapes.
use crate::facts_of_a_library::{
    FolderLook,
    LaunchEntry,
    Level,
    LibraryFacts,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
/// Import the measurement decision and the cache identity.
use crate::decision::Decision;
use crate::policy::CacheIdentity;
/// Import the slot state and opening functions.
use self::opening::{
    OwnFileSlot,
    open_facts,
    open_listening,
};
/// Import the write plan and performer.
use self::writing::{
    WritePlan,
    perform_write,
};
/// Import the takeover helper.
use self::takeover::{
    TakeOverResult,
    take_over_other_devices,
};

/// The library cache controller over one cache folder and one app folder.
/// What:
///     `MusicFolderLibrary` holds the facts in memory,
/// the positions of this installation's two numbered files,
/// and the records still waiting for the next write.
/// Why:
///     the app asks it for the launch list and levels,
/// looks and measurements are applied to memory,
/// and one write call at a pause or stop moves every change to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MusicFolderLibrary {
///   folder: CacheFolder; app: AppFolder; identity: CacheIdentity;
///   facts: LibraryFacts; listeningSlot: OwnFileSlot; lastState?: ListeningState;
///   pendingFacts: TrackFact[]; pendingStates: ListeningState[]; earlierWriteWorked: boolean;
///   damagedStart: boolean; newerFormat: boolean; takeoverNotes: [string, Uint8Array][];
/// }
/// ```
pub struct MusicFolderLibrary {
    /// The cache folder as the platform offers it.
    folder: Box<dyn CacheFolder>,
    /// The app's own private folder for notes and the writer number.
    app: Box<dyn AppFolder>,
    /// The identity every level taken from the files must carry.
    identity: CacheIdentity,
    /// The facts held in memory.
    facts: LibraryFacts,
    /// The writer number this running copy writes with.
    writer_number: u64,
    /// The position and number of the own facts file.
    facts_slot: OwnFileSlot,
    /// The position and number of the own listening-state file.
    listening_slot: OwnFileSlot,
    /// The last listening state read from the own file.
    last_state: Option<ListeningState>,
    /// Count of valid listening records read or written.
    listening_total: u64,
    /// Listening records replaced or dropped by later ones.
    listening_obsolete: u64,
    /// Facts waiting for the next write.
    pending_facts: Vec<TrackFact>,
    /// Listening states waiting for the next write.
    pending_listening: Vec<ListeningState>,
    /// Whether a write to this folder has worked before.
    earlier_write_worked: bool,
    /// Whether the highest own facts file had a damaged start.
    damaged_start: bool,
    /// Whether the highest own facts file had a newer format version.
    newer_format: bool,
    /// Notes that mark foreign files taken over,
    /// stored after their records are written.
    takeover_notes: Vec<(String, Vec<u8>)>,
}

/// Methods of the library cache controller.
impl MusicFolderLibrary {
    /// What:
    /// `pub fn open(folder: Box<dyn CacheFolder>, app: Box<dyn AppFolder>, identity: CacheIdentity) -> std::io::Result<(MusicFolderLibrary, OpenAnswer)>`
    /// lists the cache folder and reads only this installation's two own files.
    /// Why:
    /// a launch shows the saved list and levels before any other file is opened,
    /// and a library without a cache answers empty without creating anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(folder, app, identity): [MusicFolderLibrary, OpenAnswer] { ... }
    /// ```
    pub fn open(
        folder: Box<dyn CacheFolder>,
        app: Box<dyn AppFolder>,
        identity: CacheIdentity,
    ) -> std::io::Result<(MusicFolderLibrary, OpenAnswer)> {
        let writer_number: u64 = app.writer_number();
        let entries: Vec<CacheFileEntry> = match folder.list() {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        let opened_facts = open_facts(folder.as_ref(), &entries, writer_number, identity)?;
        let opened_listening = open_listening(folder.as_ref(), &entries, writer_number)?;
        let launch_list: Vec<LaunchEntry> = opened_facts.facts.launch_list();
        let levels: Vec<(Vec<u8>, Level)> = launch_list
            .iter()
            .filter_map(|entry| {
                let level = entry.level?;
                return Some((entry.path.clone(), level));
            })
            .collect();
        let earlier_write_worked: bool =
            opened_facts.slot.exists || opened_listening.slot.exists;
        let answer: OpenAnswer = OpenAnswer {
            launch_list,
            levels,
            last_listening_state: opened_listening.last_state.clone(),
            writer_number,
            damaged_start: opened_facts.damaged_start,
            newer_format: opened_facts.newer_format,
        };
        let library: MusicFolderLibrary = MusicFolderLibrary {
            folder,
            app,
            identity,
            facts: opened_facts.facts,
            writer_number,
            facts_slot: opened_facts.slot,
            listening_slot: opened_listening.slot,
            last_state: opened_listening.last_state,
            listening_total: opened_listening.total_records,
            listening_obsolete: opened_listening.total_records.saturating_sub(1),
            pending_facts: Vec::new(),
            pending_listening: Vec::new(),
            earlier_write_worked,
            damaged_start: opened_facts.damaged_start,
            newer_format: opened_facts.newer_format,
            takeover_notes: Vec::new(),
        };
        return Ok((library, answer));
    }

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
        self.takeover_notes.extend(result.pending_notes);
        return Ok(result.report);
    }

    /// What:
    /// `pub fn apply_look(&mut self, look: &FolderLook, day: u32) -> LookReport`
    /// applies one look at the opened folder and holds its records for the next write.
    /// Why:
    /// facts are written in batches when measuring pauses or ends rather than per look.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyLook(look: FolderLook, day: number): LookReport { const r = this.facts.applyLook(look, day); this.pendingFacts.push(...r.recordsToAdd); return r; }
    /// ```
    pub fn apply_look(
        &mut self,
        look: &FolderLook,
        day: u32,
    ) -> LookReport {
        let report: LookReport = self.facts.apply_look(look, day);
        self.pending_facts
            .extend(report.records_to_add.iter().cloned());
        return report;
    }

    /// What:
    /// `pub fn record_measurement(&mut self, file: &ObservedFile, decision: Decision, content_id: Option<u128>) -> Option<TrackFact>`
    /// records one measured level and holds its record for the next write.
    /// Why:
    /// measured levels become facts only through one call that reports whether anything changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordMeasurement(file, decision, contentId) { const r = this.facts.recordMeasurement(file, decision, this.identity, contentId); if (r) this.pendingFacts.push(r); return r; }
    /// ```
    pub fn record_measurement(
        &mut self,
        file: &ObservedFile,
        decision: Decision,
        content_id: Option<u128>,
    ) -> Option<TrackFact> {
        let record: Option<TrackFact> = self.facts.record_measurement(
            file,
            decision,
            self.identity,
            content_id,
        );
        if let Some(new_record) = &record {
            self.pending_facts.push(new_record.clone());
        }
        return record;
    }

    /// What:
    /// `pub fn carry_over_private_levels(&mut self, measurements: &[Measurement]) -> Vec<TrackFact>`
    /// adds levels kept in the private cache to what the next write carries into the folder.
    /// Why:
    /// levels measured while the folder could not be written,
    /// or from the private cache of a read-only library,
    /// are written once the folder can be written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// carryOverPrivateLevels(measurements: Measurement[]): TrackFact[] { ... }
    /// ```
    pub fn carry_over_private_levels(
        &mut self,
        measurements: &[Measurement],
    ) -> Vec<TrackFact> {
        let mut added: Vec<TrackFact> = Vec::new();
        for measurement in measurements {
            if let Some(record) = self.facts.record_measurement(
                &measurement.file,
                measurement.decision,
                self.identity,
                measurement.content_id,
            ) {
                self.pending_facts.push(record.clone());
                added.push(record);
            }
        }
        return added;
    }

    /// What:
    /// `pub fn flush_facts(&mut self) -> FlushResult` writes every held fact change in one go.
    /// Why:
    /// called when measuring pauses or ends;
    /// on failure the kept records are what the caller stores in the private cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flushFacts(): FlushResult { ... }
    /// ```
    pub fn flush_facts(&mut self) -> FlushResult {
        if self.pending_facts.is_empty() {
            return FlushResult {
                written: Vec::new(),
                failure: None,
                kept: Vec::new(),
            };
        }
        let append: Vec<Record> = self
            .pending_facts
            .iter()
            .cloned()
            .map(Record::Fact)
            .collect();
        let all_facts: Vec<TrackFact> = self.facts.records_to_write();
        let all: Vec<Record> = all_facts.into_iter().map(Record::Fact).collect();
        let old_number: u64 = self.facts_slot.file_number;
        let old_exists: bool = self.facts_slot.exists;
        let plan: WritePlan<'_> = WritePlan {
            append: &append,
            all: &all,
            rewrite_due: self.facts.rewrite_is_due(),
        };
        let earlier: bool = self.earlier_write_worked;
        let outcome = perform_write(
            self.folder.as_ref(),
            self.app.as_mut(),
            &mut self.facts_slot,
            &plan,
            earlier,
        );
        match outcome {
            Ok(written_outcome) => {
                self.earlier_write_worked = true;
                let written: Vec<TrackFact> = self.pending_facts.clone();
                self.pending_facts.clear();
                self.writer_number = self.app.writer_number();
                if !old_exists || written_outcome.file_number != old_number {
                    let live = self.facts.records_to_write();
                    self.facts = LibraryFacts::from_own_records(self.identity, live);
                }
                let notes = std::mem::take(&mut self.takeover_notes);
                for (key, bytes) in notes {
                    if let Err(error) = self.app.write_note(&key, &bytes) {
                        tracing::warn!(?error, "could not note a taken-over file");
                    }
                }
                return FlushResult {
                    written,
                    failure: None,
                    kept: Vec::new(),
                };
            }
            Err(failure) => {
                return FlushResult {
                    written: Vec::new(),
                    failure: Some(failure),
                    kept: self.pending_facts.clone(),
                };
            }
        }
    }

    /// What:
    /// `pub fn write_listening_state(&mut self, state: ListeningState) -> ListeningFlushResult`
    /// writes one last track and position to this device's own listening-state file.
    /// Why:
    /// called when playback pauses or stops,
    /// when the track changes,
    /// and when the app loses the front,
    /// and never for every playback tick.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeListeningState(state: ListeningState): ListeningFlushResult { ... }
    /// ```
    pub fn write_listening_state(
        &mut self,
        state: ListeningState,
    ) -> ListeningFlushResult {
        self.last_state = Some(state.clone());
        self.pending_listening.push(state);
        let append: Vec<Record> = self
            .pending_listening
            .iter()
            .cloned()
            .map(Record::ListeningState)
            .collect();
        let all: Vec<Record> = match &self.last_state {
            Some(last) => vec![Record::ListeningState(last.clone())],
            None => Vec::new(),
        };
        let total_after: u64 = self.listening_total + self.pending_listening.len() as u64;
        let obsolete_after: u64 = self.listening_obsolete
            + self.pending_listening.len() as u64;
        let rewrite_due: bool =
            crate::appended_records::rewrite_is_due_for_counts(total_after, obsolete_after);
        let old_number: u64 = self.listening_slot.file_number;
        let old_exists: bool = self.listening_slot.exists;
        let plan: WritePlan<'_> = WritePlan {
            append: &append,
            all: &all,
            rewrite_due,
        };
        let earlier: bool = self.earlier_write_worked;
        let outcome = perform_write(
            self.folder.as_ref(),
            self.app.as_mut(),
            &mut self.listening_slot,
            &plan,
            earlier,
        );
        match outcome {
            Ok(written_outcome) => {
                self.earlier_write_worked = true;
                let written: Vec<ListeningState> = self.pending_listening.clone();
                self.pending_listening.clear();
                if !old_exists || written_outcome.file_number != old_number {
                    self.listening_total = 1;
                    self.listening_obsolete = 0;
                } else {
                    self.listening_total = total_after;
                    self.listening_obsolete = obsolete_after;
                }
                self.writer_number = self.app.writer_number();
                return ListeningFlushResult {
                    written,
                    failure: None,
                    kept: Vec::new(),
                };
            }
            Err(failure) => {
                return ListeningFlushResult {
                    written: Vec::new(),
                    failure: Some(failure),
                    kept: self.pending_listening.clone(),
                };
            }
        }
    }
}

/// In-memory cache and app folders for the unit tests.
#[cfg(test)]
#[path = "music_folder_library_test_folder.rs"]
mod test_folder;

/// Unit tests of the music-folder library.
#[cfg(test)]
#[path = "music_folder_library_tests.rs"]
mod tests;
