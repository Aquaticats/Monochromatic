//! Shared Search core for the desktop and Android music players.
//!
//! The desktop music player's in-memory Search index,
//! matcher,
//! ranking,
//! results and their tests live here once,
//! so the desktop calls this crate and later rounds bind Android to it.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// `pub mod display_path;` joins and sanitizes display paths.
/// Why:
/// the folder grouping and the window's file actions need one rule for one name becoming one path segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as displayPath from "./display_path";
/// ```
pub mod display_path;

/// What:
/// `pub mod folder_index;` groups tracks into folders and their flat track lists.
/// Why:
/// the folder picker and the track list draw one grouping of the library,
/// and the Search oracle reads that same grouping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderIndex from "./folder_index";
/// ```
pub mod folder_index;

/// What:
/// `pub mod folder_rail;` carries the collation key shared with the folder rail.
/// Why:
/// Search orders names by the same key the rail uses,
/// so both call one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderRail from "./folder_rail";
/// ```
pub mod folder_rail;

/// What:
///      `mod root_order_collator_data;` holds the baked collation root-order data and its provider.
/// Why:
///       The root-only collator build turns off `icu_collator`'s compiled data and serves the
///  root order from this crate's own generated data module instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rootOrderCollatorData from "./root_order_collator_data";
/// ```
mod root_order_collator_data;

/// What:
/// `pub mod non_spacing_mark;` carries the non-spacing mark predicate and cluster starts.
/// Why:
/// Search ignores combining marks when it compares text,
/// and the deck cuts labels only between clusters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as nonSpacingMark from "./non_spacing_mark";
/// ```
pub mod non_spacing_mark;

/// What:
/// `pub mod pagination;` carries the root-level folder label shared with pagination.
/// Why:
/// the folder picker and Search name a loose track's virtual folder the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pagination from "./pagination";
/// ```
pub mod pagination;

/// What:
/// `pub mod search_index;` declares the in-memory Search index.
/// Why:
/// a keystroke reads the index's buckets instead of normalizing the whole library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndex from "./search_index";
/// ```
pub mod search_index;

/// What:
/// `pub mod search_index_batch;` prepares a batch of tracks outside the lock.
/// Why:
/// normalization and key extraction must not run under the write lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexBatch from "./search_index_batch";
/// ```
pub mod search_index_batch;

/// What:
/// `pub mod search_index_parts;` holds the library as immutable parts read as snapshots.
/// Why:
/// searches never wait for a writer when a new part is published atomically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexParts from "./search_index_parts";
/// ```
pub mod search_index_parts;

/// What:
/// `pub(crate) mod search_index_parts_answers;` holds one map of one-character answers on each parts snapshot.
/// Why:
/// a one-character search reads the snapshot's answers instead of ranking every part on every keystroke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_answers;

/// What:
/// `pub(crate) mod search_index_parts_creation;` makes the empty parts index with its merge rule.
/// Why:
/// every production index turns tail merging on,
/// and the constructors live apart from the query and append methods so both files stay under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_creation;

/// What:
/// `pub(crate) mod search_index_parts_merging;` merges the trailing small parts of a parts index when they reach a set size.
/// Why:
/// the owner chose tail merging so a large library in small appends keeps a few hundred parts
/// while every search answer and library position stays unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_merging;

/// What:
/// `pub(crate) mod search_index_parts_parallel_scan;` shares a multi-part query's candidate work among threads.
/// Why:
/// the parts scan lives apart from the parts type so both modules stay under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexPartsParallelScan from "./search_index_parts_parallel_scan";
/// ```
pub(crate) mod search_index_parts_parallel_scan;

/// What:
/// `pub(crate) mod search_index_parts_replacement;` adds replacing,
/// clearing and path-swapping to parts.
/// Why:
/// the parts index publishes whole replaced libraries and swapped part paths without a concurrency lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_replacement;

/// What:
/// `pub(crate) mod search_index_parts_installation;` installs a library built on the side into another parts index.
/// Why:
/// the desktop service builds a replaced library beside the live one
/// and publishes its finished parts in one snapshot swap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_installation;

/// What:
/// `pub(crate) mod search_index_parts_path_prefix;` puts leading folders back onto a parts index's paths.
/// What:
/// `mod` pulls in `search_index_parts_path_prefix.rs`;
/// `pub(crate)` keeps the module inside this crate.
/// Why:
/// the Android surface calls it when a scan's shared folder prefix shrinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./search_index_parts_path_prefix";
/// ```
pub(crate) mod search_index_parts_path_prefix;

/// `pub(crate) mod search_index_parts_snapshot_reads;` reads one snapshot's generation and matching display paths.
/// Why:
/// a writer names the generation and track count it expects from one snapshot
/// and the desktop service adopts a streamed library only when every path equals its final list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implementation detail of searchIndexParts
/// ```
pub(crate) mod search_index_parts_snapshot_reads;

/// What:
/// `mod search_counted_work;` pulls in the test-only counters of search and index-build work.
/// Why:
/// the speed test judges counted work rather than time,
/// and released builds must carry neither the counters nor a branch on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only work counters
/// ```
#[cfg(test)]
mod search_counted_work;

