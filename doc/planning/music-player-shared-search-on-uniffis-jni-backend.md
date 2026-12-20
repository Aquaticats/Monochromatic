# Shared Search on UniFFI's JNI backend plan

Status:
proposal,
unapproved and non-final.
Steps 1,
2 and 3 are on `main`;
no other step is implemented.
This document records the order of work and the owner decisions of
[owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
the state in [the shared Search handover](../handover/music-player-shared-search-on-uniffis-jni-backend.md),
and the measurements in
[prototype results of 2026-12-20](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md).
Paths are repository-relative.
The design is `package/music-player/PROPOSAL.shared-core.md`,
which a later round revises for this plan.

## What the project decided

- The binding is UniFFI's JNI backend (`uniffi-bindgen-kotlin-jni`),
  as the owner's plan says
  ([what the plan rests on](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#what-the-plan-rests-on)).
- Every step of the plan is built,
  and no step waits for the peak-cache work
  ([how far the work goes](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#how-far-the-work-goes)).
  The owner also answered that the peak-cache work is already merged to `main`
  ([where the peak-cache work stands](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#where-the-peak-cache-work-stands)).
- The generated Kotlin is never rewritten.
  If a Robolectric run confirms that the generated library load breaks the tests,
  library loading is fixed in the project's fork of UniFFI:
  one commit adds a `uniffi.toml` setting that names the loader function,
  also offered upstream,
  and the catalog's three UniFFI entries become `git` plus `rev` pins until a release has it.
  The plan's Gradle step that rewrites the generated line is not built
  ([how the generated Kotlin loads the native library](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#how-the-generated-kotlin-loads-the-native-library)).
  Before a fork fix,
  read the loader template and the issues at `mozilla/uniffi-rs`;
  a hook that exists there makes the fork a plain `rev` pin.
- Step 7 waits for the owner's chosen collator research and for the owner's decision on it
  ([the order of tied Search results on Android](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#the-order-of-tied-search-results-on-android)).
- The `#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]`
  on the generated scaffolding module is approved.
  The allow covers one module that holds only `include!`d generated code,
  with its reason and a note beside it
  ([the lint allow on the generated scaffolding](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#the-lint-allow-on-the-generated-scaffolding)).

## What is proposed, not decided

- **Threads stay in each app.**
  The proposal is that the index and the matching move into `package/music-player/search-core`,
  while the desktop keeps `search_service.rs` and its workers,
  Android keeps `SearchService.kt` and its worker and warm-up threads,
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
- **Triple buckets:**
  the proposal is to drop them:
  they cost 40% more append time and 24 MB at a million tracks,
  and gave little search gain on the scale-test library
  ([Triple buckets](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#triple-buckets)).
  This is not decided:
  a measurement on the owner's real library comes first,
  as the owner answers leave open.
- **Vendoring:**
  the proposal is none.
  The JNI runtime uses `jni-sys` `0.4.1`,
  the same version `jni` `0.22.5` already pulls in,
  and the vendored `jni` copy is gone since `ab3a93b3`.

## What these answers leave open

- Whether Android may match with Rust's Unicode tables instead of its ICU.
- Which GitHub account holds the fork of `mozilla/uniffi-rs`.
- The text of any pull request to `mozilla/uniffi-rs`,
  which the owner sees before it is opened.
- Step 7 also waits for the collator research result and the owner's decision on tied order.
- Step 8 waits for the Pixel 6:
  `adb devices` listed no device on 2026-12-20.

Each question is asked when the step it decides is next,
and until then is kept in [`questions-for-the-owner.md`](../handover/questions-for-the-owner.md).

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
- `pants --no-pantsd export-codegen //package/music-player/desktop-app:test` passes.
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
The rule for merging parts,
how one-character answers are held without the cache's mutex,
the path swap across parts and what makes the writer one writer are not decided;
each is shown to the owner with how it works before it is built.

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
- `warm_characters() -> Vec<String>` and `warm(character) -> bool`:
  for the warm-up thread.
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
```

`java_8_compatible` is required at minSdk 26.
Without it the generated code uses `java.lang.ref.Cleaner` (API 33).
It also uses `Reference.reachabilityFence` (API 28).

Catalog changes:

- Add `uniffi = "=0.33.0"` to `[catalogs.pinned]` in `rust-catalog.toml`.
- Select that catalog in `search-core` with `[package.metadata.rust-catalog.catalogs]`
  and use `uniffi = { workspace = true, default-features = false, optional = true }`;
  the JNI backend generates the scaffolding itself,
  so the macro scaffolding is off.
- The two `uniffi-bindgen-kotlin-jni` crates that step 3 adds each have one release,
  published by token by the account that publishes `uniffi`.
  Whether the catalog's `no-downgrade` trust policy passes them is not known;
  the catalog sync at step 2 answers it,
  and a refusal needs the owner's `trustPolicyExclude` approval before their entries are added.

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
- `pants --no-pantsd export-codegen //package/music-player/desktop-app:test` passes without the `uniffi` feature.
- `pants --no-pantsd export-codegen //:check.files` passes after the catalog change.

As built on 2026-12-20 (`src/ffi.rs` in the crate),
the surface differs from this list in three places:

- `warm_characters` and `warm` are left out.
  The parts hold no one-character answers and have nothing to warm,
  and how those answers are held is not chosen.
- `replace_library` and `clear` return a boolean,
  false when another writer published first.
- `append` reads the track count it expects from the snapshot it read the generation from,
  and tries again when another caller appended in between,
  so false still means a stale generation only.

The catalog's trust policy admitted `uniffi` 0.33.0 with no exclusion.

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
- Run the Robolectric tests against the unmodified generated Kotlin first,
  to confirm or refute the break.
  If the break is confirmed,
  fix library loading in the project's fork of UniFFI as decided in
  [how the generated Kotlin loads the native library](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#how-the-generated-kotlin-loads-the-native-library):
  read the loader template and the issues at `mozilla/uniffi-rs` first,
  because a hook that already exists there makes the fork a plain `rev` pin;
  otherwise one commit on a fork under the owner's account adds a `uniffi.toml` setting that names the loader function,
  also offered upstream,
  and the catalog's three UniFFI entries become `git` plus `rev` pins until a release has it.
  Which GitHub account holds the fork and the pull request text are owner questions recorded in
  [what these answers leave open](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md#what-these-answers-leave-open).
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
- `pants --no-pantsd export-codegen //package/music-player/android-app:test.unit`
  runs the Robolectric tests on the host library and records whether the unmodified generated Kotlin loads.
  `pants --no-pantsd export-codegen //package/music-player/android-app:test.heading`
  is the wiring subset that builds the host library.
- If the break is confirmed,
  the fork fix is in place and the same tests pass with the generated Kotlin still unmodified.
- The bindings generated with the app's settings compile and run on the host JVM.
  They use no `java.lang.ref.Cleaner` and no `reachabilityFence`
  ([prototype results, Correctness](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#correctness)).

## 6. R8 keep rules

Append these rules to `package/music-player/android-app/app/proguard-rules.pro`.
They were tested with ProGuard 7.10.0 as a stand-in for R8,
because R8 could not be downloaded in the prototype's sandbox
([prototype results, Release builds](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md#release-builds-shrinking)):

```proguard
# package/music-player/android-app/app/proguard-rules.pro
# UniFFI JNI backend: the JVM binds `external fun`s by their mangled names,
# and the Rust scaffolding calls the generated lift functions by class, name and descriptor.
-keepclasseswithmembernames,includedescriptorclasses class uniffi.**, dev.monochromatic.musicplayer.search.** { native <methods>; }
-keep class uniffi.UniffiKt { public static *; }
-keep class dev.monochromatic.musicplayer.search.uniffi.UniffiKt { public static *; }
-keepnames class dev.monochromatic.musicplayer.search.** { *; }
-keepnames class uniffi.** { *; }
```

Without them the release build fails on the first Search call;
a debug build does not show it.
The prototype measured:

- App entry point only:
  `UnsatisfiedLinkError` at the first UniFFI call.
- Plus `native` methods kept:
  Rust panics on the first search with `Class not found: dev/monochromatic/musicplayer/search/uniffi/UniffiKt`.
- Plus these rules:
  runs,
  and answers match hand JNI.

Record the missing shrinker rules gap in its own file under `doc/troubleshooting/`.

Check step 6 is done:

- `pants --no-pantsd export-codegen //package/music-player/android-app:build.release` builds the minified release APK.
- The release build's first Search call works on the device in step 8.

## 7. Kotlin: Android switches to the shared index

Step 7 waits for two owner decisions before it is built:

- the owner's decision on the order of tied Search results,
  from the collator research the owner chose;
- whether Android may match with Rust's Unicode tables instead of its ICU.

Triple buckets are decided:
the shared index keeps none,
and Android's go with its Kotlin index in this step
([the answers on the shape][shape-answers]).

Changes:

- `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchService.kt`
  keeps its threads,
  sequence numbers,
  `SearchAnswer` delivery and timing log.
  Its `SearchIndex` becomes `SharedSearchIndex`:
  `append` maps to `append`,
  `replaceLibrary` to `replace_library`,
  `replacePaths` to `replace_paths`,
  and the warm-up loop to `warmCharacters` and `warm`.
  Kotlin's read-write lock around the index goes,
  and with it `readIndex` and `pushUnderWriteLock`;
  what orders the calls instead is the surface design of step 2;
  the slow-push log times the call.
  `replacePaths` keeps the service's own rule,
  which the index's two swap steps do not carry:
  a stale generation answers false,
  and a changed title rebuilds the library through `replaceLibrary`.
- The service keeps its own list of track URIs,
  because the shared index holds display paths only,
  and converts each generated `SearchAnswer` into today's `core.SearchState`,
  filling `trackUri` by `indexInLibrary`.
  `SearchPageModel.kt`,
  `SearchPage.kt` and `PlayerHost.kt` then need no change.
  Import the generated answer under an alias:
  `core.SearchAnswer` is already a name in `SearchService.kt`.
- Delete `core/SearchIndex.kt`,
  `SearchIndexBatch.kt`,
  `SearchIndexLists.kt`,
  `SearchIndexQuery.kt`,
  `SearchIndexRank.kt`,
  `SearchIndexText.kt`,
  `SearchIndexTop.kt` and `SearchMatcher.kt`
  (2,229 lines).
  Move the `SearchHighlight` data class into `SearchResults.kt` first,
  and replace `searchTerms` in `SearchPageModel.kt` with the exported `searchTerms`.
  `AsciiCollation.kt` (178 lines) goes too:
  only `SearchIndexRank.kt` and one log line in `SearchService.kt` use it.
- Tests:
  the index and matcher tests (`SearchMatcherTest`,
  `SearchIndexParityTest`,
  `SearchIndexPublicSurfaceTest`,
  `SearchIndexTopTest`,
  `ScaleSearchTest`,
  `SearchFuzz`,
  `ReferenceSearch`,
  and `AsciiCollationTest` with its file) cover code that is deleted,
  whose replacement is tested in Rust;
  drop them or port any case the Rust tests lack.
  `SearchServiceTest` and the wiring tests stay and run through the generated bindings on the host library.

Behavior notes,
which remain proposed or open until the decisions above:

- The outside plan's note that ties take the desktop's collation key is not decided.
  The current proposal adopts the desktop's key (lowercased,
  NFD,
  marks dropped,
  then code point) instead of Android's ICU collator
  (`railCollator()` in `SearchIndexRank.kt`),
  while the owner chose to research a shared collator first;
  step 7 waits for that result and the owner's decision.
- Matching with Rust's `unicode-normalization` tables instead of Android's ICU is likewise open;
  if adopted,
  code points newer than one of the two tables can match differently.
- UniFFI's open upstream issue 3116,
  a callback from a thread Rust started crashing on Android,
  does not affect Search because Kotlin calls Rust and Rust returns on the same thread;
  it is recorded with its own file under `doc/troubleshooting/` for the later engine stages.

Check step 7 is done:

- `pants --no-pantsd export-codegen //package/music-player/android-app:test.unit` passes;
  `SearchServiceTest` and the wiring tests run through the generated bindings on the host library.
- `pants --no-pantsd export-codegen //package/music-player/android-app:test.heading` passes.
- `pants --no-pantsd export-codegen //package/music-player/android-app:lint` passes.
- `pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` passes.

## 8. Verify on the device

None of this was possible in the prototype's sandbox
(no NDK,
no Android SDK,
no device):

- Build the release with `pants --no-pantsd export-codegen //package/music-player/android-app:build.release`,
  install on the Pixel 6,
  and search once;
  the release build is the one that applies the keep rules.
- Open the real library and read `SearchAnswer.elapsedMillis` in logcat for a few queries,
  before and after the switch.
  The host JVM numbers in
  [prototype results](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md)
  are only a guide:
  on HotSpot the shared index searched 2 to 8 ms against today's Kotlin index's 2 to 17 ms,
  and appended slower (1.09 s against 0.84 s for a million paths,
  most of it the index's own preparation).
- Check the library's 16 KB page alignment as today.

Step 8 waits for the Pixel 6,
whose `adb devices` listing was empty on 2026-12-20.

## 9. Docs

- The results live first in
  [prototype results of 2026-12-20](music-player-shared-search-on-uniffis-jni-backend/prototype-results-of-2026-12-20.md),
  so `package/music-player/PROPOSAL.shared-core.md` cites them there rather than the outside bundle.
- A later round revises `package/music-player/PROPOSAL.shared-core.md`.
  Its persistence decision still names Turso,
  which `main` replaced with `rusqlite` on 2026-12-19,
  and it dates UniFFI 0.33.0 to 2026-11-20 where crates.io shows 2026-11-25.
- Record the binding decision in `doc/decision/music-player-android-port.md`.
  The outside plan said that file needed no change;
  the repository handover says the decision goes there.
  Keep `doc/handover/music-player-android-port.md` to what holds;
  the outside plan's handover change kept a superseded entry in the handover.
- Each UniFFI bug,
  gap and known upstream item recorded during the work gets its own file under `doc/troubleshooting/`.
  The findings at step 2,
  step 4,
  step 5 and step 6 each name their file there.

Check step 9 is done:

- Both planning files render and their relative links resolve.
- `pants --no-pantsd export-codegen //:check.files` passes.
