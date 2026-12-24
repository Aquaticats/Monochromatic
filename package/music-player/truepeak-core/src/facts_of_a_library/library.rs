//! The in-memory facts of one library and the records they say to write.

/// Import the gain decision type accepted after measuring.
/// What:
///     `Decision` is the gain,
///     kind,
///     measured peak,
///     and duration the resolver produces.
/// Why:
///     A measured file's level enters the facts through this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision } from "../decision";
/// ```
use crate::decision::Decision;
/// Import the cache identity type that keys measurements.
/// What:
///     `CacheIdentity` is the four-part policy,
///     meter,
///     decoder stack,
///     and schema identity tuple.
/// Why:
///     Only a level measured by the current identity is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "../policy";
/// ```
use crate::policy::CacheIdentity;
/// Import the fact record type stored per path.
/// What:
///     `TrackFact` is the plain record the appended-record file stores and rewrites.
/// Why:
///     The map holds one current fact per path and returns facts to append.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;
/// Import the map keyed by path bytes.
/// What:
///     `HashMap` maps each path's raw bytes to its one current fact.
/// Why:
///     A path lookup must be constant time at a million files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JavaScript's Map<Uint8Array, TrackFact> is not hashable by value, so a trie or keyed map is needed.
/// ```
use std::collections::HashMap;
/// Import the public report and shape types.
/// What:
///     `FolderLook`,
/// `LaunchEntry`,
/// `Level`,
/// `LookReport`,
/// `ObservedFile`,
/// and `TakeOverReport` are the values its methods accept and return.
/// Why:
///     The methods expose the public shapes without callers importing submodules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderLook, LaunchEntry, Level, LookReport, ObservedFile, TakeOverReport } from "./types";
/// ```
use super::types::{
    FolderLook,
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};

/// The facts of one library in memory.
/// What:
///     `LibraryFacts` holds one current `TrackFact` per path,
///     the current cache identity,
///     and the record counts its rewrite rule needs.
/// Why:
///     One object is loaded from the device's own file and then answers looks,
///     take-overs,
///     measurements,
///     and rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LibraryFacts {
///   currentIdentity: CacheIdentity;
///   facts: Map<string, TrackFact>;
///   totalRecords: bigint;
///   obsoleteRecords: bigint;
/// }
/// ```
pub struct LibraryFacts {
    /// The identity of this build's measurements.
    pub(super) current_identity: CacheIdentity,
    /// One current fact per path below the library root.
    pub(super) facts: HashMap<Vec<u8>, TrackFact>,
    /// Every fact record read or added so far.
    pub(super) total_records: u64,
    /// Every record replaced by a later one or dropped.
    pub(super) obsolete_records: u64,
}

/// What:
///     `impl LibraryFacts` holds every operation that reads or changes one library's facts:
///     building an empty set,
///     applying the own records and other devices' take-overs,
///     answering a look and the launch list,
///     recording a measurement,
///     and deciding the rewrite.
/// Why:
///     the counts of every record read or replaced live beside the facts map,
/// so the rewrite rule reads both without a second object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LibraryFacts {
///   new(identity); fromOwnRecords(records); applyOwnRecord(record);
///   launchList(); applyLook(files); takeOver(facts); recordMeasurement(...);
///   rewriteIsDue(); recordsToWrite();
/// }
/// ```
impl LibraryFacts {
    /// What:
    ///     `pub fn new(current_identity: CacheIdentity) -> LibraryFacts`
    ///     starts an empty set of facts for one build identity.
    /// Why:
    ///     Loading can then apply each record from the device's own file in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newLibraryFacts(currentIdentity: CacheIdentity): LibraryFacts { ... }
    /// ```
    pub fn new(current_identity: CacheIdentity) -> LibraryFacts {
        // What:     An empty path-to-fact map.
        // Why:      No records have been loaded yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = new Map<string, TrackFact>();
        // ```
        let facts: HashMap<Vec<u8>, TrackFact> = HashMap::new();
        // What:     Return the empty holder carrying the identity and zero counts.
        // Why:      Every later call mutates this one object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { currentIdentity, facts, totalRecords: 0n, obsoleteRecords: 0n };
        // ```
        return LibraryFacts {
            current_identity,
            facts,
            total_records: 0,
            obsolete_records: 0,
        };
    }

