# CI defects found from 2026-12-24T16:47:00-05:00 on

**Written by Claude**,
session "CI setup coverage and rule enforcement".
No review by another vendor has read this page yet.
The owner has accepted nothing in it so far.

## What this page is for

The owner,
on 2026-12-24:

> Currently our CI setup isn't good enough or expansive enough and many violate our own rules.
> Fix it.

> Yes,
> and I can estimate at least 100 big things wrong with our CI right now.

> And many packages don't even have any form of CI,
> which violates multiple rules.

> If the pkg doesn't have tests defined that CI of them would need,
> fix that too.

> Yes,
> and some packages don't have the correct kinds of tests.
> That should be fixed too.

> Coordinate well with other sessions.

Each entry says what is wrong,
what shows it,
and where it stands.
The reviews behind many of them are kept as they were written:
[releases that ship untested](../audit/ci-review-of-2026-12-24-releases-that-ship-untested.md),
[checks that stay green](../audit/ci-review-of-2026-12-24-checks-that-stay-green.md),
[test tasks that test nothing](../audit/ci-review-of-2026-12-24-test-tasks-that-test-nothing.md)
and [which missing tests are real](../audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md).
Only confirmed defects are listed.
An entry leaves this page when its fix is on `main` and a run there shows it.

## Where the work stands

Open branches,
each with its own worktree under `.claude/worktrees/ci-*`,
as of 2026-12-27T04:40:57-05:00.
Runs on GitHub and landings go through user units,
`ci-gate-<name>` and `ci-landing-queue-<number>`,
which outlive the session that started them;
their logs are `gate-<name>.log` and `queue-<number>.log` in the evidence folder of the session.

Being worked on:

