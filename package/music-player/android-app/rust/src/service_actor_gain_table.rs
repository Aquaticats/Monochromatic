//! Filling and maintaining the Android cache actor's in-memory table of track gains.
//!
//! What:
//! `GainTableFill` records how far the actor has filled the table,
//! and the methods here drive one idle step at a time:
//! the player's startable tracks first,
//! then the cache-records preload,
//! then the rest of the library in slices.
//! Why:
//! A track start reads the table without waiting for the actor,
//! while other requests to the actor must still be answered between fill slices.

/// Import the hash map that tracks each registered view's fill cursor.
use std::collections::HashMap;
/// Import the set used to drop repeated startable addresses while keeping their first order.
use std::collections::HashSet;

/// Import the table types and key derivation shared with both music player apps.
use truepeak_core::{
    GainsOfTracksHeldInMemory,
    PrivacyCacheListed,
    TrackGainKey,
    cache_flow::Track,
    track_gain_key,
};

/// Import the actor state these operations extend and the two helpers its lookups share.
use super::{
    ActorState,
    dirty_key,
    track_measured,
};

/// Number of tracks filled in one idle slice of the table.
/// What:
///     `pub(super) const FILL_SLICE_TRACKS: usize = 1024;` bounds one slice's lookup and batch write.
/// Why:
///     The shared table's million-key measurement fills in slices of this same size,
///     and one slice is small enough that a queued request is answered before the next slice runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL_SLICE_TRACKS = 1024;
/// ```
pub(super) const FILL_SLICE_TRACKS: usize = 1024;

/// What:
///     `pub(crate) struct GainTableFill` holds the progress of filling the table after unlock.
///     It holds the player's ordered startable addresses,
///     the next startable address to visit,
///     whether a preload is due,
///     the next unfilled position in each registered view,
///     and whether the once-per-launch fill line was logged.
/// Why:
///     The actor fills one slice per idle step and keeps every request between them answered;
///     one state value says what work remains without touching the table itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GainTableFill = {
///   startableAddresses: string[]; nextStartable: number; preloadDue: boolean;
///   viewCursors: Map<string, number>; logged: boolean;
/// };
/// ```
pub(crate) struct GainTableFill {
    /// Ordered track addresses the player says can start next, deduplicated by first appearance.
    pub(crate) startable_addresses: Vec<String>,
    /// Index of the next startable address to fill.
    pub(crate) next_startable: usize,
    /// Whether the cache-records preload runs at the next idle step.
    pub(crate) preload_due: bool,
    /// Next unfilled position in each registered unit view's file list.
    pub(crate) view_cursors: HashMap<String, usize>,
    /// Whether the one per-launch fill log line has been written.
    pub(crate) logged: bool,
}

/// Construction of the fill progress state.
impl GainTableFill {
    /// What:
    ///     `pub(crate) fn new() -> GainTableFill` builds the state before any unlock:
    ///     no startable addresses,
    ///     a preload due once the cache unlocks,
    ///     no view cursor,
    ///     and no log written.
    /// Why:
    ///     A service starts with an empty table and fills it from the cache records after unlock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new() { return { startableAddresses: [], nextStartable: 0, preloadDue: true,
    ///   viewCursors: new Map(), logged: false }; }
    /// ```
    pub(crate) fn new() -> GainTableFill {
        // What:     `HashMap::new()` and `Vec::new()` build empty owned collections for the fresh state.
        // Why:      No view or startable address is known before the service receives any.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { startableAddresses: [], nextStartable: 0, preloadDue: true, viewCursors: new Map(), logged: false };
        // ```
        return GainTableFill {
            startable_addresses: Vec::new(),
            next_startable: 0,
            preload_due: true,
            view_cursors: HashMap::new(),
            logged: false,
        };
    }
}

/// Report whether two listed rows describe the same file metadata.
fn same_listed_metadata(
    left: &PrivacyCacheListed,
    right: &PrivacyCacheListed,
) -> bool {
    return left.folder == right.folder
        && left.name == right.name
        && left.size == right.size
        && left.mtime_ns == right.mtime_ns
        && left.btime_ns == right.btime_ns;
}

