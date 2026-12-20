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

## State (2026-12-20T14:24:29-05:00)

Steps 1,
2 and 3 of the shared Search plan are on `main`;
step 2 is the UniFFI surface over the parts,
with no lock and no entry for warming.
The owner chose the shape of the shared index on 2026-12-20:
immutable parts read as snapshots,
the desktop moving onto it right after,
and no triple buckets.
The parts type `SearchIndexParts` is on `main`,
kept equal to the whole index by tests and scanning its parts in parallel.
It can be appended to,
replaced,
cleared and have its display paths swapped,
each published in one step with a generation check.
The desktop app's Search service runs on it:
its read-write lock,
the mutex that ordered its writers and its warming thread are gone.

Of the cache's five parts the owner named,
`main` holds page-at-a-time reads on both apps,
the keystore notices on both apps,
Android's time and Opus locks,
the desktop's resume by the keystore and by a folder's lock found while listing,
and read-ahead while scrolling on both apps.
All five are whole on `main`;
no device has run Android's.

These Pi runs are going,
each in its own worktree `.claude/worktrees/pi-<name>` and its own unit `pi-<name>`,
with its run folder in the runs folder `pi-runs` under the account's agent scratch folder.
When one ends,
the session reads its whole report,
checks its branch,
merges it into `main`,
deletes the branch and starts what follows it.

Shared Search:

- [The measurements of one-character answers and of merging][parts-rules] hold a reviewer's findings
   and what three runs on the crate measured afterwards.
   Neither rule has gone to the owner.
   Holding one-character answers on the snapshot is built and measured on an unmerged branch:
   the first such search takes about 1 ms at any number of parts where it takes 8 to 16 ms without,
   and writers pay;
   how much is being lowered and measured again.
   The rule for merging is not ready:
   the apps append 5,000 names at a time on the desktop and 128 tracks at a time on Android,
   so never merging would hold thousands of parts,
   which nobody had measured.
- `music-player-search-core-parts-hold-one-character-answers-on-the-snapshot`
   (branch `feat/music-player-search-core-parts-hold-one-character-answers-on-the-snapshot`),
   resumed a second time,
   to answer a review of the candidate itself.
   Its second run measured the sizes the apps append with:
   an append cost 4 to 8 ms more with the answers whatever its size,
   so a million names in Android's appends of 128 took 35 to 53 s where they took about 1 s.
   The reviewer read that cost as belonging to how the map is made,
   not to holding one,
   and named a small change that should remove most of it;
   the run makes it and measures again.
   It also carries the answers over where the desktop replaces a library,
   which recomputed them.
   A candidate:
   its branch is merged only if the owner chooses it.
- Small appends are measured
   (the run `music-player-search-core-parts-fed-by-small-appends`).
   Never merging costs nothing a search can show at 4,100 names,
   nor up to 200 parts at a million.
   At Android's 128 tracks an append it costs about a millisecond a search at 100,000 names,
   and 4 to 16 ms at a million.
   The rule built to compare,
   a last part that grows,
   holds more memory than never merging and loads more slowly;
   its branch `feat/music-player-search-core-parts-last-part-grows-on-a-small-append` stays unmerged,
   kept until the owner has decided on merging.
- When the candidate's run has ended and the record holds its figures,
   the two rules go to the owner through the question tool,
   one question a rule.
- `music-player-android-app-jni-scaffolding-for-the-shared-search-surface`
   (branch `feat/music-player-android-app-jni-scaffolding-for-the-shared-search-surface`):
   step 4 of the plan,
   the JNI scaffolding in Android's Rust crate.
   It stops and reports if the catalog's trust policy refuses the JNI runtime crate,
   because an exclusion needs the owner's approval.
   It runs beside the Android keystore run and does not wait for it:
   the two meet only in that crate's manifest and `lib.rs`,
   and a run merges `main` before its last checks.
- [The proposal on how both apps order names](../planning/music-player-shared-search-tie-order-collator-proposal.md)
   is revised,
   and its last section holds what a second reviewer found in the revision.
   The largest:
   its ranking cannot carry the choice;
   the smaller build with the root order's data alone was never tried in an app's build;
   both apps already build ICU4X crates,
   so the measured sizes are not what an app would grow by;
   and "locale-aware",
   the gain the option the owner chose had named,
   is in no option,
   because every candidate is the root order and so is Android's collator today.
   That wording was the session's own.
- `icu4x-collator-priced-in-the-real-builds-of-both-music-player-apps`
   (branch `test/music-player-icu4x-collator-priced-in-the-real-builds`,
   never merged):
   the release builds of both apps as they are,
   with the collator and all its data,
   and with the root order's data alone.
   After it the owner is asked,
   in one sitting,
   how both apps order names and whether Android matches with Rust's Unicode tables.
   The question leads with the retraction of "locale-aware" and offers measured options only.

The peak cache:

- The desktop retries an unreachable keystore quietly for five seconds before it starts a new store
   (the design's section 8a,
   step 4);
   that is on `main`.
- `music-player-android-app-retries-an-unreachable-keystore-quietly`
   (branch `feat/music-player-android-app-retries-an-unreachable-keystore-quietly`):
   the same on Android,
   where the platform's errors for a keystore that is away are read as a lost key today,
   so the settings line can never show on a device and a new store starts at once.
   It moves the schedule of the retries into `truepeak-core` for both apps,
   and shows the settings line on the emulator.
- The desktop's notices were used in the running app,
   in a nested compositor with a session bus of the run's own and a stand-in for the keyring,
   and the session looked at the captures:
   all four show whole in light and dark,
   and the Unlock button answers hover,
   press and the keyboard.
   Two defects it found are being fixed:
   - `music-player-desktop-app-restore-notice-does-not-depend-on-which-answer-comes-first`
      (branch `fix/music-player-desktop-app-restore-notice-does-not-depend-on-which-answer-comes-first`):
      the line "The last track couldn't be reopened" never showed when the walk of the reopened folder ended
      before the keystore answered,
      which a folder of a few short files does.
      A restore test failed once in a full run of the suite and passed alone;
      the run finds out whether it is the same race.
   - `music-player-desktop-app-no-keystore-call-on-the-cache-actors-thread`
      (branch `fix/music-player-desktop-app-no-keystore-call-on-the-cache-actors-thread`):
      a lookup after a listing can still read the keystore on the cache's own thread.
   What else it showed is written into the design's notice table
   (`doc/planning/music-player-peak-cache-privacy-design.md`,
   "Where the build filled this table in"):
   nothing asks a keystore again in a running launch unless a folder is opened.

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
   and holding one-character answers without the cache's mutex.
   They wait for the candidate's run named under State.
   The owner is told with them what a swap of display paths costs:
   it makes new parts that share the titles and buckets of the old ones,
   and at a million generated names it took about as long as on the whole index
   and held less memory while old and new both existed.
   The type orders its writers itself:
   each write names the generation and the track count it expects,
   and one compare-and-swap publishes it or refuses it.
   The owner accepted a slower first keystroke as the shape's cost,
   and that cost is to be lowered.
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
   asked together once the collator is priced in the real builds.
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
