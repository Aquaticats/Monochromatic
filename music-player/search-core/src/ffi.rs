//! UniFFI surface of the shared Search index behind the `uniffi` feature.
//!
//! What:
//! `SharedSearchIndex` wraps `SearchIndexParts` directly with no concurrency lock,
//! and exposes the index's append,
//! replace,
//! clear,
//! search,
//! generation,
//! track count and memory estimate to Kotlin.
//! The picker asks for root-order sort keys in batches through `folder_order_keys`.
//! `SearchAnswer` and `SearchRow` carry the page states and rows across the boundary,
//! and highlights cross as UTF-16 offsets,
//! the unit Kotlin strings and Compose `TextRange` use.
//! Why:
//! the parts index already publishes immutable snapshots atomically,
//! so an object holding it needs no mutex or read-write lock and stays `Send + Sync`;
//! Kotlin keeps its worker and warm-up threads and calls these methods from them,
//! while the surface itself leaves one-character warm-up out until the owner chooses how those answers are held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SharedSearchIndex {
//!   private parts = new SearchIndexParts(generation);
//!   append(generation: bigint, paths: string[]): boolean { /* retry a count race, false when stale */ }
//!   search(query: string): SearchAnswer { /* convert UTF-16 highlights */ }
//! }
//! ```

/// Imports the shared pointer that a UniFFI constructor returns and that the JVM cleaner owns.
/// What:
/// `Arc` is an atomically reference-counted shared ownership pointer,
/// the sibling of `Rc`,
/// which is single-threaded,
/// and `Box`,
/// which has one owner.
/// Why:
/// UniFFI objects cross the JNI boundary as shared references and Kotlin frees its wrapper from a cleaner thread,
/// so the Rust value needs thread-safe shared ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript objects are garbage-collected and shared freely across threads by the runtime.
/// ```
use std::sync::Arc;

/// Imports the prepared batch and its builder that an append makes without touching the published snapshot.
/// What:
/// `prepare_batch` normalizes titles and collects keys into a `PreparedBatch`,
/// the sibling of an unprepared `&[String]` or `Vec<String>`,
/// which the index would have to normalize itself.
/// Why:
/// batch preparation grows with the text and must run on the calling thread before the atomic append,
/// and the append method hands the prepared value to `SearchIndexParts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareBatch, type PreparedBatch } from "./search_index_batch";
/// ```
use crate::search_index_batch::{
    PreparedBatch,
    prepare_batch,
};

/// Imports the immutable-parts index that the exported object holds with no lock.
/// What:
/// `SearchIndexParts` is the shared in-memory index whose list of immutable parts sits behind one atomic snapshot pointer,
/// the sibling of the older whole-library `SearchIndex` with locks.
/// Why:
/// searches load one immutable snapshot while a writer publishes a new part,
/// so this surface needs no concurrency guard of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndexParts } from "./search_index_parts";
/// ```
use crate::search_index_parts::SearchIndexParts;

/// Imports the matcher's highlight range type that the boundary converts into UTF-16 offsets.
/// What:
/// `SearchHighlight` holds a start and end in the matcher's character offsets,
/// the sibling of the boundary `Utf16Range` whose offsets count Kotlin UTF-16 units.
/// Why:
/// the index reports highlights in Rust character offsets,
/// and Kotlin text APIs count UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SearchHighlight } from "./search_matcher";
/// ```
use crate::search_matcher::SearchHighlight;

/// Imports the result kind and page state types that the boundary answer wraps.
/// What:
/// `SearchResultKind` separates folder from track results,
/// and `SearchState` is the five-state answer of a search,
/// the siblings of the boundary `SearchAnswer`,
/// which adds a UniFFI enum derive.
/// Why:
/// `answer_of` maps the internal state into the exported answer and carries each result kind unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SearchResultKind, type SearchState } from "./search_results";
/// ```
use crate::search_results::{
    SearchResultKind,
    SearchState,
};

