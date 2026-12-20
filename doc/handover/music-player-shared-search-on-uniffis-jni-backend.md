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

## State (2026-12-20T12:58:21-05:00)

Steps 1 and 3 of the shared Search plan are on `main`.
The owner chose the shape of the shared index on 2026-12-20:
immutable parts read as snapshots,
the desktop moving onto it right after,
and no triple buckets.
The parts type `SearchIndexParts` is on `main`,
kept equal to the whole index by tests and scanning its parts in parallel;
nothing uses it yet.

Of the cache's five parts the owner named,
`main` holds page-at-a-time reads on both apps,
the keystore notices on both apps,
Android's time and Opus locks,
the desktop's resume by the keystore and by a folder's lock found while listing,
and read-ahead on Android.
The desktop's read-ahead is the part still running.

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
- A reviewer from another model vendor is reading
   [the measurements of one-character answers and of merging][parts-rules]
   before the two rules go to the owner.
   Its merging figures were taken before the parts scanned in parallel,
   so its case for merging is weaker than it reads.
- `icu4x-collator-measured-against-what-ships-with-root-data-and-the-longer-hard-cases`
   (branch `docs/audit-icu4x-collator-measured-against-what-ships`):
   the measurements a reviewer asked for after reading
   [the tie-order proposal](../planning/music-player-shared-search-tie-order-collator-proposal.md),
   whose last section holds the findings.
   The largest:
   the ordering key also orders the folder rail and the folder index on both apps,
   so the choice is wider than tied Search results.
   After this run the proposal is revised,
   and the owner is asked about the order and about Rust's Unicode tables together.

The peak cache:

- `music-player-desktop-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`
   (branch `feat/music-player-desktop-app-reads-ahead-of-the-scroll-on-a-page-wider-than-one-read`):
   two screens ahead in the direction of the scroll and one behind.
   Reading the rest of a wide page at idle is not in it.
- `music-player-desktop-app-retries-an-unreachable-keystore-quietly`
   (branch `feat/music-player-desktop-app-retries-an-unreachable-keystore-quietly`):
   the design's section 8a,
   step 4.
   After it has merged:
   the same on Android,
   where the platform's errors for a keystore that is away are read as a lost key today,
   so the settings line can never show on a device and a new store starts at once.
- `music-player-desktop-app-keystore-notices-driven-in-the-running-app`
   (branch `test/music-player-desktop-app-keystore-notices-driven-in-the-running-app`):
   the desktop's notices used in the running app,
   in a nested compositor with a session bus and a keyring of the run's own;
   the session looks at its captures.
- `music-player-android-app-keystore-notices-show-their-whole-text`
   (branch `fix/music-player-android-app-keystore-notices-show-their-whole-text`):
   on the emulator the session saw Android's three notices in light and dark;
   "Measuring again" is cut off after two lines on the unfolded display of a folding phone,
   and this run fixes that and shows it again at two widths.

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
   The first two are measured and go to the owner once their review is in.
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
[parts-rules]: ../planning/music-player-shared-search-parts-one-character-answers-and-merging.md
