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
each with one writer and its own worktree under `.claude/worktrees/ci-*`:

- `fix/ci-every-workflow-follows-the-repository-rules`:
  the small workflows,
  zizmor in the push checks,
  this page.
- `feat/monorepo-task-core-exec-push-checks-test-every-changed-package`:
  `test.unit` of every TypeScript package.
- `refactor/cargo-publish-every-crate-shares-the-same-jobs`,
  `refactor/music-player-release-steps-are-tested-programs`:
  shell into tested programs.
  The first is finished and lands with one more test.
- `feat/monorepo-task-core-exec-push-checks-test-every-changed-rust-crate`,
  `feat/monorepo-task-core-exec-push-checks-lint-every-changed-rust-crate`,
  `feat/monorepo-task-core-exec-push-checks-test-the-windows-firewall-on-windows`:
  the Rust crates,
  all three on top of the TypeScript branch,
  so they land after it.
- `test/multi-two-window-programs-are-started-by-a-test`:
  the terminal and the file manager.
  No job runs their `test.wayland` tasks yet.
- `feat/config-pnpr-a-package-is-tested-before-it-is-published`:
  finished,
  and waits for the TypeScript branch,
  whose table of what a package's tests need of the runner it should use:
  without it eleven packages would be held back.
  Before it lands,
  the tests move to a job without the publishing token,
  for the reason the owner gave when the website's jobs were split:
  no credential beside code that does not need it.
  Written by Claude;
  the owner has not been asked about this one.
- `feat/monorepo-task-core-exec-push-checks-type-check-every-changed-package`:
  `lint.types` of every TypeScript package.
- `feat/linter-kotlin-tests-run-on-every-change`:
  the Kotlin linter's tests in the push checks.
- `feat/monorepo-task-core-exec-a-pants-command-that-would-run-nothing-is-refused`:
  [the owner's decision](../decision/a-pants-command-that-would-run-nothing-is-refused.md).

- `feat/ssg-aquati.cat-is-tested-before-it-is-published`.
- `feat/monorepo-task-core-exec-npm-packages-are-tested-before-they-are-published`,
  which also takes the inline scripts of `cache-prune.yml` and `kotlin-linter-publish.yml`.
- `test/multi-every-command-is-started-by-a-test`.
- `test/multi-three-web-packages-are-tested-in-a-browser`.
- `feat/test-harness-core-every-passing-file-names-its-test-count`:
  the owner's answer of 2026-12-24,
  "Line,
  and the runner checks it (Recommended)".

Being investigated:
why CodeQL loses its machine on the Rust crates.

Next,
not begun:
tests before a crate is published
(after `cargo-publish.yml` has landed),
a Gradle cache entry of its own for the Android checks
(after the Kotlin linter's push checks have landed),
a job that runs the `test.wayland` tasks
(after the Rust tests have landed),
and the Flatpak in the music player's release files
(after `music-player-release.yml` has landed;
[what its entry needs](../audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md),
section "What a release entry for this Flatpak needs").

GitHub's machines are what the work waits for most:
one run at a time for each writer,
and none for a commit that is no longer the head.

## Main is red and does not say why

- **No finished run on `main` shows these repairs yet**,
  all of 2026-12-24:
  the container start sites test,
  the clean-up of the `cargo-shadow` suite,
  the Android device tests,
  and jobs that turn red and name the check that failed.
- **`unit-pi-shared-subagent-driver` is red on `main`**
  since its tests fail when a user manager,
  Podman or a container image is absent instead of passing.
  The TypeScript branch gives the runner what they need.
- **Four of 38 finished push runs passed** in that window (360 more were replaced while waiting,
  which is intended:
  [push runs on main finish](../planning/push-runs-on-main-finish.md)).

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- **257 packages have test tasks that no workflow runs.**
  At most 20 have any test in CI.
  TypeScript in work.
- **65 of 71 Rust crates are never tested in CI**,
  and no check runs `lint.clippy` (62 crates declare it) or `format.rust.check` (27).
  In work;
  issue 1023.
- **257 of 262 `lint.types` tasks never run in CI**,
  so a type error reaches `main` unseen.
  Open.
- **The Android app's device tests did not compile**
  (`PeakSweepWorkerTest.kt:271`),
  which its new job in the push checks found on its first run.
  Fixed on `main` (`ef12cd658fc`);
  waiting for a run that shows the job green.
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
- **The Kotlin linter's tests run before a publish and not on a push.**
  Open.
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

- **29 checkouts left their token for every later step.**
  12 of them are in the small workflows,
  and 11 of those are changed;
  `npm-release.yml` keeps its token because it pushes.
  17 are in `cargo-publish.yml`,
  in work.
- **No workflow runs zizmor**,
  though it is in the lock file.
  In work.
- **CodeQL reads no Rust**,
  though the repository holds 71 crates.
  Two attempts (run 51677196341) lost their runner at the same place,
  while the crates were still being read.
  Under investigation.

## Workflows that break the repository's own rules

- **75 jobs had no time limit**,
  so one that hangs holds a runner for GitHub's six hours:
  51 in `cargo-publish.yml`,
  15 in the small workflows,
  6 in `music-player-release.yml`,
  3 in `ide-release.yml`.
  The small ones and `ide-release.yml` have limits now,
  sized from measured runs;
  the rest in work.
- **104 shell steps are over two lines**
  ([the limit](../planning/workflow-shell-line-limit.md)):
  86 in `cargo-publish.yml`,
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
- **`cargo-publish.yml` repeats its jobs for each of 19 crates**:
  57 jobs in 4,352 lines.
  In work.
- **64 steps use short options** (rule `LFF`).
  In work.
- **Two music player steps install a floating nightly toolchain**
  instead of the locked one.
  In work.

## Releases that no test ran against

Found by a review on 2026-12-24 and confirmed at the source.

- **No crate's tests run before it is published.**
  `cargo-publish.yml` and `crate-release.yml` only compile;
  an alpha version skips even `cargo check`
  (`package/crate-release/cli/src/release-steps.ts:350`).
  Open.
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
- **Ten of eleven build jobs compile released binaries with the runner's own Rust**,
  not the locked toolchain
  ([owner decision of 2026-11-15](../../.github/actions/rust-toolchain-setup/action.yml)).
  In work.
- **The archives of `forbidden-strings` and `monochromatic-lint` are never started or inspected** before their release.
  In work.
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
- **A second run of the Kotlin linter's tests runs none**:
  Gradle calls them up to date and the task ends with success.
  In work,
  with its push checks.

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
  which failed a Kotlin run on 2026-12-24;
  a rerun passed.
  [What is known](../troubleshooting/gradle-compose-plugin-rate-limit.md).
  Google's mirror of it is not tried on a runner yet.
  Open.

- **Six workflows that no longer exist on `main` are still active on GitHub**:
  `can-a-github-runner-boot-a-virtual-machine.yml`,
  `hosted-runner-container-gate-trial.yml`,
  `hosted-runner-specimen.yml`,
  `pants-ci-probe.yml`,
  `probe-403-again.yml`,
  `probe-release-403.yml`.
  Open.
- **A closure test names three package folders that are gone**
  (`ci-push-checks-closure-rust.unit.test.ts`,
  lines 383 to 385 and 430).
  Reported by another session.
  In work.
