//! Library slices,
//! cache-record preload,
//! lock clearing and the fill log for the Android actor's gain table.
//!
//! What:
//! These methods extend `ActorState` with one bounded library slice,
//! the cache-records preload slice,
//! clearing and restarting the table when the cache locks,
//! and the once-per-launch fill log line.
//! Why:
//! The table fills from preloaded cache records in bounded slices,
//! and a locked cache leaves it empty until unlock.

/// Import the shared preload outcome,
/// listed row type,
/// cache library type,
/// track key types and table key helper.
use truepeak_core::{
    PreloadOutcome,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    TrackGainKey,
    cache_flow::Track,
    track_gain_key,
};

/// Import the actor state and dirty-overlay helpers these operations use.
use super::{
    ActorState,
    dirty_key,
    track_measured,
};

/// Run one bounded preload slice on an open cache library.
fn preload_library(library: &mut PrivacyCacheLibrary) -> std::io::Result<PreloadOutcome> {
    return library.preload();
}

/// Library slices,
/// preload and lock clearing performed on the actor thread.
impl ActorState {
    /// What:
    ///     `fn fill_rows(&mut self, unit, rows, priority_marked)` looks up each row's cached decision
    ///     unless its key is already in the table,
    ///     writes every found gain in one batch,
    ///     and drops stale entries of absent records.
    /// Why:
    ///     One batch write covers a whole slice;
    ///     a row already in the table is not looked up again,
    ///     and an I/O error keeps every held gain and removes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fillRows(unit, rows, priorityMarked): void { /* skip held, dirty overlay, one lookup, recordBatch, removals */ }
    /// ```
    pub(super) fn fill_rows(
        &mut self,
        unit: &str,
        rows: &[(String, PrivacyCacheListed)],
        priority_marked: bool,
    ) {
        // What:     Count the rows this slice visited, then return when the cache is locked or rows are empty.
        // Why:      The count is bounded by the slice whether rows are held or not, and no lookup runs locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.rowsVisitedCount += rows.length;
        // if (rows.length === 0 || !this.unlocked || !this.library) return;
        // ```
        #[cfg(test)]
        {
            self.gain_rows_visited += rows.len();
        }
        if rows.is_empty() || !self.unlocked || self.library.is_none() {
            return;
        }
        // What:     Hold each row's decision: None when skipped, Some(decision) for dirty or found rows.
        // Why:      The dirty overlay wins over the cache for a write not yet saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decisions: (Decision | null | undefined)[] = new Array(rows.length).fill(undefined);
        // const lookupIndices: number[] = [];
        // ```
        let mut decisions: Vec<Option<Option<truepeak_core::Decision>>> = vec![None; rows.len()];
        let mut lookup_indices: Vec<usize> = Vec::new();
        // What:     Skip held rows and visited priority rows, then classify dirty rows and lookup rows.
        // Why:      A table hit or completed priority visit is not looked up again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.forEach(([uri, listed], i) => { const key = trackGainKey(uri);
        //   if (this.gainTableReader.gain(key) !== undefined) return;
        //   if (priorityMarked && this.fill.visitedPriority.has(key)) return;
        //   const dirty = this.dirty.get(dirtyKey(listed));
        //   if (dirty && matches) decisions[i] = Some(dirty.decision); else lookupIndices.push(i); });
        // ```
        for (index, (uri, listed)) in rows.iter().enumerate() {
            let key = track_gain_key(uri);
            if self.gain_table_reader.gain(key).is_some()
                && !self
                    .gain_ranking
                    .entry_from_music_folder(&self.gain_table, key)
            {
                continue;
            }
            if priority_marked && self.gain_table_fill.visited_priority.contains(&key) {
                continue;
            }
            let dirty = self.dirty.get(&dirty_key(listed));
            match dirty {
                Some((size, mtime_ns, decision))
                    if *size == listed.size && *mtime_ns == listed.mtime_ns =>
                {
                    decisions[index] = Some(*decision);
                }
                _ => lookup_indices.push(index),
            }
        }
        // What:     Look up the rows not covered by the dirty overlay or existing entries.
        // Why:      One cache lookup serves the slice's looked-up rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: (Track | null)[] = [];
        // if (lookupIndices.length > 0) { found = library.lookup(listed, clusters) ?? keepGainsOnError; }
        // ```
        let found: Vec<Option<Track>> = if lookup_indices.is_empty() {
            Vec::new()
        } else {
            let mut lookup_rows: Vec<PrivacyCacheListed> = Vec::with_capacity(lookup_indices.len());
            for index in lookup_indices.iter() {
                lookup_rows.push(rows[*index].1.clone());
            }
            let lib = self.library.as_mut().expect("library checked above");
            let clusters = lib.clusters(&lookup_rows);
            match lib.lookup(&lookup_rows, &clusters) {
                Ok(values) => values,
                Err(error) => {
                    tracing::warn!(%error, "android gain table slice lookup failed");
                    self.mark_visited_priority(rows, priority_marked);
                    return;
                }
            }
        };
        #[cfg(test)]
        {
            self.gain_rows_looked_up += lookup_indices.len();
        }
        // What:     Store each looked-up answer and report it to the registered view.
        // Why:      The view learns content IDs and fresh misses from this lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lookupIndices.forEach((rowIndex, offset) => { const track = found[offset] ?? null;
        //   this.observeLookup(unit, rows[rowIndex][1], track); decisions[rowIndex] = Some(track?.measured ?? null); });
        // ```
        for (offset, index) in lookup_indices.iter().enumerate() {
            let found_track: Option<Track> = found.get(offset).copied().flatten();
            self.observe_lookup(unit, &rows[*index].1, found_track);
            decisions[*index] = Some(found_track.and_then(track_measured));
        }
        // What:     Split answers into gains to record and keys to drop only for rows this slice classified.
        // Why:      A skipped held row or failed lookup removes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measurements = []; const removals = [];
        // rows.forEach(([uri], i) => { const d = decisions[i]; if (d === undefined) return;
        //   if (d !== null) measurements.push([trackGainKey(uri), d.gain]); else removals.push(trackGainKey(uri)); });
        // ```
        let mut removals: Vec<TrackGainKey> = Vec::new();
        for (index, (uri, _listed)) in rows.iter().enumerate() {
            let key = track_gain_key(uri);
            match decisions[index] {
                Some(Some(decision)) => self.gain_ranking.record(
                    &mut self.gain_table,
                    key,
                    decision.gain,
                    decision.kind,
                    false,
                ),
                Some(None) => {
                    if self
                        .gain_ranking
                        .keeps_missing_decision(&self.gain_table, key)
                    {
                        if let Some((gain, kind)) =
                            self.gain_ranking.music_folder_level(&self.gain_table, key)
                        {
                            self.gain_ranking
                                .record(&mut self.gain_table, key, gain, kind, true);
                        }
                    } else {
                        removals.push(key);
                    }
                }
                None => {}
            }
        }
        // Drop each stale entry whose key is still present in the table.
        for key in removals {
            if self.gain_table_reader.gain(key).is_some() {
                self.gain_ranking.remove_missing(&mut self.gain_table, key);
            }
        }
        self.mark_visited_priority(rows, priority_marked);
    }