/// Gain-table operations performed on the actor thread.
impl ActorState {
    /// What:
    ///     `pub(crate) fn set_startable_tracks(&mut self, addresses: Vec<String>)` records the player's ordered
    ///     track addresses that can start next and restarts the startable part of the fill.
    /// Why:
    ///     The table keeps these tracks' gains at its bound and fills them before the rest of the library;
    ///     the player sends one message without waiting for an answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableTracks(addresses: string[]): void {
    ///   const unique = dedupeInOrder(addresses);
    ///   this.gainTable.setStartableKeys(unique.map(trackGainKey));
    ///   this.fill.startableAddresses = unique; this.fill.nextStartable = 0;
    /// }
    /// ```
    pub(crate) fn set_startable_tracks(
        &mut self,
        addresses: Vec<String>,
    ) {
        // What:     `let mut seen: HashSet<String> = HashSet::new();` and an empty ordered list build the
        //           deduplicated addresses.
        // Why:      A track named by two startable groups keeps its first priority position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = new Set<string>(); const unique: string[] = [];
        // ```
        let mut seen: HashSet<String> = HashSet::new();
        let mut unique: Vec<String> = Vec::with_capacity(addresses.len());
        // What:     `for address in addresses` consumes the incoming addresses;
        //           `seen.insert(address.clone())` tests and records membership, adding the clone to the list
        //           only when the address is new.
        // Why:      The keys and the fill order both need each address once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const address of addresses) if (!seen.has(address)) { seen.add(address); unique.push(address); }
        // ```
        for address in addresses {
            if seen.insert(address.clone()) {
                unique.push(address);
            }
        }
        // What:     `let keys: Vec<TrackGainKey> = unique.iter().map(|address| return track_gain_key(address)).collect();`
        //           maps every address to its eight-byte table key.
        // Why:      The table's eviction preference is kept in keys derived from the track addresses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keys = unique.map(trackGainKey);
        // ```
        let keys: Vec<TrackGainKey> = unique
            .iter()
            .map(|address| return track_gain_key(address))
            .collect();
        // What:     `self.gain_table.set_startable_keys(&keys);` stores the sorted startable keys for eviction.
        // Why:      At the table bound these tracks stay before the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.setStartableKeys(keys);
        // ```
        self.gain_table.set_startable_keys(&keys);
        // What:     Store the deduplicated address list and move the startable cursor back to its front.
        // Why:      The actor fills the newly named startable tracks at the next idle steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.startableAddresses = unique; this.fill.nextStartable = 0;
        // ```
        self.gain_table_fill.startable_addresses = unique;
        self.gain_table_fill.next_startable = 0;
    }

    /// What:
    ///     `pub(crate) fn has_pending_gain_fill(&self) -> bool` reports whether an idle step still has table
    ///     work to do.
    /// Why:
    ///     The actor loop runs one fill step between queued requests only while work remains,
    ///     and a locked cache or a full table with the rest read ends the idle steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasPendingGainFill(): boolean {
    ///   if (!this.unlocked) return false;
    ///   if (this.fill.nextStartable < this.fill.startableAddresses.length) return true;
    ///   if (this.fill.preloadDue) return true;
    ///   if (this.gainTable.entryCount() >= this.gainTable.entryCapacity()) return false;
    ///   return [...this.views].some(([unit, view]) => (this.fill.viewCursors.get(unit) ?? 0) < view.listed.length);
    /// }
    /// ```
    pub(crate) fn has_pending_gain_fill(&self) -> bool {
        // What:     Return false while the cache is locked, so no fill step ever runs without a readable cache.
        // Why:      A locked cache leaves the table empty and looks up nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return false;
        // ```
        if !self.unlocked {
            return false;
        }
        // What:     Return true while startable addresses remain unfilled.
        // Why:      They are the tracks that can start next and must be filled before the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.nextStartable < this.fill.startableAddresses.length) return true;
        // ```
        if self.gain_table_fill.next_startable < self.gain_table_fill.startable_addresses.len() {
            return true;
        }
        // What:     Return true while the cache-records preload is due.
        // Why:      The rest of the library is filled from the records that preload brings in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadDue) return true;
        // ```
        if self.gain_table_fill.preload_due {
            return true;
        }
        // What:     Return false when the table is full, so the rest of the library is not read.
        // Why:      The fill stops reading once the table is full, except for startable tracks already handled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainTable.entryCount() >= this.gainTable.entryCapacity()) return false;
        // ```
        if self.gain_table.entry_count() >= self.gain_table.entry_capacity() {
            return false;
        }
        // What:     Return whether any registered view still has an unfilled library position.
        // Why:      Once every view is walked, no background table work remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.views].some(([unit, view]) => (this.fill.viewCursors.get(unit) ?? 0) < view.listed.length);
        // ```
        return self.views.iter().any(|(unit, view)| {
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(unit)
                .copied()
                .unwrap_or(0);
            return cursor < view.listed.len();
        });
    }

