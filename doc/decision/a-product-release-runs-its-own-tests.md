# A product release runs its own tests

## Status

Built on 2026-12-26
(**Written by Claude**).
How it is built is Claude's and open to the owner's veto.
Until that day this page was `doc/decision/a-product-release-takes-a-commit-the-push-checks-passed.md`.

That a release publishes only after its suites passed is the owner's:

- For the music player,
  "The required checks must stop publication in that run"
  ([the player's release decision](music-player-releases.md)).
- For the IDE,
  the answer of 2026-12-25 at about 04:12
  ([tests before publishing](ide-releases.md#tests-before-publishing)).
- For the system monitor,
  written on 2026-12-26 at about 04:06:
  "On publish - the publish workflow should include the tests directly
  and we shouldn't waste time and compute to run tests separately."
  [That release does](system-monitor-releases.md#the-tests-run-inside-the-release).

At about 05:13 (-05:00) on 2026-12-26 the owner answered two questions about the IDE and the music player:

- Whether their releases should change too:
  "Change both (Recommended)".
  The question named the cost:
  the tests then run on every release,
  even when `main` has already passed them.
- Whether they should also stop until somebody has tried the built files:
  "No stop there (Recommended)".
  They keep publishing by themselves once tests and builds pass.

Rule `1GO` in `AGENTS.md` is the reason:
when one thing needs another,
do both in one go,
and never run a part first when the whole runs anyway.

## What holds

`.github/workflows/ide-release.yml` and `.github/workflows/music-player-release.yml`
have a `tests` job beside their builds.
Each `tests` job is a two-entry matrix,
one leg per architecture the release ships,
because both releases ship ARM64 Linux files as well as x86-64 ones.
The IDE's `x64` leg runs on a 16-processor,
32 GiB Namespace Ubuntu 24.04 machine,
prepared by `.github/actions/namespace-machine-setup` with no cache volume and the privileged container feature
(while the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
it uses `ubuntu-latest` too).
The music player's `x64` leg runs on `ubuntu-latest`,
which is Ubuntu 26.04 today.
The IDE's `arm64` leg always runs on GitHub's `ubuntu-24.04-arm`.
The music player's `arm64` leg runs on GitHub's `ubuntu-26.04-arm`,
because Ubuntu 24.04 has no KDE Frameworks 6 that the desktop notification tests call.
Both legs must pass for publication;
`strategy.fail-fast` is `false`,
so a dry run still shows both.
The nested compositor cache key carries `runner.arch` beside `runner.os`,
so a leg never restores a binary built for the other architecture.
The `arm64` leg tests the same crates as the `x64` one.

Each job runs `.github/actions/release-rust-tests/action.yml`,
which tests the released product's Rust crates on the Linux runner its caller gives it.
The steps are those of the `rust-tests` job of `push-checks.yml` in the same order:
the task setup,
the step program that names the product's crates from the checked-out commit,
the runner needs step,
the Ubuntu packages,
the pinned Rust toolchain with its components,
the repository tools,
the nested compositor cache restore,
`ci-push-checks-rust-tests-changed.ts`,
and the upload of `target/window-test-evidence/` when a test failed.
The action saves no cache and writes no record step.
The caller checks the repository out.

The release `tests` job runs the IDE's tasks on the runner itself,
as the push checks' `rust-tests` job does:
`package/ide/app/bin/ci-job-runs-without-a-container.ts` lists the job id `tests`,
and `src/ci-push-checks-rust-job-prerequisites.data.ts` leaves out `//package/ide/app:image` in that job
as it does in `rust-lint` and `rust-tests`.
Without either,
the ARM64 leg tried to build the x86-64-only CachyOS container image
(dry run [52092514942](https://github.com/Aquaticats/Monochromatic/actions/runs/52092514942),
2026-12-27:
`Cannot build "ide" on a "arm64" host`).

`package/monorepo-task/core-exec/src/product-release-products.data.ts`
names each product's crate folders,
and `src/product-release-tested-crates.ts` holds the selection and its refusals:
a crate whose tests another check has refuses the release,
and so does a product for which the Rust tests check tests no crate.
`src/product-release-tests-packages.ts` prints the selected crates as the action's `packages` output.

The tests run in the release itself.
No job looks for a push run,
waits for one,
or starts one:
there is no `proof` job,
no branch made for a test run,
and no job holds `actions: write`.
The `tests` job holds only `contents: read`.
Only the `release` job holds `contents: write`,
to create the tag and the release.

Nothing is attested,
tagged or published before the tests passed:

- IDE:
  the `tests` job runs the Rust tests of `package/ide/app`
  and of every crate it reaches through `path =` entries.
  `checksums` and `release` need `tests` as well as `build`.
  The builds run beside `tests`,
  and their files are workflow artifacts meanwhile.
- Music player:
  the `tests` job runs the Rust tests of the crates the player is built from,
  and the `android-checks` job runs the Android host checks (`music-player-android-app`)
  with the steps and the legs the push checks give them.
  `build-android` and `checksums` need both,
  and `release` needs `checksums`,
  a partial run included.
  No APK is signed with the release key before the Rust tests and the Android host checks passed.

The Android host checks are a job of their own and no part of `build-android`,
because together costs more:

- `build-android` saves the Gradle downloads for later runs.
  With what only the checks need the entry would be about 1.2 GB,
  over the 650 MB one entry may take
  ([the caching decision](ci-caching.md)).
- Beside the Rust tests they delay the Android build by nothing;
  inside it they would add their 21 minutes.
- When the build starts again on a fresh runner (`android-fresh-runner`),
  the checks are not repeated.

An alpha of the player leaves out both jobs,
because an alpha waits for no test suite
(decision D185 in `package/music-player/design/decisions.md`).
The jobs that need them go on past a skipped result for an alpha alone:
in every other release a skipped test job stops the release like a failed one.

The tests' sets are unchanged:

- IDE:
  the Rust tests of `package/ide/app`.
- Music player:
  the Rust tests of `package/music-player/desktop-app`,
  of the other tested crates of the player,
  and of every crate they reach through `path =` entries;
  and the Android host checks (`music-player-android-app`).

A red suite fails its job and the run names the failing test in that job's log.
No attestation,
tag or release is made from a run whose tests failed.
A dry run does the same as a real release,
including its tests.

The Windows,
macOS,
Alpine and Flatpak legs of the player's release run their own suites as before,
because the push checks run on none of those.

## What was tried before

From 2026-12-25 until this change,
the two workflows had a `proof` job instead,
`package/monorepo-task/core-exec/src/product-release-proof.ts`,
built as option D below.
It made sure a push run of `main` had passed the released commit's suites,
or waited for one already queued or in progress,
and when neither held it made a branch `release-proof/<product>/<run>-<attempt>` at the released commit,
started `push-checks.yml` there with the open crates and checks,
and removed the branch when it ended.
It needed `contents: write` for the branch and `actions: write` to start,
read and cancel runs.
The job's own token with `contents: write` created and removed branches and tags
at a commit whose workflow files differ from the default branch's;
without it the API answered `403`
([run 51757797934](https://github.com/Aquaticats/Monochromatic/actions/runs/51757797934),
2026-12-25).
No `workflows` permission was involved,
which a job's token cannot have.

The proof job also read the push checks' record steps,
counted a manual run only for the crates its record named,
treated a newer red as beating an older pass,
held a suite while a newer run was under way,
read a cancelled push run before taking a pass older than it,
and refused a red suite naming the suite,
the failing tests,
the run and the commit that run tested.
`push-checks.yml` carried a `failed music-player-android-app …` step
that stated a failed Android check,
because its record step was written only when it passed.

The first trial of a gate waited for a push run of `main` and refused when none could speak for the commit.
In the fourteen hours to 2026-12-25T02:28-05:00,
479 of the 500 newest push runs of `main` were replaced before they started.
For 120 of the replaced commits,
a quarter of them,
the next run that did start read the release's suites the same for 95 (IDE) and for 13 (music player).
So it would have refused most releases of the player for no fault of theirs.

The design options weighed then were:

- **A.**
  A push that raises a product's version gets a concurrency group of its own.
  Its run is never replaced.
  It goes against the owner's answer of 2026-12-18 that `main` has one whole run at a time and one waiting
  ([push runs on main finish](../planning/push-runs-on-main-finish.md)).
- **B.**
  The release runs the suites itself in jobs of its own.
  Push checks stay as they are,
  and each release workflow carries copies of the runner setup of two checks.
- **C.**
  A release takes the newest commit a push run passed.
  Cheapest in machine time,
  and it can ship what the changelog of the version does not name,
  in a release that cannot be changed.
- **D**,
  built then and replaced now.
  A release starts the push checks itself for what nothing else ran.
  It spent a job that could write to the repository,
  a wait that could hold the release group for hours,
  and a second run of those suites when a later push run of `main` covered the same change:
  the push checks' plan reads push runs alone,
  so it did not know the release ran them.
  The release waited for a push run already queued or in progress instead of starting one beside it.
  A refusal named the red suites and the runs,
  and the player was held by the shared crates its files were built from,
  including crates only its tests used.
  A release was refused when one of its crates had its tests run by another check,
  because the Rust tests record would not say whether they passed.

The old proof job's measurements,
as history:

- IDE
  ([run 51766564678](https://github.com/Aquaticats/Monochromatic/actions/runs/51766564678)):
  the builds took 24 minutes (x64) and 19 (arm64);
  the `proof` job took 29:
  2 planning the test run,
  11 waiting for a free runner and 15 testing.
- Music player
  ([run 51766589841](https://github.com/Aquaticats/Monochromatic/actions/runs/51766589841),
  the builds switched off):
  the `proof` job refused a red suite after 25 minutes.
  The test jobs ran 19 minutes (the Rust tests of 18 crates) and 21 (Android),
  beside each other,
  and were done 27 minutes after detection.
- Repeated on the mended gate:
  IDE
  ([run 51800331214](https://github.com/Aquaticats/Monochromatic/actions/runs/51800331214))
  took 20 minutes of tests and released 8 minutes later than its builds alone would have allowed;
  music player
  ([run 51800341627](https://github.com/Aquaticats/Monochromatic/actions/runs/51800341627),
  with planted failures in a Rust crate and the Android app)
  refused after 21 minutes,
  naming the crate and its test.

A second Claude,
not an independent reviewer,
reviewed the proof gate on 2026-12-25 and found cases it fixed:
a run under way letting an older pass beat a newer red,
a failed Android check never reading as red,
a red leg lost when another leg recorded nothing,
a cancelled push run ignored with its red,
the cleanup step failing a passed proof,
a lasting refusal looking like waiting,
a refusal naming the wrong commit,
looks spending the hourly API requests,
a red run seeming to stick,
and built files being workflow artifacts beside the proof.
Those fixes belonged to the proof design,
which this change replaced.

On 2026-12-26 the owner wrote that the system monitor's publish workflow should include the tests directly
and not run them separately,
and chose "Change both" and "No stop there" for the IDE and the music player.
That ended the proof design:
each release now runs its own tests,
waits for no run,
starts no branch,
and needs no repository-writing permission for tests.

## How much later a release comes

The tests run beside the builds,
so a release waits for the slower of its builds and its tests.

- IDE:
  in trial run [51938422124](https://github.com/Aquaticats/Monochromatic/actions/runs/51938422124) (2026-12-26)
  the `tests` job took 33 minutes beside builds of 18 and 20,
  so the release came about 15 minutes later than its builds alone would have allowed.
  17 of the 33 went into the IDE's runtime files (`package/ide/app:runtime`),
  which both its own tests and its window test need,
  and 10 into compiling the window test.
  Giving the two parts a runner each was tried the same day and taken back:
  the runtime files would be built twice,
  and the window test alone would still take about 30 minutes.
  Its first run failed after 6 minutes,
  because nothing had built the base image of the IDE's container there
  ([run 51946334011](https://github.com/Aquaticats/Monochromatic/actions/runs/51946334011)).
  The old proof job took 29 minutes at worst,
  5 minutes longer than its builds alone.
  With all three on Namespace machines,
  in dry run
  [52005098646](https://github.com/Aquaticats/Monochromatic/actions/runs/52005098646) (2026-12-26),
  the `tests` job took 11 min 23 s,
  the x64 build 7 min 44 s and the arm64 build 19 min 40 s;
  the whole run took 21 min 42 s against 38 min 34 s in trial run 51938422124,
  16 min 52 s less and past the owner's twelve-minute bar.
  The arm64 build set the release time.
  At 16 units a minute the three jobs spent about 620 unit minutes.
  So the arm64 build went back to GitHub's runner,
  which took 20 min 3 s for it in run 51938422124:
  building its images takes more than twice as long on the Namespace machine,
  and the release comes no later for half the units.
  The first Namespace dry run,
  [52000722095](https://github.com/Aquaticats/Monochromatic/actions/runs/52000722095),
  failed because the machine setup installed `passt` but not `slirp4netns`,
  which podman build asks for;
  `package/monorepo-task/core-exec/src/namespace-machine-setup-machine.ts` installs it now.
  In that run one checkout took 17 minutes,
  so the workflow sets `GIT_HTTP_LOW_SPEED_LIMIT` and `GIT_HTTP_LOW_SPEED_TIME`
  and git starts a slow transfer again.
- Music player:
  the measured Rust tests took 19 minutes
  ([run 51766589841](https://github.com/Aquaticats/Monochromatic/actions/runs/51766589841),
  2026-12-25),
  and the Android host checks took 21 minutes in one leg
  ([run 51681402680](https://github.com/Aquaticats/Monochromatic/actions/runs/51681402680),
  2026-12-24).
  A full release's longest build takes longer
  (61 minutes for Windows x64 in dry run 51723983874);
  the longest build of the player's last real release,
  0.2.1-alpha.4,
  took 31 min 54 s on Ubuntu ARM64
  ([run 52069580652](https://github.com/Aquaticats/Monochromatic/actions/runs/52069580652),
  2026-12-27).
  `build-android` waits for both,
  which run beside each other,
  the checks in two legs of about 16 minutes,
  and takes 22 minutes at most itself.

## Measured on the ARM64 legs

Dry run [52097101947](https://github.com/Aquaticats/Monochromatic/actions/runs/52097101947) of `ide-release.yml`
(2026-12-27,
commit `bfebc13b638`) passed every job with both legs:
tests (x64) 5 min 43 s,
tests (arm64) 13 min 43 s,
build (x64) 6 min 18 s,
build (arm64) 18 min 25 s,
checksums 11 s and release 8 s;
the whole run took 19 min 56 s.
Both tests legs ended before the longest build:
the arm64 tests ended 4 min 41 s before build (arm64),
so the tests added no delay past the builds.
Dry run [52092514942](https://github.com/Aquaticats/Monochromatic/actions/runs/52092514942) of the same workflow
before the prerequisite fix failed its arm64 tests leg after 12 min 54 s with
`Cannot build "ide" on a "arm64" host`,
while the x64 tests leg,
8 min 9 s,
passed.

Dry run [52116683819](https://github.com/Aquaticats/Monochromatic/actions/runs/52116683819) of `music-player-release.yml`
(2026-12-27,
commit `668f1bb41cb` on the trial branch,
with platforms narrowed to `macos-arm64`) ran both tests legs and one build:
tests (x64) 16 min 53 s,
tests (arm64) 20 min 28 s,
Desktop (nscloud-macos-sequoia-arm64-6x14) 3 min 42 s.
The longest build of the last real release took 31 min 54 s (run 52069580652),
so neither leg makes a release later.
The x64 leg passed every crate.
The arm64 leg passed 2,616 of the 2,617 desktop tests and every other crate.
Red there is `picture_room_tests::a_film_stops_at_its_stretch`,
"a film is not kept whole".
The test is at fault,
as the player's session found:
a held file starts with its full room,
and on that machine the whole fixture was read before its header lowered the room to the film's stretch.
`fix/music-player-the-film-stretch-test-decides-by-state` mends it.
Until that is on `main` a release that is no alpha ends red before it publishes,
and an alpha does not run these legs.

## What the push checks pass, and what nobody runs

Read from the steps and logs of push run 51727000959 (commit `34f848695519`,
2026-12-24).
All of it on Linux x86_64.

Passed by the push checks and by the release's own tests:

- `//package/ide/app:test`:
  the library and integration tests without the `gui` feature.
- `//package/music-player/desktop-app:test`,
  and the `test` task of each other crate named under "What holds".
- The Android app's `test.native`,
  `test.unit.app`,
  `test.unit`,
  Clippy,
  detekt,
  Android Lint,
  and the build of the device test APKs.

Run by nobody,
so no release has them:

- The IDE's own tests in the program (`test.native`,
  `test.annotations-native`,
  `test.native.stress`),
  which need the `gui` feature,
  some of them a hardware GPU.
- The IDE's `cli_process` tests,
  compiled only with `gui`;
  its `test.bin`,
  `test.design` and `test.nextest-config`.
- The player's `desktop-app:test.e2e` and `desktop-app:test.release`.
- The Android app's tests on a device or emulator,
  which are built and not run.
- Tests marked `#[ignore]`.
- Anything of the IDE or the player on ARM64 in the push checks.
  Their releases' `tests` jobs test both products on ARM64 Linux with glibc.
