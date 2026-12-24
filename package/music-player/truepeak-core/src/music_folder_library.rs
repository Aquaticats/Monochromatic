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
/// Whether an own file still is this copy's own.
pub mod ownership;
/// Writing one own file with notes,
/// rewrites,
/// and failures.
pub mod writing;
/// Counting the bytes one write adds.
pub mod bytes_of_a_write;
/// Choosing the next file number and deleting older files.
pub mod rewrite_files;
/// Read-only queries over the library facts and listening state.
pub mod queries;
/// Taking over other devices' changed facts files.
pub mod takeover;

/// Re-exports the public data shapes.
/// What:
///     `CacheFileEntry`,
/// `WriteFailure`,
/// `OpenAnswer`,
/// `FlushResult` and
/// `ListeningFlushResult` are the module's public values.
/// Why:
///     Apps construct and return these shapes at the module's public boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { CacheFileEntry, WriteFailure, OpenAnswer, FlushResult, ListeningFlushResult } from "./types";
/// ```
pub use self::types::{
    CacheFileEntry,
    FlushResult,
    ListeningFlushResult,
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
    LibraryFacts,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
/// Import the measurement decision and the cache identity.
use crate::decision::Decision;
/// What:
/// imports `crate::policy::CacheIdentity` so music folder library can reach the shared types and helpers it names.
use crate::policy::CacheIdentity;
/// Import the slot state and opening functions.
use self::opening::{
    OwnFileSlot,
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
    /// How often a facts write collected the list of every live record,
    /// counted for the tests only.
    #[cfg(test)]
    whole_lists_built: std::cell::Cell<u32>,
}

/// Methods of the library cache controller.
impl MusicFolderLibrary {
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
            self.takeover_notes.retain(|(waiting, _bytes)| return *waiting != key);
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
    fn write_takeover_notes(&mut self) {
        for (key, bytes) in std::mem::take(&mut self.takeover_notes) {
            if let Err(error) = self.app.write_note(&key, &bytes) {
                tracing::warn!(?error, "could not note a taken-over file");
            }
        }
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
        return self.apply_look_leaving(look, &[], day);
    }

    /// What:
    /// `pub fn apply_look_leaving(&mut self, look, unread, day) -> LookReport`
    /// is `apply_look` for a look that could not read the files at or below the paths of `unread`.
    /// Why:
    /// none of them counts as gone,
    /// while the rest of the look is still whole.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyLookLeaving(look: FolderLook, unread: Uint8Array[], day: number): LookReport
    /// ```
    pub fn apply_look_leaving(
        &mut self,
        look: &FolderLook,
        unread: &[Vec<u8>],
        day: u32,
    ) -> LookReport {
        let report: LookReport = self.facts.apply_look_leaving(look, unread, day);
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
    /// What:
    /// `pub fn apply_changes(&mut self, changed, removed, day) -> LookReport`
    /// applies files a watcher added or changed and paths it reported removed,
    /// holding their records for the next write.
    /// Why:
    /// watcher changes go to the library facts without a full walk or one write per file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyChanges(changed: ObservedFile[], removed: Uint8Array[], day: number): LookReport { ... }
    /// ```
    pub fn apply_changes(
        &mut self,
        changed: &[ObservedFile],
        removed: &[Vec<u8>],
        day: u32,
    ) -> LookReport {
        // What:     Apply the changes to the in-memory facts.
        // Why:      recognition and gone marking follow the facts module's rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = this.facts.applyChanges(changed, removed, day);
        // ```
        let report: LookReport = self.facts.apply_changes(changed, removed, day);
        // What:     Hold every new record for the next facts write.
        // Why:      the owner's sync must see one batch, not one write per changed file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingFacts.push(...report.recordsToAdd);
        // ```
        self.pending_facts
            .extend(report.records_to_add.iter().cloned());
        return report;
    }

    /// What:
    /// `pub fn record_measurement(&mut self, file, decision, content_id) -> Option<TrackFact>`
    /// records one measured level and holds its record for the next write.
    /// Why:
    /// measured levels become facts only through one call that reports whether anything changed.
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
        // What:     `Box::new(move || ...)` wraps a function that runs later, if ever;
        //           `move` hands it the two borrowed values it reads.
        // Why:      The list of every live record grows with the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const all = () => this.facts.recordsToWrite().map(asFact);
        // ```
        let facts: &LibraryFacts = &self.facts;
        #[cfg(test)]
        let built: &std::cell::Cell<u32> = &self.whole_lists_built;
        let all: Box<dyn FnOnce() -> Vec<Record> + '_> = Box::new(move || {
            #[cfg(test)]
            built.set(built.get() + 1);
            return facts.records_to_write().into_iter().map(Record::Fact).collect();
        });
        let old_number: u64 = self.facts_slot.file_number;
        let old_exists: bool = self.facts_slot.exists;
        let plan: WritePlan<'_> = WritePlan {
            append: &append,
            all: std::cell::LazyCell::new(all),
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
        // The plan borrows the facts, which the success case below replaces.
        drop(plan);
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
                self.write_takeover_notes();
                return FlushResult {
                    written,
                    failure: None,
                    kept: Vec::new(),
                };
            }
            Err(failure) => {
                let kept: Vec<TrackFact> = self.pending_facts.clone();
                return FlushResult {
                    written: Vec::new(),
                    failure: Some(failure),
                    kept,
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
        // What:     Whole-second position used by the equality check and the record.
        // Why:      one-second writing times that differ only below a second are one state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wholeSeconds = Math.max(0, Math.floor(state.positionSecs));
        // ```
        let whole_seconds: f64 = state.position_secs.max(0.0).floor();
        // What:     Normalized state before writing.
        // Why:      the file and the last-state comparison see the same value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let normalized = { ...state, positionSecs: wholeSeconds };
        // ```
        let mut normalized: ListeningState = ListeningState {
            path: state.path,
            position_secs: whole_seconds,
            written_at_nanos: state.written_at_nanos,
        };
        // What:     Skip a state equal to the last one written or read,
        //           when no earlier failed write waits.
        // Why:      the folder is written only when the place really changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pending.length === 0 && last && samePlace(last, normalized)) return { written: [], kept: [] };
        // ```
        if self.pending_listening.is_empty()
            && let Some(last) = self.last_state.as_ref()
            && last.path == normalized.path
            && last.position_secs == normalized.position_secs
        {
            return ListeningFlushResult {
                written: Vec::new(),
                failure: None,
                kept: Vec::new(),
            };
        }
        // What:     Keep the writing time after the previous state's time.
        // Why:      a clock set back cannot make a newer place rank older than the one it replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (last && normalized.writtenAtNanos <= last.writtenAtNanos) normalized.writtenAtNanos = last.writtenAtNanos + 1;
        // ```
        // A state equal to the last one is the same write tried again after a failure, and keeps its time.
        if let Some(last) = self.last_state.as_ref()
            && *last != normalized
            && normalized.written_at_nanos <= last.written_at_nanos
        {
            normalized.written_at_nanos = last.written_at_nanos + 1;
        }
        self.last_state = Some(normalized.clone());
        self.pending_listening = vec![normalized];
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
            // The list is one record here, so it is made at once and only wrapped in the box the plan takes.
            all: std::cell::LazyCell::new(Box::new(move || return all)),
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

/// A power loss at every step of writing facts and the listening state.
#[cfg(test)]
#[path = "music_folder_library_power_loss_tests.rs"]
mod power_loss_tests;

#[cfg(test)]
#[path = "music_folder_library_failed_write_tests.rs"]
mod failed_write_tests;