    /// What:
    ///     `pub(crate) fn run_gain_table_step(&mut self)` runs one idle slice of table work:
    ///     startable tracks,
    ///     else the cache-records preload,
    ///     else the next library slice,
    ///     and writes the one per-launch fill line when the pass ends.
    /// Why:
    ///     The actor loop calls this between queued requests,
    ///     so a page read or a measurement write is answered between fill slices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runGainTableStep(): void {
    ///   if (!this.unlocked) return;
    ///   if (startableRemain) this.fillStartableSlice();
    ///   else if (preloadDue) { this.fill.preloadDue = false; this.preloadCacheRecords(); }
    ///   else if (notFull) this.fillLibrarySlice();
    ///   this.maybeLogFilled();
    /// }
    /// ```
    pub(crate) fn run_gain_table_step(&mut self) {
        // What:     Return when the cache is locked.
        // Why:      No lookup or record write may run against a locked cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return;
        // ```
        if !self.unlocked {
            return;
        }
        // What:     Fill one startable slice while any startable address is unfilled.
        // Why:      The saved track, playing folder, open page and search results come before the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.nextStartable < this.fill.startableAddresses.length) { this.fillStartableSlice(); this.maybeLogFilled(); return; }
        // ```
        if self.gain_table_fill.next_startable < self.gain_table_fill.startable_addresses.len() {
            self.fill_startable_slice();
            self.maybe_log_table_filled();
            return;
        }
        // What:     Run the cache-records preload once when it is due.
        // Why:      The rest of the table is filled from the records the preload brought in memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadDue) { this.fill.preloadDue = false; this.preloadCacheRecords(); this.maybeLogFilled(); return; }
        // ```
        if self.gain_table_fill.preload_due {
            self.gain_table_fill.preload_due = false;
            self.preload_cache_records();
            self.maybe_log_table_filled();
            return;
        }
        // What:     Fill one library slice only while the table has room for more entries.
        // Why:      Once the table is full, the rest of the library is not read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.gainTable.entryCount() < this.gainTable.entryCapacity()) this.fillLibrarySlice();
        // ```
        if self.gain_table.entry_count() < self.gain_table.entry_capacity() {
            self.fill_library_slice();
        }
        // What:     Write the fill log when the pass has ended.
        // Why:      The emulator check reads one line per launch with the track count and elapsed time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.maybeLogFilled();
        // ```
        self.maybe_log_table_filled();
    }

    /// What:
    ///     `fn fill_startable_slice(&mut self)` looks up the cache records of the next startable addresses
    ///     and writes their gains to the table.
    /// Why:
    ///     The player's ordered startable list is filled before the rest of the library,
    ///     in slices so queued requests are answered between them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fillStartableSlice(): void { /* resolve addresses to rows, group by unit, fillRows each group */ }
    /// ```
    fn fill_startable_slice(&mut self) {
        // What:     `let total = ...; let start = ...;` name the startable list length and the cursor,
        //           and return when the list is fully visited.
        // Why:      The cursor is advanced by the addresses this slice examines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const total = this.fill.startableAddresses.length; const start = this.fill.nextStartable;
        // if (start >= total) return;
        // ```
        let total = self.gain_table_fill.startable_addresses.len();
        let start = self.gain_table_fill.next_startable;
        if start >= total {
            return;
        }
        // What:     Compute the exclusive slice end and copy that slice's addresses.
        // Why:      The addresses are looked up while the actor mutates the table, so the slice is owned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(start + FILL_SLICE_TRACKS, total);
        // const slice: string[] = this.fill.startableAddresses.slice(start, end);
        // ```
        let end = (start + FILL_SLICE_TRACKS).min(total);
        let slice: Vec<String> = self.gain_table_fill.startable_addresses[start..end].to_vec();
        // What:     Move the cursor past the addresses this slice examines.
        // Why:      The next idle step continues with the next addresses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.nextStartable = end;
        // ```
        self.gain_table_fill.next_startable = end;
        // What:     Build unit groups of resolved rows in address order.
        // Why:      One lookup serves each unit's consecutive rows and the table write keeps priority order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups: [string, [string, Listed][]][] = [];
        // for (const address of slice) { const loc = this.locateAddress(address); if (!loc) continue;
        //   const row = this.rowAt(loc.unit, loc.index); if (!row) continue;
        //   let group = groups.find(g => g[0] === loc.unit);
        //   if (!group) { group = [loc.unit, []]; groups.push(group); } group[1].push(row); }
        // ```
        let mut groups: Vec<(String, Vec<(String, PrivacyCacheListed)>)> = Vec::new();
        for address in slice {
            let Some((unit, index)) = self.locate_address(&address) else {
                continue;
            };
            let Some(row) = self.row_at(&unit, index) else {
                continue;
            };
            let existing = groups.iter_mut().find(|(name, _rows)| *name == unit);
            match existing {
                Some((_name, rows)) => rows.push(row),
                None => groups.push((unit, vec![row])),
            }
        }
        // What:     Fill each unit's group of rows from cache records and write their gains in one batch.
        // Why:      Every resolved startable track reaches the table before the next library slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, rows] of groups) this.fillRows(unit, rows);
        // ```
        for (unit, rows) in groups {
            self.fill_rows(&unit, &rows);
        }
    }