    /// What:
    ///     `pub fn from_own_records(...) -> LibraryFacts` fills the facts
    ///     from records read in order from the device's own file.
    /// Why:
    ///     A later record for the same path replaces an earlier one,
    ///     and stale-identity levels are ignored while loading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromOwnRecords(currentIdentity: CacheIdentity, records: Iterable<TrackFact>): LibraryFacts { ... }
    /// ```
    pub fn from_own_records(
        current_identity: CacheIdentity,
        records: impl IntoIterator<Item = TrackFact>,
    ) -> LibraryFacts {
        // What:     Start with the empty holder.
        // Why:      Records are applied in order into this holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = newLibraryFacts(currentIdentity);
        // ```
        let mut library: LibraryFacts = LibraryFacts::new(current_identity);
        // What:     Apply each record in file order.
        // Why:      The last record for a path must be the current one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const record of records) facts.applyOwnRecord(record);
        // ```
        for record in records {
            library.apply_own_record(record);
        }
        // What:     Return the filled holder.
        // Why:      Callers receive the loaded facts in one value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return facts;
        // ```
        return library;
    }

    /// What:
    ///     `pub fn apply_own_record(&mut self, fact: TrackFact)` applies one record
    ///     from the device's own file in order.
    /// Why:
    ///     Loading streams records through this method and a later record replaces the earlier one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function applyOwnRecord(fact: TrackFact): void { ... }
    /// ```
    pub fn apply_own_record(
        &mut self,
        fact: TrackFact,
    ) {
        // What:     Strip a level whose identity is not this build's.
        // Why:      A stale level is not used and its file counts as not measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const normalized = normalizeIdentity(fact, currentIdentity);
        // ```
        let mut normalized: TrackFact = fact;
        // What:     Test the identity stored beside the level.
        // Why:      Only the current identity's level is usable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (normalized.measuredBy !== currentIdentity) clearLevel(normalized);
        // ```
        if normalized.measured_by != Some(self.current_identity) {
            normalized.gain = None;
            normalized.measured_peak = None;
            normalized.decision_kind = None;
            normalized.measured_by = None;
        }
        // What:     Count this record and remember whether a path was already held.
        // Why:      A later record for a path makes the earlier one obsolete for the rewrite rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existed = facts.has(normalized.path);
        // totalRecords += 1n;
        // if (existed) obsoleteRecords += 1n;
        // ```
        let existed: bool = self.facts.contains_key(&normalized.path);
        self.total_records += 1;
        if existed {
            self.obsolete_records += 1;
        }
        // What:     Store the normalized fact under its path.
        // Why:      The map keeps exactly the latest fact per path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // facts.set(normalized.path, normalized);
        // ```
        self.facts.insert(normalized.path.clone(), normalized);
    }

    /// What:
    ///     `pub fn launch_entry(&self, path: &[u8]) -> Option<LaunchEntry>` gives the row of one track.
    ///     `&[u8]` is a borrowed view of bytes (its sibling `Vec<u8>` would give the bytes away),
    ///     and `Option` holds the row or nothing.
    /// Why:
    ///     A caller that knows which paths changed reads those rows alone,
    ///     never the whole list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function launchEntry(path: Uint8Array): LaunchEntry | undefined
    /// ```
    pub fn launch_entry(&self, path: &[u8]) -> Option<LaunchEntry> {
        // What:     `self.facts.get(path)?` returns early with nothing for an unknown path.
        // Why:      A dropped file has no row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fact = facts.get(path); if (!fact) return undefined; return entryOf(fact);
        // ```
        return entry_of(self.facts.get(path)?);
    }

