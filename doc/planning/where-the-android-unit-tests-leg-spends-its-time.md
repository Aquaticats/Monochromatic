# Where the Android unit tests' leg spends its time, and the shortest way to nine minutes

Status:
unapproved and non-final.
Written by a Pi round on 2026-12-26T14:20:00-05:00,
with no review by another vendor.
Nothing here is adopted by this page;
the app's build files belong to the player's session.

## What has been taken from it since

- Four test processes on 4 processors in place of two,
  each with a heap of 1 GiB in place of 3,
  on `main` since 2026-12-26T16:52-05:00 (6a23036b6da).
  The player's session measured the test task in turns on one rented machine of 4 processors and 16 GB:
  435.5 and 430.2 s before,
  343.8 and 344.4 s after,
  with at most 6.5 GB in use on the whole machine.
  On one of GitHub's machines,
  in turns in run `52017387037`,
  it was 493.0,
  465.5 and 476.4 s before and 405.1,
  414.5 and 418.1 s after:
  about 66 s less,
  a ratio of 0.86.
  At least 9.4 GB of its 16 stayed free.
- `generateUniffiKotlin` and `buildHeadingHost` can be kept by Gradle's build cache,
  on `main` since 2026-12-26T16:23-05:00 (33a2534476b).
  `perf/monorepo-task-core-exec-the-android-checks-take-the-rust-parts-from-the-last-run` keeps that cache between runs.

Every number on the rest of this page is from before both.

## Numbers before and after the hashFiles-kept Rust build and Clippy (2026-12-27)

Three manual runs of `push-checks.yml` on
`perf/monorepo-task-core-exec-the-android-checks-keep-their-unchanged-rust-build`
with `checks=music-player-android-app` measured the change.

The key is GitHub's own `hashFiles` over the Android job's `ANDROID_APP_RUST_INPUTS`
and the digest of the `chromapm.lock.json` rows the two cached tasks use,
which `package/monorepo-task/core-exec/src/ci-push-checks-android-app-rust-key.ts` writes to the key step's output.
The patterns cover every crate folder the app's native manifest reaches through `path` entries,
the one file `search-core` names outside them with `#[path]`,
the root `.cargo/config.toml` and `clippy.toml`,
and the app's `BUILD`,
with `**/target/**` excluded.
`chromapm.lock.json` is left out of the patterns,
because a change of another tool's row leaves the digest unchanged,
and no Cargo target folder is kept.
`build.native` skips when its `10 MB` entry of `app/src/main/jniLibs` and a mark is restored;
`lint.clippy` skips when its `235 B` mark is restored;
both print `RUST PART CACHED`.
`test.native` is never skipped,
because its tests read files outside the crates.

The Cargo target folder was measured on a rented machine with 4 processors on 2026-12-27 and left out for its price.
It was 1.5 GB after the three Rust tasks,
392 MB compressed,
against 7.6 MB for the two libraries.
A fresh checkout gives every file a new time,
so 14 crates of `build.native` were built again with the folder in place:
139 seconds,
against 257 without it.

The cold run `52062749020` at `f735f760b79` missed both keys and saved them:
`build.native` `4m 36.5s` (`276.5 s`),
`test.native` `1m 55.4s` (`115.4 s`,
`225` tests run),
`lint.clippy` `1m 38.2s` (`98.2 s`),
`490.1 s` together.
It saved `10,070,097` bytes for `build.native` and `235` bytes for `lint.clippy`.

The second run `52063998829` at the same commit restored both entries:
`build.native` `0.1 s` and `lint.clippy` `0.1 s`,
both printing `RUST PART CACHED`,
while `test.native` took `1m 5.0s` (`65.0 s`) and still ran all `225` tests.