    /// What:
    ///     `fn fill_library_slice(&mut self)` looks up the next slice of one registered view's files
    ///     and writes their gains to the table.
    /// Why:
    ///     The rest of the library fills in slices after the startable tracks and the preload,
    ///     so queued requests are answered between the slices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fillLibrarySlice(): void { /* pick the first view with a remaining row, fill its next slice */ }
    /// ```
    fn fill_library_slice(&mut self) {
        // What:     Sort the registered unit names so the library walk is deterministic.
        // Why:      The actor's view map has no order of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = [...this.views.keys()].sort();
        // ```
        let mut units: Vec<String> = self.views.keys().cloned().collect();
        units.sort();
        // What:     Find the first unit with an unfilled row and keep its cursor and row count.
        // Why:      One idle step reads one slice from one view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let next: [string, number, number] | null = null;
        // for (const unit of units) { const len = this.views.get(unit)!.listed.length;
        //   const cursor = this.fill.viewCursors.get(unit) ?? 0; if (cursor < len) { next = [unit, cursor, len]; break; } }
        // ```
        let mut next_unit: Option<(String, usize, usize)> = None;
        for unit in units {
            let Some(view) = self.views.get(&unit) else {
                continue;
            };
            let cursor = self
                .gain_table_fill
                .view_cursors
                .get(&unit)
                .copied()
                .unwrap_or(0);
            if cursor < view.listed.len() {
                next_unit = Some((unit, cursor, view.listed.len()));
                break;
            }
        }
        let Some((unit, start, len)) = next_unit else {
            return;
        };
        // What:     Compute this slice's exclusive end within the chosen view.
        // Why:      The slice size bounds the lookup and the batch write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(start + FILL_SLICE_TRACKS, len);
        // ```
        let end = (start + FILL_SLICE_TRACKS).min(len);
        // What:     Collect the slice's URI and metadata rows from the registered view.
        // Why:      The cache lookup takes metadata while the table key comes from the track's address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = []; for (let i = start; i < end; i++) rows.push([view.uris[i], view.listed[i]]);
        // ```
        let rows: Vec<(String, PrivacyCacheListed)> = match self.views.get(&unit) {
            Some(view) => {
                let mut collected: Vec<(String, PrivacyCacheListed)> = Vec::with_capacity(end - start);
                for index in start..end {
                    if let (Some(uri), Some(listed)) = (view.uris.get(index), view.listed.get(index)) {
                        collected.push((uri.clone(), listed.clone()));
                    }
                }
                collected
            }
            None => Vec::new(),
        };
        // What:     Store the advanced cursor before the lookup and write.
        // Why:      The next idle step continues after this slice even if the lookup fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.viewCursors.set(unit, end);
        // ```
        self.gain_table_fill.view_cursors.insert(unit.clone(), end);
        // What:     Look up and record this slice's gains.
        // Why:      One batch write serves the slice's tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fillRows(unit, rows);
        // ```
        self.fill_rows(&unit, &rows);
    }