/// What:
/// `pub struct Utf16Range` is a highlight range in UTF-16 code units of the text it belongs to.
/// Why:
/// Kotlin strings and Compose `TextRange` count UTF-16 units,
/// so the boundary converts the matcher's character offsets into this pair before crossing JNI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Utf16Range = { start: number; end: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Utf16Range {
    /// What:
    /// `start: i32` is the index of the first highlighted UTF-16 unit,
    /// the sibling of `u32`,
    /// which cannot be negative,
    /// and `i64`,
    /// which is wider than Kotlin's fixed 32-bit `Int`.
    /// Why:
    /// UniFFI maps `i32` to Kotlin `Int`,
    /// the type Compose range APIs take,
    /// and matcher offsets are signed for the same reason.
    pub start: i32,
    /// What:
    /// `end: i32` is the index one past the last highlighted UTF-16 unit,
    /// the sibling of `start`,
    /// the start of the same range.
    /// Why:
    /// the pair follows Kotlin's half-open range convention and matches `start`'s `Int` type.
    pub end: i32,
}

/// What:
/// `pub struct SearchRow` is one result row,
/// ready to draw.
/// Why:
/// the Search page needs the kind,
/// title,
/// context,
/// action target,
/// owning folder,
/// tier and both highlight lists in one record that crosses the UniFFI boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SearchRow = {
///   kind: SearchResultKind; name: string; parentContext: string | null;
///   indexInLibrary: number | null; folderName: string; tier: number;
///   nameHighlights: Utf16Range[]; parentHighlights: Utf16Range[];
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchRow {
    /// What:
    /// `kind: SearchResultKind` says whether this row is a folder or a track,
    /// the sibling of `SearchAnswer`,
    /// which carries the whole page state.
    /// Why:
    /// tapping a folder opens it and tapping a track plays it,
    /// so the row's action depends on its kind.
    pub kind: SearchResultKind,
    /// What:
    /// `name: String` is the folder name or track title,
    /// the sibling of `&str`,
    /// which borrows text and cannot cross the boundary as an owned record field.
    /// Why:
    /// the row displays the matched name and the caller keeps it after the Rust call returns.
    pub name: String,
    /// What:
    /// `parent_context: Option<String>` is the folder path holding a track,
    /// or `None` for a folder result or a root-level track.
    /// Why:
    /// the page shows the context line only when a track lives in a folder,
    /// and Kotlin sees this optional string as `String?`.
    pub parent_context: Option<String>,
    /// What:
    /// `index_in_library: Option<i32>` is the track's position in the library list,
    /// or `None` for a folder result;
    /// the siblings of `i32` are `u32`,
    /// which the prototype used and Kotlin sees as `UInt`,
    /// and `i64`,
    /// which is `Long`.
    /// Why:
    /// Kotlin's existing `SearchRow.indexInLibrary` is `Int?`,
    /// so signed `i32` keeps the generated property type unchanged.
    pub index_in_library: Option<i32>,
    /// What:
    /// `folder_name: String` is the top-level folder that owns the result,
    /// the sibling of `parent_context`,
    /// which is the full holding path for a track.
    /// Why:
    /// the page groups or labels rows by their top-level folder,
    /// and a folder result names itself here.
    pub folder_name: String,
    /// What:
    /// `tier: i32` is the relevance tier where zero is the best match,
    /// the sibling of `index_in_library`,
    /// which is a library position rather than a rank.
    /// Why:
    /// tests and presentation read the tier,
    /// and `i32` matches the internal result and Kotlin's `Int`.
    pub tier: i32,
    /// What:
    /// `name_highlights: Vec<Utf16Range>` lists the ranges of `name` to emphasize,
    /// the sibling of `parent_highlights`,
    /// which covers the context text.
    /// Why:
    /// the page paints the matched letters in the row's title.
    pub name_highlights: Vec<Utf16Range>,
    /// What:
    /// `parent_highlights: Vec<Utf16Range>` lists the ranges of `parent_context` to emphasize,
    /// the sibling of `name_highlights`,
    /// which covers the title.
    /// Why:
    /// a track can match through its folder path,
    /// so the page paints matches in the context line too.
    pub parent_highlights: Vec<Utf16Range>,
}

