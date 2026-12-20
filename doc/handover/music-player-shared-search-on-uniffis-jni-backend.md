# Handover: shared Search on UniFFI's JNI backend, and the peak cache's missing parts

Open work on two plans for the music player,
both set going on 2026-12-20:
moving Search into `package/music-player/search-core` and binding Android to it through UniFFI's JNI backend,
and building the parts of the peak cache that `main` still lacks.

## Where things live

- What the owner decided:
   [the answers on shared Search][shared-search-answers] and [the answers on the cache][cache-answers].
- The shared Search plan,
   step by step,
   with what the outside plan left out:
   [the plan](../planning/music-player-shared-search-on-uniffis-jni-backend.md).
   Its measurements are in the folder of the same name beside it.
- The cache's design:
   [the design](../planning/music-player-peak-cache-privacy-design.md).
   Its plan for this repository,
   with where `main` stands for each item:
   [the cache's plan](../planning/music-player-peak-cache-repo-plan.md).
- The collator research:
   the evidence files `doc/audit/evidence-on-*-for-the-shared-search-tie-order-2026-12-20.md`.
- The two outside bundles are in the owner's Downloads folder
   (`shared-search-bundle.zip` and `cache-privacy-bundle (1).zip`);
   the runs read extracted copies in the account's agent scratch folder,
   which expire a day after their last change.

## State (2026-12-20T10:50:18-05:00)

Eleven Pi runs are going,
each in its own worktree `.claude/worktrees/pi-<name>` and its own unit `pi-<name>`,
with its run folder in the runs folder `pi-runs` under the account's agent scratch folder.
When one ends,
the session reads its whole report,
checks its branch,
merges it into `main`,
deletes the branch and starts what follows it.

Shared Search:

- `music-player-search-core-swaps-display-paths-in-place`
   (branch `feat/music-player-search-core-swaps-display-paths-in-place`):
   the path swap Android needs,
   the part of step 1 still missing.
   Step 1 itself is on `main`:
   the crate `package/music-player/search-core`,
   which the desktop imports.
- `measure-icu4x-collator-for-the-shared-search-tie-order` and `measure-feruca-for-the-shared-search-tie-order`
   (branches `docs/audit-<name>`):
   size,
   speed and order of the two collators that passed their gates,
   by one protocol.
   `rust_icu` left at a hard gate:
   it needs an ICU C library that Android does not offer at minSdk 26.
   After both:
   the vet report with its ranking,
   which goes to the owner before step 7.
- `shared-search-index-without-concurrency-locks-shapes-measured`
   (branch `docs/planning-shared-search-index-without-concurrency-locks`,
   kept while the round goes on):
   its proposal is on `main`,
   `doc/planning/music-player-shared-search-index-without-concurrency-locks.md`.
   Its first ranking rests on a comparison that mixes two things
   (parts scanned one after another against a whole index scanned on four threads),
   so the round was resumed for four more measurements and a second look at the ranking.
   The owner sees it after that,
   before step 2 starts.

The Pi launcher:

- `pi-launcher-cpu-option-is-named-cpu-percent-and-the-old-name-is-refused`
   (branch `feat/pi-shared-subagent-driver-the-cpu-option-is-named-cpu-percent-and-the-old-name-is-refused`):
   the owner chose to rename `--cpu` to `--cpu-percent` and the batch field to `cpuPercent`
   (`doc/decision/owner-answer-of-2026-12-20-the-pi-launchers-cpu-option-carries-its-unit.md`).
   Lists already written with `cpu` are refused once it lands,
   so the session "CLI git rust implementation handover" was told and asked what of its queue carries the option;
   the round also builds a command that rewrites queued lists.
   The refusal of a quota under 25 is already on `main`.

Started at 10:23 (-05:00),
on files other runs are also changing,
so each was told which files are whose:

- `music-player-releases-and-caches-name-search-core-beside-truepeak-core`
   (branch `ci/music-player-releases-and-caches-name-search-core-beside-truepeak-core`):
   release selection and cache pruning name the new crate.
   It was told to stop and say so if a check needs the crate's folder,
   which is not on `main` until step 1 lands.
- `music-player-desktop-app-shows-the-keystore-notices`
   (branch `feat/music-player-desktop-app-shows-the-keystore-notices`)
   and `music-player-android-app-shows-the-keystore-notices`
   (branch `feat/music-player-android-app-shows-the-keystore-notices`):
   the keystore notices on each app's screen.
   The session looks at each notice in light and dark after the merge.

The peak cache:

- `music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`
   (branch `feat/music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`):
   page-at-a-time reads on the desktop.
   After it has merged:
   read-ahead while scrolling,
   and locks tried as each folder is listed
   (the owner's choice,
   in [the answers on the cache][cache-answers]).
- `music-player-desktop-app-resumes-the-saved-track-before-the-folder-is-walked`
   (branch `feat/music-player-desktop-app-resumes-the-saved-track-before-the-folder-is-walked`):
   resume on the desktop where the keystore gives the secret.
   Its first run ended with its tests passing on a tree without step 1,
   so it was sent back to take `main` and check the combined tree;
   it merges after that.
   It adds `PrivacyCacheLibrary::accepts_secret` to `truepeak-core`.
- `music-player-android-app-writes-and-tries-time-and-opus-locks`
   (branch `feat/music-player-android-app-writes-and-tries-time-and-opus-locks`):
   Android's locks.
   After it has merged:
   page-at-a-time reads and read-ahead on Android.

The decision of which keystore notice shows is on `main`
(`package/music-player/truepeak-core/src/cache_keystore_notices.rs`);
the screen rounds call it.

## What waits, and for what

- Step 2 of shared Search:
   the path swap merged,
   and a design of the index's Android surface with no concurrency lock,
   which the owner sees first
   ([the answers' section "Concurrency locks"][shared-search-answers]).
   Both apps guard the index with a read-write lock today
   (`desktop-app/src/search_worker.rs`,
   Android's `SearchService.kt`),
   and the index holds a mutex of its own around its one-character cache (`search_index_top.rs`).
- Step 4:
   steps 2 and 3 merged,
   and Android's cache rounds merged,
   because both edit `android-app/rust/src/lib.rs` and `android-app/rust/Cargo.toml`.
   The catalog's trust check has passed the generator crate only;
   the JNI runtime and `uniffi` meet it in steps 2 and 4.
- Steps 5 and 6:
   step 4 merged.
   Step 5 is the generator crate's first check inside the repository.
   Its fix for library loading waits for a Robolectric run of the unmodified generated Kotlin.
   UniFFI offers no way to name the loader,
   at its 0.33.0 tag or on its main branch
   (`doc/troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md`),
   so a confirmed break means a commit of ours on the fork,
   and the owner is asked which account holds it.
- Step 7:
   the collator decision,
   the triple-bucket decision,
   and the owner's word on Rust's Unicode tables on Android.
   The triple-bucket measurement is in
   `doc/planning/music-player-shared-search-on-uniffis-jni-backend/triple-buckets-on-the-real-library-2026-12-20.md`:
   on the real library of 4,114 tracks no query differed beyond the run-to-run spread,
   while an append took 1.72 times as long and the index was 21.5 percent larger;
   on a million synthetic paths triples made one query about 2 ms faster.
   The owner is asked about triples together with the collator,
   once the collator measurements are in.
   The measuring run printed one track's path and two file names with their folder
   to the writer pool's provider before a note from the session reached it,
   and the library's root folder about five seconds after the note was delivered;
   the owner was told of all three.
- Step 8 and every device check of the cache rounds:
   an Android device.
   `adb devices` listed none on 2026-12-20.


## Owed once the rounds have landed

- `truepeak-core`'s README says a change of its public surface raises the minor version and regenerates four lockfiles.
   The surface changed on 2026-12-19 and again with the notice decision,
   and the version is still 0.2.0.
   One bump after the cache rounds have landed,
   so the apps' manifests change once.
- The review of `main` that came with the owner's cache instruction lists more that `main` lacks:
   holding the cache in memory at idle,
   a new unit at a mount point,
   the reference crate's tests,
   overwriting the old `decisions.db` before it is deleted,
   and comments that still name `DecisionCache`.
   The owner named none of them;
   none is started.

[shared-search-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[cache-answers]: ../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md