    /// What:
    ///     `fn fill_rows(&mut self, unit: &str, rows: &[(String, PrivacyCacheListed)])` looks up each row's
    ///     cached decision,
    ///     writes every found gain in one batch,
    ///     and drops the entries of rows whose record is absent or forgotten.
    /// Why:
    ///     One batch write covers a whole slice;
    ///     a replaced or forgotten file loses its stale gain because its current metadata no longer finds a record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fillRows(unit, rows): void { /* dirty overlay, one library lookup, recordBatch, removals */ }
    /// ```
    fn fill_rows(
        &mut self,
        unit: &str,
        rows: &[(String, PrivacyCacheListed)],
    ) {
        // What:     Return when there are no rows, the cache is locked, or the library is absent.
        // Why:      No lookup can run without an unlocked cache, and a missing lookup must not clear gains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rows.length === 0 || !this.unlocked || this.library === null) return;
        // ```
        if rows.is_empty() || !self.unlocked || self.library.is_none() {
            return;
        }
        // What:     `let mut decisions: Vec<Option<Option<Decision>>> = vec![None; rows.len()];` holds each
        //           row's answer: a dirty decision, or the library lookup's decision, or a missing record.
        // Why:      The dirty overlay wins over the cache for a write not yet saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decisions: (Decision | null | undefined)[] = new Array(rows.length).fill(undefined);
        // const lookupIndices: number[] = [];
        // ```
        let mut decisions: Vec<Option<Option<truepeak_core::Decision>>> = vec![None; rows.len()];
        let mut lookup_indices: Vec<usize> = Vec::new();
        // What:     Classify each row as covered by the dirty overlay or needing a library lookup.
        // Why:      A dirty write is newer than the records on disk and must answer the track's gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.forEach(([, listed], i) => { const dirty = this.dirty.get(dirtyKey(listed));
        //   if (dirty && dirty.size === listed.size && dirty.mtime === listed.mtimeNs) decisions[i] = dirty.decision;
        //   else lookupIndices.push(i); });
        // ```
        for (index, (_uri, listed)) in rows.iter().enumerate() {
            let key = dirty_key(listed);
            let dirty = self.dirty.get(&key);
            match dirty {
                Some((size, mtime_ns, decision))
                    if *size == listed.size && *mtime_ns == listed.mtime_ns =>
                {
                    decisions[index] = Some(*decision);
                }
                _ => lookup_indices.push(index),
            }
        }
        // What:     Look up the rows the dirty overlay did not cover, using one clusters call and one lookup.
        // Why:      The cache reads a slice's records together instead of once per track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: (Track | null)[] = [];
        // if (lookupIndices.length > 0) { const listed = lookupIndices.map(i => rows[i][1]);
        //   const clusters = library.clusters(listed); found = library.lookup(listed, clusters); }
        // ```
        let found: Vec<Option<Track>> = if lookup_indices.is_empty() {
            Vec::new()
        } else {
            let lookup_rows: Vec<PrivacyCacheListed> = lookup_indices
                .iter()
                .map(|index| return rows[*index].1.clone())
                .collect();
            let lib = self.library.as_mut().expect("library checked above");
            let clusters = lib.clusters(&lookup_rows);
            match lib.lookup(&lookup_rows, &clusters) {
                Ok(values) => values,
                Err(error) => {
                    tracing::warn!(%error, "android gain table slice lookup failed");
                    vec![None; lookup_indices.len()]
                }
            }
        };
        // What:     Store each looked-up answer and report it to the registered view.
        // Why:      The view learns content IDs and fresh misses from this lookup,
        //           and a missing record leaves the row without a decision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lookupIndices.forEach((rowIndex, offset) => { const track = found[offset] ?? null;
        //   this.observeLookup(unit, rows[rowIndex][1], track);
        //   decisions[rowIndex] = track?.measured ?? null; });
        // ```
        for (offset, index) in lookup_indices.iter().enumerate() {
            let found_track: Option<Track> = found.get(offset).copied().flatten();
            self.observe_lookup(unit, &rows[*index].1, found_track);
            decisions[*index] = Some(found_track.and_then(track_measured));
        }
        // What:     Split the answers into gains to record and keys whose table entries must be dropped.
        // Why:      One batch write records every found gain, while absent records remove a stale entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measurements: [TrackGainKey, number][] = []; const removals: TrackGainKey[] = [];
        // rows.forEach(([uri], i) => { const d = decisions[i] ?? null;
        //   if (d) measurements.push([trackGainKey(uri), d.gain]); else removals.push(trackGainKey(uri)); });
        // ```
        let mut measurements: Vec<(TrackGainKey, f32)> = Vec::new();
        let mut removals: Vec<TrackGainKey> = Vec::new();
        for (index, (uri, _listed)) in rows.iter().enumerate() {
            let key = track_gain_key(uri);
            match decisions[index] {
                Some(Some(decision)) => measurements.push((key, decision.gain)),
                Some(None) => removals.push(key),
                None => {}
            }
        }
        // What:     Write every found gain in one batch when any row had one.
        // Why:      The batch costs one sorted merge and one snapshot publication for the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (measurements.length > 0) this.gainTable.recordBatch(measurements);
        // ```
        if !measurements.is_empty() {
            self.gain_table.record_batch(&measurements);
        }
        // What:     Drop each stale entry whose key is still present in the table.
        // Why:      A replaced or forgotten file answers "not known" instead of its old gain,
        //           and an entry that was never stored costs no snapshot write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of removals) if (this.gainTableReader.gain(key) !== undefined) this.gainTable.remove(key);
        // ```
        for key in removals {
            if self.gain_table_reader.gain(key).is_some() {
                self.gain_table.remove(key);
            }
        }
    }

