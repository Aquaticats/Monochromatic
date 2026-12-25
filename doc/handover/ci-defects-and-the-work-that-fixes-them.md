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
as of 2026-12-24T21:45-05:00.

With a writer:

- `feat/electron-infra-core-window-tests-run-without-a-parent-session`:
  the window tests of the two Electron programs.
  The Rust programs' run in the Rust tests job on `main` since 2026-12-25T00:40-05:00.
- `feat/monorepo-task-core-exec-code-for-other-systems-is-linted`:
  Clippy over code that only Windows or macOS compiles.
- `feat/monorepo-task-core-exec-a-product-release-takes-a-commit-the-push-checks-passed`:
  the releases of the IDE and the music player.
- `test/multi-the-programs-before-every-command-count-their-disk-work`:
  the next piece of the speed tests.
- `fix/async-prompt-cli-the-fish-speed-test-tells-a-slower-build-from-chance`
  and `fix/advisor-claude-code-mcp-its-deadline-test-holds-on-a-busy-machine`:
  two tests that fail now and then with nothing changed
  (runs 51733104844 and 51727000959).
- `test/gradle-switch-library-sites-its-test-runs-on-github`,
  then the checksums of
  [the owner's answer](../decision/gradle-builds-switch-to-the-other-library-site-by-themselves-and-check-every-library.md),
  then a Gradle cache entry of its own for the Android checks.
- `feat/monorepo-task-core-exec-the-browser-job-runs-the-end-to-end-files`:
  the five end-to-end files of `dom/core` in the browser job,
  and a deploy of `player-page.yml` that waits for its page's test.
- the second bundle,
  on `fix/ci-every-workflow-follows-the-repository-rules`:
  a change of `core-exec` selects everything only for what a job runs,
  the end-to-end files in the browser job,
  three more silent forms of a rule file refused,
  browser builds that rename their files into place,
  the advisor's deadline test,
  and two slow orders of TypeScript code.
- `perf/monorepo-task-pants-build-a-build-step-finds-its-packages-without-reading-the-whole-store`:
  each step that uses `sandbox_setup` reads every entry a package has in pnpm's store,
  6,039 for one package,
  because entries of removed working folders stay.
- `perf/multi-two-slow-orders-take-linear-time`:
  the lint plugin on helpers written before their callers,
  and one comparison in `session-transcript`.
- `feat/crate-release-cli-a-release-publishes-the-commit-that-was-tested`:
  a crate release takes the tested commit and not whatever `main` holds,
  so nothing on `main` waits for a release and no release is refused because `main` moved
  ([why](../decision/no-commit-hold-between-a-release-dispatch-and-its-publication.md)).
- `feat/monorepo-task-core-exec-every-test-task-is-run-or-says-why-not`:
  the check for test tasks that no workflow runs,
  and the first group of them.
- `feat/monorepo-task-core-exec-the-container-tests-run-every-night`:
  the container tests of the list of tasks that no workflow runs.
- `fix/forbidden-strings-cli-words-joined-under-one-heading-are-refused`:
  three more forms of a rule file that match nothing and say nothing.
- `fix/config-rolldown-browser-builds-put-their-files-in-place-by-renaming`:
  a build that never leaves a listed file missing.
- `fix/ci-every-workflow-follows-the-repository-rules`:
  the prompt's speed test checks who built the release it starts.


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
- **Two of tonight's landings turned `main` red** (run 51706823465):
  the container ledger did not list the package tests' image pull
  and formatting put two Rust files over their line limit.
  All three are mended;
  no finished run has shown it yet.
  Since then every landing runs the repository lint over its files,
  the container ledger,
  and every test that reaches a changed file.
- **Four of 38 finished push runs passed** in that window (360 more were replaced while waiting,
  which is intended:
  [push runs on main finish](../planning/push-runs-on-main-finish.md)).

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- **Three TypeScript packages were red in run 51733266028**:
  `config/pnpr`,
  mended on `main` since 01:28,
  `crate-release/cli`,
  whose table of crates lacked the secret store (lands with the second bundle),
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
  To build,
  after the Kotlin linter's push checks have landed.
  Issue 1024.
- **Code compiled for Windows only is never linted.**
  `lint.clippy` of `package/windows-firewall/command-app` checks the host target;
  the same holds for `service-app` and `windows-access-rust`.
  Reported by the session that develops them.
  The Windows job of the push checks runs their tests and no Clippy.
  Open.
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
  The gaps it found are the entries of `unit_test_exempt_packages.json` that say "open gap":
  eleven commands and three web packages are briefed,
  and nobody has the two commands of `package/pi-shared/subagent-driver` yet.
- **249 packages have no speed test** (rule `HFM` in `AGENTS.md`).
  [An investigation sorted them](../audit/ci-speed-tests-which-packages-need-one-2026-12-24.md):
  28 have nothing to time,
  89 are libraries whose time is their caller's,
  and 132 need one.
  In this order:
  hooks and programs that run at every prompt,
  key or agent call;
  a count of files opened and programs started for the wrappers in front of every command;
  a Rust crate that holds the way `async-prompt` compares two programs in turns;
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
  In that trial 5,873 files were read without an error and 15 with one.
  The nightly run has not shown it yet.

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
  In work,
  with the registry branch.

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
- **The two product releases build only a commit the push checks passed**
  ([the proposal as built](../planning/a-product-release-takes-a-commit-the-push-checks-passed.md)).
  Still open:
  nobody runs the IDE's tests in the program (`gui` feature,
  `cli_process` included) or its `bin/` tests,
  the player's `test.e2e`,
  `test.release` and Android device tests,
  or any test on ARM64 Linux with glibc,
  though both releases ship ARM64 Linux files.
  A busy `main` often leaves a release commit that no run can prove,
  and the release is refused;
  the ways out need the owner
  ([the proposal as built](../planning/a-product-release-takes-a-commit-the-push-checks-passed.md)).
  No real release has passed the gate yet.
- **The private registry takes a package once the push checks passed its tests**,
  on `main` since 2026-12-25T01:28-05:00.
  The first publish of that kind has not run yet.
- **The music player's Linux and Android files ship without their suites**;
  Windows,
  macOS and Alpine run theirs.
  Open.
- **The IDE release runs none of the IDE's suites.**
  [The decision](../decision/ide-releases.md) records why;
  which of them could run is open.
- **`npm-publish.yml` offers two packages**,
  so any other public package can only be published around it.
  Open.
- **On Windows,
  Node is checked against a list from the server it came from**,
  because the lock file records no Windows archive.
  Open.
- **`async-prompt-speed.yml` starts a downloaded release** without checking its attestation.
  In work.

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
  so a rule that starts to apply to an unchanged file shows up in the daily run alone.
  Open.

## Left over

- **The root's own aggregate tasks can still read a folder while it is built**
  (`//:test.unit`,
  `//:lint` and their steps).
  The other 838 such tasks are mended on `main` since 2026-12-25T00:50-05:00,
  and a test in `package/monorepo-task/pants-build` keeps new ones out.
  In work,
  at its cause:
  the browser builds empty their folder before they write it.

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