- The long checks people wait for move to Namespace machines.
  The owner,
  on 2026-12-26:
  "I just bought Namespace.so "Business" plan and logged in to nsc.
  Run everything that can save >=12min per run AND people/agents may wait for on nsc instead of gh."
  and
  "And namespace has better caching capabilities.
  Use them well."
  What the trials measured,
  what runs there and what it costs stand in [the CI provider decision](../decision/ci-provider.md)
  and in [core-exec's README](../../package/monorepo-task/core-exec/README.md).
  Still open:
  - Count the empty cache volumes again on 2026-12-28,
    and the units of that day with them;
    if more than one in five is still empty,
    try a compiler cache that lies on no single computer (`nsc cache sccache`).
  - The namespaced Cargo test of `cargo-shadow/cli` failed once at GitHub without saying why
    (run 52042551878);
    every such failure now prints its last lines,
    and the Git session repeats the test a hundred times on a rented machine
    (unit `loop-pch-6360`,
    `doc/handover/cli-git-rust-implementation.md`).
  - `starting-and-watching-programs` waits for a run that meets its red (issue 7329).
  - Nobody knows why the Orca test of a Slint window fell silent beside other crates twice
    (runs 51985617526 and 52003101050);
    the next silent run prints the session's log,
    Orca's log and the processes,
    and shows the cause.
  - Decided here,
    open to the owner's veto:
    a run of somebody else's fork stays on GitHub's machines,
    and a release reads no cache a branch can write.
- **The first night with the container and fuzz checks has yet to show the mends**,
  and no night has run the fuzz check yet;
  the next schedule run shows it.
  The wrapper's session is checking the other test of `git-policy/cli:native.test.container`
  that failed by itself.
- **Lint and inspection tasks that no job runs** (issue 1023):
  21 inspections of `ide/app` use a container or a window,
  and none could go into a job as it was
  ([what each did, and what to try next][inspections-that-can-run-in-the-push-checks]).
  Eleven of them are the guard inspections,
  which a nightly check runs now.
- **The Android job's longest leg** is the app's own unit tests
  ([where the time goes](../planning/where-the-android-unit-tests-leg-spends-its-time.md)).
  Since 2026-12-27 the job neither builds nor checks the app's Rust part again while nothing in it changed,
  so the times its three legs are cut by are to be taken again from the first run of `main` that kept it.
- The narrowed checks have not run yet:
  no pull request has yet run with the checks narrowed for a version-only pull request
  or a new package-list entry,
  and no daily update has yet taken the plugin bundles GitHub built
  or renewed the five lists of measured times from the nightly run,
  which starts at 04:17 UTC.
- **`main` passed every push check again at 04:27 on 2026-12-27** (run 52086901771).
  One test is known to turn it red now and then:
  `watch_does_not_copy_conflict_markers_and_names_the_source` of `file-enforcer/core-rust`,
  because the watch really copies a source that is still being written;
  `fix/file-enforcer-core-rust-a-source-is-read-once-its-writer-has-closed-it` mends the watch.
- The Rust tests and Clippy take two Namespace machines above ten expected minutes
  on `perf/monorepo-task-core-exec-two-namespace-machines-for-a-long-rust-job`:
  1,215 seconds became 813 and 974 became 408 (run 52087038391).
  Before it lands,
  each machine has to answer for itself,
  so that both keep their caches when a crate is red.
- Both product releases ship ARM64 Linux files that no test ran on.
  `feat/a-product-release-runs-its-tests-on-arm64-linux-too` gives their tests a second machine;
  it lands only after a green dry run of both,
  because the player's next alpha starts by itself.
- **`main` passed every push check last at 04:27 on 2026-12-27** (run 52086901771).
  Run 52116756598 (13:37 UTC) took 17.5 minutes,
  run 52107348207 before it 57.
  Red after the mends of that day,
  each with a session that has it:
  the Hyper-V tests of `mvm`,
  which take several times as long since the merges between 05:18 and 06:41 of that day
  (`perf/mvm-cli-the-hyper-v-commands-are-as-quick-as-before`),
  `automatic_cleaning_in_a_real_manager` of `podman-shadow`,
  the speed test of `putting-a-hook-into-every-shell/core-rust`,
  and the owner's new lint rules.
- **The Rust tests and Clippy take two Namespace machines above ten expected minutes** since 2026-12-27T08:26-05:00.
  What is open:
  the time of the first long run of `main` against the 813 and 408 seconds measured in run 52087038391.
- **Both product releases test on ARM64 Linux too** since 2026-12-27T09:09-05:00.
  One desktop test of the player is red there and is itself at fault;
  the player's session mends it before the next release that is no alpha
  (`fix/music-player-the-film-stretch-test-decides-by-state`).
- **The guard inspections of the source navigator run at night** since 2026-12-27T05:47-05:00,
  for the cases whose code or test changed.
  The first nightly run (52099269565) went over all 580 cases in 40 to 72 minutes a leg and found 53 red.
  Their mends are on `main` since 2026-12-27T09:41-05:00:
  the script counted a test twice that starts itself again (33 cases),
  the scripts did not build a server their window tests start (17),
  two texts were old,
  and one safeguard had no test that noticed its absence.
  What is open:
  the nightly run of 2026-12-28 has to pass them,
  then issue 1023 gets its answer.
- **The nightly run holds at most 12 of GitHub's 20 machines** since 2026-12-27T09:31-05:00;
  before that it held 19 while branch checks and releases waited.
  What is open:
  the peak and the length of its first run,
  on 2026-12-28 at about 11:07 UTC.
  The simulation says 12 machines and 200 minutes.
- **`package/agent-wall/cli` lacks a speed test.**
  Its type check,
  Clippy,
  format and the bounds of its containers and release jobs are on `main` since 2026-12-27T09:49-05:00.
  The speed test waits for three writers of another session that split its files.
  A Codex session of the owner writes the package,
  and messages do not reach it.
## Main is red and does not say why

- Two container tests have no measured time:
  `test.gate-image` of the ZFS request crate,
  a target of its own since 301ba7642c1 (2026-12-26T06:22-05:00),
  and its `test.tooling`,
  which holds the time from before.
  The first green run on GitHub that has them gives both
  (`ci-push-checks-container-tests-times.data.ts`).
  The crate's own tests no longer build that image,
  which took about seven minutes.
- **The package store of this computer holds 104,643 dead entries**,
  of 113,193 counted on 2026-12-27
  ([which, and why](../troubleshooting/pnpm-global-virtual-store-keeps-an-entry-for-every-checkout-behind-a-link-override.md)).
  No build step reads them since 2026-12-25T06:59-05:00.
  They are not removed yet:
  each new worktree writes its own again,
  so the growth ends first.

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- Windows or macOS code is not linted where its dependencies need a compiler of that system.
  On `main` since 2026-12-25T05:08-05:00 the Rust lint reads it for each crate whose dependencies allow it from Linux.
  The rest are named with their reason in `unit_test_exempt_packages.json`
  (`rust-windows-clippy`,
  `rust-macos-clippy`);
  `chromapm`,
  `monochromatic-lint` and the music player on macOS need a runner of that system,
  and the others name a dependency that compiles only for one system,
  or a session changing the crate.
  Open.

## Packages without the right kinds of tests

First counted on 2026-12-24:
263 packages needed tests and 13 had every kind.
On 2026-12-27 the package test kinds check judged 285 packages and found none missing.

- **Four packages still need a speed test** (rule `HFM` in `AGENTS.md`),
  counted on 2026-12-27:
  `chromapm/cli`,
  `git-policy/cli`,
  `music-player/design` and `music-player/search-core`,
  all in the work of other sessions.
  On 2026-12-24 there were 249.
  Since 2026-12-25T09:50-05:00 a package without one is refused unless `speed_test_entries.json` says why:
  on 2026-12-27 the test is still to be written for 4,
  another package's test covers 62,
  and nothing in it takes time for 42.
  Which package needs which test is in [the audit](../audit/ci-speed-tests-which-packages-need-one-2026-12-24.md).
  The entries "covered by" come from what imports what,
  and nobody has followed each through a run.
  Written one package at a time.
- `no-arrow-function` reads a file again for arrow functions inside each other.
  Three rules like it were mended since 2026-12-25;
  this one is known and held by its test,
  and is to be rewritten to one pass.
- **Nested phrases of `i18n-compose/core` take the square of their depth**,
  because the joined text is copied whole at each level to read its last character.
  Its test of 2026-12-25 measures a depth no page reaches
  and holds the known behavior,
  so it says when that changes;
  the next step is to join each level without copying the text below it.
- `music-player/desktop-e2e` loads every session's code at each start
- **`no-arrow-function` reads a file again for arrow functions inside each other.**
  Its test holds the known behavior.
  Decided by Claude on 2026-12-27:
  not rewritten,
  because no file here nests them deep enough to cost time.
- **Nested phrases of `i18n-compose/core` take the square of their depth**,
  because the joined text is copied whole at each level to read its last character.
  Its test measures a depth no page reaches and says when that changes.
  Decided by Claude on 2026-12-27:
  not rewritten before a page needs it.
- **`music-player/desktop-e2e` loads every session's code at each start**
  (about 15 times an empty Node program,
  by its test of 2026-12-25).
  `music-player/readme-gallery` imports a subcommand's code only when it is asked for,
  and `terminal-recording/windows-desktop-video` imports mvm functions
  from their own modules rather than the package index.
  Next:
  `desktop-e2e` imports only the session it runs.

## Security

- **CodeQL reads no `package/git-policy`**,
  the largest crate.
  Its extractor fills the machine's memory and GitHub shuts the machine down,
  with the crate's test files left out too
  (run 51705971074;
  [the investigation](../audit/codeql-loses-its-machine-on-the-rust-crates-2026-12-24.md)).
  All other Rust is read every night in two parts since 2026-12-24T22:06-05:00
  (until then none was).
  The first night (run 51772185611,
  2026-12-25T05:41-05:00) read 6,065 files without an error and 15 with one;
  the longer part took 58.5 of its 90 minutes.
  Next:
  a part or runner that reads `package/git-policy` without losing its machine.

## Releases that no test ran against

Found by a review on 2026-12-24 and confirmed at the source.

- A crate is tested before it is published,
  and no non-alpha release has shown it.
  On `main` since 2026-12-24T22:34-05:00;
  a dry run passed (51714064672),
  and alphas wait for no tests by the owner's rule of 2026-11-11;
  their two jobs passed in a real release on 2026-12-25 (run 51730315635).
  No crate has gone to crates.io from a release branch yet,
  so the first non-alpha crate release proves both.
- The two product releases run their own tests before publishing
  ([the decision](../decision/a-product-release-runs-its-own-tests.md)).
  Still open:
  nobody runs the IDE's tests that need a graphics card or the `gui` feature,
  or its `bin/` tests,
  the player's `test.e2e`,
  `test.release` and Android device tests,
  or any test on ARM64 Linux with glibc,
  though both releases ship ARM64 Linux files.
  No non-alpha release has passed the new tests job yet;
  the next step is to run the remaining tests there and pass one.
- No single dry run of the music player has passed on every platform at one commit.
  The test that failed on macOS is mended:
  macOS alone passed all 2,374 tests on 2026-12-25 (run 51770634398),
  and the other platforms passed the day before at an earlier commit (run 51723983874).
  A release proves it at one commit,
  and the owner wants no rehearsal of everything as a routine.
- **On Windows,
  Node is checked against a list from the server it came from**,
  because the lock file records no Windows archive.
  chromapm cannot record one yet:
  its list of platforms has Linux and macOS only
  (`package/chromapm/cli/src/toolchain/update_resolve.rs`),
  and its README says Windows is not a host at all (`package/chromapm/cli/README.md`,
  "Lock rows").
  Next:
  a Windows platform row and archive in chromapm,
  or this check stays.

## Tests that pass without testing

Found by a review on 2026-12-24 and confirmed at the source or by the session that owns the package.

- `test.unit` of the Android app runs its TypeScript tests only.
  `test.unit.app` runs the Kotlin ones.
  To join them,
  whatever runs every package's `test.unit` must first be able to install
  the Android toolchain or leave this package out.
  Open.

## Left over

- Most packages that `npm-publish.yml` offers cannot publish yet.
  It offers every public package,
  40 on 2026-12-27,
  and `npm-publish-offers-every-public-package.unit.test.ts` keeps the list so.
  The [decision record](../decision/npm-publishing.md) names it as the trusted publisher
  of `logger/core` and `fs-path/core` only;
  each other one first needs [a first publish by hand](../runbook/publish-npm-package-first-time.md).
  The install check of its workflow failed for 19 packages on 2026-12-25:
  16 need a package of this repository that npm does not hold at that version,
  and `config/dprint`,
  `ownership-marker/foreign-borrowed` and `pnpm-override/stub-throwing` fail it as they are built.
  Open.

- **Two commands of `package/pi-shared/subagent-driver` answer bad input badly**,
  found by their new tests on 2026-12-25.
  `check-a-start-after-a-merge-to-the-drivers-source` ends with a `NotAnOrdinaryFileError` stack
  and no "no round started" lines when the driver dies before it writes anything
  (`what-a-run-folder-without-a-turn-holds.ts` reads the `bin/` folder as a file).
  `hold-the-write-and-sync-probe` ends with an uncaught stack and status 1 on a bad command line
  (its status 2 is never reached),
  refuses `--help`,
  and its `--print-the-start-line` does not quote a word that holds a space.
  Open.

- The root's own aggregate tasks can read a file that a build beside them removes
  (`//:test.unit`,
  `//:lint` and their steps),
  when an older build is still there and the name of a chunk changed.
  No build empties its folder any more since 2026-12-25T05:18-05:00,
  and a fresh checkout as in CI does not meet this.
  Open.

- **235 of 1,432 test,
  lint and inspection tasks run in no workflow**,
  each with its reason in `ci-push-checks-test-tasks-no-job-runs.data.ts`
  (2026-12-27;
  the check counted 1,197 that jobs run and 235 listed;
  [what the test tasks were on 2026-12-24](../audit/test-tasks-that-no-workflow-runs-2026-12-24.md)).
  Most need arguments,
  a rented machine,
  a person's hardware or hours:
  the long fuzz runs,
  the benchmarks and the mutation campaigns have no schedule yet.
  Two short fuzz runs are push checks (`logger-fuzz` and `toml-edit-fuzz`);
  `git-policy-cli-fuzz` only type-checks its package.
- **Every start of a built command reads its own sources again**,
  to notice that it is stale:
  23 files before `terminal-exec` opens a terminal,
  counted on 2026-12-25.
  And a command built from many modules opens each:
  56 of one library for one `backup-path`.
  `launcher` starts from one bundled file since 2026-12-25T08:49-05:00;
  if that holds,
  the other small commands can follow it.

[inspections-that-can-run-in-the-push-checks]: ../planning/which-inspections-of-the-source-navigator-can-run-in-the-push-checks.md