    /// What:
    ///     `fn preload_cache_records(&mut self)` calls the opened library's one record preload when unlocked.
    /// Why:
    ///     The cache's own records are held in memory too,
    ///     so the rest of the table and later page reads find their records there instead of on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preloadCacheRecords(): void { try { this.library?.preload(); } catch (error) { log(error); } }
    /// ```
    fn preload_cache_records(&mut self) {
        // What:     Borrow the library and call its single `preload` method,
        //           logging whether records loaded and warning on error.
        // Why:      `preload` reads nothing when the records do not all fit today,
        //           and the rest of the table is filled from the records it brought in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.library?.preload(); // result is a boolean
        // ```
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        match lib.preload() {
            Ok(loaded) => tracing::debug!(loaded, "android cache records preloaded for the gain table"),
            Err(error) => tracing::warn!(%error, "android cache record preload failed"),
        }
    }

    /// What:
    ///     `fn maybe_log_table_filled(&mut self)` writes the one per-launch line when the first fill pass ends.
    /// Why:
    ///     The emulator check reads how many tracks the table held and how long the fill took since service start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maybeLogTableFilled(): void {
    ///   if (logged || views.size === 0 || startableRemain || preloadDue || libraryPending) return;
    ///   logged = true; log.info(`gain table filled tracks=${entryCount} since_start_ms=${elapsedMs}`);
    /// }
    /// ```
    fn maybe_log_table_filled(&mut self) {
        // What:     Return when the line was already written for this launch or no view is registered yet.
        // Why:      The log is written once per launch after a real library pass, never for an empty view map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.logged || this.views.size === 0) return;
        // ```
        if self.gain_table_fill.logged || self.views.is_empty() {
            return;
        }
        // What:     Return while startable tracks or the preload are still pending.
        // Why:      The table is not filled until the startable gains are in and the preload ran.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.nextStartable < this.fill.startableAddresses.length || this.fill.preloadDue) return;
        // ```
        if self.gain_table_fill.next_startable < self.gain_table_fill.startable_addresses.len()
            || self.gain_table_fill.preload_due
        {
            return;
        }
        // What:     Test whether any view still has an unfilled row while the table has room.
        // Why:      A full table stops the rest of the fill, so its pass also counts as ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isFull = this.gainTable.entryCount() >= this.gainTable.entryCapacity();
        // const viewPending = !isFull && [...this.views].some(...);
        // if (viewPending) return;
        // ```
        let table_full = self.gain_table.entry_count() >= self.gain_table.entry_capacity();
        let view_pending = !table_full
            && self.views.iter().any(|(unit, view)| {
                let cursor = self
                    .gain_table_fill
                    .view_cursors
                    .get(unit)
                    .copied()
                    .unwrap_or(0);
                return cursor < view.listed.len();
            });
        if view_pending {
            return;
        }
        // What:     Mark the line written and log the track count and milliseconds since the service started.
        // Why:      One line per launch lets the emulator check read the filled table without naming any track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.logged = true;
        // log.info(`gain table filled tracks=${tracks} since_start_ms=${elapsedMs}`);
        // ```
        self.gain_table_fill.logged = true;
        let tracks = self.gain_table.entry_count();
        let since_start_ms = self.service_started.elapsed().as_millis();
        tracing::info!("gain table filled tracks={tracks} since_start_ms={since_start_ms}");
    }

    /// What:
    ///     `pub(super) fn note_saved_for_gain_table(&mut self)` marks the cache-records preload due again.
    /// Why:
    ///     The design calls `Library::preload` again at idle after a save,
    ///     and the rest of the table then fills from the records it brought in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteSavedForGainTable(): void { this.fill.preloadDue = true; }
    /// ```
    pub(super) fn note_saved_for_gain_table(&mut self) {
        // What:     Set the preload flag so the next idle step calls the cache library's preload again.
        // Why:      Records brought into memory after a save serve the remaining table fill and page reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.preloadDue = true;
        // ```
        self.gain_table_fill.preload_due = true;
    }