/// What:
/// `mod search_broad_query_measurement_tests;` pulls in the ignored step-by-step timing of a search.
/// Why:
/// it is compiled with the tests only,
/// and reads the steps of a search that are visible inside this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the timing is in search_broad_query_measurement_tests.rs
/// ```
#[cfg(test)]
mod search_broad_query_measurement_tests;

/// What:
/// `pub(crate) mod scale_library_tests;` shares the deterministic scale library generator between test modules.
/// Why:
/// the search and path-swap measurements must build the same million generated names from one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture module
/// ```
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../desktop-app/src/scale_library_tests.rs"]
pub(crate) mod scale_library_tests;

/// What:
/// `mod search_speed_tests;` pulls in the automatic speed test that judges counted work.
/// Why:
/// the ordinary suite runs it without timing,
/// and it fails when a keystroke or an index build does superlinear work as the library grows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the speed test is in search_speed_tests.rs
/// ```
#[cfg(test)]
#[path = "search_speed_tests.rs"]
mod search_speed_tests;

/// What:
/// `pub(crate) mod search_index_query_scan;` chooses a query's bucket and tiers its members.
/// Why:
/// the whole index and a snapshot of parts share one matching scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexQueryScan from "./search_index_query_scan";
/// ```
pub(crate) mod search_index_query_scan;

/// What:
/// `pub(crate) mod search_index_storage;` holds the mutable fields an append fills and one part's storage.
/// Why:
/// the whole index and an immutable part share one append implementation and the same track fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexStorage from "./search_index_storage";
/// ```
pub(crate) mod search_index_storage;

/// What:
/// `pub(crate) mod search_index_view;` names the track and result fields that search reads.
/// Why:
/// matching and ranking work on a whole index,
/// one part or a snapshot through these views.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexView from "./search_index_view";
/// ```
pub(crate) mod search_index_view;

/// What:
/// `pub mod search_index_query;` answers a Search query from the index.
/// Why:
/// the query path stays apart from the index storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexQuery from "./search_index_query";
/// ```
pub mod search_index_query;

/// What:
/// `pub mod search_index_rank;` tests relevance tiers and selects the best results.
/// Why:
/// ranking needs integer keys first and string keys only for ties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexRank from "./search_index_rank";
/// ```
pub mod search_index_rank;

/// What:
/// `pub mod search_index_records;` holds folder records and the prepared path replacement.
/// Why:
/// the index and its path swap share one record layout and one folder-name normalization rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexRecords from "./search_index_records";
/// ```
pub mod search_index_records;

/// What:
/// `pub mod search_index_text;` stores normalized titles and paths in arenas.
/// Why:
/// one buffer per list keeps a million names to a few allocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexText from "./search_index_text";
/// ```
pub mod search_index_text;

/// What:
/// `mod search_index_tie_order;` pulls in the order among candidates of one tier and length.
/// Why:
/// the ranking asks it only for the candidates the two integers cannot separate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tieOrder from './search_index_tie_order';
/// ```
pub(crate) mod search_index_tie_order;

/// What:
/// `pub mod search_index_top;` caches the single-character answer.
/// Why:
/// a one-character query matches much of the library,
/// so its answer is kept and merged with later tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchIndexTop from "./search_index_top";
/// ```
pub mod search_index_top;

/// What:
/// `pub mod search_matcher;` carries normalization,
/// query terms,
/// tiers and highlights.
/// Why:
/// Search results and the Search page both need the same matching rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchMatcher from "./search_matcher";
/// ```
pub mod search_matcher;

/// What:
/// `pub(crate) mod search_matcher_term_start;` carries the single rule for where a term may begin.
/// Why:
/// the matcher,
/// the index keys and the tier search must ask the same start rule so they never disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as termStart from "./search_matcher_term_start";
/// ```
pub(crate) mod search_matcher_term_start;

/// What:
/// `pub mod search_results;` carries the ranked results and their page states.
/// Why:
/// the Search page renders these results and their order and limit are fixed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchResults from "./search_results";
/// ```
pub mod search_results;

/// What:
/// `pub mod track;` carries the library track value.
/// Why:
/// folder grouping and the result builder read a track's URI and display path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as track from "./track";
/// ```
pub mod track;

/// What:
/// `pub mod track_entries;` carries the track title helper shared with the track list.
/// Why:
/// the desktop rows and Search show the same title for a track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trackEntries from "./track_entries";
/// ```
pub mod track_entries;

/// What:
/// `pub mod ffi;` is the UniFFI surface behind the `uniffi` feature.
/// Why:
/// the Android app binds its Search calls to the shared index through this module,
/// while the desktop build enables no UniFFI feature and compiles none of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as ffi from "./ffi";
/// ```
#[cfg(feature = "uniffi")]
pub mod ffi;

// What:     `uniffi::setup_scaffolding!()` declares the crate's UniFFI namespace and buffer helpers.
// Why:      the JNI backend reads the namespace and generated scaffolding from this crate's exports,
//           so the macro runs exactly when the surface is compiled.
//
// In TS you'd write (pseudocode):
// ```ts
// // No direct equivalent: the binding generator reads the module's exported metadata instead.
// ```
#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();