/// What:
/// `pub enum SearchAnswer` is the five states a Search page can be in after a query.
/// Why:
/// the page must tell an empty prompt,
/// an empty library,
/// an unavailable source,
/// a finished no-match,
/// and ranked results apart;
/// UniFFI maps this enum to a Kotlin sealed class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SearchAnswer =
///   | { kind: "emptyQuery" }
///   | { kind: "emptyInventory" }
///   | { kind: "unavailable" }
///   | { kind: "noMatch"; query: string }
///   | { kind: "results"; items: SearchRow[]; truncated: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchAnswer {
    /// What:
    /// `EmptyQuery` means the query had no usable term.
    /// Why:
    /// the page shows its invitation instead of a no-match claim.
    EmptyQuery,
    /// What:
    /// `EmptyInventory` means the library holds no tracks.
    /// Why:
    /// no name can be searched yet,
    /// which the page tells apart from a miss.
    EmptyInventory,
    /// What:
    /// `Unavailable` means the library cannot be searched right now.
    /// Why:
    /// the page makes no result claim while the source is unavailable.
    Unavailable,
    /// What:
    /// `NoMatch { query }` means the query was evaluated and matched nothing,
    /// carrying the trimmed query text in `query: String`.
    /// Why:
    /// the page shows which query had no match,
    /// and `String` owns that text across the boundary.
    NoMatch {
        /// What:
        /// `query: String` is the trimmed query that matched nothing,
        /// the sibling of `&str`,
        /// which cannot outlive the call.
        /// Why:
        /// the page displays the user's query in its no-match message.
        query: String,
    },
    /// What:
    /// `Results { items, truncated }` carries ranked rows and whether the result cap cut the list,
    /// with `items: Vec<SearchRow>` and `truncated: bool`.
    /// Why:
    /// the page draws up to five hundred rows and tells the user when more matched.
    Results {
        /// What:
        /// `items: Vec<SearchRow>` holds the ranked rows,
        /// the sibling of a slice `&[SearchRow]`,
        /// which cannot cross the boundary as an owned list.
        /// Why:
        /// the page renders every surviving row,
        /// and the index caps the list before sending it.
        items: Vec<SearchRow>,
        /// What:
        /// `truncated: bool` is whether more matches existed than `items` holds,
        /// the sibling of a count,
        /// which would overstate the list's size.
        /// Why:
        /// the page tells the user when the result limit hid further matches.
        truncated: bool,
    },
}

/// What:
/// `pub struct SharedSearchIndex` is the exported object holding one `SearchIndexParts` with no lock.
/// Why:
/// `SearchIndexParts` already publishes immutable snapshots through one atomic pointer,
/// so this object can answer searches and accept writes from any Kotlin thread as `Send + Sync`,
/// including the JVM cleaner thread that drops its wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SharedSearchIndex { private readonly parts: SearchIndexParts }
/// ```
#[derive(uniffi::Object)]
pub struct SharedSearchIndex {
    /// What:
    /// `parts: SearchIndexParts` is the entire index state behind one atomic snapshot pointer,
    /// the sibling of a guarded whole index such as `RwLock<SearchIndex>`,
    /// which needs a lock.
    /// Why:
    /// the parts type owns publication,
    /// searches and replacements without a concurrency guard,
    /// and this object holds it directly so no lock is kept here.
    parts: SearchIndexParts,
}

/// What:
/// `utf16_ranges` converts character offsets of `text` into UTF-16 code-unit ranges.
/// Why:
/// the matcher reports highlights in Rust `char` offsets,
/// while Kotlin strings and Compose `TextRange` count UTF-16 units;
/// ASCII text needs no prefix table because every character is one unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function utf16Ranges(text: string, ranges: SearchHighlight[]): Utf16Range[] {
///   if (ranges.length === 0) return [];
///   if (/^[\x00-\x7F]*$/.test(text)) return ranges;
///   // prefix[i] = UTF-16 length of text.slice(0, i)
///   return ranges.map((r) => ({ start: prefix[r.start], end: prefix[r.end] }));
/// }
/// ```
fn utf16_ranges(
    text: &str,
    ranges: &[SearchHighlight],
) -> Vec<Utf16Range> {
    // An empty highlight list maps to an empty list without scanning the text.
    if ranges.is_empty() {
        return Vec::new();
    }
    // ASCII characters are each one UTF-16 unit, so the offsets are already equal.
    if text.is_ascii() {
        let mut out: Vec<Utf16Range> = Vec::with_capacity(ranges.len());
        for range in ranges {
            out.push(Utf16Range {
                start: range.start,
                end: range.end,
            });
        }
        return out;
    }
    // Build the prefix table where entry i is the UTF-16 unit count before character i.
    let mut prefix: Vec<i32> = Vec::with_capacity(text.len() + 1);
    let mut units: i32 = 0;
    prefix.push(0);
    for character in text.chars() {
        // `char::len_utf16` reports one or two units, so `unwrap_or(2)` only satisfies the type conversion.
        units += i32::try_from(character.len_utf16()).unwrap_or(2);
        prefix.push(units);
    }
    // Map every character offset through the prefix table, clamping an out-of-range index to the text's end.
    let mut out: Vec<Utf16Range> = Vec::with_capacity(ranges.len());
    for range in ranges {
        // A negative offset clamps to zero, the start table position, like the prototype did.
        let start_index: usize = usize::try_from(range.start).unwrap_or(0);
        // A negative end offset clamps to zero in the same way.
        let end_index: usize = usize::try_from(range.end).unwrap_or(0);
        let start: i32 = prefix.get(start_index).copied().unwrap_or(units);
        let end: i32 = prefix.get(end_index).copied().unwrap_or(units);
        out.push(Utf16Range {
            start,
            end,
        });
    }
    return out;
}