    /// What:
    ///     `pub(super) fn note_new_measurement(&mut self, unit: &str, listed: &PrivacyCacheListed, gain: f32)`
    ///     replaces the table entry of a track whose measurement was just written.
    /// Why:
    ///     Every new measurement replaces its entry,
    ///     so a later start reads the new gain at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteNewMeasurement(unit, listed, gain): void {
    ///   const uri = this.addressOf(unit, listed); if (uri === null) return;
    ///   this.gainTable.record(trackGainKey(uri), gain);
    /// }
    /// ```
    pub(super) fn note_new_measurement(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        gain: f32,
    ) {
        // What:     Resolve the track's address from the registered view, returning when no view names it.
        // Why:      The table key is made from the track's address, and a track no view lists has no key here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri = this.addressOf(unit, listed); if (uri === null) return;
        // ```
        let Some(uri) = self.address_of(unit, listed) else {
            return;
        };
        // What:     Record the new gain under the key derived from the address.
        // Why:      A start reads this entry without waiting for the actor's next fill step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.record(trackGainKey(uri), gain);
        // ```
        self.gain_table.record(track_gain_key(&uri), gain);
    }

    /// What:
    ///     `pub(super) fn drop_gain_for_track(&mut self, unit: &str, listed: &PrivacyCacheListed)` removes one
    ///     track's entry after its measurement was forgotten.
    /// Why:
    ///     A forgotten measurement must not keep answering an old gain,
    ///     and the next start looks the track up again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dropGainForTrack(unit, listed): void {
    ///   const uri = this.addressOf(unit, listed); if (uri === null) return;
    ///   this.gainTable.remove(trackGainKey(uri));
    /// }
    /// ```
    pub(super) fn drop_gain_for_track(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) {
        // What:     Resolve the track's address from the registered view, returning when no view names it.
        // Why:      A missing address means this actor never stored a table entry for the track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri = this.addressOf(unit, listed); if (uri === null) return;
        // ```
        let Some(uri) = self.address_of(unit, listed) else {
            return;
        };
        // What:     Remove the address's key from the table.
        // Why:      Its old gain must answer "not known" from now on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.remove(trackGainKey(uri));
        // ```
        self.gain_table.remove(track_gain_key(&uri));
    }

    /// What:
    ///     `pub(super) fn note_gain_table_view_changed(&mut self, unit: &str, old_entries: &[(String, PrivacyCacheListed)])`
    ///     drops the gains of files that were replaced or removed when a view is registered again,
    ///     and restarts that view's library fill.
    /// Why:
    ///     A replaced file keeps its URI but has new metadata, and a removed file has no row in the new view;
    ///     either must lose its stale gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteGainTableViewChanged(unit, oldEntries): void {
    ///   this.fill.viewCursors.set(unit, 0); this.fill.nextStartable = 0;
    ///   for (const [uri, listed] of oldEntries) {
    ///     const now = this.listedAt(unit, uri);
    ///     if (now === null || !sameListed(listed, now)) this.gainTable.remove(trackGainKey(uri));
    ///   }
    /// }
    /// ```
    pub(super) fn note_gain_table_view_changed(
        &mut self,
        unit: &str,
        old_entries: &[(String, PrivacyCacheListed)],
    ) {
        // What:     Move the view's library cursor back to its start and restart the startable fill.
        // Why:      The new view metadata is looked up again, so new measurements reach the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.viewCursors.set(unit, 0); this.fill.nextStartable = 0;
        // ```
        self.gain_table_fill.view_cursors.insert(unit.to_owned(), 0);
        self.gain_table_fill.next_startable = 0;
        // What:     Collect the keys of old entries whose file is gone or whose metadata changed.
        // Why:      Removing them after the view is replaced keeps the lookup of one self consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stale: TrackGainKey[] = [];
        // for (const [uri, listed] of oldEntries) { const now = this.listedAt(unit, uri);
        //   if (now === null || !sameListed(listed, now)) stale.push(trackGainKey(uri)); }
        // ```
        let mut stale: Vec<TrackGainKey> = Vec::new();
        for (old_uri, old_listed) in old_entries {
            let unchanged = match self.views.get(unit) {
                Some(view) => match view.index_of_uri(old_uri) {
                    Some(index) => match view.listed.get(index) {
                        Some(listed) => same_listed_metadata(old_listed, listed),
                        None => false,
                    },
                    None => false,
                },
                None => false,
            };
            if !unchanged {
                stale.push(track_gain_key(old_uri));
            }
        }
        // What:     Remove each stale key that still holds an entry.
        // Why:      A replaced or removed track stops answering its old gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of stale) if (this.gainTableReader.gain(key) !== undefined) this.gainTable.remove(key);
        // ```
        for key in stale {
            if self.gain_table_reader.gain(key).is_some() {
                self.gain_table.remove(key);
            }
        }
    }

