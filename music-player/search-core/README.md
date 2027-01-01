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
- `ffi::SharedSearchIndex` (feature `uniffi`) holds one `SearchIndexParts` with no concurrency lock.
  Android's service numbers its libraries in the order they are asked for,
  fills a second `SharedSearchIndex` batch by batch
  and swaps it in with `adopt_library(expected_generation, generation, built)`,
  only over the number it read and only under a higher number,
  so the index stays aligned with the list the app feeds it from.
  `prefix_paths(expected_generation, folders)` puts folders back before every display path,
  for a scan whose shared folder prefix shrank.
  `new(generation)`,
  `append(expected_generation, paths)`,
  `replace_paths(expected_generation, paths)`,
  `replace_library(generation, paths)`,
  `adopt_library`,
  `prefix_paths`,
  `clear(generation)`,
  `search(query)`,
  `generation()`,
  `track_count()` and `heap_bytes()` delegate to the parts methods;
  `append` retries a changed track count while the generation is current and returns false only for a stale generation,
  and `replace_library` and `clear` return false when another writer published first.
  `replace_library` also refuses a generation at or below the live one.
  `SearchAnswer`,
  `SearchRow` and `Utf16Range` carry the five page states,
  rows and UTF-16 highlight offsets,
  and free `search_terms(query)` returns the normalized query terms.
  Android passes the names of a group to `ffi::folder_order_keys` in one call.
  Each position receives the same key as `folder_rail::collation_key` gives Search.
  A character encodes one byte of the key,
  so Kotlin can compare the keys as strings.
  Warm-up is not exported:
  each parts snapshot holds its one-character answers,
  and no warm-up call exists.
- `search_index_batch::prepare_batch` and `PreparedBatch`:
  the lock-free preparation of a batch of display paths.
- `search_matcher`:
  normalization,
  query terms,
  the rule for where a term may begin (after any character that is no letter,
  no digit and no mark,
  while an apostrophe or single quote (`'`,
  `‘`,
  `’` or `ʼ`) belongs to the word before it only when a letter,
  a digit or a mark stands right before it,
  and anywhere in a run of Chinese,
  Japanese or Korean characters,
  while a Korean match stays at a syllable start),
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

## Speed test

`src/search_speed_tests.rs` runs in the ordinary suite and fails when counted work grows faster than the library.
It follows D184 in `package/music-player/design/decisions.md`:
a time decides nothing in ordinary tests,
so the test judges counts that are the same on every machine,
not milliseconds.
The counts are normalized titles tested,
postings recorded or copied,
and text entries copied,
all behind `#[cfg(test)]` in `src/search_counted_work.rs`,
so a released build carries no counter and no branch on one.

The test judges three operations a person waits for:

- building the index of a library in the desktop scan stream's 5,000-name batches,
  including batch preparation,
  part appends,
  tail merges and the held one-character answers:
  postings recorded,
  text entries copied and titles ranked for held answers must grow linearly;
- a broad one-character keystroke on a fresh whole index,
  whose first search ranks the character's whole bucket before its answer is kept:
  titles tested must grow linearly,
  and a second identical search must test no title at all,
  while a one-character keystroke on the parts index both apps search reads its held answer and ranks no track;
- a narrow several-character keystroke on the parts index,
  taken from a generated title:
  titles tested must grow linearly.

The two libraries come from `scale_library_tests::build_library`
at the owner's 4,100 tracks and four times that,
16,400 tracks.
Four times the tracks makes one pass land near four and work for every pair of entries near sixteen,
so a limit of eight separates them without relying on the machine's load.
Growth does not see work that is many times too large at both sizes,
so a keystroke may also test no more titles than the library has tracks.
The test prints its counts at both sizes,
and a slowdown that repeats work per entry turns it red.

## Memory for names with Chinese, Japanese or Korean characters

`tests/million_track_index_bytes_half_japanese.rs` counts `SearchIndexParts::heap_bytes`
after `replace_library` for one million invented names,
every second one Japanese.
Run it before and after a change to how those runs are keyed or stored,
never on every push,
since it builds a million names:

```sh
# package/music-player/search-core
cargo nextest run --release --locked --offline \
  --test million_track_index_bytes_half_japanese \
  --run-ignored only --no-capture
```

Before D197 added a key at each character inside a Chinese,
Japanese or Korean run,
the index took 133,983,814 bytes for that library,
133 bytes a track.
After the change it took 166,901,306 bytes,
166 bytes a track.
The difference covers the extra first-character and two-character keys and the one-character answers held for them.

## Root-order collation data

`folder_rail::collation_key` writes ICU4X's root-order primary sort key from the baked data in
`src/root_order_collator_data/`,
with `icu_collator`'s bundled compiled data turned off.
The module holds the collator's root files,
its empty tailoring provider macro and the normalizer's NFD files,
wrapped by `RootOrderCollatorData` in `mod.rs` and the generated macros in `generated_data.rs.data`.
The root order's tailoring data is omitted because the root metadata is not tailored;
the empty macro returns `IdentifierNotFound`.
The committed collator and normalizer files are `icu4x-datagen` 2.4.0 output for CLDR 49.0.0
and Unicode's ICU export `release-79.1rc`,
run with `--pretty` and the `--und` locale,
with the tailoring file replaced by the empty macro described below.

### Making the files again with icu4x-datagen

`icu4x-datagen` 2.4.0 generates the data set.
It downloads Unicode's CLDR release from `github.com` and ICU's export data from GitHub's release host,
so it needs a network connection that allows both.

```sh
# package/music-player/search-core
icu4x-datagen --format baked --pretty --locales '@und' --markers CollationRootV1 CollationTailoringV1 CollationDiacriticsV1 CollationJamoV1 CollationMetadataV1 CollationReorderingV1 CollationSpecialPrimariesV1 NormalizerNfcV1 NormalizerNfdDataV1 NormalizerNfdSupplementV1 NormalizerNfdTablesV1 NormalizerNfkdDataV1 NormalizerNfkdTablesV1 NormalizerUts46DataV1 LocaleLikelySubtagsLanguageV1 LocaleParentsV1 --out target/root-order-data
```

After generation,
copy the six `collation_*` root files and the two `normalizer_nfd_*` files into `src/root_order_collator_data/`,
replace `collation_tailoring_v1.rs.data` with the empty macro in
`doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/measuring-program/empty-collation-tailoring.rs.data`,
and refresh `generated_data.rs.data` from datagen's `mod.rs` while keeping `mod.rs`'s
`RootOrderCollatorData` provider and `icu` re-exports.
The empty tailoring macro is kept because the root metadata is not tailored and the root collator
never loads the generated `und` script tailoring,
which would otherwise add about 1.5 MB.

### Making the files again offline

The local Cargo registry carries the published `icu_collator_data` 2.4.0 and
`icu_normalizer_data` 2.4.0 crates once the crate's dependencies are fetched.
This command copies their six collator root files,
their two normalizer NFD files and the empty tailoring macro into the module:

```sh
# package/music-player/search-core
python3 scripts/assemble-root-data-from-registry.py
```

The script takes `--cargo-registry-src` and `--out` when the registry is elsewhere or the files go
to another directory.
It overwrites the data files and leaves the `mod.rs` and `generated_data.rs.data` wrappers in place.
The published crate files include every locale's entries in the diacritics,
metadata and reordering files,
while the datagen `@und` output holds only the `und` entries;
both hold the same root-order data the collator loads.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/search-core:<task>`.