/// What:
/// `answer_of` turns the index's internal `SearchState` into the boundary `SearchAnswer`.
/// Why:
/// the index works in Rust-owned results and character offsets,
/// while Kotlin receives records whose highlight offsets are UTF-16 units and whose positions are `Int?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(state: SearchState): SearchAnswer { /* map state and convert each row */ }
/// ```
pub(crate) fn answer_of(state: SearchState) -> SearchAnswer {
    return match state {
        // The query's empty states and the unavailable state cross unchanged.
        SearchState::EmptyQuery => SearchAnswer::EmptyQuery,
        SearchState::EmptyInventory => SearchAnswer::EmptyInventory,
        SearchState::Unavailable => SearchAnswer::Unavailable,
        // A no-match carries its trimmed query text across.
        SearchState::NoMatch(query) => SearchAnswer::NoMatch {
            query,
        },
        // A results state converts every row's highlights and library position.
        SearchState::Results {
            items,
            truncated,
        } => {
            let mut rows: Vec<SearchRow> = Vec::with_capacity(items.len());
            for item in items {
                // A folder or root track has no parent context and therefore no parent highlights.
                let parent_highlights: Vec<Utf16Range> = match &item.parent_context {
                    Some(parent) => utf16_ranges(parent, &item.parent_highlights),
                    None => Vec::new(),
                };
                // A folder has no library position; a track's position must fit Kotlin's signed Int.
                let index_in_library: Option<i32> = match item.index_in_library {
                    Some(index) => i32::try_from(index).ok(),
                    None => None,
                };
                rows.push(SearchRow {
                    kind: item.kind,
                    name_highlights: utf16_ranges(&item.name, &item.name_highlights),
                    name: item.name,
                    parent_context: item.parent_context,
                    index_in_library,
                    folder_name: item.folder_name,
                    tier: item.tier,
                    parent_highlights,
                });
            }
            SearchAnswer::Results {
                items: rows,
                truncated,
            }
        }
    };
}

/// What:
/// The `#[uniffi::export]` block exposes the shared index object and its methods to Kotlin.
/// Why:
/// UniFFI's JNI backend reads these exported constructors and methods,
/// and each method takes `&self` so the generated Kotlin object can call them through a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class SharedSearchIndex { /* exported methods below */ }
/// ```
#[uniffi::export]
impl SharedSearchIndex {
    /// What:
    /// `new(generation)` builds an empty shared index for library `generation`.
    /// Why:
    /// Kotlin's constructor creates an index before the first library batch arrives,
    /// and UniFFI needs the constructor to return the shared object reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SharedSearchIndex(generation: bigint);
    /// ```
    #[uniffi::constructor]
    pub fn new(generation: u64) -> Arc<Self> {
        return Arc::new(SharedSearchIndex {
            parts: SearchIndexParts::new(generation),
        });
    }

    /// What:
    /// `generation` returns the library number of the loaded snapshot.
    /// Why:
    /// a feeder and the page compare it to tell whether a library was replaced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generation(): bigint { return this.parts.generation(); }
    /// ```
    pub fn generation(&self) -> u64 {
        return self.parts.generation();
    }

    /// What:
    /// `track_count` returns the number of tracks in the loaded snapshot as `u32`.
    /// Why:
    /// Kotlin reads it as `UInt`,
    /// and the index has far fewer tracks than `u32::MAX`,
    /// so the conversion saturates only on an impossible count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trackCount(): number { return this.parts.trackCount(); }
    /// ```
    pub fn track_count(&self) -> u32 {
        let count: usize = self.parts.track_count();
        return u32::try_from(count).unwrap_or(u32::MAX);
    }

