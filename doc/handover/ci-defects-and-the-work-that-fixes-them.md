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
as of 2026-12-25T07:36-05:00.

With a writer:

- `feat/monorepo-task-core-exec-a-product-release-takes-a-commit-the-push-checks-passed`:
  the releases of the IDE and the music player.
  When no run on `main` proves the commit,
  the release starts the push checks for it itself,
  because of 120 player commits a run on `main` would have proven 13.
- `perf/monorepo-task-core-exec-the-closure-check-compiles-each-dependency-once`:
  101 and 111 job minutes in the last two finished runs on `main`,
  a quarter of each.
- the seventh bundle,
  on `fix/multi-the-last-two-commands-are-started-and-npm-publish-offers-every-public-package`:
  the last two commands no test started,
  every public package in the list of `npm-publish.yml`,
  the last shell steps over the limit,
  and the disk counts of `backup-path/cli` and `fy/cli`.
- `fix/forbidden-strings-cli-its-container-tests-start-on-any-machine`:
  four container tests of the scanner build on an image that only one computer has.
- `perf/environment-launcher-starts-from-one-bundled-file`:
  a start of `launcher` opens 74 source files of ours,
  and took 126 to 138 ms where its bundle took 46 and an empty Node 25
  (measured in turns on 2026-12-25).
- `test/multi-how-fast-a-window-shows-its-first-picture`.
- `test/fs-id-cli-counts-the-disk-work-of-a-question`,
  then the same for `terminal-exec/cli`,
  `dependency-catalog/cli-tighten` and `file-enforcer/cli`.
- `ci/multi-apt-asks-only-ubuntus-own-lists`:
  `apt-get update` asks other vendors' package lists too,
  and one of them answered 403 from 2026-12-12 to 2026-12-16.
- `feat/monorepo-task-core-exec-every-package-has-a-speed-test-or-says-whose-test-covers-it`.
- `fix/monorepo-task-core-exec-every-download-tries-again-after-a-lost-connection`:
  eight programs start `curl` once;
  three seconds without `ziglang.org` turned a commit of `main` red on 2026-12-25.
- `ci/push-checks-the-eight-cargo-shadow-tests-that-need-the-io-controller-run`:
  GitHub's runner gives its user no `io` controller,
  so eight tests of `cargo-shadow/cli` run nowhere in CI.

A crate release publishes the commit it names,
whatever `main` does meanwhile,
since 2026-12-25T06:21-05:00
([how, and the rescue](../decision/releases-run-in-ci.md)).
The first real one,
an alpha of `before-enter`,
went through whole.
An alpha goes to GitHub alone,
so an upload to crates.io from a release branch has not been seen yet.

Both this computer and GitHub are full
(load 96 on 30 threads and all 20 machines running with 12 jobs waiting,
2026-12-25T00:49-05:00),
because most landings change what selects every package,
and then `main`'s run tests nearly everything for about 48 minutes.
So finished branches land in bundles:
one round of checks here and one run on GitHub for all of them.
A run that GitHub lists as queued can have most of its jobs running;
count jobs,
not runs.
Checks of one branch run on GitHub for the packages it changes only:
`gh workflow run push-checks.yml --ref <branch> --field checks=package-tests --field packages='<folders>'`.
A landing that finds `main` moved in the same area merges and checks again before it pushes.
A landing that changes a file other tests import runs every test that imports it:
on 2026-12-24 a landing broke `pants-setup.unit.test.ts` through a shared fixture and nobody had run it.

## Main is red and does not say why

- **The checks `main` had on the afternoon of 2026-12-24 are repaired**:
  run 51699631507 passed all of them but the lint of one research page,
  whose 287 links are mended since (`git log -- doc/research/prior-art-for-a-local-secret-store-2026-12-24.md`).
  Run 51706823465 is the first with this evening's new checks,
  the tests of every TypeScript package and Clippy and rustfmt of every crate among them,
  and shows the packages listed on this page red.
