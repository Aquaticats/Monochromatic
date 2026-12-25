//! Answering a Search query from the shared index,
//! one part or a snapshot of parts.
//!
//! What:
//! a query becomes the same `SearchState` the replaced `search_library` produced:
//! it picks the smallest bucket among the query terms,
//! tiers its members,
//! merges the matching folders,
//! keeps the best five hundred in result order,
//! and only then builds rows with parent context and highlights.
//! Why:
//! D112 requires the answer to be identical to the old matcher's while costing milliseconds at one million tracks.
//! The work per keystroke is therefore the bucket size plus five hundred rows,
//! not the library size.
//! The same matching,
//! folder merge,
//! selection and row building serve the whole index and a snapshot of parts,
//! so their answers stay equal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function search(view: ResultView, query: string): SearchState { /* bucket, tier, best 500, rows */ }
//! ```

/// Imports the label of a track's top-level folder.
use crate::pagination::root_level_folder_label;
/// Imports the index type and the bit,
/// slot and marker constants that tell folders from tracks.
use crate::search_index::{
    FOLDER_BIT,
    ROOT_FOLDER_SLOT,
    SearchIndex,
    UNFILED,
};
/// Imports the function that finds the folder part of a name.
use crate::search_index_batch::folder_of;
/// Imports the ranked candidate type and the best-first selection.
use crate::search_index_rank::{
    Ranked,
    select_best,
};
/// Imports the single-character cached answer that the whole index warms.
use crate::search_index_top::single_character_tracks;
/// Imports the folder matching and track scanning that query finishing reads.
use crate::search_index_query_scan::{
    folder_matches,
    track_matches,
};
/// Imports the result view that row building and folder matching read.
use crate::search_index_view::ResultView;
/// Imports the matcher helpers that split a query and find its highlights.
use crate::search_matcher::{
    SearchHighlight,
    WORD_SEPARATORS,
    highlight_ranges_for_terms,
    search_terms,
    trim_kotlin_whitespace,
};
/// Imports the result types that a search returns.
use crate::search_results::{
    SEARCH_RESULT_LIMIT,
    SearchResult,
    SearchResultKind,
    SearchState,
};
/// Imports the title that a result shows.
use crate::track_entries::track_title_for;

/// What:
///      `pub(crate) const PARALLEL_SCAN_FROM: usize = 32_768;`.
///  The bucket size from which a query is tiered by several threads.
/// Why:
///       Below it the scan takes under a millisecond and a thread would cost about as much;
/// above it the scan is the largest part of a keystroke.
pub(crate) const PARALLEL_SCAN_FROM: usize = 32_768;

/// What:
///      `pub(crate) enum QueryStart` is the first decision an answer makes.
///  Either the query is ready for matching with its terms and joined text,
/// or the answer is already one of the two early states.
/// Why:
///       Every index shape answers an empty query and an empty library the same way,
/// so one function decides those states and both callers continue with the same terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueryStart = { kind: "ready"; terms: string[]; joined: string } | { kind: "finished"; state: SearchState };
/// ```
pub(crate) enum QueryStart {
    /// Terms and their space-joined text,
    /// ready to match.
    Ready(
        /// Normalized non-empty terms of the query.
        Vec<String>,
        /// Terms joined by one space for the tier test.
        String,
    ),
    /// An answer that needs no matching,
    /// namely an empty query or an empty inventory.
    Finished(
        /// The early search state.
        SearchState,
    ),
}

/// What:
///      `pub(crate) fn start_query(query: &str, track_count: usize) -> QueryStart`.
///  Splits a query into terms or returns the early state that applies before matching.
/// Why:
///       Empty queries and empty libraries must produce the same states for the whole index and for parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startQuery(query: string, trackCount: number): QueryStart {
///   const terms = searchTerms(query);
///   if (terms.length === 0) return { kind: "finished", state: { kind: "emptyQuery" } };
///   if (trackCount === 0) return { kind: "finished", state: { kind: "emptyInventory" } };
///   return { kind: "ready", terms, joined: terms.join(" ") };
/// }
/// ```
pub(crate) fn start_query(
    query: &str,
    track_count: usize,
) -> QueryStart {
    // Split the query into normalized terms; blank text produces none.
    let terms: Vec<String> = search_terms(query);
    if terms.is_empty() {
        return QueryStart::Finished(SearchState::EmptyQuery);
    }
    // A library with no tracks has no name to match.
    if track_count == 0 {
        return QueryStart::Finished(SearchState::EmptyInventory);
    }
    // Join the terms once for tier tests and mark the query ready.
    let joined: String = terms.join(" ");
    return QueryStart::Ready(terms, joined);
}

/// What:
///      `fn parent_context_for(display_path: &str) -> Option<String>`.
///  The folder path that holds a track,
/// or `None` for a root-level track.
/// Why:
///       The second line of a track result names its folder;
/// a root-level track has no parent.
fn parent_context_for(display_path: &str) -> Option<String> {
    // Split off the file name, leaving the parent path or an empty string for a root track.
    let parent: &str = match display_path.rsplit_once('/') {
        Some((parent_path, _file_name)) => parent_path,
        None => "",
    };
    if parent.is_empty() {
        return None;
    }
    return Some(parent.to_string());
}

