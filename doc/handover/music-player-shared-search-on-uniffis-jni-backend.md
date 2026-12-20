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
   the vets `doc/audit/evidence-on-*-for-the-shared-search-tie-order-2026-12-20.md`
   and the measurements `doc/audit/measurements-of-*-for-the-shared-search-tie-order-2026-12-20.md`.
- The shapes of an index shared without a concurrency lock,
   measured:
   [the lock-free proposal](../planning/music-player-shared-search-index-without-concurrency-locks.md).
- The two outside bundles are in the owner's Downloads folder
   (`shared-search-bundle.zip` and `cache-privacy-bundle (1).zip`);
   the runs read extracted copies in the account's agent scratch folder,
   which expire a day after their last change.

## State (2026-12-20T11:06:07-05:00)

Steps 1 and 3 of the shared Search plan are on `main`,
step 1 with the path swap.
Of the cache's missing parts,
`main` holds the decision of which keystore notice shows,
the desktop's resume where the keystore gives the secret,
and Android's time and Opus locks.

These Pi runs are going,
each in its own worktree `.claude/worktrees/pi-<name>` and its own unit `pi-<name>`,
with its run folder in the runs folder `pi-runs` under the account's agent scratch folder.
When one ends,
the session reads its whole report,
checks its branch,
merges it into `main`,
deletes the branch and starts what follows it.

Shared Search:

- `shared-search-tie-order-collator-proposal-from-the-measurements`
   (branch `docs/planning-shared-search-tie-order-collator-proposal`):
   the proposal the owner decides the tie order from,
   written from the vets and the measurements.
   What they show:
   ICU4X's collator ordered a million generated names as ICU4J at primary strength does,
   and its hard cases too;
   ICU4J stands in for Android today.
   It adds about 1.2 MB to a library;
   `feruca` has no primary strength,
   so it orders case and accents where both apps tie today;
   `rust_icu` left at a hard gate.

The peak cache:

- `music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`
   (branch `feat/music-player-desktop-app-true-peaks-for-the-screen-come-from-one-page-read`):
   page-at-a-time reads on the desktop.
   After it has merged:
   read-ahead while scrolling,
   and locks tried as each folder is listed
   (the owner's choice,
   in [the answers on the cache][cache-answers]),
   which is also what a launch without a usable keystore needs to resume early.
- `music-player-android-app-true-peaks-for-the-screen-come-from-one-page-read`
   (branch `feat/music-player-android-app-true-peaks-for-the-screen-come-from-one-page-read`):
   page-at-a-time reads on Android.
   After it has merged:
   read-ahead on Android.
- `music-player-desktop-app-shows-the-keystore-notices`
   (branch `feat/music-player-desktop-app-shows-the-keystore-notices`):
   its first run passed its tests on a tree without the desktop's resume,
   and the session looked at its captures in light and dark.
   It was sent back for three things:
   to take `main`,
   where the restore's keystore-only unlock must report its events to the notice decision;
   to centre the warning glyph on the text in the overlay notices;
   and to give the "Unlock" button a hit area of at least 48 px each way.
   After its merge the notices are driven in the running app,
   with hover,
   press and keyboard in light and dark,
   in a nested compositor with a session bus of its own and a locked keyring:
   the round rendered previews only.
- `music-player-android-app-shows-the-keystore-notices`
   (branch `feat/music-player-android-app-shows-the-keystore-notices`):
   the keystore notices on Android's screen.
   The session looks at each notice in light and dark before the merge.

The Pi launcher:

- `pi-launcher-cpu-option-is-named-cpu-percent-and-the-old-name-is-refused`
   (branch `feat/pi-shared-subagent-driver-the-cpu-option-is-named-cpu-percent-and-the-old-name-is-refused`):
   the owner chose to rename `--cpu` to `--cpu-percent` and the batch field to `cpuPercent`
   (`doc/decision/owner-answer-of-2026-12-20-the-pi-launchers-cpu-option-carries-its-unit.md`).
   The session "CLI git rust implementation handover" answered that one script of its own carries the option
   and switches by itself once the package's source holds the new name,
   and that it has no batch lists queued.
   After the merge the session builds the package and runs its unit tests on `main`,
   because the round's worktree was made while the Git wrapper's relink of new worktrees failed (issue 7122),
   checks that `--cpu` is refused and `--cpu-percent` accepted,
   and tells that session at once.

## What a brief for these rounds says that the frame does not

- The desktop's tests run with `pants --no-pantsd run //package/music-player/desktop-app:test`;
   `export-codegen` on that target matches nothing and exits 0.
- The tests of `package/monorepo-task/core-exec` read the package's built files:
   on `main` after a merge,
   `:build` runs before `:test`.
- A page under `doc/troubleshooting/` or `doc/handover/` points at another place by its heading or its path.
   The test `repository-document-claims.unit.test.ts` of `core-exec` refuses a pointer by position there,
   and the repository linter does not catch one.
- A round that reads the owner's music library is told in its brief to print counts and timings only.
   A note sent after the start came too late on 2026-12-20:
   one track's path,
   two file names with their folder and the library's root folder reached the writer pool's provider,
   and the owner was told.
- The launcher takes `--cpu=200` until the rename has landed,
   and `--cpu-percent=200` after.

## What waits, and for what

- Step 2 of shared Search:
   the owner's choice among the shapes of an index shared with no concurrency lock
   ([the answers' section "Concurrency locks"][shared-search-answers]),
   which the session puts to the owner with the measurements.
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
   the owner's decisions on the order of tied results,
   on triple buckets,
   and on Rust's Unicode tables on Android.
   The triple-bucket measurement is in
   `doc/planning/music-player-shared-search-on-uniffis-jni-backend/triple-buckets-on-the-real-library-2026-12-20.md`:
   on the real library of 4,114 tracks no query differed beyond the run-to-run spread,
   while an append took 1.72 times as long and the index was 21.5 percent larger;
   on a million synthetic paths triples made one query about 2 ms faster in one of two control runs.
- Step 8 and every device check of the cache rounds:
   an Android device.
   `adb devices` listed none on 2026-12-20.

## Owed once the rounds have landed

- `truepeak-core`'s README says a change of its public surface raises the minor version and regenerates four lockfiles.
   The surface changed on 2026-12-19,
   with the notice decision,
   and with `PrivacyCacheLibrary::accepts_secret`,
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
