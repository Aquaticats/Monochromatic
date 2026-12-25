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

- `feat/monorepo-task-core-exec-push-checks-test-every-changed-package`,
  whose first parts are on `main`,
  a manual run that names packages among them:
  Node where `subagent-driver` looks for it,
  and fewer pushes that test everything.
- `fix/multi-crates-whose-tests-lack-something-pass-on-a-github-machine` and
  `fix/multi-four-crates-pass-their-tests-on-a-github-machine`:
  the crates that are red there.
- `feat/monorepo-task-core-exec-push-checks-start-the-window-programs`:
  a job for the `test.wayland` tasks.
- `style/multi-every-rust-crate-is-formatted`:
  the crates without a format check,
  and a check that a crate has one.
- `fix/multi-packages-that-need-something-of-the-machine-pass-their-tests-on-github`:
  seven of the packages that are red on GitHub.
- `fix/multi-a-fresh-cost-log-lock-is-never-taken-for-the-old-one`:
  a fault those tests found,
  in two sister plugins.
- `fix/multi-no-task-lists-a-folder-while-it-is-built`:
  five tasks list a package's built files while a step of theirs rebuilds them.
  That turned `logger-fuzz` red in run 51706823465 on `main` before any of its tests ran.
- `feat/multi-gradle-builds-switch-to-the-other-library-site-by-themselves`:
  [the owner's answer](../decision/gradle-builds-switch-to-the-other-library-site-by-themselves-and-check-every-library.md),
  and a Gradle cache entry of its own for the Android checks.
- `feat/crate-release-cli-a-crates-tests-pass-before-it-is-published`:
  lands after the Rust tests;
  alphas stay out of it by the owner's rule of 2026-11-11.
- `feat/monorepo-task-core-exec-push-checks-run-the-browser-tests`:
  no workflow ran `//:test.browser` until 2026-12-24.
- `test/multi-typescript-functions-over-large-input-have-growth-tests`:
  a piece of the speed tests.
  The Rust piece and the one for hooks and key presses are done.
- `feat/music-player-release-holds-the-flatpak`
  ([what its entry needs](../audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md),
  section "What a release entry for this Flatpak needs").

Finished once,
now being brought up to `main`:

- `feat/config-pnpr-a-package-is-tested-before-it-is-published`.
  It is to use the table of what a package's tests need of the runner:
  without it eleven packages would be held back.
  Before it lands,
  the tests move to a job without the publishing token,
  for the reason the owner gave when the website's jobs were split:
  no credential beside code that does not need it.
  Written by Claude;
  the owner has not been asked about this one.

- `feat/crate-release-cli-a-release-publishes-the-commit-that-was-tested`:
  a crate release takes the tested commit and not whatever `main` holds,
  so nothing on `main` waits for a release and no release is refused because `main` moved
  ([why](../decision/no-commit-hold-between-a-release-dispatch-and-its-publication.md)).
- `feat/monorepo-task-core-exec-every-test-task-is-run-or-says-why-not`:
  the check for test tasks that no workflow runs,
  and the first group of them.

Next,
not begun:

- Gradle builds that check a recorded checksum of every library,
  after they switch library sites by themselves.

This computer is what the work waits for most
(load 92 on 30 threads at 2026-12-24T20:48-05:00,
while GitHub had 4 jobs running and none waiting),
so heavy checks run on GitHub:
`gh workflow run push-checks.yml --ref <branch> --field checks=package-tests --field packages='<folders>'`.
Branches land side by side,
each tested on `main` as it is.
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
- **Every push run on `main` checked the whole tree**,
  because no check found the record of its last pass behind the runs that were replaced before they started.
  Mended on `main` since 2026-12-24T21:30-05:00;
  the quick job's line "M of N checks hold a record" of the next run shows it.
- **Four of 38 finished push runs passed** in that window (360 more were replaced while waiting,
  which is intended:
  [push runs on main finish](../planning/push-runs-on-main-finish.md)).

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- **9 TypeScript packages are red on GitHub**,
  where the push checks test every one since 2026-12-24
  (run 51706823465 on `main` names these nine,
  six that are mended since,
  and `monorepo-task/core-exec`,
  whose four causes are mended since;
  until then at most 20 packages had any test in CI).
  Under `package/`:
  `doodle-widget/app`,
  `music-player/design`,
  `music-player/desktop-e2e`,
  `mutation-test/cli`,
  `mutation-test/cli-cargo-mutants`,
  `mvm/cli`,
  `pi-shared/subagent-driver`,
  `wg/core-allowedips`
  and `zfs/request-to-openzfs-kernel-device`.
  `subagent-driver` and `mvm` are with the session that owns them,
  the others in work.
- **A change to `package/monorepo-task/` tests all 211 packages**,
  an hour of machine time;
  18% of the merges of the last two weeks touched it.
  In work.
- **Ten Rust crates are red on GitHub**,
  where the push checks test every changed crate since 2026-12-24T21:46-05:00
  (until then 65 of 71 were never tested in CI).
  In their last run:
  `async-prompt/cli`,
  `codex-plugin/bash-limit`,
  `git-policy/cli.bench`,
  `ide/app`,
  `music-player/desktop-app`,
  `nested-wayland-session/cli`,
  `search-shadow/cli`,
  `trash-and-put-back/core-rust`,
  `wg/cli-quicker-exempt`
  and `zfs/request-to-openzfs-kernel-device`.
  `cli.bench` is with the wrapper's session,
  `desktop-app` with the music player's,
  the others in work.
  The first full run on `main` has not finished.
- **Two crates are unformatted and show red**:
  `async-prompt/cli` (92 files) and `git-policy/cli.bench`,
  found by the Rust lint job that is on `main` since 2026-12-24.
  Each belongs to a session that changes it.
- **More than twenty crates have no format check**
  because they are not formatted,
  `music-player/desktop-app` (361 files) first among them.
  Open.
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
- **`core-exec`'s own tests never run in CI**,
  and they are what pins the workflows.
  In work,
  with the TypeScript packages.
- **Code compiled for Windows only is never linted.**
  `lint.clippy` of `package/windows-firewall/command-app` checks the host target;
  the same holds for `service-app` and `windows-access-rust`.
  Reported by the session that develops them.
  In work.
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
  The terminal and the file manager are in work.
  `package-test-kinds.ts` in the push checks now fails a package that lacks a test its kind needs.
  The gaps it found are the entries of `unit_test_exempt_packages.json` that say "open gap":
  eleven commands and three web packages are briefed,
  and nobody has `monochromatic-file-manager-qt`
  and the two commands of `package/pi-shared/subagent-driver` yet.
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
- **18 shell steps are over two lines**
  ([the limit](../planning/workflow-shell-line-limit.md)):
  17 in `music-player-release.yml`,
  1 in `kotlin-linter-publish.yml`.
  In work,
  except the last.
- **13 inline Node scripts outside the release workflows have no test**,
  up to 91 lines long:
  `cache-prune.yml`,
  `kotlin-linter-publish.yml`,
  `pnpr-publish.yml`,
  `site-publish.yml`.
  In work,
  except `pnpr-publish.yml`.
- **10 steps use short options** (rule `LFF`),
  8 of them in `music-player-release.yml`.
  In work.
- **Two music player steps install a floating nightly toolchain**
  instead of the locked one.
  In work.

## Releases that no test ran against

Found by a review on 2026-12-24 and confirmed at the source.

- **No crate's tests run before it is published.**
  An alpha version skips even `cargo check`
  (`package/crate-release/cli/src/release-steps.ts:350`).
  In work.
- **The music player cannot be released today**:
  tests of the app fail on Windows and Alpine
  (runs 51679834933,
  51685083114 and 51688408322).
  With the session that owns the app.
- **The pnpr registry gets every package version after a build alone**
  (`package/config/pnpr/src/publish-planned-package.ts`).
  In work.
- **The music player's Linux and Android files ship without their suites**;
  Windows,
  macOS and Alpine run theirs.
  Open.
- **The IDE release runs none of the IDE's suites.**
  [The decision](../decision/ide-releases.md) records why;
  which of them could run is open.
- **`npm-publish.yml` and `site-publish.yml` skip tests their packages declare** beside `test.unit`.
  Open.
- **`npm-publish.yml` offers two packages**,
  so any other public package can only be published around it.
  Open.
- **On Windows,
  Node is checked against a list from the server it came from**,
  because the lock file records no Windows archive.
  Open.
- **`async-prompt-speed.yml` starts a downloaded release** without checking its attestation.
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

- **768 test files print nothing when they pass.**
  Their top suite has an empty name,
  as the README of `package/test-harness/core` advises,
  so a pass looks like a run that never started.
  In work.

- **`pants export-codegen` on a `run_shell_command` target does nothing and exits 0.**
  `//package/monorepo-task/core-exec:lint.oxlint` is one:
  it printed "No codegen files/targets matched" and passed while two findings stood.
  No workflow step names such a target today.
  [Such a command will be refused](../decision/a-pants-command-that-would-run-nothing-is-refused.md).
- **The push lint reads only changed files**,
  so a rule that starts to apply to an unchanged file shows up in the daily run alone.
  Open.

## Left over

- **Maven Central refuses GitHub's runners now and then** (HTTP 429),
  and Gradle then stops the build.
  In work.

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
- **A closure test names three package folders that are gone**
  (`ci-push-checks-closure-rust.unit.test.ts`,
  lines 383 to 385 and 430).
  Reported by another session.
  In work.