    /// What:
    ///     `pub fn launch_list(&self) -> Vec<LaunchEntry>` gives the tracks a launch shows.
    /// Why:
    ///     Each live fact carries the path and,
    ///     where known,
    ///     the length and level without touching the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function launchList(): LaunchEntry[] { ... }
    /// ```
    pub fn launch_list(&self) -> Vec<LaunchEntry> {
        // What:     Output entries, one per live fact.
        // Why:      The map holds one current fact per path but iteration order is unspecified.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: LaunchEntry[] = [];
        // ```
        let mut out: Vec<LaunchEntry> = Vec::new();
        // What:     Visit every current fact and keep the row of each live one.
        // Why:      Gone files are skipped because they are not in the library now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of facts.values()) { const row = entryOf(fact); if (row) out.push(row); }
        // ```
        for fact in self.facts.values() {
            // What:     `if let Some(entry) = ...` runs the block only when a row came back.
            // Why:      A gone file has none.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (row !== undefined) out.push(row);
            // ```
            if let Some(entry) = entry_of(fact) {
                out.push(entry);
            }
        }
        // What:     Sort entries by path.
        // Why:      A deterministic list is easier for a launch to show and for tests to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.sort((a, b) => compareBytes(a.path, b.path));
        // ```
        out.sort_by(|a, b| return a.path.cmp(&b.path));
        // What:     Return the sorted entries.
        // Why:      The app shows this list at a launch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }

    /// What:
    ///     `pub fn apply_look(&mut self, look: &FolderLook, day: u32) -> LookReport`
    ///     applies one look at the opened folder.
    /// Why:
    ///     The app learns which files are known,
    ///     new,
    ///     changed,
    ///     or gone,
    ///     and which records to append.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function applyLook(look: FolderLook, day: number): LookReport { ... }
    /// ```
    pub fn apply_look(
        &mut self,
        look: &FolderLook,
        day: u32,
    ) -> LookReport {
        return super::look::apply_look(self, look, &[], day);
    }

    /// What:
    ///     `pub fn apply_look_leaving(&mut self, look, unread, day) -> LookReport`
    ///     applies one look that could not read the files at or below the paths of `unread`.
    ///     `&[Vec<u8>]` lends a list of paths as bytes.
    /// Why:
    ///     A folder the system denies keeps its facts while the rest of the look still marks what is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function applyLookLeaving(look: FolderLook, unread: Uint8Array[], day: number): LookReport { ... }
    /// ```
    pub fn apply_look_leaving(
        &mut self,
        look: &FolderLook,
        unread: &[Vec<u8>],
        day: u32,
    ) -> LookReport {
        return super::look::apply_look(self, look, unread, day);
    }

    /// What:
    ///     `pub fn apply_changes(&mut self, changed, removed, day) -> LookReport`
    ///     applies files a watcher added or changed and paths it reported removed.
    /// Why:
    ///     a watcher names what changed,
    ///     so the facts take only those files
    ///     without a full look that could mark other files gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function applyChanges(changed: ObservedFile[], removed: Uint8Array[], day: number): LookReport { ... }
    /// ```
    pub fn apply_changes(
        &mut self,
        changed: &[ObservedFile],
        removed: &[Vec<u8>],
        day: u32,
    ) -> LookReport {
        // What:     Take the added or changed files through the normal look rules,
        //           with no complete-look gone marking.
        // Why:      recognition stays in one place while other files are untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = this.applyLook({ openedFolder: [], files: changed, endedWithoutError: false }, day);
        // ```
        let look: FolderLook = FolderLook {
            opened_folder: Vec::new(),
            files: changed.to_vec(),
            ended_without_error: false,
        };
        let mut report: LookReport = self.apply_look(&look, day);
        // What:     Mark each removed path gone with its day.
        // Why:      a removed file keeps its level until a later day still misses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of removed) { const f = facts.get(path); if (!f) continue; f.goneSinceDay = day; store(f); report.gone.push(path); }
        // ```
        // What:     Expand each removed path to the fact paths it names.
        // Why:      a removed folder marks every fact that lies in it, as the refresh does.
        let mut gone_paths: Vec<Vec<u8>> = Vec::new();
        for path in removed {
            if self.facts.contains_key(path) {
                gone_paths.push(path.clone());
                continue;
            }
            let mut prefix: Vec<u8> = path.clone();
            prefix.push(b'/');
            for known in self.facts.keys() {
                if known.starts_with(&prefix) {
                    gone_paths.push(known.clone());
                }
            }
        }
        gone_paths.sort();
        gone_paths.dedup();
        for path in gone_paths {
            let existing: Option<TrackFact> = self.facts.get(&path).cloned();
            let Some(mut fact) = existing else {
                continue;
            };
            if fact.gone_since_day != Some(day) {
                fact.gone_since_day = Some(day);
                if self.store_fact(fact.clone()) {
                    report.records_to_add.push(fact);
                }
            }
            report.gone.push(path);
        }
        report.gone.sort();
        report
            .records_to_add
            .sort_by(|a, b| return a.path.cmp(&b.path));
        return report;
    }

    /// What:
    ///     `pub fn take_over(&mut self, other_records: &[TrackFact], present: &[ObservedFile])`
    ///     takes levels,
    ///     lengths,
    ///     and content IDs from another device's facts.
    /// Why:
    ///     A launch reads the other device's facts and keeps what fits files present here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function takeOver(otherRecords: TrackFact[], present: ObservedFile[]): TakeOverReport { ... }
    /// ```
    pub fn take_over(
        &mut self,
        other_records: &[TrackFact],
        present: &[ObservedFile],
    ) -> TakeOverReport {
        return super::takeover::take_over(self, other_records, present);
    }

    /// What:
    ///     `pub fn record_measurement(...) -> Option<TrackFact>` stores a measured level for one file.
    /// Why:
    ///     After the app measures a file it needs the record to append,
    ///     or no record when nothing changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordMeasurement(file: ObservedFile, decision: Decision, identity: CacheIdentity, contentId?: bigint): TrackFact | undefined { ... }
    /// ```
    pub fn record_measurement(
        &mut self,
        file: &ObservedFile,
        decision: Decision,
        measured_by: CacheIdentity,
        content_id: Option<u128>,
    ) -> Option<TrackFact> {
        // What:     Start from the existing fact for this path or a bare fact for the observed file.
        // Why:      Our own size and time stay the ones here even after taking over a foreign measure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = facts.get(file.path) ?? bareFact(file);
        // ```
        let base: TrackFact = match self.facts.get(&file.path) {
            Some(existing) => existing.clone(),
            None => bare_fact(file),
        };
        // What:     Build the new fact with our own path,
        //           size,
        //           and time.
        // Why:      A measurement describes the file as it is here now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = { ...base, path: file.path, size: file.size, timeNanos: file.timeNanos, goneSinceDay: undefined };
        // ```
        let mut next: TrackFact = base;
        next.path = file.path.clone();
        next.size = file.size;
        next.time_nanos = file.time_nanos;
        next.gone_since_day = None;
        // What:     Apply the measurement only when its identity is the current build's.
        // Why:      A stale identity's level must not be used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (measuredBy === currentIdentity) { next.gain = ...; } else { clearLevel(next); }
        // ```
        if measured_by == self.current_identity {
            next.duration_secs = Some(decision.duration_secs);
            next.gain = Some(decision.gain);
            next.measured_peak = Some(decision.measured_peak);
            next.decision_kind = Some(decision.kind);
            next.measured_by = Some(measured_by);
        } else {
            next.gain = None;
            next.measured_peak = None;
            next.decision_kind = None;
            next.measured_by = None;
        }
        // What:     Keep the given content ID or the one already known.
        // Why:      Measuring a file is when its content ID is read from the file anyway.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (contentId !== undefined) next.contentId = contentId;
        // ```
        if content_id.is_some() {
            next.content_id = content_id;
        }
        // What:     Store the fact and report whether a record must be appended.
        // Why:      An unchanged fact adds no record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return storeFact(next) ? next : undefined;
        // ```
        if self.store_fact(next.clone()) {
            return Some(next);
        }
        return None;
    }

    /// What:
    ///     `pub fn recorded_file(&self, path: &[u8]) -> Option<ObservedFile>` gives the size and time
    ///     the facts hold for one path.
    /// Why:
    ///     a measurer that knows a file's time only to the second asks for the exact time seen at the last look,
    ///     so its record does not turn the file into a changed one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordedFile(path: Uint8Array): ObservedFile | undefined { const f = this.facts.get(path); return f && { path, size: f.size, timeNanos: f.timeNanos }; }
    /// ```
    pub fn recorded_file(&self, path: &[u8]) -> Option<ObservedFile> {
        // What:     `?` returns `None` early when no fact has this path; `Some(...)` wraps the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fact === undefined) return undefined;
        // ```
        let fact: &TrackFact = self.facts.get(path)?;
        return Some(ObservedFile {
            path: fact.path.clone(),
            size: fact.size,
            time_nanos: fact.time_nanos,
        });
    }

    /// What:
    ///     `pub fn rewrite_is_due(&self) -> bool` says whether the file should be written anew.
    /// Why:
    ///     Writing anew is due once more than half of the records were replaced or dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rewriteIsDue(): boolean { return rewriteIsDueForCounts(totalRecords, obsoleteRecords); }
    /// ```
    pub fn rewrite_is_due(&self) -> bool {
        return crate::appended_records::rewrite_is_due_for_counts(
            self.total_records,
            self.obsolete_records,
        );
    }

    /// What:
    ///     `pub fn records_to_write(&self) -> Vec<TrackFact>` returns one record for each live file.
    /// Why:
    ///     A rewrite drops replaced records and dropped files and keeps one fact per path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordsToWrite(): TrackFact[] { ... }
    /// ```
    pub fn records_to_write(&self) -> Vec<TrackFact> {
        // What:     Output one clone per current fact.
        // Why:      The caller writes these into the new file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = [...facts.values()];
        // ```
        let mut out: Vec<TrackFact> = self
            .facts
            .values()
            .cloned()
            .collect();
        // What:     Sort by path.
        // Why:      The rewritten file has a deterministic order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.sort((a, b) => compareBytes(a.path, b.path));
        // ```
        out.sort_by(|a, b| return a.path.cmp(&b.path));
        // What:     Return the records.
        // Why:      The app writes them into the file written anew.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }

    /// What:
    ///     `pub(super) fn store_fact(&mut self, fact: TrackFact) -> bool`
    ///     stores a changed fact and updates the record counts.
    /// Why:
    ///     Looks,
    ///     take-overs,
    ///     and measurements share one place that counts replaced records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function storeFact(fact: TrackFact): boolean { ... }
    /// ```
    pub(super) fn store_fact(
        &mut self,
        fact: TrackFact,
    ) -> bool {
        // What:     Compare the new fact with the current one for its path.
        // Why:      An identical fact is an unchanged library and must add no record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (facts.get(fact.path)?.equals(fact)) return false;
        // ```
        if let Some(existing) = self.facts.get(&fact.path)
            && existing == &fact
        {
            return false;
        }
        // What:     Count the new record and whether it replaced an earlier one.
        // Why:      The rewrite rule counts records a later one replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existed = facts.has(fact.path);
        // totalRecords += 1n;
        // if (existed) obsoleteRecords += 1n;
        // ```
        let existed: bool = self.facts.contains_key(&fact.path);
        self.total_records += 1;
        if existed {
            self.obsolete_records += 1;
        }
        // What:     Insert the fact under its path.
        // Why:      The map keeps the latest fact per path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // facts.set(fact.path, fact);
        // ```
        self.facts.insert(fact.path.clone(), fact);
        // What:     Report that a record must be appended.
        // Why:      The caller includes it in its report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `pub(super) fn drop_fact(&mut self, path: &[u8]) -> bool`
    ///     removes a dropped file's fact and counts its last record obsolete.
    /// Why:
    ///     A file missed on a later day leaves the facts and the next rewrite omits it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dropFact(path: Uint8Array): boolean { ... }
    /// ```
    pub(super) fn drop_fact(
        &mut self,
        path: &[u8],
    ) -> bool {
        // What:     Remove the current fact for this path.
        // Why:      A missing path has no fact after it was dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!facts.delete(path)) return false;
        // ```
        if self.facts.remove(path).is_none() {
            return false;
        }
        // What:     Count the removed record as obsolete.
        // Why:      The next rewrite omits it even though no newer record replaced it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // obsoleteRecords += 1n;
        // ```
        self.obsolete_records += 1;
        // What:     Report that the fact was removed.
        // Why:      The look report lists the path as dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
}

/// What:
///     `fn entry_of(fact: &TrackFact) -> Option<LaunchEntry>` turns one stored fact into a launch row.
///     `&TrackFact` borrows the fact,
///     and `Option` is nothing for a file that is gone.
/// Why:
///     The whole list and one row are made by the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryOf(fact: TrackFact): LaunchEntry | undefined
/// ```
fn entry_of(fact: &TrackFact) -> Option<LaunchEntry> {
    // What:     `is_some()` asks whether the optional day is set, and `None` is "no row".
    // Why:      Gone files are not in the library now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fact.goneSinceDay !== undefined) return undefined;
    // ```
    if fact.gone_since_day.is_some() {
        return None;
    }
    // What:     `match` on a group of three optional fields builds the level when all are present.
    // Why:      A launch row has a level exactly when the fact holds one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const level = gain !== undefined && peak !== undefined && kind !== undefined ? { gain, peak, kind } : undefined;
    // ```
    let level: Option<Level> = match (fact.gain, fact.measured_peak, fact.decision_kind) {
        (Some(gain), Some(measured_peak), Some(kind)) => Some(Level {
            gain,
            measured_peak,
            kind,
        }),
        _ => None,
    };
    // What:     `Some(...)` wraps the row; `.clone()` copies the path bytes so the row owns them.
    // Why:      The row outlives the borrowed fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path: fact.path.slice(), durationSecs: fact.durationSecs, level };
    // ```
    return Some(LaunchEntry {
        path: fact.path.clone(),
        duration_secs: fact.duration_secs,
        level,
    });
}

/// What:
///     `pub(super) fn bare_fact(file: &ObservedFile) -> TrackFact`
///     builds an unmeasured fact from an observed file.
/// Why:
///     A new or changed file starts with its path,
///     size,
///     and time and no measurements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bareFact(file: ObservedFile): TrackFact { ... }
/// ```
pub(super) fn bare_fact(file: &ObservedFile) -> TrackFact {
    // What:     Return a fact whose optional fields are all absent.
    // Why:      Nothing is known about the file's content yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path: file.path, size: file.size, timeNanos: file.timeNanos };
    // ```
    return TrackFact {
        path: file.path.clone(),
        size: file.size,
        time_nanos: file.time_nanos,
        duration_secs: None,
        gain: None,
        measured_peak: None,
        decision_kind: None,
        measured_by: None,
        content_id: None,
        gone_since_day: None,
    };
}
