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

## State (2026-12-20T17:13:24-05:00)

Steps 1 to 4 of the shared Search plan are on `main`.
Step 2 is the UniFFI surface over the parts,
with no lock and no entry for warming;
step 4 is the JNI scaffolding in Android's Rust crate,
whose runtime crate the catalog's trust policy admitted with no exclusion.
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

- The owner settled the parts shape's two open rules on 2026-12-20
   (`doc/decision/owner-answers-of-2026-12-20-the-shared-search-indexs-one-character-answers-and-merging.md`):
   one-character answers are kept on each snapshot,
   which is on `main`;
   and the small parts at the end are merged by a rule built in the crate,
   against the session's recommendation of never merging.
- Tail merging is on `main`:
   the small parts at the end of the index merge once they hold 10,000 names,
   the size the session chose from the run's figures,
   which the owner may veto.
   At a million names in Android's appends it holds 169 parts and 134.6 MB where never merging held 7,813 and 180.1 MB.
- The owner settled the order of names,
   Android's rail,
   matching text and the account of the UniFFI fork the same day
   (`doc/decision/owner-answers-of-2026-12-20-the-order-of-names-the-rail-matching-text-and-the-uniffi-fork.md`):
   ICU4X's root order with its data in the crate;
   Android's folder rail and folder index move onto it after step 7;
   Android matches with the crate's tables;
   the fork is `Aquaticat/uniffi-rs`,
   which the session made.
- `music-player-search-core-orders-names-by-icu4x-root-order`
   (branch `feat/music-player-search-core-orders-names-by-icu4x-root-order`):
   the crate orders names by the root order.
   The measuring branch `test/music-player-icu4x-collator-priced-in-the-real-builds` holds the module it starts from,
   and is deleted once this lands.
- `music-player-android-app-generates-the-shared-search-kotlin-in-gradle`
   (branch `feat/music-player-android-app-generates-the-shared-search-kotlin-in-gradle`),
   resumed:
   step 5 confirmed that the generated Kotlin's load of the library by name breaks the host tests.
   The run now makes the one commit on the fork,
   pins the catalog's three UniFFI entries to it,
   and makes the test pass;
   it drafts the pull request to `mozilla/uniffi-rs`,
   which the owner reads before anything is opened.

The peak cache:

- The owner's five named parts are on `main` on both apps,
   and so are the fixes that followed:
   an unreachable keystore is retried quietly for five seconds on both apps,
   with one schedule in `truepeak-core`;
   Android tells a keystore that is away from a key that is gone,
   and its settings line was seen on the emulator in light and dark;
   the desktop's last-track notice no longer depends on which answer comes first;
   and no keystore call runs on the desktop cache's own thread.
- What is open there:
   on Android a first launch with no sealed secret is read as a lost key before the keystore is asked,
   so the settings line cannot show then;
   and nothing asks a keystore again in a running launch unless a folder is opened,
   which the design's notice table now says.
   The owner has named neither.

## What a brief for these rounds says that the frame does not

- The desktop's tests run with `pants --no-pantsd run //package/music-player/desktop-app:test`;
   `export-codegen` on that target matches nothing and exits 0.
- Android's Kotlin host tests run with `./gradlew :app:testDebugUnitTest --no-daemon --console=plain`
   in `package/music-player/android-app`;
   the Pants target `:test.unit` runs the package's TypeScript test only.
- The tests of `package/monorepo-task/core-exec` read the package's built files:
   on `main` after a merge,
   `:build` runs before `:test`.
- A plain Pants build writes its files on `main`,
   so a build needs no `--no-local-cache`
   (issue 7129).
   A build that exits 0 within a second or two and writes nothing is a regression,
   reported on that issue.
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
- This machine's firewall,
   OpenSnitch,
   asks the person at the desk before a program it has no rule for connects,
   and an unanswered prompt becomes a deny that leaves the connection waiting.
   A round that builds a tool and runs it against the network needs an allow rule first;
   `icu4x-datagen` has one
   (`doc/troubleshooting/opensnitch-holds-icu4x-datagens-cldr-download-from-github-until-someone-answers.md`).
- A raw output kept in the repository is a `.txt` file,
   because `.gitignore` ignores `*.log`.

## What waits, and for what

- Step 6:
   step 5 merged.
   Step 5's fix for library loading waits for its own run of the host tests on the unmodified generated Kotlin.
   UniFFI offers no way to name the loader,
   at its 0.33.0 tag or on its main branch
   (`doc/troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md`),
   so a confirmed break means a commit of ours on the fork,
   and the owner is asked which account holds it.
- Step 7:
   step 5 and step 6 merged.
   The owner's answers on the order of names and on matching text are in,
   so step 7 also deletes Android's Kotlin text normalization,
   and a round after it moves Android's folder rail and folder index onto the shared order.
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