    /// What:
    /// `append(expected_generation, paths)` prepares `paths` on the calling thread and publishes one new part,
    /// returning false when the library is no longer `expected_generation`.
    /// Why:
    /// a batch for a replaced library must not land in the new one,
    /// and when another writer appends between this call's snapshot read and its publication the count changed:
    /// like the desktop's path feeder,
    /// this method re-reads the count and retries while the generation is still the same,
    /// so two callers racing on the count both publish in some order and only a stale generation returns false.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// append(expectedGeneration: bigint, paths: string[]): boolean {
    ///   while (true) {
    ///     const [generation, tracks] = this.parts.generationAndTrackCount();
    ///     if (generation !== expectedGeneration) return false;
    ///     const batch = prepareBatch(paths);
    ///     if (this.parts.append(expectedGeneration, tracks, batch)) return true;
    ///   }
    /// }
    /// ```
    pub fn append(
        &self,
        expected_generation: u64,
        paths: Vec<String>,
    ) -> bool {
        loop {
            // Read the generation and track count together from one snapshot, as the desktop feeder does.
            let (current_generation, expected_tracks): (u64, usize) =
                self.parts.generation_and_track_count();
            // A library that was replaced refuses the batch and leaves the new library untouched.
            if current_generation != expected_generation {
                return false;
            }
            // Borrow each owned path as a slice for batch preparation without moving the caller's strings.
            let mut slices: Vec<&str> = Vec::with_capacity(paths.len());
            for path in &paths {
                slices.push(path.as_str());
            }
            // Prepare titles, keys and folders off the published snapshot, on this calling thread.
            let batch: PreparedBatch = prepare_batch(&slices);
            // Publish the part only when the generation and track count still match this snapshot.
            if self
                .parts
                .append(expected_generation, expected_tracks, batch)
            {
                return true;
            }
            // Another writer changed the count or generation first;
            // the loop re-reads the snapshot, returning false only when the generation became stale.
        }
    }

    /// What:
    /// `replace_paths(expected_generation, paths)` swaps every track's display path on immutable parts,
    /// returning false for a stale generation,
    /// another track count or a changed title.
    /// Why:
    /// a scan can shrink the prefix every path shares without changing titles or buckets,
    /// and the parts method refuses the whole swap when any precondition fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replacePaths(expectedGeneration: bigint, paths: string[]): boolean {
    ///   return this.parts.replacePaths(expectedGeneration, paths);
    /// }
    /// ```
    pub fn replace_paths(
        &self,
        expected_generation: u64,
        paths: Vec<String>,
    ) -> bool {
        return self.parts.replace_paths(expected_generation, &paths);
    }

    /// What:
    /// `adopt_library(expected_generation, generation, built)` puts `built`'s tracks in place of the live library
    /// in one swap under `generation`,
    /// returning false unless the live library is still `expected_generation`.
    /// `Arc<SharedSearchIndex>` is the other index as Kotlin holds it.
    /// Why:
    /// Kotlin fills `built` batch by batch,
    /// so no list of all paths crosses at once,
    /// while searches go on answering from the old library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// adoptLibrary(expected: bigint, generation: bigint, built: SharedSearchIndex): boolean {
    ///   return this.parts.replaceLibraryFromPartsOver(expected, generation, built.parts);
    /// }
    /// ```
    pub fn adopt_library(
        &self,
        expected_generation: u64,
        generation: u64,
        built: Arc<SharedSearchIndex>,
    ) -> bool {
        return self.parts.replace_library_from_parts_over(
            expected_generation,
            generation,
            &built.parts,
        );
    }

    /// What:
    /// `prefix_paths(expected_generation, folders)` puts `folders` and a `/` before every display path,
    /// returning false for a stale generation.
    /// Why:
    /// when a scan's shared folder prefix shrinks,
    /// the paths already fed get the folders back without Kotlin listing them all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prefixPaths(expectedGeneration: bigint, folders: string): boolean {
    ///   return this.parts.prefixPaths(expectedGeneration, folders);
    /// }
    /// ```
    pub fn prefix_paths(
        &self,
        expected_generation: u64,
        folders: String,
    ) -> bool {
        return self.parts.prefix_paths(expected_generation, &folders);
    }

