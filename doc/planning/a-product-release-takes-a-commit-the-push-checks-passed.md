# A product release takes a commit whose suites the push checks passed

## Status

Built on 2026-12-25
(**Written by Claude**,
not reviewed or accepted by the owner,
so it stays a proposal under `doc/planning/` until it is).
The choices under "Choices made while building it" are Claude's and open to the owner's veto.

## The question

The IDE release ran none of the IDE's suites,
and the music player's Linux and Android files shipped without theirs.
The push checks run those suites for every change.
How does a release learn that they passed,
without running them a second time?

## What holds

`package/monorepo-task/core-exec/src/product-release-proof.ts` runs in the `detect` job
of `.github/workflows/ide-release.yml` and `.github/workflows/music-player-release.yml`,
and every job that builds needs that job.
It looks for one push run of `main` whose record steps say that all of this passed:

- IDE:
  the Rust tests of `package/ide/app`.
- Music player:
  the Rust tests of `package/music-player/desktop-app`,
  of the other tested crates of the player,
  and of every crate they reach through `path =` entries;
  and the Android host checks (`music-player-android-app`).

A run counts when it tested the released commit,
or a commit that differs from it in nothing those suites read,
as the push checks themselves decide what a change needs tested again.
The step's log and the run's summary name the run that proved the commit.

- A real release waits for up to five hours,
  and fails as soon as no run can prove the commit:
  a run found a failure and none newer is under way,
  every run that tested it ended without a pass,
  or `main` moved on with a change to what the suites read.
- A dry run looks once,
  says what a real release would do,
  and goes on.
- The Windows,
  macOS,
  Alpine and Flatpak legs of the player's release run their own suites as before,
  because the push checks run on none of those.

## What the push checks pass, and what nobody runs

Read from the steps and logs of push run 51727000959 (commit `34f848695519`,
2026-12-24).
All of it on Linux x86_64.

Passed by the push checks:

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
- Anything of the IDE on ARM64,
  and anything of the player on ARM64 Linux with glibc,
  although both releases ship such files.

## A busy main often leaves a release commit that no run can prove

A push to `main` that arrives while a push run is under way replaces the run that waits behind it.
In the fourteen hours to 2026-12-25T02:28-05:00,
479 of the 500 newest push runs of `main` were replaced before they started.
For 120 of the replaced commits,
a quarter of them,
the next run that did start read the release's suites the same for 95 (IDE)
and for 13 (music player).
The others differ in the product's own code or a crate it is built from,
so a pass there says nothing of the replaced commit,
and a release of that commit is refused.

A release goes through when the push run of its commit is not replaced:
when `main` gets no push between the release's push and the end of the run then under way,
or when no run is under way.

Ways to take that limit away,
none of them built,
each needing the owner:

- A push that raises a product's version gets a concurrency group of its own,
  so its push run is never replaced.
  It changes the owner's answer of 2026-12-18 that `main` has one whole run at a time
  and one waiting ([push runs on main finish](push-runs-on-main-finish.md)),
  and costs a second run beside the usual one for each release.
- The release runs the suites itself when no run can prove its commit.
  Nobody runs them at that commit otherwise,
  so nothing runs twice,
  and each release workflow gets its own jobs with the runner setup of the two push checks.
- A release takes the newest commit a push run passed instead of the commit that raised the version,
  which can hold changes the changelog of that version does not name.

## Choices made while building it

A commit without a finished run waits,
and does not run the missing suite itself.
The run of that commit,
or a later one that reads the suites the same,
runs the suite anyway,
so running it in the release would run it twice,
and a release would need its own copy of each suite's runner setup.
When no run can speak for the commit,
the release is refused and says so.
The price:
a real release publishes later,
by the time a push run takes,
up to twice that when one is already running.
A waiting job holds a runner and its workflow's queue:
a second run of the same release workflow,
a dry run included,
waits behind it.

The gate stands before the builds.
A commit whose suites failed builds nothing,
and every job that needs `detect` is behind the gate,
a job added later included.
The price:
the builds start after the proof instead of beside the push checks.

The player is held by the tests of the shared crates it is built from,
not by its own crates alone,
because their code is in the released files.
`package/monorepo-task/core-exec/src/product-release-proof-products.data.ts` names each product's crate folders.
A release is refused when one of those crates has its tests run by another check,
because the Rust tests record would not say whether they passed.

The player's releases wait for their tests,
although each is a GitHub pre-release.
The owner's "an alpha waits for no tests" is about versions `-alpha.N`
([the owner's answers of 2026-11-11](../decision/wrapper-release-and-reviewer-owner-answers-of-2026-11-11.md)).
Neither product can have such a version:
their `detect` jobs refuse a suffix,
and [the player's release decision](../decision/music-player-releases.md) marks every release as a pre-release
because the project is under active development,
and asks that required checks stop publication in the production run.
