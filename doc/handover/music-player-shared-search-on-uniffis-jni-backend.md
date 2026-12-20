# Handover: shared Search on UniFFI's JNI backend, and the peak cache's missing parts

Open work on two plans for the music player,
both set going on 2026-12-20:
moving Search into `package/music-player/search-core` and binding Android to it through UniFFI's JNI backend,
and building the parts of the peak cache that `main` still lacks.

## Where things live

- What the owner decided:
   [the answers on shared Search][shared-search-answers],
   [the answers on the index's shape, the desktop and triple buckets][shape-answers],
   and [the answers on the cache][cache-answers].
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
   the vets `doc/audit/evidence-on-*-for-the-shared-search-tie-order-2026-12-20.md`,
   the measurements `doc/audit/measurements-of-*-for-the-shared-search-tie-order-2026-12-20.md`,
   each with a folder of raw outputs beside it,
   and [the proposal the owner decides from](../planning/music-player-shared-search-tie-order-collator-proposal.md).
- The shapes of an index shared without a concurrency lock,
   measured:
   [the lock-free proposal](../planning/music-player-shared-search-index-without-concurrency-locks.md).
- The two outside bundles are in the owner's Downloads folder
   (`shared-search-bundle.zip` and `cache-privacy-bundle (1).zip`);
   the runs read extracted copies in the account's agent scratch folder,
   which expire a day after their last change.

## State (2026-12-20T12:38:24-05:00)

Steps 1 and 3 of the shared Search plan are on `main`.
The owner chose the shape of the shared index on 2026-12-20:
immutable parts read as snapshots,
the desktop moving onto it right after,
and no triple buckets.
Of the cache's missing parts,
`main` holds the notice decision,
the desktop's resume where the keystore gives the secret,
page-at-a-time reads on both apps,
Android's time and Opus locks,
and the keystore notices on both apps.

These Pi runs are going,
each in its own worktree `.claude/worktrees/pi-<name>` and its own unit `pi-<name>`,
with its run folder in the runs folder `pi-runs` under the account's agent scratch folder.
When one ends,
the session reads its whole report,
checks its branch,
merges it into `main`,
deletes the branch and starts what follows it.

Shared Search:

- `music-player-search-core-parts-replace-clear-and-swap-display-paths`
   (branch `feat/music-player-search-core-parts-replace-clear-and-swap-display-paths`):
   what a library does besides growing:
   replaced,
   cleared,
   and every display path swapped,
   each published in one step with a generation check.
   The parts type `SearchIndexParts` is on `main` with tests that keep it equal to the whole index,
   and scans its parts in parallel:
   at a million generated names,
   searches of two characters and more no longer differ from the whole index beyond the control's spread,
   at 16 and at 100 parts.
   Nothing uses the type yet.
- `shared-search-parts-one-character-answers-and-merging-measured`
   (branch `docs/planning-shared-search-parts-one-character-answers-and-merging`):
   the choices for holding one-character answers and for merging parts,
   measured,
   for the owner to decide.
   As built a repeated `k` took 12.1 ms against 1.5 ms,
   because a part has no cache.
- `icu4x-collator-measured-against-what-ships-with-root-data-and-the-longer-hard-cases`
   (branch `docs/audit-icu4x-collator-measured-against-what-ships`):
   the measurements a reviewer from another model vendor asked for after reading
   [the tie-order proposal](../planning/music-player-shared-search-tie-order-collator-proposal.md),
   whose last section holds the findings.
   The largest:
   the ordering key also orders the folder rail and the folder index on both apps,
   so the choice is wider than tied Search results;
   ICU4X's cost was measured against a desktop arm without its ASCII shortcut;
   and agreement with ICU4J shows nothing about the ICU a device carries.
   After this run and the matching-text record:
   the proposal is revised,
   and the owner is asked about the order and about Rust's Unicode tables together.

The peak cache:

- `music-player-desktop-app-tries-each-folders-locks-as-it-is-listed`
   (branch `feat/music-player-desktop-app-tries-each-folders-locks-as-it-is-listed`):
   the owner's choice in [the answers on the cache][cache-answers],
   and what a launch without a usable keystore needs to resume early.
- `music-player-desktop-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`
   (branch `feat/music-player-desktop-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`):
   two screens ahead in the direction of the scroll and one behind.
   Reading the rest of a wide page at idle is not in it.
- `music-player-android-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`
   (branch `feat/music-player-android-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`):
   the same rule on Android,
   whose page-at-a-time reads are on `main`.
   A page there passes one unit for all its rows;
   the round says what a page of more than one unit does.

- `music-player-android-app-keystore-notices-show-their-whole-text`
   (branch `fix/music-player-android-app-keystore-notices-show-their-whole-text`):
   the session saw Android's three notices on the emulator in light and dark.
   "The last track couldn't be reopened" and the settings line are whole and clear of the system bars.
   "Measuring again" is cut off after two lines on the unfolded display of a folding phone,
   and this run fixes that and shows it again on the emulator at two widths.
   The switch that makes a debug launch lose its keystore provider is on `main`,
   in the debug source set only.
## What a brief for these rounds says that the frame does not

- The desktop's tests run with `pants --no-pantsd run //package/music-player/desktop-app:test`;
   `export-codegen` on that target matches nothing and exits 0.
- Android's Kotlin host tests run with `./gradlew :app:testDebugUnitTest --no-daemon --console=plain`
   in `package/music-player/android-app`;
   the Pants target `:test.unit` runs the package's TypeScript test only.
- The tests of `package/monorepo-task/core-exec` read the package's built files:
   on `main` after a merge,
   `:build` runs before `:test`.
- A Pants build can exit 0 and write nothing,
   answered from the cache of another checkout that built the same sources
   (issue 7129,
   found 2026-12-20).
   A build whose files a test or a program is about to read takes `--no-local-cache`,
   and what it built is checked by what the built program does.
- A page under `doc/troubleshooting/` or `doc/handover/` points at another place by its heading or its path.
   The test `repository-document-claims.unit.test.ts` of `core-exec` refuses a pointer by position there,
   and the repository linter does not catch one.
- A round that reads the owner's music library is told in its brief to print counts and timings only.
   A note sent after the start came too late on 2026-12-20:
   one track's path,
   two file names with their folder and the library's root folder reached the writer pool's provider,
   and the owner was told.
- The launcher takes `--cpu-percent=200`,
   and a batch list says `cpuPercent`.
- A start can fail when another command holds the main checkout's `index.lock` (issue 7120);
   the same batch list is started again.
- A raw output kept in the repository is a `.txt` file,
   because `.gitignore` ignores `*.log`.

## What waits, and for what

- The rules of the parts shape that the owner's answer named without a how
   ([the answers on the shape][shape-answers]):
   merging parts and bounding their number,
   holding one-character answers without the cache's mutex,
   swapping display paths across parts,
   and what makes the writer one writer.
   The first two are being measured and go to the owner with their figures.
   The path swap,
   and replacing and clearing a library,
   are being built;
   an append already refuses another track count than it expects.
   The session builds the swap the one way immutable parts allow
   (new parts that share what did not change),
   and tells the owner what it costs.
   The owner accepted a slower first keystroke as the shape's cost,
   and that cost is to be lowered.
- The desktop's Search service moving onto the parts:
   those rules decided and built.
- Step 2 of shared Search,
   the UniFFI surface:
   the desktop moved.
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
   the owner's decisions on the order of names and on Rust's Unicode tables on Android,
   asked together once the proposal is revised for its review.
   The record of what differs between Kotlin's matching text and the crate's is on `main`
   (`doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md`):
   the generated names and both hard-case lists come out alike on both sides,
   and what differs is characters newer than a device's Unicode tables,
   which are older the older the Android release.
   Reading the collator of a phone and of an emulator at the lowest supported release
   would show how far a device's order is from ICU4X's;
   nobody has done it.
- The quiet retry of an unreachable keystore
   (the design's section 8a,
   built on neither app):
   the round that tries each folder's locks merged,
   because both change the unlock path in `src/peakcache_service/actor.rs`,
   and the notices round met conflicts there twice on 2026-12-20 when a neighbour landed first.
   The desktop first,
   then Android,
   where the emulator run found that the platform's errors for a keystore that is away are read as a lost key,
   so the settings line can never show on a device and a new store starts at once.
- Driving the desktop's notices in the running app,
   with hover,
   press and keyboard in light and dark,
   in a nested compositor with a session bus of its own and a locked keyring:
   memory.
   The host had 11 GB available and a load of over a hundred at 12:36 (-05:00) on 2026-12-20,
   with an emulator run about to start again,
   so this starts when a desktop round ends.
   The session has seen the notices' previews in light and dark,
   with the glyph centred and the "Unlock" button at 64 by 48 px;
   nobody has driven them in the app.
- Step 8 and every device check of the cache rounds:
   an Android device.
   `adb devices` listed none on 2026-12-20.

## Owed once the rounds have landed

- `truepeak-core`'s README says a change of its public surface raises the minor version and regenerates four lockfiles.
   The surface changed on 2026-12-19,
   with the notice decision,
   with `PrivacyCacheLibrary::accepts_secret`,
   and with the page lookup that says whether a page came in whole,
   and the version is still 0.2.0.
   One bump after the cache rounds have landed,
   so the apps' manifests change once.
- The review of `main` that came with the owner's cache instruction lists more that `main` lacks:
   holding the cache in memory at idle,
   reading the rest of a wide page at idle,
   a new unit at a mount point,
   the reference crate's tests,
   overwriting the old `decisions.db` before it is deleted,
   and comments that still name `DecisionCache`.
   The owner named none of them;
   none is started.

[shared-search-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[cache-answers]: ../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md
[shape-answers]: ../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-shape-the-desktop-and-triple-buckets.md
