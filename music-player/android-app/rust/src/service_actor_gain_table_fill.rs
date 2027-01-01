//! Priority fill steps for the Android cache actor's in-memory gain table.
//!
//! What:
//! These methods extend `ActorState` with one idle step at a time through the saved track,
//! the playing and open pages by name,
//! the visible rows the player sent,
//! priority address grouping and one rest-of-library slice.
//! Why:
//! The tracks that can start next fill before preload and the rest of the library,
//! and each slice stays bounded so queued requests are answered between them.

/// Import the listed row type and key derivation shared with both music player apps.
use truepeak_core::{
    PrivacyCacheListed,
    track_gain_key,
};

/// Import the fill state and page/library step types from the gain table module.
use super::gain_table::{
    FILL_SLICE_TRACKS,
    PageCursor,
    PageSlot,
    VisibleList,
};

/// Import the actor state these operations extend.
use super::ActorState;

/// Priority fill steps performed on the actor thread.
impl ActorState {
    /// Run one idle slice of table work:
    /// priority rows,
    /// then one preload slice,
    /// then one library slice.
    pub(crate) fn run_gain_table_step(&mut self) {
        // What:     Return when the cache is locked.
        // Why:      No lookup or table write runs without an unlocked cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return;
        // ```
        if !self.unlocked {
            return;
        }
        // What:     Fill one saved-track or page or visible-row slice while priority work remains.
        // Why:      These are the tracks that can start next, so they fill before preload and the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.savedPending()) { this.fillSaved(); this.maybeLogFilled(); return; }
        // if (this.fillPlayingPageSlice() || this.fillOpenPageSlice()) { this.maybeLogFilled(); return; }
        // if (this.fillVisibleSlice('page') || this.fillVisibleSlice('search')) { this.maybeLogFilled(); return; }
        // ```
        if self.saved_pending() {
            self.fill_saved_step();
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_page_step(PageSlot::Playing) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_visible_step(VisibleList::Page) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_page_step(PageSlot::Open) {
            self.maybe_log_table_filled();
            return;
        }
        if self.fill_visible_step(VisibleList::Search) {
            self.maybe_log_table_filled();
            return;
        }
        // What:     Call one cache-records preload slice while one is due.
        // Why:      Other requests are answered between bounded preload slices, and the rest of the table
        //           fills from the records the preload brought in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadDue) { this.preloadCacheRecords(); this.maybeLogFilled(); return; }
        // ```
        if self.gain_table_fill.preload_due {
            let _more_left: bool = self.preload_cache_records();
            self.maybe_log_table_filled();
            return;
        }
        // What:     Fill one bounded slice of the rest of the library after preload and while the table has room.
        // Why:      Once the table is full, the library is not read, and a finished walk waits for a listing change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.fill.preloadRan && !this.fill.libraryWalkDone
        //     && this.gainTable.entryCount() < this.gainTable.entryCapacity()) this.fillLibrarySlice();
        // ```
        if self.gain_table_fill.preload_ran
            && !self.gain_table_fill.library_walk_done
            && self.gain_table.entry_count() < self.gain_table.entry_capacity()
        {
            self.fill_library_slice();
        }
        // What:     Write the once-per-launch fill line when the pass has ended.
        // Why:      The emulator check reads the track count and elapsed time from one log line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.maybeLogFilled();
        // ```
        self.maybe_log_table_filled();
    }

    /// Fill the one saved track's row when it is not already held or visited.
    fn fill_saved_step(&mut self) {
        // What:     Clone the saved address, returning when none exists.
        // Why:      The address is borrowed while the table and visited set change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const saved = this.fill.saved; if (saved === null) return;
        // ```
        let Some(saved) = self.gain_table_fill.saved.clone() else {
            return;
        };
        let addresses: [String; 1] = [saved];
        self.fill_priority_addresses(&addresses);
    }

    /// Fill one bounded slice of the playing or open page's rows.
    fn fill_page_step(
        &mut self,
        slot: PageSlot,
    ) -> bool {
        // What:     Take the selected slot's cursor, returning false when the slot is absent or done.
        // Why:      One idle step walks one page's next slice only while that page has rows left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cursor = slot === 'playing' ? this.fill.playing : this.fill.open;
        // if (cursor === null || cursor.done) return false;
        // ```
        let current: Option<PageCursor> = match slot {
            PageSlot::Playing => self.gain_table_fill.playing.clone(),
            PageSlot::Open => self.gain_table_fill.open.clone(),
        };
        let Some(mut cursor) = current else {
            return false;
        };
        if cursor.done {
            return false;
        }
        // What:     Advance the cursor over at most one slice of rows and collect those rows per unit.
        // Why:      The cursor's advance is bounded by rows visited, whether the table holds them or not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups = this.advancePageCursor(cursor);
        // ```
        let groups = self.advance_page_cursor(&mut cursor);
        match slot {
            PageSlot::Playing => self.gain_table_fill.playing = Some(cursor),
            PageSlot::Open => self.gain_table_fill.open = Some(cursor),
        }
        // What:     Look up and record each unit group of this slice as priority rows.
        // Why:      The slice's gains enter the table before the next idle step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, rows] of groups) this.fillRows(unit, rows, true);
        // ```
        for (unit, rows) in groups {
            self.fill_rows(&unit, &rows, true);
        }
        return true;
    }

    /// Advance a page cursor by at most one slice of rows and return the rows grouped by unit.
    fn advance_page_cursor(
        &self,
        cursor: &mut PageCursor,
    ) -> Vec<(String, Vec<(String, PrivacyCacheListed)>)> {
        // What:     Sort the registered unit names so the page walk is deterministic.
        // Why:      The view map has no order of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = [...this.views.keys()].sort();
        // ```
        let mut units: Vec<String> = self.views.keys().cloned().collect();
        units.sort();
        // What:     Keep the groups collected from each unit this slice touches.
        // Why:      One batch fill per unit covers the slice's rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups: [string, Row[]][] = [];
        // ```
        let mut groups: Vec<(String, Vec<(String, PrivacyCacheListed)>)> = Vec::new();
        // What:     Visit at most `FILL_SLICE_TRACKS` page rows across sorted units.
        // Why:      Rows visited stay bounded whether the table holds them or not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = FILL_SLICE_TRACKS;
        // while (remaining > 0 && cursor.unitCursor < units.length) { ... }
        // ```
        let mut remaining: usize = FILL_SLICE_TRACKS;
        while remaining > 0 && cursor.unit_cursor < units.len() {
            let unit = &units[cursor.unit_cursor];
            let Some(view) = self.views.get(unit) else {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            };
            let Some(rows) = view.page_rows(&cursor.page) else {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            };
            if cursor.row_cursor >= rows.len() {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
                continue;
            }
            // What:     Take the next at-most-remaining row positions of this unit's page.
            // Why:      The slice ends at the page's end or when the slice budget is spent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = Math.min(cursor.rowCursor + remaining, rows.length);
            // ```
            let end: usize = (cursor.row_cursor + remaining).min(rows.len());
            let mut collected: Vec<(String, PrivacyCacheListed)> =
                Vec::with_capacity(end - cursor.row_cursor);
            for position in &rows[cursor.row_cursor..end] {
                if let (Some(uri), Some(listed)) =
                    (view.uris.get(*position), view.listed.get(*position))
                {
                    collected.push((uri.clone(), listed.clone()));
                }
                remaining -= 1;
            }
            if !collected.is_empty() {
                groups.push((unit.clone(), collected));
            }
            cursor.row_cursor = end;
            if cursor.row_cursor >= rows.len() {
                cursor.unit_cursor += 1;
                cursor.row_cursor = 0;
            }
        }
        // What:     Mark the cursor done when every unit was visited.
        // Why:      A done cursor stops the idle loop until a message names another page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cursor.unitCursor >= units.length) cursor.done = true;
        // ```
        if cursor.unit_cursor >= units.len() {
            cursor.done = true;
        }
        return groups;
    }

    /// Fill one bounded slice of one visible-row list.
    fn fill_visible_step(
        &mut self,
        list: VisibleList,
    ) -> bool {
        // What:     Read the list and cursor, returning false when the list is finished.
        // Why:      Only the visible rows the player sent take priority work here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addresses = list === 'page' ? this.fill.visiblePage : this.fill.visibleSearch;
        // const cursor = list === 'page' ? this.fill.visiblePageCursor : this.fill.visibleSearchCursor;
        // if (cursor >= addresses.length) return false;
        // ```
        let (addresses, cursor): (&Vec<String>, usize) = match list {
            VisibleList::Page => (
                &self.gain_table_fill.visible_page,
                self.gain_table_fill.visible_page_cursor,
            ),
            VisibleList::Search => (
                &self.gain_table_fill.visible_search,
                self.gain_table_fill.visible_search_cursor,
            ),
        };
        if cursor >= addresses.len() {
            return false;
        }
        // What:     Take up to one slice of visible addresses and advance the list's cursor.
        // Why:      A visible list is one screenful, and the slice still bounds one idle step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(cursor + FILL_SLICE_TRACKS, addresses.length);
        // const slice = addresses.slice(cursor, end);
        // list === 'page' ? this.fill.visiblePageCursor = end : this.fill.visibleSearchCursor = end;
        // ```
        let end: usize = (cursor + FILL_SLICE_TRACKS).min(addresses.len());
        let slice: Vec<String> = addresses[cursor..end].to_vec();
        match list {
            VisibleList::Page => self.gain_table_fill.visible_page_cursor = end,
            VisibleList::Search => self.gain_table_fill.visible_search_cursor = end,
        }
        // What:     Look up and record this slice's visible rows as priority rows.
        // Why:      Visible rows can start next and fill before the rest of the open page or library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fillPriorityAddresses(slice);
        // ```
        self.fill_priority_addresses(&slice);
        return true;
    }

    /// Resolve addresses to registered rows and fill their groups as priority rows.
    fn fill_priority_addresses(
        &mut self,
        addresses: &[String],
    ) {
        // What:     Group the resolved rows by unit, keeping address order.
        // Why:      One library lookup serves each unit's consecutive rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups: [string, Row[]][] = [];
        // ```
        let mut groups: Vec<(String, Vec<(String, PrivacyCacheListed)>)> = Vec::new();
        for address in addresses {
            let key = track_gain_key(address);
            if self.gain_table_reader.gain(key).is_some()
                || self.gain_table_fill.visited_priority.contains(&key)
            {
                continue;
            }
            let Some((unit, index)) = self.locate_address(address) else {
                self.gain_table_fill.visited_priority.insert(key);
                continue;
            };
            let Some(row) = self.row_at(&unit, index) else {
                self.gain_table_fill.visited_priority.insert(key);
                continue;
            };
            let mut existing: Option<usize> = None;
            for (group_index, (name, _rows)) in groups.iter().enumerate() {
                if *name == unit {
                    existing = Some(group_index);
                    break;
                }
            }
            match existing {
                Some(group_index) => groups[group_index].1.push(row),
                None => groups.push((unit, vec![row])),
            }
        }
        // What:     Fill every unit group as priority rows.
        // Why:      Their gains enter the table before preload and the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [unit, rows] of groups) this.fillRows(unit, rows, true);
        // ```
        for (unit, rows) in groups {
            self.fill_rows(&unit, &rows, true);
        }
    }

    /// Fill one bounded slice of one registered view's files for the rest-of-library walk.
    fn fill_library_slice(&mut self) {
        // What:     Sort the registered unit names so the library walk is deterministic.
        // Why:      The view map has no order of its own.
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
        // for (const unit of units) { ... }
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
            self.gain_table_fill.library_walk_done = true;
            return;
        };
        // What:     Compute this slice's exclusive end within the chosen view.
        // Why:      The slice size bounds rows visited, lookups, and the batch write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(start + FILL_SLICE_TRACKS, len);
        // ```
        let end: usize = (start + FILL_SLICE_TRACKS).min(len);
        // What:     Collect the slice's URI and metadata rows from the registered view.
        // Why:      The lookup takes metadata while the table key comes from the track's whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = []; for (let i = start; i < end; i++) rows.push([view.uris[i], view.listed[i]]);
        // ```
        let rows: Vec<(String, PrivacyCacheListed)> = match self.views.get(&unit) {
            Some(view) => {
                let mut collected: Vec<(String, PrivacyCacheListed)> =
                    Vec::with_capacity(end - start);
                for index in start..end {
                    if let (Some(uri), Some(listed)) =
                        (view.uris.get(index), view.listed.get(index))
                    {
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
        if end >= len {
            let mut all_done: bool = true;
            for (name, view) in self.views.iter() {
                if name == &unit {
                    continue;
                }
                let cursor = self
                    .gain_table_fill
                    .view_cursors
                    .get(name)
                    .copied()
                    .unwrap_or(0);
                if cursor < view.listed.len() {
                    all_done = false;
                    break;
                }
            }
            self.gain_table_fill.library_walk_done = all_done;
        }
        // What:     Look up and record this slice's gains as library rows.
        // Why:      One batch write serves the slice's tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fillRows(unit, rows, false);
        // ```
        self.fill_rows(&unit, &rows, false);
    }
}
