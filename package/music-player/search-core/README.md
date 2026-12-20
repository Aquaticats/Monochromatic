# search-core

Shared Search core for the desktop and Android music players.

The desktop music player used to keep its in-memory Search index,
matcher,
ranking,
results and their tests in `package/music-player/desktop-app`.
This crate is now the single owner of that behavior.
The desktop app depends on it by path.
Its optional `uniffi` feature exports the shared index to Kotlin through UniFFI's JNI backend,
while the desktop build compiles no UniFFI code.

Status:
unapproved and non-final.
The crate holds the desktop's Search code and the UniFFI surface over the immutable parts index;
checks and measurements live in the round's report.

## Public surface

- `search_index::SearchIndex`:
  the append-only index of display paths,
  normalized titles,
  first-character and two-character buckets,
  folder records and the single-character answer cache.
  `prepare_replacement` builds `search_index::PathReplacement` off the lock,
  and `apply_replacement` swaps in the new paths,
  folder table and single-character answer cache,
  keeping titles and buckets.
- `search_index_parts::SearchIndexParts`:
  the same library held as immutable parts behind one atomically swapped snapshot.
  `new(generation)` makes an empty library,
  `append(expected_generation, expected_tracks, PreparedBatch)` publishes one new part only when the library
  is still the expected generation and holds exactly the expected track count,
  `replace_library(generation, paths)` builds a fresh library beside the old one and publishes it in one step,
  `replace_paths(expected_generation, paths)` publishes parts with new display paths and folder tables when
  the generation and count are unchanged and every title is kept,
  `clear(generation)` publishes an empty library under the generation given,
  `replace_library_from_parts(generation, built)` publishes a parts library built on the side under the generation
  given,
  shares its immutable parts and carries its answers over,
  and every writer refuses its change when another writer published first.
  A path swap shares each replaced part's titles and buckets through an `Arc` and copies only paths and folders.
  Each snapshot holds one map of one-character answers beside its parts:
  an append merges answers from the tracks it appends with the map before it in the same compare-and-swap that publishes the part,
  a library replacement or path swap recomputes the answers from its new parts and paths,
  an installation carries the side-built library's answers over,
  and a clear publishes an empty map.
  A one-character search reads the loaded snapshot's answer and ranks no track;
  a losing write leaves its parts and answers unpublished.
  Every index made through `new` merges the trailing parts smaller than the constant merge set size
  when they and the appended batch add up to that size,
  and the measured choice is `MERGE_SET_SIZE` at 10,000 names.
  A merge builds one part whose path and title arenas,
  bucket vectors and folder table have exact capacity,
  keeps the tracks in library order and carries the snapshot's one-character answer map over
  instead of making it again,
  and publishes through one compare-and-swap while readers keep the old snapshot;
  every writer works over merged parts and a losing write leaves no part,
  answer or track behind.
  `search(query)` reads one snapshot and returns the same `SearchState` as a whole `SearchIndex`,
  `generation` and `track_count` read the loaded snapshot,
  `generation_and_track_count()` reads both facts from one snapshot,
  `matching_paths_generation(names)` returns the snapshot's generation when every display path equals `names`,
  and `heap_bytes()` estimates the loaded snapshot's memory including its answers.
  A query of two characters or more scans the parts on several threads when the work of all parts together
  reaches the whole index's threshold,
  sharing the candidate work among the threads by splitting a large part and grouping small parts.
- `ffi::SharedSearchIndex` (feature `uniffi`):
  the exported object holding one `SearchIndexParts` with no concurrency lock.
  `new(generation)`,
  `append(expected_generation, paths)`,
  `replace_paths(expected_generation, paths)`,
  `replace_library(generation, paths)`,
  `clear(generation)`,
  `search(query)`,
  `generation()`,
  `track_count()` and `heap_bytes()` delegate to the parts methods;
  `append` retries a changed track count while the generation is current and returns false only for a stale generation,
  and `replace_library` and `clear` return false when another writer published first.
  `SearchAnswer`,
  `SearchRow` and `Utf16Range` carry the five page states,
  rows and UTF-16 highlight offsets,
  and free `search_terms(query)` returns the normalized query terms.
  Warm-up is not exported yet:
  each parts snapshot holds its one-character answers,
  but that surface exports no warm-up call.
- `search_index_batch::prepare_batch` and `PreparedBatch`:
  the lock-free preparation of a batch of display paths.
- `search_matcher`:
  normalization,
  query terms,
  relevance tiers and highlight ranges.
- `search_results`:
  `SearchResult`,
  `SearchResultKind`,
  `SearchState`,
  the result limit and `search_library`.
  Behind the `testing` feature,
  `search_results::oracle` holds the replaced matcher the parity tests compare with.
- `non_spacing_mark`:
  the `Mn` combining-mark table and `cluster_starts`.
- `folder_rail::collation_key`,
  `pagination::root_level_folder_label`,
  `pagination::letter_key` and `track_entries::track_title_for`:
  the helpers shared with the desktop's folder rail,
  pagination and track rows.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/search-core:<task>`.