- **Run 51758577743** (commit `692736063dc`,
  2026-12-25T03:53-05:00) passed 37 of 41 checks,
  the Git wrapper's own suite among them.
  Red there:
  the lock check,
  for four crates of the secret store whose publisher or repository changed
  (reviewed;
  the exceptions wait for the owner)
  and five versions that were hours old when they were locked and are old enough since the afternoon of that day;
  the formatting of `music-player/paired-text`,
  mended;
  and the tests or the lint of `mvm/cli`,
  `core-exec` and `music-player/design`,
  each with a mend on `main` or on a branch.
- **A lock file can be written without anyone asking for the age or the publisher of a crate**,
  on this computer:
  an agent's shell finds `/usr/bin/cargo` before our shadow of it,
  and `cargo metadata --offline` writes a missing or stale lock file
  with the newest version the local index holds:
  so three lock files took crates that were hours old on 2026-12-25.
  The lock check on GitHub finds them,
  but only after the push.
  With the session of the Git wrapper:
  the shadow comes first,
  and judges every command that changes a lock file.
- **The account's hourly limit of GitHub calls was used up from about 04:40 to 04:49** on 2026-12-25,
  mostly by one script that read 3,300 logs.
  One program asks for all sessions since.
- **Four of 38 finished push runs passed** in that window (360 more were replaced while waiting,
  which is intended:
  [push runs on main finish](../planning/push-runs-on-main-finish.md)).

- **A push run took 65 minutes because of one job of 61.**
  On `main` since 2026-12-25T05:55-05:00 that job is three.
  The first run of `main` with it (51775608627) had its work done after 46 minutes,
  up to 23 of them waiting for machines other runs held;
  the seven runs before it took 48 to 80.
  Its longest job is now Clippy with 30 minutes.

- **The Android job fails on `main`**,
  because a program it starts imports a workspace package and the job installs none.
  The mend lands as a commit of its own.
- **The package store of this computer holds 92,402 entries of checkouts that are gone**,
  of 100,778
  ([which, and why](../troubleshooting/pnpm-global-virtual-store-keeps-an-entry-for-every-checkout-behind-a-link-override.md)).
  No build step reads them since 2026-12-25T06:59-05:00.
  They are not removed yet:
  each new worktree writes its own again,
  so the growth ends first.

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- **Three TypeScript packages were red in run 51733266028**:
  `config/pnpr`,
  mended on `main` since 01:28,
  `crate-release/cli`,
  whose table of crates lacked the secret store,
  mended on `main` since 2026-12-25T03:13-05:00,
  and `mvm/cli`,
  which hangs until its time limit and has a writer in its own session.
- **Every Rust crate passed its tests,
  Clippy and rustfmt on `main`** in run 51733266028 (2026-12-25T00:37-05:00),
  for the first time,
  with every package's Oxlint,
  the closure rule and the browser tests.
  The Git wrapper's own check `unit-git-policy-cli` was red there
  (`accepted_cases_match_evidence_and_cleanup`),
  with the wrapper's session.
- **Some crates have no format check yet.**
  `unit_test_exempt_packages.json` names each with its reason (`rust-format-check`),
  and `package-test-kinds.ts` fails for one that has neither the check nor a reason.
- **The Android app's device tests did not compile**
  (`PeakSweepWorkerTest.kt:271`),
  which its new job in the push checks found on its first run.
  Fixed;
  the job is green in run 51690219096.
- **That job downloads what only the tests need on every run.**
  Saved with the rest,
  the Gradle cache entry is about 1.2 GB,
  against the 650 MB that [the caching decision](../decision/ci-caching.md) allows for one.
  [Measured](../audit/gradle-downloads-of-the-android-checks-what-fills-them-2026-12-24.md):
  what only the checks need is 727 MB,
  151 MB of it a second Gradle distribution for the Kotlin linter's build.
  Without that,
  an entry of its own is 576 MB and fits the rule.
  Not built:
  it would save about 27 seconds of a run of about 20 minutes,
  by the audit's estimate.
  Issue 1024.