    /// What:
    ///     `fn address_of(&self, unit: &str, listed: &PrivacyCacheListed) -> Option<String>` returns the track's
    ///     registered address for one metadata row.
    /// Why:
    ///     Measurements and tombstones travel by metadata,
    ///     while the table key is derived from the track address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addressOf(unit, listed): string | null {
    ///   const view = this.views.get(unit); const index = view?.indexOf(listed);
    ///   return index === undefined ? null : view.uris[index] ?? null;
    /// }
    /// ```
    fn address_of(
        &self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) -> Option<String> {
        // What:     Look up the view and the row's index, then clone its registered address.
        // Why:      The returned string outlives the immutable borrow of the view map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = this.views.get(unit); if (!view) return null;
        // const index = view.indexOf(listed); return index === undefined ? null : view.uris[index] ?? null;
        // ```
        let view = self.views.get(unit)?;
        let index = view.index_of(listed)?;
        return view.uris.get(index).cloned();
    }

    /// What:
    ///     `fn locate_address(&self, address: &str) -> Option<(String, usize)>` finds the unit and row index
    ///     that name one track address in the registered views.
    /// Why:
    ///     The player's startable addresses are track addresses, and filling them needs their metadata rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locateAddress(address): [string, number] | null {
    ///   for (const [unit, view] of this.views) { const index = view.indexOfUri(address);
    ///     if (index !== undefined) return [unit, index]; } return null;
    /// }
    /// ```
    fn locate_address(
        &self,
        address: &str,
    ) -> Option<(String, usize)> {
        // What:     Search each registered view by its URI index map.
        // Why:      A view already indexes every address it registered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, view] of this.views) { const index = view.indexOfUri(address);
        //   if (index !== undefined) return [unit, index]; } return null;
        // ```
        for (unit, view) in &self.views {
            if let Some(index) = view.index_of_uri(address) {
                return Some((unit.clone(), index));
            }
        }
        return None;
    }

    /// What:
    ///     `fn row_at(&self, unit: &str, index: usize) -> Option<(String, PrivacyCacheListed)>` clones one
    ///     registered row's address and metadata.
    /// Why:
    ///     The fill lookup owns its row copies so the view map stays free for observation updates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rowAt(unit, index): [string, Listed] | null {
    ///   const view = this.views.get(unit); const uri = view?.uris[index]; const listed = view?.listed[index];
    ///   return uri === undefined || listed === undefined ? null : [uri, listed];
    /// }
    /// ```
    fn row_at(
        &self,
        unit: &str,
        index: usize,
    ) -> Option<(String, PrivacyCacheListed)> {
        // What:     Read the view's address and metadata at the index, returning absent when either is missing.
        // Why:      A malformed view with unequal lists contributes no row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = this.views.get(unit); const uri = view?.uris[index]; const listed = view?.listed[index];
        // return uri === undefined || listed === undefined ? null : [uri, listed];
        // ```
        let view = self.views.get(unit)?;
        let uri = view.uris.get(index)?;
        let listed = view.listed.get(index)?;
        return Some((uri.clone(), listed.clone()));
    }

    /// What:
    ///     `#[cfg(test)] pub(crate) fn replace_gain_table_for_test(&mut self, max_entries: usize)` swaps the
    ///     table for one with a direct entry bound.
    /// Why:
    ///     The full-table test needs a tiny bound without depending on the machine's memory share.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replaceGainTableForTest(maxEntries: number): void {
    ///   this.gainTable = GainsOfTracksHeldInMemory.withEntryCapacity(maxEntries);
    ///   this.gainTableReader = this.gainTable.reader();
    ///   this.gainTable.setStartableKeys(this.fill.startableAddresses.map(trackGainKey));
    /// }
    /// ```
    #[cfg(test)]
    pub(crate) fn replace_gain_table_for_test(
        &mut self,
        max_entries: usize,
    ) {
        // What:     Replace writer and reader with a new table of the requested entry capacity.
        // Why:      The test's writes go through the same production write path at its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable = GainsOfTracksHeldInMemory.withEntryCapacity(maxEntries);
        // this.gainTableReader = this.gainTable.reader();
        // ```
        self.gain_table = GainsOfTracksHeldInMemory::with_entry_capacity(max_entries);
        self.gain_table_reader = self.gain_table.reader();
        // What:     Re-apply the startable keys to the new table.
        // Why:      The test sets startable tracks once and expects the replacement table to prefer them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.setStartableKeys(this.fill.startableAddresses.map(trackGainKey));
        // ```
        let keys: Vec<TrackGainKey> = self
            .gain_table_fill
            .startable_addresses
            .iter()
            .map(|address| return track_gain_key(address))
            .collect();
        self.gain_table.set_startable_keys(&keys);
    }
}
