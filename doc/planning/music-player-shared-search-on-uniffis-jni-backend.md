# Shared Search on UniFFI's JNI backend plan

The desktop and Android now share Search.
Steps 1 to 7 and the folder ordering follow-up are implemented.
The [Pixel 6 check](#8-verify-on-the-device) passed on the minified arm64 build.
The verification record in step 9 covers the merged code,
the emulator and the scope of the remaining checks.
This document records the order of work and the owner decisions of
[owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
the state in [the shared Search handover](../handover/music-player-shared-search-on-uniffis-jni-backend.md),
and the measurements in
[prototype results of 2026-12-20](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md).
Paths are repository-relative.
The design is `package/music-player/PROPOSAL.shared-core.md`,
which covers this implementation and the proposed engine work.

## What the project decided

- The binding is UniFFI's JNI backend (`uniffi-bindgen-kotlin-jni`),
  as the owner's plan says
  ([what the plan rests on](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#what-the-plan-rests-on)).
- Every step of the plan is built,
  and no step waits for the peak-cache work
  ([how far the work goes](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#how-far-the-work-goes)).
  The owner also answered that the peak-cache work is already merged to `main`
  ([where the peak-cache work stands](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#where-the-peak-cache-work-stands)).
- Generated Kotlin stays unchanged.
  [The fork and ordering decisions][order] selected `Aquaticat/uniffi-rs`,
  shared matching tables and ICU4X root order for Search and the folder picker.
  Note 2026-12-27:
  the loader setting merged upstream as `2e66b4d8e031` (pull request 3130),
  so `rust-catalog.toml` now pins the newest `mozilla/uniffi-rs` main revision.
  [The loader record][loader] includes the reproduction and upstream verification.
- The `#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]`
  on the generated scaffolding module is approved.
  The allow covers one module that holds only `include!`d generated code,
  with its reason and a note beside it
  ([the lint allow on the generated scaffolding](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#the-lint-allow-on-the-generated-scaffolding)).

## Implementation choices

- **Threads stay in each app.**
  The proposal is that the index and the matching move into `package/music-player/search-core`,
  while the desktop keeps `search_service.rs` and its workers,
  Android keeps `SearchService.kt` and its query worker,
  and both call the shared index.
  The prototype found no reason to share the threads too;
  its measurements cover the index through the boundary,
  not a shared thread pool
  ([prototype results, Append](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#append-one-million-paths),
  [Search](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#search-500-rows-one-million-tracks)).
- **Boundary shape:**
  the proposal is `append(generation, List<String>)` and typed result records.
  Packed variants were measured and culled for append:
  none of B,
  D and E beats A end to end
  ([Append](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#append-one-million-paths)).
  For results,
  packing would save about 0.3 to 0.6 ms of a 2 to 8 ms search on the host JVM,
  at the cost of a hand-written decoder
  ([Search](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#search-500-rows-one-million-tracks)).
  Keep the typed records unless the device timing in step 8 says otherwise.
- The [shape decision][shape-answers] drops triple buckets after measurements on the real library.
- **Vendoring:**
  the proposal is none.
  The JNI runtime uses `jni-sys` `0.4.1`,
  the same version `jni` `0.22.5` already pulls in,
  and the vendored `jni` copy is gone since `ab3a93b3`.

## What remains open

UniFFI [merged the loader setting](https://github.com/mozilla/uniffi-rs/pull/3130#event-40151262931).
Keep the fork pin until a published release contains it.
The [handover](../handover/music-player-shared-search-on-uniffis-jni-backend.md) tracks the fork pin.

[loader]: ../troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md
[order]: ../decision/owner-answers-of-2026-12-20-the-order-of-names-the-rail-matching-text-and-the-uniffi-fork.md
[parts]: ../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-one-character-answers-and-merging.md

## Order, and the cache work

Steps 1 to 6 may be built in order.
Steps 1,
2 and 4 are serial,
because they share the crate,
the catalog and the tables `file-enforcer` generates.
The peak-cache work in `package/music-player/truepeak-core` is already merged to `main`,
so steps 4 onward do not wait for it.

## 1. `search-core`: the desktop's Search, moved

Create `package/music-player/search-core/` as crate `search-core`,
version `0.1.0`,
edition 2024,
set up like `package/music-player/truepeak-core`:
its own empty `[workspace]` table,
the same `[lints.clippy]` block,
`publish = false`,
`license = "LGPL-3.0-or-later"`,
`LICENSES`,
`README.md`,
and a `BUILD` like `truepeak-core`'s
(`build`,
`build.debug`,
`build.default`,
`lint`,
`lint.clippy`,
`format.clippy`,
`test`,
`test.debug`).

Move these files from `package/music-player/desktop-app/src/`
into `package/music-player/search-core/src/` with their tests:

- `search_index.rs`,
  `search_index_batch.rs`,
  `search_index_query.rs`,
  `search_index_rank.rs`,
  `search_index_text.rs`,
  `search_index_top.rs`,
  with `search_index_tests.rs`.
- `search_matcher.rs`,
  with `search_matcher_tests.rs`.
- `search_results.rs`,
  with `search_results_tests.rs`,
  `search_results_order_tests.rs`,
  `search_results_oracle.rs`.
- `non_spacing_mark.rs`,
  with `non_spacing_mark_tests.rs`.

Move three small helpers into the crate and have the desktop modules call the crate's versions,
so each exists once:

- `collation_key` from `package/music-player/desktop-app/src/folder_rail.rs`.
- `root_level_folder_label` with its `letter_key` from `package/music-player/desktop-app/src/pagination.rs`.
- `track_title_for` with `file_name_of` from `package/music-player/desktop-app/src/track_entries.rs`.

`non_spacing_mark` is also used by `package/music-player/desktop-app/src/ui_deck_labels.rs`;
that module imports from the crate.

The oracle parity tests (`search_index_tests.rs` against `search_results_oracle.rs`)
also use the desktop's `folder_index.rs` and `display_path.rs`.
Keep one copy:
prefer keeping the parity tests in `desktop-app`
and reaching the crate through a `testing` feature that makes `search_with` public.
`folder_index.rs` and `display_path.rs` stay in `desktop-app`.
`search_scale_tests.rs` uses `scale_library_tests.rs`;
leave both in `desktop-app`,
calling the crate.

Add Android's path swap to the index:
`prepare_replacement` and `apply_replacement`,
with the batch helper,
as the prototype has them.
Titles and buckets stay;
paths,
the folder table and the single-character cache are replaced.

Desktop changes:

- Add `search-core = { path = "../search-core", version = "=0.1.0" }` to `package/music-player/desktop-app/Cargo.toml`.
- Remove the `mod search_*` declarations in `package/music-player/desktop-app/src/lib.rs` for moved files.
- Have `search_service.rs`,
  `search_worker.rs`,
  `search_feed.rs`,
  `search_stream.rs`,
  `search_page_model.rs` and `ui_search*.rs` import from the crate.
- Desktop does not enable the `uniffi` feature,
  so it compiles no UniFFI code.

Repository wiring for the second shared crate:

- Add `package/music-player/search-core` to the `cargo-dylint` only directories in `file-enforcer.config.jsonc`,
  because the moved `search_index_query.rs` carries a `dylint_lib` suppression.
  Run `pants --no-pantsd export-codegen //:sync.files` so the generated manifest table adds the cfg.
- Add `../search-core` to the container sibling mounts in `package/music-player/desktop-app/BUILD`,
  and add the `../search-core` entries to its `workspace_invalidation_sources` wherever `../truepeak-core` appears.
- Add `package/music-player/search-core/**` to `workspace_sources_package_music-player_desktop-app` in the root `BUILD`.
- Add the crate's `build`,
  `test` and `lint` targets to the root `BUILD`'s `build`,
  `test.packages` and `_lint_step_0` lists,
  which name every package's targets by hand:
  a crate missing from them is passed by when `//:build`,
  `//:test` and `//:lint` run.
- Add `package/music-player/search-core/` to `PLAYER_LIBRARIES` in
  `package/monorepo-task/core-exec/src/music-player-release-selection.ts`.
- Add `search_core*`,
  `search-core*` and `libsearch_core*` to the artifact patterns beside `truepeak_core*` in
  `package/monorepo-task/core-exec/src/music-player-desktop-action-cache.ts`
  and `package/monorepo-task/core-exec/src/music-player-windows-tests-action-launch-prune.ts`.

Check step 1 is done:

- `pants --no-pantsd export-codegen //package/music-player/search-core:test` passes;
  its nextest run covers the moved tests including parity against the replaced matcher.
- `pants --no-pantsd export-codegen //package/music-player/search-core:lint.clippy` passes.
- `pants --no-pantsd run //package/music-player/desktop-app:test` passes.
  Its forced-container task `:test.container` builds in a container that mounts sibling crates,
  so it is the check that `../search-core` is found;
  a local `cargo test` proves nothing about that.
- `pants --no-pantsd export-codegen //package/music-player/desktop-app:lint.clippy` passes.
- `pants --no-pantsd export-codegen //package/monorepo-task/core-exec:test` passes after the pattern changes.
- `pants --no-pantsd export-codegen //:check.files` passes.
- Search behaves the same in the desktop app.

## 2. `search-core`: the UniFFI surface (feature `uniffi`)

Port the prototype's `ffi.rs` into the repository's style,
behind `#[cfg(feature = "uniffi")]`,
with `uniffi::setup_scaffolding!()` in `lib.rs` under the same feature.

The surface shares the index between threads with no concurrency lock.
The outside prototype held the index behind a read-write lock and two mutexes,
and the project uses as few concurrency locks as possible,
preferably none
([owner answers of 2026-12-20, "Concurrency locks"](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#concurrency-locks)).
The owner chose the shape on 2026-12-20:
immutable parts,
whose list is published atomically and read as a snapshot by a search
([the answers on the shape][shape-answers]).
The shape is built in `search-core` first,
the desktop's service moves onto it in a round of its own,
and only then does this step bind Android to it.
Each snapshot holds its one-character answers.
The [merging decision][parts] combines trailing small parts.
The crate merges them once they reach 10,000 names.

[shape-answers]: ../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-shape-the-desktop-and-triple-buckets.md

Exported surface:

- `SharedSearchIndex::new(generation)`,
  Kotlin constructor:
  an empty index.
- `append(expected_generation, paths: Vec<String>) -> bool`,
  Kotlin `append(ULong, List<String>)`:
  prepares the batch on the calling thread,
  pushes it into the index,
  and returns false for a stale generation.
- `replace_library(generation, paths)`:
  builds a new index beside the old one and swaps it in,
  so a search meanwhile sees the old library,
  not an empty one.
- `replace_paths(expected_generation, paths) -> bool`:
  the path swap from step 1;
  false for a stale generation,
  another count or a changed title.
- `search(query) -> SearchAnswer`,
  Kotlin sealed class:
  the five states;
  `Results` holds up to 500 `SearchRow`s.
- `folder_order_keys(names)` returns the ICU4X sort keys for a group in input order.
- `clear(generation)`,
  `generation()`,
  `track_count()`,
  `heap_bytes()`.
- `search_terms(query) -> Vec<String>` as a function:
  `SearchPageModel.kt` uses it to tell an empty query.

`SearchRow` carries `kind` (`SearchResultKind`,
whose derive is `#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]` in `search_results.rs`),
`name`,
`parent_context`,
`index_in_library`,
`folder_name`,
`tier`,
and highlights as UTF-16 offsets (`Utf16Range`),
converted from the matcher's character offsets at the boundary.
Make `index_in_library` an `Option<i32>` so Kotlin sees `Int?` as today;
the prototype used `u32`.
Leave out the prototype's benchmark-only members:
`append_utf8*`,
`append_utf16`,
`repeat_last*`,
`search_packed` and `PackedAnswer`.

Create `package/music-player/search-core/uniffi.toml`:

```toml
# package/music-player/search-core/uniffi.toml
[bindings.kotlin]
package_name = "dev.monochromatic.musicplayer.search"
android = true
java_8_compatible = true
loader_function = "dev.monochromatic.musicplayer.loadPlayerLibrary"
```

`java_8_compatible` is required at minSdk 26.
Without it the generated code uses `java.lang.ref.Cleaner` (API 33).
It also uses `Reference.reachabilityFence` (API 28).

The catalog pins the runtime and generators to the same fork revision.
The trust check accepted the dependencies without an exclusion.

Record the UniFFI findings from this surface work in their own files under `doc/troubleshooting/`:

- An object method taking `&[u8]` generates Kotlin that does not compile in 0.33.0;
  upstream fixed it at `9f5a6195` after the release,
  and zero-copy `&[u8]` was no faster end to end,
  so Search does not use it.
- Numeric vectors cross as boxed Kotlin lists (`Vec<u16>`,
  `Vec<u32>` and the like);
  Search sends `List<String>`,
  and a later surface that needs a large numeric array can send `Vec<u8>`.

Check step 2 is done:

- `pants --no-pantsd export-codegen //package/music-player/search-core:test` passes;
  its nextest run uses `--all-features`,
  so it runs the ported `ffi.rs` tests under the `uniffi` feature.
- `pants --no-pantsd export-codegen //package/music-player/search-core:lint.clippy` passes with all features.
- `pants --no-pantsd run //package/music-player/desktop-app:test` passes without the `uniffi` feature.
- `pants --no-pantsd export-codegen //:check.files` passes after the catalog change.

Android's `replaceLibrary` also refuses an equal or older library number.
It compares that number against the very snapshot used in the final atomic swap.
The general Rust index accepts unordered identifiers.
`append` retries a changed track count while the generation is current.

## 3. The Kotlin generator binary

Create the standalone crate `package/music-player/android-app/uniffi-bindgen/` with its own empty `[workspace]`,
one `main` that calls `uniffi_bindgen_kotlin_jni::main()`,
a `README.md`,
`LICENSES`,
a `license` field and a `BUILD` like `truepeak-core`'s.

This step landed on `main` on 2026-12-20 as the crate `musicplayer-kotlin-bindgen`,
with its `build` and `lint` targets in the root `BUILD`'s lists.
The catalog's release-age and trust checks accepted `uniffi-bindgen-kotlin-jni` 0.33.0 and every crate it pulls in;
only that entry is in the catalog so far,
and the runtime's and `uniffi`'s entries come with the steps that use them.
The crate has no test of its own,
so step 5's generation is its first check inside the repository.

Catalog changes:

- Add `uniffi-bindgen-kotlin-jni = "=0.33.0"` and
  `uniffi-bindgen-kotlin-jni-runtime = "=0.33.0"` to `[catalogs.pinned]` in `rust-catalog.toml`,
  and select the pinned catalog.
- The generator,
  the runtime and `uniffi` must always sit on one version or one fork revision.
  When a fork fix is needed,
  the three entries move to one `git` and `rev` together;
  Cargo takes UniFFI's internal crates from that revision without a `[patch]` table,
  and `search-core`,
  `android-app/rust` and the generator binary all take the entries from the catalog.
  Return to crates.io exact pins when a release contains every fix the project uses.

Check step 3 is done:

- `pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:build` builds the one binary.
- `pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:lint.clippy` passes.
- `pants --no-pantsd export-codegen //:check.files` passes.
- If the catalog's `no-downgrade` trust policy refuses either generator crate's single release,
  the owner has approved a `trustPolicyExclude` entry before the catalog entry lands.

## 4. `android-app/rust`: the JNI scaffolding

Changes:

- In `package/music-player/android-app/rust/Cargo.toml`,
  add `search-core = { path = "../../search-core", features = ["uniffi"], version = "=0.1.0" }`
  and `uniffi-bindgen-kotlin-jni-runtime = { workspace = true }` under `[dependencies]`
  for all targets,
  because the host build feeds the Robolectric tests,
  and add `uniffi-bindgen-kotlin-jni = { workspace = true }` under `[build-dependencies]`.
- In `package/music-player/android-app/rust/build.rs`,
  call `uniffi_bindgen_kotlin_jni::generate_scaffolding()` for every target;
  the `liblog` link stays Android-only.
- In `package/music-player/android-app/rust/src/lib.rs`,
  include the generated scaffolding in the approved allowed module:

```rust monochromatic-lint-skip-rustdoc
// package/music-player/android-app/rust/src/lib.rs
#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
mod uniffi_scaffolding {
    include!(concat!(env!("OUT_DIR"), "/uniffi_bindgen_kotlin_jni.uniffi.rs"));
}
```

The generated code trips edition 2024's `unsafe_op_in_unsafe_fn` 37 times,
and the clippy task runs with `--deny warnings`.
Add the repository's dylint suppressions to the same module if its lints flag generated code;
that was not run in the prototype.
- The 37 hand-written `Java_` exports stay as they are.
- `package/music-player/android-app/rust/about.toml` needs no change:
  UniFFI's crates are MPL-2.0,
  already accepted,
  and every other new dependency is MIT,
  Apache-2.0,
  Zlib or Unicode-3.0.
- Add `../search-core/src`,
  `../search-core/Cargo.toml` and `../search-core/uniffi.toml`
  as inputs of `buildHeadingHost` in `package/music-player/android-app/app/build.gradle.kts`
  and of the cargo-ndk build in `package/music-player/android-app/BUILD`.
- Add the `search_core*`,
  `search-core*` and `libsearch_core*` patterns to the Android native cache pruning in
  `.github/workflows/music-player-release.yml` beside `truepeak_core*`.

Record the `unsafe_op_in_unsafe_fn` scaffolding gap in its own file under `doc/troubleshooting/`.

Check step 4 is done:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build.native` builds both ABIs.
- `pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` passes.
- `nm -D` on the built library lists the
  `Java_dev_monochromatic_musicplayer_search_uniffi_Scaffolding_*` symbols next to today's exports.
- `pants --no-pantsd export-codegen //package/music-player/android-app:build` assembles the debug APK.
- `pants --no-pantsd export-codegen //:check.files` passes.

## 5. Gradle: generate the Kotlin

Add a Gradle task,
for example `generateUniffiKotlin`,
that runs the step 3 binary from `package/music-player/android-app/rust`:

```sh
# run from package/music-player/android-app/rust
cargo run --locked --release --manifest-path ../uniffi-bindgen/Cargo.toml -- \
  bindings src:musicplayer-native <build>/generated/uniffi/kotlin
```

- Inputs:
  `package/music-player/android-app/rust/src`,
  `package/music-player/android-app/rust/Cargo.toml`,
  `package/music-player/android-app/rust/Cargo.lock`,
  `package/music-player/android-app/rust/build.rs`,
  `package/music-player/search-core/src`,
  `package/music-player/search-core/Cargo.toml`,
  `package/music-player/search-core/uniffi.toml`.
  Output:
  the generated directory,
  registered with
  `androidComponents { onVariants { it.sources.kotlin?.addGeneratedSourceDirectory(task, Task::outputDir) } }`.
- The generated Kotlin is never rewritten.
  Do not add the outside plan's step that replaces `System.loadLibrary("musicplayer_native")`
  with a call to `loadPlayerLibrary()`.
- The [Robolectric test][loader] reproduced the extra by-name load.
  The fork now selects the app's loader in `uniffi.toml`.
- The generated code must never be older than the library:
  UniFFI's checksum check is off for source-parsed bindings,
  so a stale binding fails at run time,
  not at load.
  Generating in the same build from the same inputs covers it.

Record the library-loading gap and the source-parsed binding checksum limit in their own files under
`doc/troubleshooting/`.

Check step 5 is done:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build`
  compiles the generated Kotlin and assembles the debug APK.
- Run `./gradlew :app:testDebugUnitTest --no-daemon --console=plain` from `package/music-player/android-app`.
  `SharedSearchBindingsHostTest` constructs the generated index and searches the host library.
  The Pants `test.unit` task only checks the TypeScript runner.
- The bindings generated with the app's settings compile and run on the host JVM.
  They use no `java.lang.ref.Cleaner` and no `reachabilityFence`
  ([prototype results, Correctness](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#correctness)).

## 6. R8 keep rules

The [production rules](../../package/music-player/android-app/app/proguard-rules.pro)
keep native methods and generated classes,
including the Kotlin lift functions Rust looks up by name.
The [release comparison](../troubleshooting/uniffi-jni-bindings-ship-no-r8-keep-rules.md)
found that preserving names alone still allowed R8 to remove unused entry points.
The minified app must answer a query after installation.

## 7. Kotlin: Android switches to the shared index

[The Android service](../../package/music-player/android-app/README.md#shared-search-and-folder-order)
uses `SharedSearchIndex`.
The Kotlin matcher,
index,
ASCII shortcut and warming loop are gone.
The service keeps its query worker,
refresh queue and URI table.
A stale append or path replacement fails.
Changed titles require rebuilding the library.
A competing library replacement retries with a fresh generation.
`SearchPageModel.kt` uses the generated `searchTerms`.
The crate reports highlights in UTF-16 units.

`FolderRail.kt` and `FolderIndex.kt` use the shared sort keys.
A tie preserves the rail's first-seen order and breaks by code point for a folder or subfolder.
Root-level labels still follow Android's picker rule,
so `Émilie` remains under `E`.
The [matching study](music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md)
covers the changes from using the crate's Unicode tables.

## 8. Verify on the device

### Pixel 6 on 2026-12-20T20:22:33-05:00

Codex built and tested the release after the owner connected the phone.
The phone ran Android 17 (API 37) on arm64,
with 4,096-byte pages,
dark mode and a font scale of 1.5.
No owner acceptance of the results is recorded.

The [individual observations](music-player-shared-search-on-uniffis-jni-backend/pixel-6-search-timings-2026-12-20.csv)
contain test inputs,
counts and timings.
For the real library,
both versions indexed 4,561 tracks from 4,564 MediaStore audio rows.
Each recorded hit showed 11 to 13 visible track or folder rows.
The deliberate miss showed the no-results state.
These checks cover visible outcomes and service latency,
not equality of every ranked row or time to the last painted frame.

### Builds and isolation

The Kotlin control was `322cfc7d435`,
the parent of the Android Search switch.
The shared build used `b1a44b0f33e` on `main`.
The main release came from `pants --no-pantsd export-codegen //package/music-player/android-app:build.release`.
The control used `build.native` from its own worktree.
A disposable Gradle init script set a separate output folder and release application ID suffix for each
`:app:assembleRelease` run.
Both test packages used the local debug signing key with release optimization and R8 enabled.
Neither was debuggable.
The shared test APK contained the same native library byte for byte as the ordinary arm64 release.
Both test APKs and the ordinary release passed `zipalign -c -P 16 -v 4`.
`readelf --wide --program-headers` showed `0x4000` alignment for every native load segment.
This phone exercised 4 KB pages.
The Fold run in step 9 exercised 16 KB pages.

The test apps could read audio on the current Android user only.
No notification permission was granted.
A separately signed test package using the same debug certificate drove each isolated app through Android
instrumentation.
The runner and both test apps were removed.
The original player retained version 0.1.20,
its update timestamp and its audio and notification grants.
MediaStore still reported 4,564 audio rows.

### Timing method and limits

The runner opened Search and set its editable field through Android's accessibility action.
The first misses during discovery still had `complete=false` even with 4,561 tracks.
Waiting for the first completed no-results screen excluded partial scans.
Each measured field change had its own non-refresh `MusicPlayerSearch` answer with `complete=true`,
`known=4561` and a following screen check.
The shared build logged `search service uses the shared index`.
The control did not.

The blocks ran Kotlin,
shared,
shared,
Kotlin.
Each used a fresh process with the same sequence repeated three times.
The queries were `k`,
`ka`,
`the` and the miss `qxzxqvzz`,
each followed by the control `a` in that build.
All 96 samples include `SearchAnswer.elapsedMillis` and visible row counts.
The CSV's `next_control_ms` is the time of the immediately following `a` query.
Each ratio here is a query time divided by that paired control.
Ratios are summarized by their median and range.

- `k` had a median of 71.74 ms in Kotlin and 43.43 ms shared.
  The block medians were 84.10 and 57.65 ms in Kotlin,
  48.28 and 38.57 ms shared.
  The ratios were 2.27 (1.33 to 3.77) and 1.46 (1.09 to 2.96).
- `ka` had a median of 17.07 ms in Kotlin and 14.30 ms shared.
  The block medians were 28.31 and 17.01 ms in Kotlin,
  13.81 and 14.78 ms shared.
  The ratios were 0.42 (0.25 to 1.03) and 0.44 (0.38 to 0.66).
- `the` had a median of 52.25 ms in Kotlin and 34.19 ms shared.
  The block medians were 53.26 and 51.92 ms in Kotlin,
  32.93 and 35.45 ms shared.
  The ratios were 1.38 (0.63 to 1.51) and 1.17 (1.07 to 3.19).
- The miss had a median of 0.297 ms in Kotlin and 0.099 ms shared.
  The ratios were 0.0071 (0.0061 to 0.0101) and 0.0034 (0.0023 to 0.0049).
- The control itself varied from 21.35 to 113.49 ms in Kotlin (median 37.96 ms)
  and 23.63 to 38.64 ms shared (median 29.71 ms).

The observed medians favor the shared build.
Only the miss separated the full ranges of paired ratios.
The control exercises each build's own search code and can change with the implementation.
The background peak sweep could overlap a query.
These measurements do not establish a general speedup or isolate the cost of crossing JNI.

The [cache run](music-player-peak-cache-repo-plan.md#pixel-6-cache-checks) used disposable tracks.

## 9. Documentation and verification on 2026-12-20T19:18:06-05:00

The [Android binding decision](../decision/music-player-android-port.md#the-kotlin-to-rust-binding-is-uniffis-jni-backend)
and [shared-core proposal](../../package/music-player/PROPOSAL.shared-core.md) describe the JNI boundary.
Claude's implementation rounds supplied the generator,
root order,
R8 rules and Android service.
Codex integrated them,
added picker keys and the delayed replacement regression test,
and checked the result.
No owner acceptance of the implementation is recorded.

- `search-core:test` passed 195 tests with 6 skipped.
  A delayed replacement first failed at `the delayed writer must retry`.
  Enforcing increasing numbers for all Rust callers failed
  `concurrent_searches_see_only_snapshots_whose_answers_match_their_parts`.
  Restricting that condition to the Android surface passed both cases.
  The crate's `lint.clippy` passed.
- The desktop run passed 1,680 tests with 2 skipped and `truepeak-core:test` passed 113.
  Android's `testDebugUnitTest` passed 1,559 with the opt-in measurement skipped.
  After the generation fix the affected host suites passed all 98 tests,
  including `concurrentLibraryReplacementsRetryAndKeepTheNewestUris`,
  `primaryTiesKeepTheFirstSeenCellFirst` and `punctuationSortsBeforeLettersAtBothFolderLevels`.
- `android-app:build.release` produced both APKs.
  `zipalign -c -P 16 -v 4` passed on each.
  `readelf --wide --program-headers` showed `0x4000` alignment for every load segment of both packaged libraries.
- On a private Fold emulator with 16,384-byte pages,
  the minified x86_64 build indexed 12 invented WAV files.
  The picker put `a~/Studio` before `aA/Concert`.
  In light mode `k` returned Kaolin Lantern and both Kestrel tracks.
  In both modes `kestrel` returned Sunlit Kestrel and Northern Kestrel.
  In dark mode `emilie` found Émilie.
  Logcat reported `known=12`.
  This checks loading and results.
  The physical phone comparison is recorded in [step 8](#8-verify-on-the-device).

### Measurement limits

The [host runs](music-player-shared-search-on-uniffis-jni-backend/android-search-host.txt)
compare JIT-compiled Kotlin with unoptimized Rust on 100,000 generated tracks.
Load time divided by the control was 5.64 to 7.36 for Kotlin and 95.16 to 103.70 for debug Rust.
These separate builds do not establish a release performance change on Android.
For the [paired native measurements](music-player-shared-search-on-uniffis-jni-backend/icu4x-root-order.txt),
the median ratio for loading a million tracks with ICU4X versus the old order was 1.4782
(range 1.3444 to 1.5963).