- **Code that only macOS or Windows compiles is not linted in every crate.**
  The three firewall programs have a Clippy target for Windows and always had;
  every other crate had none,
  and macOS code was never read.
  On `main` since 2026-12-25T05:08-05:00 the Rust lint reads it for each crate whose dependencies allow it from Linux;
  no run there has shown it yet.
  The rest are named with their reason in `unit_test_exempt_packages.json`
  (`rust-windows-clippy`,
  `rust-macos-clippy`);
  `file-manager/app`,
  `chromapm`,
  `monochromatic-lint` and the music player on macOS need a runner of that system.
- **Twelve tasks are named by hand** in `ci-push-checks-catalogue.data.ts`,
  which is why coverage did not grow with the repository.
  In work.

## Packages without the right kinds of tests

First count,
by a script that reads file names and text,
so each gap is confirmed before a test is written.
263 packages need tests;
13 have every kind.

- **Packages without a unit test,
  and commands no test starts.**
  The plugins' shipped bundles,
  three Rust commands,
  five Node commands and the structured-clone shim are tested on `main`.
  The terminal,
  the file managers and the browser selector are started in the nested compositor.
  `package-test-kinds.ts` in the push checks now fails a package that lacks a test its kind needs.
  The gaps it found are the entries of `unit_test_exempt_packages.json` that say "open gap".
  Two are left,
  both commands of `package/pi-shared/subagent-driver`.
  In work.
- **249 packages have no speed test** (rule `HFM` in `AGENTS.md`).
  [An investigation sorted them](../audit/ci-speed-tests-which-packages-need-one-2026-12-24.md):
  28 have nothing to time,
  89 are libraries whose time is their caller's,
  and 132 need one.
  In this order:
  hooks and programs that run at every prompt,
  key or agent call;
  a count of files opened and programs started for the wrappers in front of every command;
  the window tests' move onto `package/speed-comparison-in-turns/core-rust`,
  once `test/multi-how-fast-a-window-shows-its-first-picture` has landed with its own `comparing_first_windows.rs`;
  functions over large input,
  with `expectLinearTimeGrowth`,
  which nothing uses yet;
  the first picture of a window.
  Open.
- **Four packages that read text have no growth or fuzz test**:
  `css/cli`,
  `done/variant-postcss`,
  `linter/kotlin`,
  `linter/monochromatic-lint-closure`.
  In work for the two the review confirmed.

## Security

- **One checkout leaves its token for every later step**,
  the one in `npm-release.yml`,
  because that job pushes.
  Not a defect;
  28 others were repaired on 2026-12-24.
- **zizmor sees no program a step starts**,
  so a write to `GITHUB_PATH` or a download inside one is not among its findings.
  Its check runs in the push checks since 2026-12-24 and finds nothing in `.github/`.
  Not a defect of ours;
  those programs have tests.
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

## Workflows that break the repository's own rules

- **75 jobs had no time limit** on the afternoon of 2026-12-24.
  None is left,
  and `every-job-of-a-workflow-has-a-time-limit.unit.test.ts` keeps it so.
  A run on `main` has not shown the test yet.
- **`pnpr-publish.yml` still has shell steps over two lines**
  ([the limit](../planning/workflow-shell-line-limit.md)).
  It is the only workflow left with any,
  and no workflow holds an inline Node script any more
  (counted over every `run:` on 2026-12-25).
  Four steps are left,
  the longest 63 lines.
  In work.

## Releases that no test ran against

Found by a review on 2026-12-24 and confirmed at the source.

- **A crate is tested before it is published,
  and no real release has shown it.**
  On `main` since 2026-12-24T22:34-05:00;
  a dry run passed (51714064672).
  Alphas wait for no tests by the owner's rule of 2026-11-11.
  Their two jobs,
  `publish-crate-alpha` and `create-release-alpha`,
  passed in a real release on 2026-12-25
  (run 51730315635,
  `git-policy-cli` 0.6.1-alpha.143,
  published from its own release branch).
  No crate has gone to crates.io from such a branch yet.
- **The music player cannot be released today**:
  one test of the app fails on macOS
  (run 51723983874,
  `folders_read_ahead_tests.rs`),
  and every other platform passed in that dry run.
  With the session that owns the app.
