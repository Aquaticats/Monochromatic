//! Measuring program for the two open rules of the parts shape of the shared Search index.
//!
//! What:
//! the crate compiles the repository's own `search-core` source files by path and adds prototype
//! holders for one-character answers and merging;
//! no repository crate file is changed.
//! Why:
//! the owner's record needs measured choices for the first keystroke and for bounding the part count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * as variants from "./variants";
//! export * as merge from "./merge";
//! ```

/// Import the allocation counter used to report live and peak bytes during merges.
pub mod alloc;
/// Import the prototype parts holder values.
pub mod part_holders;
/// Import the prototype parts carrying one-character answers.
pub mod one_character_parts;
/// Import the atomic cache beside a snapshot.
pub mod one_character_cache;
/// Import the support values for the one-character measurements.
pub mod onechar_support;
/// Import the added-part one-character measurement.
pub mod onechar_append;
/// Import the support values for the owner-scale measurement.
pub mod small_support;
/// Import the added-part owner-scale measurement.
pub mod small_after_append;
/// Import the merging choices at owner scale.
pub mod small_merge;
/// Import the prototype holders for one-character answers and their memory accounting.
pub mod variants;
/// Import the memory accounting helpers for prototype values.
pub mod memory;
/// Import the direct part merge and the size-tier rule for bounding the part count.
pub mod merge;
/// Import the tab-separated log helper.
pub mod reporting;
/// Import shared fixtures and helpers for the measurement scenarios.
pub mod helpers;
/// Import the one-character answer measurements.
pub mod measure_onechar;
/// Import the merging measurements.
pub mod measure_merge;
/// Import the owner-scale measurements.
pub mod measure_small;

// The repository's own crate source files, compiled by relative path so no code is copied here.
/// Module `non_spacing_mark` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/non_spacing_mark.rs"]
pub mod non_spacing_mark;
/// Module `folder_rail` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/folder_rail.rs"]
pub mod folder_rail;
/// Module `pagination` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/pagination.rs"]
pub mod pagination;
/// Module `search_matcher` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_matcher.rs"]
pub mod search_matcher;
/// Module `search_results` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_results.rs"]
pub mod search_results;
/// Module `track` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/track.rs"]
pub mod track;
/// Module `track_entries` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/track_entries.rs"]
pub mod track_entries;
/// Module `search_index_batch` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_batch.rs"]
pub mod search_index_batch;
/// Module `search_index_text` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_text.rs"]
pub mod search_index_text;
/// Module `search_index_top` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_top.rs"]
pub mod search_index_top;
/// Module `search_index_rank` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_rank.rs"]
pub mod search_index_rank;
/// Module `search_index_records` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_records.rs"]
pub mod search_index_records;
/// Module `search_index_query_scan` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_query_scan.rs"]
pub mod search_index_query_scan;
/// Module `search_index_storage` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_storage.rs"]
pub mod search_index_storage;
/// Module `search_index_view` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_view.rs"]
pub mod search_index_view;
/// Module `search_index_query` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_query.rs"]
pub mod search_index_query;
/// Module `search_index` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index.rs"]
pub mod search_index;
/// Module `search_index_parts` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/search-core/src/search_index_parts.rs"]
pub mod search_index_parts;
/// Module `scale_library_tests` compiled from the repository crate by path.
#[path = "../../../../../package/music-player/desktop-app/src/scale_library_tests.rs"]
pub mod scale_library_tests;