With the save guard back to `main` only,
a third run `52065401789` at `e20802f99c4`,
with one changed line in `package/music-player/paired-text/src/lib.rs`,
missed the new key (named in that run's restore step) and compiled again:
`build.native` `2m 59.6s` (`179.6 s`),
`lint.clippy` `1m 37.0s` (`97.0 s`),
`test.native` `1m 55.8s`,
with no entry saved.

## What was measured

- Both baseline runs used GitHub's `ubuntu-latest` machine:
  4 processors and 16 GB of memory,
  with Gradle 9.9.3 and the app tree at `cd56aa77bcb`.
- The trial branch `ci/try-where-the-android-unit-tests-spend-their-time`
  added a Gradle init script that records every task's start and end,
  plus wrapper start and end around the Pants invocation.
- The timing logs are artifacts of runs `51988103302` and `51993984160`;
  the trial branch was deleted after the measurements.
- Run `51988103302` started at 2026-12-26T18:13:43Z
  and took `10m 34s` inside Gradle (`637.1 s` including the wrapper).
- Run `51993984160` started at 2026-12-26T19:02:17Z
  and took `12m 27s` inside Gradle (`749.7 s` including the wrapper).
- The player's session reported ten completed `main` runs
  whose Gradle time ranged from `10m 23s` to `15m 48s`,
  a spread of `5m 25s`;
  our two runs spread by `1m 53s`.
- The test task alone was `403.8 s` in the faster run
  and `484.5 s` in the slower run,
  a spread of `80.7 s`.
- Therefore every comparison between the ways on this page was run in turns on one machine inside run `51988103302`,
  except the second baseline run,
  which supplies the machine-speed range.

## Where the time of `test:unit:app` goes

The matrix leg began at 18:14:13Z and its check step ended at 18:26:32Z.
The whole leg was `739.7 s` (`12m 20s`) in the faster run
and `858.8 s` (`14m 19s`) in the slower run.
The setup before the check step was `102.5 s` in the faster run
and `108.8 s` in the slower run.
It holds checkout,
cache restore,
Pants setup and the locked toolchain install;
the toolchain step alone took `48.6 s` in the faster run.

Inside the `test:unit:app` check step,
the faster run spent:

- `4.8 s` from wrapper start to the init script,
  which covers Pants startup,
  the Gradle JVM and wrapper startup.
- `28.9 s` in configuration before the task graph was ready:
  `10.1 s` evaluating settings,
  `15.4 s` evaluating projects and `3.4 s` building the graph.
- `198.5 s` in tasks before the tests:
  task durations sum to `210.1 s` because tasks overlap by `11.6 s`.
  - Rust codegen took `123.1 s`:
    `generateUniffiKotlin` `83.5 s` and `buildHeadingHost` `39.7 s`.
  - Kotlin and Java compilation took `73.1 s`:
    `compileDebugKotlin` `42.7 s`,
    `compileDebugUnitTestKotlin` `23.8 s` and `compileDebugUnitTestJavaWithJavac` `6.4 s`.
  - Resources and manifests took `10.6 s` across their tasks.
  - `syncRobolectricRuntime` took `3.3 s`.
- `403.8 s` in `testDebugUnitTest`,
  which is `63.4%` of the check step.
  It ran 2,729 tests in 362 classes with 14 skipped;
  the source holds 357 `*Test.kt` files with tests.
- `0.8 s` after the test task to the wrapper end.

The slower run followed the same shape:
`38.2 s` to the first task (`5.6 s` startup and `32.4 s` configuration),
`226.2 s` in tasks before the tests,
`484.5 s` in `testDebugUnitTest` and `0.9 s` after it.
Its pre-test groups were `137.3 s` Rust codegen,
`86.3 s` Kotlin and Java compilation,
`19.1 s` resources and manifests and `3.7 s` Robolectric sync.

## Ways to bring the leg under nine minutes

The figures use the faster run unless marked;
the slower run shows the spread any answer has to carry.

### More test processes

`app/build.gradle.kts:205` gives a 4-processor machine `processors / 2`,
which is 2 test processes.
Changing that formula to 4 processes on 4 processors saves the test task `101.3 s` to `127.8 s`
against the 2-process samples of `403.8 s`,
`389.1 s` and `377.3 s`,
whose mean is `390.1 s` and whose own spread is `26.5 s`.
The paired arms,
in turns on the same machine,
measured:

- 1 process:
  `643.3 s` in `testDebugUnitTest`,
  wrapper `652.0 s`.
- 2 processes:
  the three samples named before,
  mean `390.1 s`.
- 4 processes:
  `276.0 s` in `testDebugUnitTest`,
  wrapper `283.8 s`.

At 4 processes the full `test:unit:app` check step would be about `509.3 s`
(`8m 29s`) on the faster machine.
The whole matrix leg would be about `611.8 s` (`10m 12s`) with its `102.5 s` setup.
Applying the measured 4-process ratio to the slower run gives a calculated check step of about `607.8 s` (`10m 08s`)
and a matrix leg of about `716.6 s` (`11m 57s`).
This costs no extra machine time and actually lowers wall time;
its risk is memory,
because 4 forks of a 3 GiB heap can approach the 16 GB machine.
It could hide timing-sensitive test failures under more CPU contention,
and the 4-fork arm only ran once on the faster machine.
The file it changes is `package/music-player/android-app/app/build.gradle.kts`.

### Splitting test classes over two matrix legs

Halving the test task saves `201.9 s` on the faster run
and `242.2 s` on the slower run,
if both legs still pay the whole pre-test build.
The faster check step would be `435.2 s` (`7m 15s`) and its matrix leg with setup `537.7 s` (`8m 58s`).
The slower check step would be `507.3 s` (`8m 27s`) and its matrix leg `616.1 s` (`10m 16s`).
It is the only single listed way that brings the check step under nine minutes on both measured machines,
and the whole faster matrix leg just under nine minutes.

Its cost is a second runner carrying the same `102.5 s` to `108.8 s` setup and the same pre-test build:
about `336 s` to `373 s` of extra machine time per run,
plus a fourth matrix leg and its queue wait on GitHub.
It could hide an incomplete suite because `ci-push-checks-android-app-junit.ts:402` requires at least one suite
for every one of the 357 `*Test.kt` files;
each subset leg has fewer suites and turns red unless the check learns each leg's subset.
A fixed class list would also drift as tests are added.
The files it changes are the player's `BUILD` or `package/music-player/android-app/app/build.gradle.kts`,
plus `package/monorepo-task/core-exec/src/ci-push-checks-android-app-shards.ts`,
`ci-push-checks-android-app-tasks.ts`,
`ci-push-checks-android-app-junit.ts`
and `.github/workflows/push-checks.yml`.

### Keeping Gradle's build cache between runs

Clearing `app/build`,
the root `build`,
`.gradle`,
`rust/target` and `uniffi-bindgen/target` while keeping `~/.gradle` and a warm `~/.cargo`
gave `9m 38s` (`578.5 s`) against the faster baseline's `10m 34s` (`637.1 s`),
a measured saving of `58.6 s`.
Of that,
`24.8 s` came from Gradle's kept script and transform caches,
not from the build cache;
the 19 tasks that came `FROM-CACHE` took `1.9 s` against `13.3 s` in the baseline,
a `11.4 s` saving.
Hoisting only `~/.gradle/caches/build-cache-1` would miss the other caches.

What still ran with nothing of the app changed was most of the leg:
`testDebugUnitTest` executed for `389.1 s`,
`generateUniffiKotlin` executed for `83.1 s`,
`buildHeadingHost` executed for `35.9 s`,
`compileDebugKotlin` executed for `35.7 s` and `compileDebugUnitTestKotlin` executed for `25.5 s`.
Eighteen tasks executed and five were up to date;
the cache only removed resource,
manifest and Java pre-compile work.
It is also slow for a cache that must restore and save a large entry;
the existing download entry is already about `452 MB` compressed,
against the policy's `650 MB` single-entry guide and 10 GB cap,
and no restore or save time was measured.
It could hide test records if the test task ever becomes cacheable:
`suiteEvidenceOf` would accept restored JUnit XML after `clearBefore` deleted it,
which is the rule that a check may not pass on a record of something else.
The files it changes are `.github/workflows/push-checks.yml`,
`package/monorepo-task/core-exec/src/cache-prune-rules.ts`,
`doc/decision/ci-caching.md` and possibly the player's `app/build.gradle.kts` to keep test outputs out of the cache.

### Taking `compileDebugKotlin` from another leg

The test leg's `compileDebugKotlin` took `42.7 s` on the faster run
and `51.0 s` on the slower run,
and sits on the serial path immediately before `compileDebugUnitTestKotlin`.
The other legs already compile the same task:
shard 2 took `115.4 s` and shard 3 took `58.3 s` in the faster run.
The same task therefore runs on all three legs,
about `216 s` of duplicated machine work per run.

The test leg cannot wait for either leg:
shard 3 finished its compile at 18:22:54Z and shard 2 at 18:25:40Z,
whereas the test leg needed its compiled classes at 18:19:17Z,
so waiting would delay the test leg by about `3m 37s` to `6m 22s` to save `42.7 s`.

Sharing through a cache or an artifact also failed to restore `compileDebugKotlin` in the unchanged warm-cache run.
A separate compile job would add its own setup of about `102.5 s`
to save `42.7 s` unless it is combined with sharing all three legs' output.
It could hide stale compiled classes if an artifact crosses a toolchain
or variant without a matching cache key.
The files it changes are `.github/workflows/push-checks.yml`,
`package/monorepo-task/core-exec/src/ci-push-checks-android-app-shards.ts`
and the player's `app/build.gradle.kts` or `gradle.properties`.

### Configuration cache

Configuration took `28.9 s` on the faster run and `32.4 s` on the slower run,
so even a perfect reuse saves at most that much,
about `4.5%` of the check step.
Both `--configuration-cache --dry-run` runs on the same machine failed after `8.5 s` and `7.8 s` with:

```text
# package/music-player/android-app/app/build.gradle.kts:225
Configuration cache entry discarded with 1 problem.
Task ':app:testDebugUnitTest' of type 'com.android.build.gradle.tasks.factory.AndroidUnitTest':
cannot serialize Gradle script object references as these are not supported with the configuration cache.
```

So its measured saving today is zero.
The error points at the player's build script,
which would have to change before `org.gradle.configuration-cache=true`
in `package/music-player/android-app/gradle.properties:5` can help.
Our own timing init script also uses build and task-graph listeners,
which Gradle does not support with the configuration cache,
so a measurement init script would have to be removed or rewritten.
Saving configuration across fresh runners would add another cache entry
and prune family in `.github/workflows/push-checks.yml`,
`package/monorepo-task/core-exec/src/cache-prune-rules.ts`
and `doc/decision/ci-caching.md`.
It could hide undeclared environment or property changes if the cached
configuration is reused where a build input is not tracked.

### Making the Rust codegen tasks cacheable

`generateUniffiKotlin` and `buildHeadingHost` took `123.1 s` together
on the faster run and `137.3 s` on the slower run,
and both still executed in full in the warm-cache run (`119.0 s`).
When measured,
the custom `GenerateUniffiKotlinTask` was not marked `@CacheableTask`,
and the `Exec` task `buildHeadingHost` was not restored by the build cache either.
Both are now cacheable tasks in `package/music-player/android-app/app/build.gradle.kts`
(see the Android app README);
making their outputs restorable saves at most `123.1 s` to `137.3 s` on the check step without another runner,
taking the faster check step to about `514.0 s` (`8m 34s`) and its matrix leg to about `616.5 s` (`10m 17s`).
Combined with 4 test processes it would give about `386.2 s` on the faster run
and about `470.5 s` on the slower run,
with matrix legs of about `488.7 s` (`8m 09s`) and `579.3 s` (`9m 39s`).
The same tasks also run on the other legs,
so sharing their outputs saves more duplicated machine time.

The cost is a cache entry,
restore and save time,
and declaring the Rust toolchain and every feature or environment input.
It could hide a stale generated Kotlin file or host library
if the toolchain or a feature is missing from the cache key.
The files it changes are `package/music-player/android-app/app/build.gradle.kts`,
`.github/workflows/push-checks.yml`,
`package/monorepo-task/core-exec/src/cache-prune-rules.ts`
and `doc/decision/ci-caching.md`.

### Namespace machines

The owner's rule in [the CI provider decision](../decision/ci-provider.md) lets a job move to Namespace
only when that saves at least twelve minutes per run.
The reported Namespace time was `5m 23s` on 16 processors and `6m 15s` on 8,
against GitHub's `10m 23s` to `15m 48s`.
The largest saving is `10m 25s`,
below twelve minutes,
and the faster GitHub run saves only `5m`.
Raising the job's parallelism with a Namespace machine also spends the 250,000 monthly unit minutes.
So the rule forbids this move as measured;
changing the rule would change [the CI provider decision](../decision/ci-provider.md).

## Ranking

1.  More test processes,
    4 on 4 processors.
    Saves `101.3 s` to `127.8 s` of the check step in a paired run,
    spends no extra machine time,
    touches one player formula
    and leaves the check's fresh-test evidence intact.
    It alone brings the `test:unit:app` check step under nine minutes on the faster machine (`8m 29s`),
    though the whole matrix leg stays about `10m 12s` there.
    It ranks first because it buys the saving with the least waste.
2.  Make `generateUniffiKotlin` and `buildHeadingHost` cacheable.
    Saves up to `123.1 s` to `137.3 s` with no extra runner,
    and combined with 4 processes brings the faster matrix leg to `8m 09s`.
    It ranks below 4 processes because it needs a player build-script change,
    a cache family and input hygiene,
    while 4 processes needs one formula and no cache.
3.  Split test classes over two matrix legs.
    Saves `201.9 s` to `242.2 s` and is the only single listed way
    to bring the faster whole matrix leg under nine minutes (`8m 58s`),
    and the check step under nine on both runs (`7m 15s` and `8m 27s`).
    It ranks below codegen caching because it spends about `336 s` to `373 s` of extra machine time per run,
    adds a runner
    and forces the suite-evidence check to understand subsets.
4.  Keep Gradle's build cache between runs.
    Saves only `11.4 s` from cached tasks,
    or `58.6 s` with Gradle's script and transform caches and a warm cargo registry,
    and still leaves `571 s` of task work when nothing changed.
    It ranks below splitting because it cannot approach nine minutes
    and spends cache budget,
    policy and prune work for a small saving.
5.  Take `compileDebugKotlin` from another leg.
    Saves `42.7 s` to `51.0 s` on the test leg,
    but the other legs reach it minutes later than the test leg needs it,
    so waiting costs more than it saves,
    and a separate job adds more setup than it removes.
    It ranks below the build cache because even its best shared case is smaller and its timing is worse.
6.  Configuration cache.
    Saves zero today because `AndroidUnitTest` cannot be serialized,
    and at most `28.9 s` to `32.4 s` after fixing the player's build script
    and adding a cache entry.
    It ranks below taking `compileDebugKotlin` because it has no working
    saving yet and its best case is smaller than the compile task.
7.  Move the job to a Namespace machine.
    The owner's twelve-minute rule forbids it:
    the measured saving is at most `10m 25s`,
    and it would spend the limited monthly unit minutes.
    It ranks last because the rule refuses it before any saving is counted.

## Disagreements with the brief

- The `185 s` figure in `app/build.gradle.kts` is not the cost of the suite;
  it comes from comparing 2 test processes with 4 on a rented 4-processor machine on 2026-12-25.
  On GitHub's 4-processor machine the test task alone was `403.8 s` to `484.5 s`.
- The source text contains 3,166 occurrences of `@Test`,
  but only 2,729 are annotation lines that start with `@Test`;
  Gradle ran 2,729 tests in 362 classes with 14 skipped.
  The `358` files with `@Test` text include `WiringFixtures.kt`.
- The completed runs of `main` and the Namespace figures came from the player's session;
  our own two baseline runs and paired experiments were measured on this branch.

## What was not checked

- The split-leg way was calculated from the measured test and pre-test times,
  not run as two real matrix legs.
- The codegen-cache and 4-process combinations were calculated,
  not run end to end on a slower machine.
- Cache entry size,
  restore time and save time for a Gradle build cache
  or script cache were not measured.
- Peak memory for 4 test processes was not measured;
  all four forks succeeded on the 4 CPU,
  16 GB runner.
- Configuration cache after fixing the player's build script was not run.
- The Namespace comparison reuses earlier measurements,
  not a new Namespace run.