- **The pnpr registry gets every package version after a build alone**
  (`package/config/pnpr/src/publish-planned-package.ts`).
  In work.
- **The two product releases publish only after the push checks passed their suites**
  ([the decision](../decision/a-product-release-takes-a-commit-the-push-checks-passed.md)).
  Still open:
  nobody runs the IDE's tests that need a graphics card or the `gui` feature,
  or its `bin/` tests,
  the player's `test.e2e`,
  `test.release` and Android device tests,
  or any test on ARM64 Linux with glibc,
  though both releases ship ARM64 Linux files.
  No real release has passed the gate yet.
- **No single dry run of the music player has passed on every platform at one commit.**
  The test that failed on macOS is mended:
  a dry run of macOS alone passed all 2,374 tests on 2026-12-25 (run 51770634398);
  the other platforms passed the day before,
  at an earlier commit (run 51723983874).
  A release proves it,
  and the owner wants no rehearsal of everything as a routine.
- **The private registry takes a package once the push checks passed its tests**,
  on `main` since 2026-12-25T01:28-05:00.
  The first one (run 51748270337) sent out 105 versions
  and held 4 for red tests of theirs or of what they need.
  It ended 89 minutes after the push:
  65 of them were the push checks,
  which tested nearly every package,
  and 12 a wait for a machine.
- **The music player's Linux and Android files ship without their suites**;
  Windows,
  macOS and Alpine run theirs.
  Open.
- **The IDE is released without its suites.**
  The owner,
  on 2026-12-25 at about 04:12,
  asked whether a release goes out only after its tests have passed on exactly that commit:
  "Wait for the tests".
  In work,
  with the music player's.
- **`npm-publish.yml` offers two packages**,
  so any other public package can only be published around it.
  In work.
- **On Windows,
  Node is checked against a list from the server it came from**,
  because the lock file records no Windows archive.
  chromapm cannot record one yet:
  its list of platforms has Linux and macOS only
  (`package/chromapm/cli/src/toolchain/update_resolve.rs`).
  Open.

## Tests that pass without testing

Found by a review on 2026-12-24 and confirmed at the source or by the session that owns the package.

- **`test.unit` of the Android app runs its TypeScript tests only.**
  `test.unit.app` runs the Kotlin ones.
  To join them,
  whatever runs every package's `test.unit` must first be able to install the Android toolchain or leave this package out.
  Open.
- **`test.hetzner`,
  `test.gcloud` and `test.ovh` of `package/mvm/cli` pass when the credential is missing.**
  In work by the session that owns them.
- **Five test files of `package/pi-shared/subagent-driver` pass without a user manager or Podman.**
  In work by the session that owns them.

Not a defect:
`test.push-check` of `package/cargo-shadow/cli` leaves tests out and ends with success by the owner's decision of 2026-11-15,
and names each one it left out.

## Tools that say yes without looking

- **The push lint reads only changed files**,
  so a rule that starts to apply to an unchanged file showed up in the daily run alone.
  On `main` since 2026-12-25T05:08-05:00 a push that changes a rule lints the whole tree;
  no run there has shown it yet.

## Left over

- **The root's own aggregate tasks can read a file that a build beside them removes**
  (`//:test.unit`,
  `//:lint` and their steps),
  when an older build is still there and the name of a chunk changed.
  No build empties its folder any more since 2026-12-25T05:18-05:00,
  and a fresh checkout as in CI does not meet this.
  Open.

- **Many tests and checks run in no workflow**
  ([the list of 2026-12-24](../audit/test-tasks-that-no-workflow-runs-2026-12-24.md)).
  Examples are the script tests of `forbidden-strings/cli`,
  the Node tests of `ide/app`,
  every `test.container` task,
  the `verify.extension` tasks of the Pi plugins
  and the end-to-end files of `dom/core`.
  First comes a check that every such task is run by CI or named with the reason why not,
  with the ones that need only Node;
  then containers,
  then fuzzing,
  benchmarks and mutation runs by schedule.