/// What:
/// `result_for` builds the row of one ranked candidate.
/// Why:
/// titles,
/// parent context and highlights are computed for the five hundred rows that are shown,
/// not for every match.
fn result_for<V: ResultView + ?Sized>(
    view: &V,
    ranked: Ranked,
    terms: &[String],
) -> SearchResult {
    // The row's tier is the ranked tier as a signed number.
    let tier: i32 = i32::from(ranked.tier);
    // A folder candidate carries a folder name and no library position.
    if ranked.id & FOLDER_BIT != 0 {
        let slot: u32 = ranked.id & !FOLDER_BIT;
        let name: String = match view.folder(slot as usize) {
            Some(record) if slot != ROOT_FOLDER_SLOT => record.name.clone(),
            _ => UNFILED.to_string(),
        };
        return SearchResult {
            kind: SearchResultKind::Folder,
            name_highlights: highlight_ranges_for_terms(&name, terms),
            folder_name: name.clone(),
            name,
            parent_context: None,
            index_in_library: None,
            name_in_library: String::new(),
            tier,
            parent_highlights: Vec::new(),
        };
    }
    // A track candidate reads its path and builds title, context and folder name.
    let position: usize = ranked.id as usize;
    let path: &str = view.path(position);
    let title: String = track_title_for(path);
    let parent_context: Option<String> = parent_context_for(path);
    let parent_highlights: Vec<SearchHighlight> = match &parent_context {
        Some(parent_path) => highlight_ranges_for_terms(parent_path, terms),
        None => Vec::new(),
    };
    let (top_folder, segments) = folder_of(path);
    let folder_name: String = match top_folder {
        Some(name) if segments >= 2 => name.to_string(),
        _ => root_level_folder_label(path),
    };
    return SearchResult {
        kind: SearchResultKind::Track,
        name_highlights: highlight_ranges_for_terms(&title, terms),
        name: title,
        parent_context,
        index_in_library: Some(position),
        name_in_library: path.to_string(),
        folder_name,
        tier,
        parent_highlights,
    };
}

/// What:
///      `pub(crate) fn finish_track_query(view: &impl ResultView, query: &str, terms: &[String], joined: &str, candidates: Vec<Ranked>, track_total: usize) -> SearchState`.
///  Merges folders,
///  selects the best rows and builds the result state once track candidates are known.
/// Why:
///       The whole index and a snapshot of parts differ only in where their track candidates come from;
/// the folder merge,
/// the cap and the row shapes stay one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishTrackQuery(view, query, terms, joined, candidates, trackTotal): SearchState { /* folders, best 500, rows */ }
/// ```
pub(crate) fn finish_track_query<V: ResultView + Sync + ?Sized>(
    view: &V,
    query: &str,
    terms: &[String],
    joined: &str,
    mut candidates: Vec<Ranked>,
    track_total: usize,
) -> SearchState {
    // Rank the folders of the view and count every matching hit.
    let folders: Vec<Ranked> = folder_matches(view, terms, joined);
    let total: usize = track_total + folders.len();
    // No track and no folder matched.
    if total == 0 {
        return SearchState::NoMatch(trim_kotlin_whitespace(query).to_string());
    }
    // Tracks and folders share one result order and one cap.
    candidates.extend(folders);
    let best: Vec<Ranked> = select_best(view, candidates, SEARCH_RESULT_LIMIT);
    // Build rows only for the candidates that survived the cap.
    let mut items: Vec<SearchResult> = Vec::with_capacity(best.len());
    for ranked in best {
        items.push(result_for(view, ranked, terms));
    }
    // Report whether the total exceeded the cap.
    return SearchState::Results {
        items,
        truncated: total > SEARCH_RESULT_LIMIT,
    };
}

/// Methods of `SearchIndex` that answer queries.
impl SearchIndex {
    /// What:
    /// `search` answers one query over every track appended so far.
    /// Why:
    /// it is the whole of Search:
    /// the same states,
    /// order,
    /// cap and highlights as the replaced matcher.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const state = index.search("cam"); // { kind: "results", items, truncated }
    /// ```
    #[must_use]
    pub fn search(
        &self,
        query: &str,
    ) -> SearchState {
        return self.search_with(query, PARALLEL_SCAN_FROM);
    }

    /// What:
    /// `search_with` answers one query,
    /// tiering buckets of `parallel_from` members or more on several threads.
    /// Why:
    /// tests force the parallel scan on small libraries,
    /// and the sequential scan on large ones,
    /// to prove both give one answer.
    #[must_use]
    pub(crate) fn search_with(
        &self,
        query: &str,
        parallel_from: usize,
    ) -> SearchState {
        // Decide the early states or split the query into terms.
        let (terms, joined): (Vec<String>, String) = match start_query(query, self.track_count()) {
            QueryStart::Finished(state) => return state,
            QueryStart::Ready(terms, joined) => (terms, joined),
        };
        // Rank every matching track from this index's own storage.
        let (candidates, track_total): (Vec<Ranked>, usize) =
            track_matches(self, &terms, &joined, parallel_from);
        // Merge folders, select the best rows and build the state.
        return finish_track_query(self, query, &terms, &joined, candidates, track_total);
    }

    /// What:
    /// `warm` brings the cached answer of one first character up to date.
    /// Why:
    /// a background pass calls it so the first keystroke of a letter reads a cache entry.
    pub fn warm(
        &self,
        character: char,
    ) {
        if !WORD_SEPARATORS.contains(&character) {
            let _answer = single_character_tracks(self, character);
        }
    }
}
