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

## Current state at 2026-12-20T20:22:33-05:00

Both apps use the shared index,
its one-character answers and the [tail merge rule][part-choices].
The [ordering and fork decisions][order] are implemented.
Android uses the generated Kotlin,
the R8 rules and the crate's keys for the folder picker.
The [integration checks][checks] include the regression for delayed library replacement and a minified emulator run.
The [Pixel 6 check](../planning/music-player-shared-search-on-uniffis-jni-backend.md#8-verify-on-the-device)
ran both minified builds on 4,561 real tracks.
The [cache check](../planning/music-player-peak-cache-repo-plan.md#pixel-6-cache-checks)
used disposable measurements in the isolated arm64 app.
Both test apps and the instrumentation package were removed.

Both apps read the peak cache by page,
read ahead during scrolling and show keystore notices.
Android also writes time and Opus locks.
Desktop can restore the selected track while it walks the folder.
On ordinary Android launch the player still finishes scanning before it restores the selection.
The separate media Play path can open a saved track directly.
`truepeak-core` is at 0.3.0 with regenerated path dependencies and lockfiles.
The [cache plan](../planning/music-player-peak-cache-repo-plan.md#current-state-on-main-checked-2026-12-20)
separates the implemented paths from the original assessment.
An unreachable keystore is retried quietly for five seconds,
and Android distinguishes an unavailable store from a lost key.
The desktop's restore notice handles both answer orders and its cache actor delegates keystore calls.

## Open work

- The owner's visual check of wide-page scrolling and keystore notices is still open.
  The Pixel run verified native page replies and the notice decisions using simulated events.
- UniFFI [merged the loader setting](https://github.com/mozilla/uniffi-rs/pull/3130#event-40151262931).
  On 2026-12-27 `uniffi`,
  `uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime` moved together in `rust-catalog.toml`
  to `https://github.com/mozilla/uniffi-rs`,
  at the newest main revision recorded in that file;
  no release contains the setting yet.
  Move the three entries to crates.io exact pins together when 0.34 or a later release has it.
  [The loader record][loader] has the reproduction and verification.
- The cache treats a first launch with no sealed secret as a lost key before it asks the keystore.
  A running launch only asks again on opening a folder after retries end.
  The owner did not select further work on either case.
  The original review's idle preload,
  wide-page idle reads,
  mount point handling,
  reference tests,
  old database overwrite and stale comments were also outside the selected work.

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

[shared-search-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[cache-answers]: ../decision/owner-answers-of-2026-12-20-the-peak-caches-missing-parts.md
[shape-answers]: ../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-shape-the-desktop-and-triple-buckets.md

[checks]: ../planning/music-player-shared-search-on-uniffis-jni-backend.md#9-documentation-and-verification-on-2026-12-20t191806-0500
[part-choices]: ../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-one-character-answers-and-merging.md
[order]: ../decision/owner-answers-of-2026-12-20-the-order-of-names-the-rail-matching-text-and-the-uniffi-fork.md
[loader]: ../troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md