    /// Remember every row key of a priority slice so a repeated message does not look it up again.
    fn mark_visited_priority(
        &mut self,
        rows: &[(String, PrivacyCacheListed)],
        priority_marked: bool,
    ) {
        // What:     Return when the rows are library rows rather than priority rows.
        // Why:      The library walk cursor already visits its rows once per listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!priorityMarked) return;
        // ```
        if !priority_marked {
            return;
        }
        // What:     Insert each row's table key into the visited priority set.
        // Why:      A repeated visible or page message skips visited rows, hit or miss.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [uri] of rows) this.fill.visitedPriority.add(trackGainKey(uri));
        // ```
        for (uri, _listed) in rows {
            self.gain_table_fill
                .visited_priority
                .insert(track_gain_key(uri));
        }
    }

    /// What:
    ///     `fn preload_cache_records(&mut self) -> bool` calls the opened library's one bounded preload slice
    ///     and records whether another slice remains.
    /// Why:
    ///     The cache's own records are held in memory too,
    ///     so the rest of the table and later page reads find their records there;
    ///     an I/O error keeps the held gains,
    ///     lets the library walk go on with ordinary lookups,
    ///     and retries the preload at the next save,
    ///     while a locked cache clears the table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preloadCacheRecords(): boolean {
    ///   const outcome = library.preload();
    ///   if (outcome === "moreLeft") return true;
    ///   if (outcome === "locked") { this.noteCacheLocked(); return false; }
    ///   if (outcome === "error") { log(error); return false; }
    ///   this.fill.preloadRan = true; return false;
    /// }
    /// ```
    pub(super) fn preload_cache_records(&mut self) -> bool {
        // What:     Count the preload call and take the library's one bounded slice.
        // Why:      The test counts preload calls to show a message never schedules another pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.library?.preload();
        // ```
        #[cfg(test)]
        {
            self.preload_calls += 1;
        }
        let result: Option<std::io::Result<PreloadOutcome>> =
            self.library.as_mut().map(preload_library);
        // What:     Handle each preload outcome: more slices, locked cache, I/O error, or finished pass.
        // Why:      Only MoreLeft keeps preload due; a locked cache empties the table, and an I/O error keeps gains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (outcome) { case "moreLeft": return true; case "locked": this.noteCacheLocked(); return false;
        //   case "allHeld": case "budgetFull": this.fill.preloadRan = true; return false; }
        // ```
        match result {
            Some(Ok(PreloadOutcome::MoreLeft)) => {
                tracing::debug!("android cache records preload slice left more records");
                self.gain_table_fill.preload_due = true;
                return true;
            }
            Some(Ok(PreloadOutcome::Locked)) => {
                self.note_cache_locked();
                return false;
            }
            Some(Ok(PreloadOutcome::AllHeld)) => {
                self.gain_table_fill.preload_ran = true;
                self.gain_table_fill.preload_due = false;
                return false;
            }
            Some(Ok(PreloadOutcome::BudgetFull)) => {
                self.gain_table_fill.preload_ran = true;
                self.gain_table_fill.preload_due = false;
                return false;
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "android cache record preload failed; keeping held gains until next save");
                // What:     Clear the due flag and mark the first preload pass as done so the library walk proceeds.
                // Why:      Ordinary lookups still fill the table after a preload error, while the next save retries
                //           preload because `note_saved_for_gain_table` sets the due flag again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.fill.preloadDue = false; this.fill.preloadRan = true;
                // ```
                self.gain_table_fill.preload_due = false;
                self.gain_table_fill.preload_ran = true;
                return false;
            }
            None => {
                self.gain_table_fill.preload_due = false;
                return false;
            }
        }
    }

    /// Note that the cache locked,
    /// emptying the table and restarting its fill after unlock.
    pub(crate) fn note_cache_locked(&mut self) {
        // What:     Mark the cache locked and clear the table.
        // Why:      A locked cache leaves the table empty and never records an unmeasured track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.unlocked = false; this.gainTable.clear();
        // ```
        self.unlocked = false;
        self.gain_table.clear();
        // What:     Restart the fill cursors so the walk runs again after unlock.
        // Why:      The walk runs again only after a listing change or a lock in between.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fill.visitedPriority.clear(); this.fill.viewCursors.clear(); this.fill.libraryWalkDone = false;
        // for (const page of [playing, open]) page?.restart();
        // this.fill.visiblePageCursor = 0; this.fill.visibleSearchCursor = 0;
        // this.fill.preloadRan = false; this.fill.preloadDue = this.fill.firstScreenSeen;
        // ```
        self.gain_table_fill.visited_priority.clear();
        self.gain_table_fill.view_cursors.clear();
        self.gain_table_fill.library_walk_done = false;
        if let Some(cursor) = self.gain_table_fill.playing.as_mut() {
            cursor.restart();
        }
        if let Some(cursor) = self.gain_table_fill.open.as_mut() {
            cursor.restart();
        }
        self.gain_table_fill.visible_page_cursor = 0;
        self.gain_table_fill.visible_search_cursor = 0;
        self.gain_table_fill.preload_ran = false;
        self.gain_table_fill.preload_due = self.gain_table_fill.first_screen_seen;
        // What:     Restore the startable preference from the cached keys after clearing the table.
        // Why:      Clearing drops the table's startable list, and the cached page keys need no new hashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refreshStartableKeys();
        // ```
        self.refresh_startable_keys();
    }

    /// Write the once-per-launch fill line when the pass has ended.
    pub(super) fn maybe_log_table_filled(&mut self) {
        // What:     Return when the line was already written, no view is registered, or work remains.
        // Why:      The line records the track count and elapsed time once per launch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (logged || views.size === 0 || savedPending || pagesPending || visiblePending || preloadDue) return;
        // ```
        if self.gain_table_fill.logged || self.views.is_empty() {
            return;
        }
        if self.saved_pending()
            || self.page_pending(&self.gain_table_fill.playing)
            || self.page_pending(&self.gain_table_fill.open)
            || self.gain_table_fill.visible_page_cursor < self.gain_table_fill.visible_page.len()
            || self.gain_table_fill.visible_search_cursor
                < self.gain_table_fill.visible_search.len()
            || self.gain_table_fill.preload_due
        {
            return;
        }
        // What:     Return until preload ran and the library walk ended or the table is full.
        // Why:      The fill pass is not ended before those conditions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.fill.preloadRan) return;
        // const full = entryCount >= entryCapacity;
        // if (!full && !libraryWalkDone) return;
        // ```
        if !self.gain_table_fill.preload_ran {
            return;
        }
        let table_full: bool = self.gain_table.entry_count() >= self.gain_table.entry_capacity();
        let mut view_pending: bool = false;
        if !table_full {
            for (unit, view) in self.views.iter() {
                let cursor = self
                    .gain_table_fill
                    .view_cursors
                    .get(unit)
                    .copied()
                    .unwrap_or(0);
                if cursor < view.listed.len() {
                    view_pending = true;
                    break;
                }
            }
        }
        if view_pending || (!table_full && !self.gain_table_fill.library_walk_done) {
            return;
        }
        // What:     Mark the line written and log the track count and milliseconds since service start.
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
}