    /// What:
    /// `search(query)` answers one query from one loaded snapshot.
    /// Why:
    /// Kotlin calls it on its query worker and receives the converted answer with UTF-16 highlights,
    /// without waiting for a writer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// search(query: string): SearchAnswer { return answerOf(this.parts.search(query)); }
    /// ```
    pub fn search(
        &self,
        query: String,
    ) -> SearchAnswer {
        let state: SearchState = self.parts.search(&query);
        return answer_of(state);
    }

    /// What:
    /// `replace_library(generation, paths)` builds a fresh library beside the live one and publishes it in one swap,
    /// returning false if the generation did not advance or another writer published first.
    /// Why:
    /// a search meanwhile sees the old library whole or the new one whole,
    /// never an empty intermediate state;
    /// a refusal is possible under a concurrent writer and the returned boolean tells Kotlin so it can retry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replaceLibrary(generation: bigint, paths: string[]): boolean {
    ///   return this.parts.replaceLibrary(generation, paths);
    /// }
    /// ```
    pub fn replace_library(
        &self,
        generation: u64,
        paths: Vec<String>,
    ) -> bool {
        // What: Hold one owned snapshot until publication compares its identity again.
        // Why: A delayed Android caller can enter JNI after a caller with a newer number.
        //      Rolling back the index would leave no matching URI table in SearchService.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = this.parts.snapshot.load();
        // if (generation <= read.generation) return false;
        // return this.parts.replaceLibraryFromSnapshot(read, generation, paths);
        // ```
        let read = self.parts.snapshot.load_full();
        if generation <= read.generation {
            return false;
        }
        return self
            .parts
            .replace_library_from_snapshot(&read, generation, &paths);
    }

    /// What:
    /// `clear(generation)` publishes an empty library under `generation`,
    /// returning false when another writer published first.
    /// Why:
    /// a rescan that cannot be expressed as appends starts over under a new library number,
    /// and the returned boolean tells Kotlin whether its publication won.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clear(generation: bigint): boolean { return this.parts.clear(generation); }
    /// ```
    pub fn clear(
        &self,
        generation: u64,
    ) -> bool {
        return self.parts.clear(generation);
    }

    /// What:
    /// `heap_bytes` estimates the memory the loaded snapshot holds as `u64`.
    /// Why:
    /// diagnostics and tests report the index's live memory,
    /// and `u64` crosses the boundary as Kotlin `ULong` without a lossy cast on 64-bit targets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heapBytes(): bigint { return BigInt(this.parts.heapBytes()); }
    /// ```
    pub fn heap_bytes(&self) -> u64 {
        let bytes: usize = self.parts.heap_bytes();
        return u64::try_from(bytes).unwrap_or(u64::MAX);
    }
}

/// What:
/// `search_terms(query)` splits a query into its normalized search terms.
/// Why:
/// `SearchPageModel.kt` calls it to tell an empty query,
/// and the matcher owns the normalization and splitting rule,
/// so the surface exports that same function at module level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function searchTerms(query: string): string[] { return searchTermsImpl(query); }
/// ```
#[uniffi::export]
pub fn search_terms(query: String) -> Vec<String> {
    return crate::search_matcher::search_terms(&query);
}

/// What:
/// `folder_order_keys` receives an owned list of names from Kotlin and returns one key per name in input order.
/// Why:
/// Android can sort a group with one JNI call and keep its own tie rules for labels and folder names.
/// Each key character encodes one byte,
/// so comparing these strings by UTF-16 unit gives the same order as comparing the bytes in Rust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function folderOrderKeys(names: string[]): string[] { return names.map(collationKey); }
/// ```
#[uniffi::export]
pub fn folder_order_keys(names: Vec<String>) -> Vec<String> {
    // What: Map borrowed names through the same key function that ranks Search results.
    // Why: Collecting the keys preserves duplicates and positions without copying the original names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names.map(name => collationKey(name));
    // ```
    return names
        .iter()
        .map(String::as_str)
        .map(crate::folder_rail::collation_key)
        .collect();
}

/// What:
/// `mod tests;` pulls in the UniFFI surface tests from `ffi_tests.rs`.
/// Why:
/// the tests live in a sidecar file so this module stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests live in ffi_tests.rs
/// ```
#[cfg(test)]
#[path = "ffi_tests.rs"]
mod tests;
