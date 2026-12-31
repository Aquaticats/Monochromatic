# Test, lint and build tasks that can pass without testing

A record of 2026-12-24,
kept as the reviewing agent wrote it.
Written by a Pi run on the reviewer or writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What became of each finding stands in [the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Paths under `~/temp/agent` are gone.

Review only;
no worktree file changed,
no workflow started,
no GitHub write.
Report and evidence are also in `~/temp/agent/ci-audit-test-tasks-that-test-nothing-scratch/keep/{report,evidence}.md`.


## Findings, worst first

### 1. The repository's own Pants command does nothing for 204 targets, including the root test tasks

`AGENTS.md` (`CM3`,
lines 982 to 983) tells every reader to run a package task with `pants --no-pantsd export-codegen //package/<path>:<target>` and a root task with `//:<target>`.
`export-codegen` accepts only codegen targets;
on a `run_shell_command` target it prints `[WARN] No codegen files/targets matched.` and exits 0 (the measured runs of 2026-12-24 are recorded in `doc/handover/ci-defects-and-the-work-that-fixes-them.md:214` and `doc/planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md:160-237`).

Reading all 310 committed `BUILD` files (4,615 `adhoc_tool`,
204 `run_shell_command` targets):
204 named targets are `run_shell_command`,
and 50 have a test,
lint,
build,
verify or check name,
including:

- root `//:test` (`BUILD:988`),
  `//:buildAndTest` (`BUILD:1135`),
  `//:test:browser` (`BUILD:1029`),
  `//:test:browser:chromium`/`firefox`/`webkit` (`BUILD:1048-1066`),
  `//:test:e2e` (`BUILD:1038`);
- `//package/monorepo-task/core-exec:lint.oxlint` (`BUILD:187`,
  the brief's known example) and `:lint.parse` (`BUILD:211`);
- `//package/music-player/android-app:test.instrumented.device` (`BUILD:249`);
- `//package/ide/app:test.native` (`BUILD:289`),
  `:test` (`BUILD:231`),
  `:test.syntax` (`BUILD:1163`);
- `//package/music-player/desktop-app:test` (`BUILD:130`);
- the `test.mutation`,
  `test.filter`,
  `test.selected`,
  `test.sweep`,
  `test.sweep.control` and `native.test.*` targets.

What it lets through:
any caller following the rule (agent or person) sees exit 0 and no test,
lint or build ran.
A corrected scan of tracked live files (all extensions,
excluding historical docs) found no workflow step invoking one of these 50 through `export-codegen` today;
the 19 live references are all in fixtures or dated planning docs,
so the damage is manual and future invocations.
The guard that would catch a new wrong command,
`package/monorepo-task/core-exec/src/pants-goal-target-compatibility.unit.test.ts`,
only matches literal `pants ... export-codegen <address>` strings in tracked live files,
and its package's `test.unit` is not among the checks the push-checks workflow runs.

Smallest fix:
a thin `pants` wrapper installed by `repo-tools-setup` that refuses `export-codegen` on a `run_shell_command` target (or rewrites it to `run`),
and a change of `CM3`/`CM5` to state which goal each target kind takes.

Rule broken:
`CM3`,
`CM5`.

### 2. 298 Android Kotlin host unit-test files are run by no task

`package/music-player/android-app/app/src/test` holds 298 `*Test.kt` files.
The only Gradle unit-test invocations in the repository are two filtered tasks:

- `//package/music-player/android-app:test.heading` (`BUILD:180-182`) runs `./gradlew :app:testDebugUnitTest --tests '*.DeckHeadingWiringTest' --tests '*.DeckLayoutRulesTest' --tests '*.DeckOwnRowWiringTest' --tests '*.TabletopRowHopWiringTest.thePlayerScreenHopsTheDecksOwnText'`;
- `//package/music-player/android-app:test.file-details` (`BUILD:197-199`) names three more classes.

The package's `test.unit` (`BUILD:146`) is `root-unit-test-discovery`,
which globs only `*.unit.test.ts` (TypeScript),
so it passes with the Kotlin suite untouched.
`package/music-player/android-app/README.md:59` tells a person to run the whole suite by hand (`./gradlew :app:testDebugUnitTest --no-daemon --console=plain`);
no Pants target and no workflow does.
The other androidTest files are device tests behind the manual `test.instrumented` tasks.

What it lets through:
a change that breaks almost any Music Player Android logic passes `test.unit` and every CI check;
only the handful of named wiring classes are ever run.
Fix:
add a `test.kotlin` target running `./gradlew :app:testDebugUnitTest --no-daemon --console=plain` with no `--tests` filter,
and make `test.unit` depend on it.
Rule:
`PKG`,
`TCV`;
it is also the owner's "if the pkg doesn't have tests defined that CI of them would need,
fix that too" where the tests exist but are never wired.

### 3. The only cargo-shadow CI suite returns 0 after leaving 8 tests out

This finding was closed on 2026-12-31:
the switch `CARGO_SHADOW_PUSH_CHECK` is gone,
and a run that leaves a test out ends with status 69 at GitHub too.
That morning the silent status 0 had hidden 172 tests for half an hour:
an empty home had taken the user's service manager away from them.

`package/cargo-shadow/cli/bin/test-suite.ts` leaves tests that print the `cargo-shadow tests: not run [name]: reason` line out of its totals (lines 69-81,
510-516).
`test.push-check` (`package/cargo-shadow/cli/BUILD:151-160`) sets `CARGO_SHADOW_PUSH_CHECK=1`,
and lines 510-515 turn the left-out ending into status 0.
`package/cargo-shadow/cli/README.md:5576-5577` states that on the hosted runner 164 of the 172 delegated-control tests pass and the other 8 are left out with that line;
line 5652 documents that `test:push-check` reports status 0 after printing them.
The only push-checks step for this package is `pants --no-pantsd export-codegen //package/cargo-shadow/cli:test.push-check` (`.github/workflows/push-checks.yml:827`).

What it lets through:
`cargo-shadow`'s sole CI test step is green while 8 tests never run (six in `control_group_stop::leftover_tests`,
`inherited_limits::...`,
`round_sixteen_tests::...`,
per README 5577-5588),
so a regression in those controls passes CI.
The repository's decision of 2026-11-15 made the default `test` task exit 69 so a caller must accept the degradation explicitly;
`test.push-check` accepts it silently.
Smallest fix:
have `test.push-check` exit 69 as `test` does,
or run the 8 controls in a container on the runner as `test`'s `OWN_RUNTIME` path does.
Rule:
`TCV`,
`TRV`.

### 4. mvm's live provisioning test tasks pass after provisioning nothing

- `package/mvm/cli/src/backend/hetzner/provision.expensive.unit.test.ts:55-60`
- `package/mvm/cli/src/backend/gcloud/provision.expensive.unit.test.ts:77-81`
- `package/mvm/cli/src/backend/ovh/provision.expensive.unit.test.ts:120-126`

Each reads an environment variable or credential and,
when absent,
asserts `false` against `false` and returns.
`package/mvm/cli/BUILD:322`,
`:341`,
`:360` (`test.hetzner`,
`test.ovh`,
`test.gcloud`) run these files directly,
so with no token/key set `pants --no-pantsd export-codegen //package/mvm/cli:test.gcloud` (and `:test.hetzner`,
`:test.ovh`) exits 0 having called no cloud API and tested nothing.
They are not marked `tags=["manual"]`.
`root-unit-test-discovery --all` includes `.expensive.` files too,
so the same three pass there.
Fix:
throw when the authorization variable is absent,
or move these files out of test tasks and keep them as manual targets.
Rule:
`PP8`,
`TRV`.

### 5. Eleven early returns make 5 subagent-driver test files pass when no user manager answers

`package/pi-shared/subagent-driver/src/a-scope-starts-inside-the-runs-unit-against-a-real-manager.unit.test.ts:290,301-303`,
`path-in-a-unit-property-against-a-real-manager.unit.test.ts:305,317-319,333-335`,
`the-git-folders-a-unit-may-write.unit.test.ts:491,695-697,768-770,914-916`,
`an-agent-container-ends-when-its-run-ends.unit.test.ts:514-517,524-526,546-548`,
`a-podman-hand-over-answers-version-with-no-search-path.unit.test.ts:294-297,304-306`.

Each calls `noManagerReason()` (or probes for podman) and on absence does `console.log(... skipped ...); return;`,
so the test body runs no assertion and the harness reports a pass.
The path file alone covers 10 cases under this return (9 `AWKWARD_NAMES` values plus `absent-cache`,
lines 55-65 and 313-335).
On any host or container without a `systemd --user` manager (including GitHub hosted Ubuntu runners without loginctl linger,
the condition `push-checks.yml:817-824` works around for cargo-shadow) all these cases pass while checking nothing.
Fix:
follow `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md` (fail unless an explicit acknowledgement variable is set),
or give CI the lingering manager.
Rule:
`PP8`,
`TRV`.

### 6. Package `test.unit` exits 0 when every unit file is `.expensive.`

`package/monorepo-task/core-exec/src/root-unit-test-discovery.ts`:
lines 601-610 throw when `discovered === 0` ("it would report success without running a test");
lines 614-616 handle `discovered > 0` but `files.length === 0` (every `*.unit.test.ts` contains `.expensive.`,
excluded at lines 498 and 512) with only `console.error(... runs no file ...)`;
line 618 skips the run when `files.length === 0`,
so `main()` returns and the process exits 0.

No package has only expensive unit files today (all 211 `test.unit` packages checked),
so this is latent,
but renaming one file to `*.expensive.unit.test.ts` turns `test.unit` green with no test.
The guard `package/monorepo-task/core-exec/src/expensive-tests-have-owners.unit.test.ts` only asserts a file is named by a target or README,
not that a task runs it,
and globs only `package/*/*/src/**` (line 99).
Fix:
throw in the `files.length === 0` branch like the `discovered === 0` branch.

### 7. `package/ide/app:test.bin` silently drops one test file

`package/ide/app/BUILD:409` lists 39 `bin/*.test.ts` files as `--test` arguments,
while `package/ide/app/bin` holds 40:
`bin/bring-what-the-build-embeds.test.ts` is missing (two tests;
its name appears in no `BUILD` target or README).
`test.unit` only discovers `*.unit.test.ts`,
so the dropped file is run by no task and no command.
`package/terminal/app:test.bin` and `package/forbidden-strings/cli:test.scripts` match their folders today.
Fix:
add the file,
and make the task or a control fail when a `bin/*.test.ts` file is not in the list (derive the list instead of keeping it by hand).

### 8. `bash-poke:test.tui` exits 0 with all three cases skipped inside a Pi session

`package/pi-plugin/bash-poke/src/tui.expensive.unit.test.ts:112-124` sets `skip: 'skipped inside a Pi session; ...'` on every `it` (lines 463,
499, 527) whenever `PI_CODING_AGENT` is set and `BASH_POKE_TUI_VERIFY` is not `1`.
`package/test-harness/core/src/it.ts:160-165` logs `[SKIP]` and returns;
the suite exits 0.
`push-checks.yml:934` runs `export-codegen //package/pi-plugin/bash-poke:test.tui`;
CI does not set `PI_CODING_AGENT`,
so CI runs the three cases,
but any agent-run task passes with zero tests.
Fix:
set `BASH_POKE_TUI_VERIFY=1` in the task's `extra_env_vars`,
or make the in-session branch exit non-zero instead of reporting a passed suite.

### 9. `tofu:test.external-caches` has no assertion when the cache files are absent

`package/config/tofu/BUILD:303-305` wraps all three checks in `if (existsSync('src/cache_AS41231.txt'))`,
`if (existsSync('src/cache_tor_relays.txt'))` and `if (existsSync('src/cache_resolved_hosts.json'))`,
with no `else`.
The three files are tracked today,
so it checks them now;
deleting or moving them makes the task exit 0 after checking nothing.
Fix:
fail when none of the three exists.

## Suspicions not confirmed

### `test.instrumented.device` hiding a failure beyond finding 1

I read `package/music-player/android-app/bin/instrumented-runner.ts`:
`checkInstrumentationResult` rejects missing required classes,
assumption skips,
failures and zero executed cases (lines 319-372);
the `catch`/`finally` rethrows `primaryError` (lines 696-748);
and `BUILD:249` is a `run_shell_command` propagating the child status through `run-task-with-forwarded-arguments.ts`.
The only failure-hiding path I confirmed is the `export-codegen` no-op in finding 1 (and the class filter letting a caller check 1 class instead of the 7 in `FULL_SUITE_CLASSES`).
What would settle it:
run the task on a device whose `am instrument` returns a failing test and compare exit statuses;
then run `pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented.device`.

### The guard for wrong Pants goals never runs in CI

`pants-goal-target-compatibility.unit.test.ts` lives in `package/monorepo-task/core-exec`,
and I did not find `core-exec:test.unit` among the fast-subset tasks or the push-checks steps I read.
What would settle it:
the full list of `TASKS` entries in `.github/workflows/push-checks.yml` compared with that package address;
I did not print every heavy-job step.

### The 8 cargo-shadow tests on current main

The count comes from the package README (measured 2026-11-27 and updated later);
I did not run the suite (a full release nextest run would violate the read-only and no-synthetic-load rules).
What would settle it:
one push-check run's log for the `cargo-shadow-suite` step on the commit being audited.

## What I did not get to

- I did not run `pants`,
  any test suite,
  Gradle,
  nextest or podman:
  this was a read-only review and I avoided writing caches or generating load.
  Every claim above is from committed source,
  BUILD files and recorded runs.
- Of the 204 `run_shell_command` targets I read every command string's target/kind and the 50 test/lint/build-looking names,
  not all 204 bodies line by line (the other 154 are publish,
  fuzz,
  inspect,
  format and run tasks).
- I did not audit the 20 `.mjs`/`.ts` test scripts in `package/music-player/design` (hand-rolled scripts rather than the harness).
- I did not audit the Rust `#[ignore]` tests' owners beyond grouping them by package and checking whether the package has a `--run-ignored` target;
  I did not verify each owner actually runs the ignored test.
- I did not audit `package/git-policy/cli`'s e2e/ZFS guest recipes,
  `package/linter/kotlin`'s Gradle test target,
  `package/monorepo-task/pants-build`'s generators,
  or the `lint` aggregates of the Rust crates (where `lint` is `cargo check` and separate `lint.clippy`/`format.rust.check` targets exist but are outside the brief's test-task shape;
  noted,
  not ranked).
- I did not re-check `BUILD` files outside `package/` except root `BUILD` targets used by workflows.
