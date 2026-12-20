//! Test-only control arms and exact-snapshot searches for the answer-holder tests.
//!
//! What:
//! the no-answers control builds parts snapshots through the same production part and folder assembly
//! without attaching answers,
//! and answers a one-character search through production's query scan helpers.
//! An exact-snapshot search answers from the answers held on one loaded snapshot.
//! Why:
//! production code carries no switch for tests,
//! and measuring the type as main had it needs its own small control outside production modules;
//! the control shares the production assembly and scan functions so it cannot drift from main's path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only helpers, never compiled into the library without cfg(test)
//! ```

/// Imports the shared reference that wraps snapshots and parts.
use std::sync::Arc;

/// Imports the snapshot and index types that the control wraps.
use crate::search_index_parts::{
    IndexSnapshot,
    Part,
    SearchIndexParts,
};
/// Imports the part-list builders and assembly that the control shares with production.
use crate::search_index_parts_replacement::{
    prepare_replace_library_parts,
    prepare_replace_paths_parts,
};
/// Imports the query start,
/// scan and finishing functions that production's one-character path calls.
use crate::search_index_query::{
    QueryStart,
    finish_track_query,
    start_query,
};
/// Imports the ranked candidate type.
use crate::search_index_rank::Ranked;
/// Imports the search state that a query returns.
use crate::search_results::SearchState;

/// Methods of `IndexSnapshot` for the answer tests.
#[cfg(test)]
impl IndexSnapshot {
    /// What:
    /// `search_held_answers` answers a one-character query from this exact snapshot's held answers.
    /// Why:
    /// the concurrent-reader test loads one snapshot and compares its answer with a whole index of its parts.
    pub(crate) fn search_held_answers(
        &self,
        query: &str,
    ) -> SearchState {
        // Split the query into terms or return the early state for empty input.
        let (terms, joined): (Vec<String>, String) =
            match start_query(query, self.track_count) {
                QueryStart::Finished(state) => return state,
                QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // This helper is called with one-character queries only.
        let character: char =
            crate::search_index_query_scan::single_character_query(&terms)
                .expect("search_held_answers expects a one-character query");
        // Read the held candidates and finish the same folder merge and row build as production.
        let (candidates, track_total): (Vec<Ranked>, usize) = self.answer_candidates(character);
        return finish_track_query(self, query, &terms, &joined, candidates, track_total);
    }
}

/// Test-only control writes and searches that hold no one-character answers.
#[cfg(test)]
impl SearchIndexParts {
    /// What:
    /// `from_snapshot_for_test` wraps an existing snapshot in a fresh index so one write can be timed from it.
    /// Why:
    /// the measurements repeat one write against the same baseline snapshot without rebuilding the library.
    pub(crate) fn from_snapshot_for_test(
        snapshot: Arc<IndexSnapshot>,
    ) -> SearchIndexParts {
        return SearchIndexParts {
            snapshot: arc_swap::ArcSwap::from(snapshot),
            merge_set_size: None,
        };
    }

    /// What:
    /// `append_without_answers` appends one prepared batch through production's part assembly holding no answers.
    /// Why:
    /// the measurement times the old shape's append against the answer-holding append on the same baseline.
    pub(crate) fn append_without_answers(
        &self,
        expected_generation: u64,
        expected_tracks: usize,
        batch: crate::search_index_batch::PreparedBatch,
    ) -> bool {
        // Read one snapshot and refuse a stale generation or count as production does.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        if read.generation != expected_generation || read.track_count != expected_tracks {
            return false;
        }
        // Build one part and assemble the next snapshot without answers.
        let part: Arc<Part> = Arc::new(Part::new(expected_tracks, batch));
        let next: IndexSnapshot = read.with_part_base(part);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `replace_library_without_answers` replaces the library through production's part construction holding no answers.
    /// Why:
    /// the measurement times the old shape's replacement against the answer-holding replacement.
    pub(crate) fn replace_library_without_answers<S: AsRef<str>>(
        &self,
        generation: u64,
        paths: &[S],
    ) -> bool {
        // Read one snapshot and build the fresh part list through production's builder.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let parts: Vec<Arc<Part>> = prepare_replace_library_parts(paths);
        let next: IndexSnapshot = IndexSnapshot::from_parts_base(generation, parts);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `replace_paths_without_answers` swaps paths through production's swapped-part builder holding no answers.
    /// Why:
    /// the measurement times the old shape's path swap against the answer-holding path swap.
    pub(crate) fn replace_paths_without_answers<S: AsRef<str>>(
        &self,
        expected_generation: u64,
        new_paths: &[S],
    ) -> bool {
        // Read one snapshot and build the swapped part list through production's builder.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let Some(parts) =
            prepare_replace_paths_parts(&read, expected_generation, new_paths)
        else {
            return false;
        };
        let next: IndexSnapshot = IndexSnapshot::from_parts_base(read.generation, parts);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `replace_library_from_parts_without_answers` installs a side-built library while holding no answers.
    /// Why:
    /// the measurement times the old shape's installation against the answer-carrying installation.
    pub(crate) fn replace_library_from_parts_without_answers(
        &self,
        generation: u64,
        built: &SearchIndexParts,
    ) -> bool {
        // Read the live and built snapshots before publishing against the live one.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let built_snapshot: Arc<IndexSnapshot> = Arc::clone(&*built.snapshot.load());
        // Copy the built snapshot's fields under the new generation with no answers.
        let next: IndexSnapshot = IndexSnapshot {
            generation,
            track_count: built_snapshot.track_count,
            parts: built_snapshot.parts.clone(),
            folders: built_snapshot.folders.clone(),
            folder_slots: built_snapshot.folder_slots.clone(),
            has_root_track: built_snapshot.has_root_track,
            root_prefixed: built_snapshot.root_prefixed,
            answers: crate::search_index_parts_answers::AnswerMap::new(),
        };
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `search_without_answers` answers a query by scanning the parts as main's one-character path did.
    /// Why:
    /// the measurement compares its one-character search against the answer-holding search on the same snapshot.
    pub(crate) fn search_without_answers(
        &self,
        query: &str,
    ) -> SearchState {
        // Load one snapshot for the whole query.
        let snapshot = self.snapshot.load();
        // Split the query into terms or return the early state.
        let (terms, joined): (Vec<String>, String) =
            match start_query(query, snapshot.track_count) {
                QueryStart::Finished(state) => return state,
                QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // Scan the parts one after another through production's part scan and query finish.
        let (candidates, track_total): (Vec<Ranked>, usize) =
            crate::search_index_parts::scan_parts_group(
                &snapshot.parts,
                &terms,
                &joined,
                crate::search_index_query::PARALLEL_SCAN_FROM,
            );
        // Merge folders, select rows and build the state on the snapshot view.
        return finish_track_query(
            &**snapshot,
            query,
            &terms,
            &joined,
            candidates,
            track_total,
        );
    }
}
