# What the push checks need to run through Pants

Status:
unapproved and non-final,
written by the Pi run `what-the-push-checks-need-to-run-through-pants` on 2026-12-17 (America/Toronto morning).
Owner acceptance:
none recorded.
Review by another vendor:
none.

What this page did and checked:
read `.github/workflows/push-checks.yml`,
its two composite actions,
the push-checks programs and README of `package/monorepo-task/core-exec`,
the Pants decision and migration plan,
the CI caching and mise-free CI decisions,
the pilot page on branch `docs/what-pants-costs-with-many-checkouts-and-one-package`,
and the jobs and logs of the last ten finished runs of `push-checks.yml`.
Open:
no Pants workflow was run,
no result store was persisted across GitHub runs,
and issue 1658 remains held.

## Which steps start tasks through task-run today

The workflow runs one check per step or loop program.
The addresses below keep today's `//package/<path>:<task>` form first
and give the Pants address from the migration plan second,
where `:` becomes `.` ([the plan](task-slice-pants-migration.md),
"Task names").

### Quick job

- `Prepare the pnpm dependencies and the gitignored local outputs` runs `task-run prepare:pnpm`.
  In Pants this is the root spec `//:prepare.pnpm`.
  The pilot generator emitted no root tasks,
  so this target is open work.
- `pnpr config drift` runs `task-run //package/config/pnpr:check:config`
  through `ci-push-checks-drift-check.ts` (`DRIFT_CHECK=pnpr-server-config`).
  In Pants it is `//package/config/pnpr:check.config`.
- `Check every committed plugin bundle against its source` runs
  `//<plugin>:build` for every package with tracked files under `bundle/node/` or `dist/`
  through `ci-push-checks-plugin-bundles.ts`.
  The job log of run `50081955386` names nine bundles:
  `package/claude-code-plugin/bash-output-filter`,
  `claude-spawn`,
  `correction-reminder`,
  `cost-dismissal`,
  `guardrail`,
  `prompt-time`,
  `session-start-housekeeping`,
  `stop-reminder` and `terminal-title`.
  Each becomes `//<plugin>:build` with the dot separator.
  Because these builds write the committed bundle into the checkout,
  the pilot's sandbox finding applies:
  a sandboxed task's writes do not reach the checkout,
  so each needs a workspace environment or declared outputs with a materializer
  (pilot page,
  "Tasks that write into the checkout").
- `Run the container-limit ledger test, which reads every tracked file` runs
  `task-run //package/container-limit/core:test:unit`.
  In Pants it is `//package/container-limit/core:test.unit`.

The other quick steps run no task through `task-run`:
`forbidden-strings-cli-install.ts` and `forbidden-strings-cli-scan.ts`,
`ci-push-checks-lint-changed.ts` (which starts `monochromatic-lint` by name),
the three drift checks that run `file-enforcer` or `chromapm` directly,
`ci-push-checks-plugin-bundles-changed.ts`'s Git comparison,
`catalog-specifiers-negative-control.ts`,
and `ci-push-checks-status.ts` are direct Node or tool programs.

### Oxlint package job

- `Prepare the pnpm dependencies and the gitignored local outputs` runs `task-run prepare:pnpm`.
- `Lint the packages this push selected with Oxlint` runs
  `task-run //package/config/oxlint:build:js:node` once as preparation,
  then for each selected package that needs a build it runs
  `task-run //<folder>:build` or `task-run //<folder>:build:js` through `ci-push-checks-oxlint-program.ts`,
  and then starts the `oxlint-wrapper` directly from Node rather than through `task-run`.
  Under Pants these are `//package/config/oxlint:build.js.node`,
  `//<folder>:build` or `//<folder>:build.js`,
  and the package target `//<folder>:lint.oxlint` for the lint itself.

The run log of `50081955386` shows the selected package `package/pi-shared/subagent-driver`
and its `build:js` and `build:js:node`;
other runs in the sample select many packages,
up to the whole repository when a shared input changes.

### Heavy Linux job

- `Run the fast-subset tasks this push selected` runs the selected ones of eleven tasks
  through `ci-push-checks-heavy-linux.ts`:
  `//package/logger/core:build`,
  `//package/upstream-fork/p-map:build`,
  `//package/toml-edit/core:build`,
  `//package/forbidden-strings/cli:build`,
  `//package/linter/monochromatic-lint:build`,
  `//package/logger/core:test:unit`,
  `//package/upstream-fork/p-map:test:unit`,
  `//package/toml-edit/core:test:unit`,
  `//package/forbidden-strings/cli:test`,
  `//package/linter/monochromatic-lint:test`,
  `//package/git-policy/cli:test:unit`.
  Each becomes the same address with `:` changed to `.`.
- `Run the logger burst-capacity guard, fuzz smoke and its coverage gate` runs six task-run lines
  through `ci-push-checks-check-tasks.ts`:
  `//package/logger/core:build`,
  `//package/logger/core:test:burst-capacity`,
  `//package/logger/core.fuzz:lint:types`,
  `//package/logger/core.fuzz:test:unit`,
  `//package/logger/core.fuzz:fuzz -- --budget 3000`,
  `//package/logger/core.fuzz:fuzz:coverage`.
- `Run the toml-edit fuzz smoke, the conformance suite and the coverage gate` runs ten lines:
  `//package/toml-edit/core:build`,
  `//package/toml-edit/core:lint:types`,
  `//package/toml-edit/core.conformance:lint:types`,
  `//package/toml-edit/core.conformance:test:unit`,
  `//package/toml-edit/core.fuzz:lint:types`,
  `//package/toml-edit/core:test:unit`,
  `//package/toml-edit/core.fuzz:test:unit`,
  `//package/toml-edit/core.fuzz:fuzz -- --budget 3000`,
  `//package/toml-edit/core.conformance:test:conformance`,
  `//package/toml-edit/core.fuzz:fuzz:coverage`.
- `Type-check the wrapper fuzz sidecar against the wrapper` runs `//package/git-policy/cli.fuzz:lint:types`.
- `Rust lockfile frozen install` runs `cargo-shadow install --frozen-lockfile` directly,
  not through `task-run`.

The `-- --budget 3000` lines need task argument forwarding,
which the pilot generator does not emit yet
(pilot page `doc/planning/task-slice-pants-pilot.md` on branch
`docs/what-pants-costs-with-many-checkouts-and-one-package`,
"How far the generator reaches").

### Host evidence jobs

- `Linux host evidence checks` runs three `check-tasks` steps through `task-run`:
  `semantic-bridge-linux` runs `//package/oxlint-plugin/prefer-readonly-parameter-type:build:js:node`,
  `:test:semantic-bridge-host` and `:test:external-consumer-host`;
  `env-local-json-host` runs `//package/test-harness/core-matrix:build`,
  `//package/test-harness/core-matrix:test`,
  `//package/env-local-json/core:build`,
  `:test:unit`,
  `//package/search-fetch/core:build`,
  `:test:unit`,
  `//package/search-fetch/mcp:buildAndTest`,
  `//package/search-fetch/pi-plugin:verify:extension`,
  `//package/search-fetch/cli:buildAndTest`;
  `env-local-json-container` runs `//package/env-local-json/core:build` and `:test:container`.
  In Pants all are the same addresses with `:` changed to `.`;
  `//package/search-fetch/mcp:buildAndTest` is one of the 71 root tasks the pilot generator does not emit yet.
- `fs-id-linux` runs `node package/fs-id/core/src/host-evidence.ts` directly.

The macOS and Windows semantic bridge jobs each run the same three
`prefer-readonly-parameter-type` tasks through `check-tasks`,
and the `fs-id` macOS and Windows jobs run the same direct Node program.

## Where the store of results lives between two runs

Pants' local store is `~/.cache/pants/lmdb_store` by default
(`local_store_dir`,
pilot page "Result reuse across checkouts").
On a developer machine it is shared across checkouts.
The pilot found that a sandboxed task's result is reused across checkouts,
while a local-workspace task's default cache scope is `session`:
its result lasts one Pants invocation and is not reused by the next invocation.
Setting `cache_scope = "success"` skipped workspace side effects without restoring their output,
so the repository now gives every checkout-writing target (builds,
Cargo targets,
generators and build chains) `cache_scope="session"`,
and read-only workspace checks keep `cache_scope="success"` with their built inputs
(`:build_outputs` and `//:workspace_sources_<package>`) in their execution dependencies.
Sandboxed execution remains the way to reuse a result across checkouts for a task whose effect is not a checkout write.

Between two GitHub-hosted runs there is no running local store:
each job gets a fresh runner,
and `~/.cache/pants/lmdb_store` and `.pants.d` die with it.
The repository has no result store of its own:
no workflow uploads task results as artifacts,
and no Pants remote store is configured or proposed in this repository's decisions.
The only storage that survives from one push run to the next is GitHub's own Actions cache.
The passed-run records live in GitHub's run list and step names,
not in a repository store.

### GitHub Actions cache

- Size limit:
  10 GB for the repository
  ([the caching policy](../decision/ci-caching.md),
  "Size budget against the 10 GB cap").
  At 2026-12-17T15:13Z the API reported 13 active entries of 8,084,338,119 bytes.
- Eviction:
  at the cap GitHub evicts the least recently used entry of any workflow,
  and an entry unread for 7 days is also evicted.
  `.github/workflows/cache-prune.yml` runs daily and deletes superseded entries of each
  listed family on each ref and entries of branches GitHub no longer has.
  Restore and save run only on `main`.
- Fetch cost,
  from the caching policy's own measurements:
  restores of 172 MiB,
  530 MiB,
  931 MiB and 129 MiB took 2 s,
  10 s,
  16 s and 7 s;
  saves took 3 to 5 s for 172 to 262 MiB.
  The wrapper fuzz sidecar entry of 253 MiB compressed restored in 2 to 15 s and saved in 3 to 5 s.
  A Pants probe entry of 45,597 bytes restored in 1 s.
- The policy's rule for a new large family:
  an edit to `doc/decision/ci-caching.md` first,
  entries under 650 MB compressed,
  and a family pattern in `cache-prune.yml`.

### Pants store sizes and the probe measurement

The pilot page gives Pants' resident memory,
not an on-disk store size:
an idle `pantsd` holds about 140 to 160 MiB PSS per checkout,
143 to 147 MiB after a build,
ten checkouts stayed at 1.57 GiB PSS (1.92 GiB RSS) idle,
and one whole-repository checkout peaked at 0.29 GiB PSS
(pilot page "Idle cost and the smallest bound" and "Memory against today").
The pilot page reports no size for `lmdb_store`.

The separate probe page on branch `docs/the-push-checks-start-through-pants-without-mise`
measured one Linux runner (run `49975441767`,
2026-12-17):
`~/.cache/pants` was 1,875,968 bytes on disk in 96 files,
all under `lmdb_store`,
and its GitHub cache entry was 45,597 bytes;
`~/.cache/nce` was 2,339,847,753 bytes on disk in 16,978 files
and 174,007,530 bytes as a cache entry (about 166 MB);
`.pants.d` was 1,766 to 2,856 bytes.
Those two cache entries were saved on a feature branch and are unreadable from `main`;
the page says the local store bought nothing observable there because workspace tasks ran again.
Caching a sandboxed result store of the whole repository has not been measured,
so its size and restore cost are unknown.

## What Pants makes needless, and what it does not replace

### Checks that work out for themselves what a push changed

Pants builds a target graph and keys results on declared inputs.
Its `--changed-since` and `--changed-dependents=direct|transitive` exist in 2.33.2
(`pantsbuild/pants` tag `release_2.33.2`,
`src/python/pants/vcs/changed.py`),
and the probe branch exercised them on a throwaway fixture:
a changed package source selected its source target and transitive dependents,
and changed documents or ignored files selected nothing.

The current plan program does that job itself,
per check:
`ci-push-checks.ts` runs `ci-push-checks-plan.ts` over the catalogue's `reads` patterns
(`ci-push-checks-catalogue.data.ts`),
closes over the workspace and Cargo dependency graph (`ci-push-checks-manifests.ts`),
reads the record of each check,
computes changed paths with its own two-commit Git diff (`ci-push-checks-git.ts`),
deepens the shallow checkout to the oldest record it may read
(`ci-push-checks-history.ts`),
selects packages for Oxlint (`ci-push-checks-oxlint-package-selection.ts` and its siblings),
and decides whether a plugin bundle's range affects a build
(`ci-push-checks-plugin-bundles-range-check.ts`).
Pants can make this duplicated change analysis needless once the generated `BUILD` files:
declare the shared inputs the catalogue names (`SHARED_INPUT_PATTERNS`),
declare workspace `workspace:*` and Cargo `path =` dependency edges,
emit the root tasks and argument forwarding,
and handle a shallow clone whose base commit is missing
(a fixture case exited 1 with `Invalid symmetric difference expression <base>...HEAD`).
Until then Pants' `--changed-since` cannot decide these checks:
the pilot generator declares none of those shared inputs or cross-package edges,
and a change to root `mise.toml` returned no package target.

### Records of passed runs

The per-check record steps,
their carry tokens,
the marker versions,
the run-list and jobs reads of `ci-push-checks-records-*`,
and the Oxlint red-package state exist to remember across runs what already passed.
Pants' result cache is itself such a record:
a target whose inputs match has a stored result
and runs no task.
That can make the passed-run records needless only when the result store survives between runs
and is trusted for the same range.
Today it does not:
workspace-writing targets use `session` cache scope,
read-only workspace checks use `success` only when their sources and built inputs match,
a GitHub runner's `lmdb_store` is discarded after the job,
and the only measured cache entry is 45 KB in workspace mode with no reused result.
A persisted sandboxed store would need its measured size and a GitHub cache family first,
and its keys would replace the record markers.
Until that exists the records are still what skips unchanged checks on the next push.

### What Pants would not replace

- Direct Node programs and the status job:
  `forbidden-strings-cli-install.ts`,
  `forbidden-strings-cli-scan.ts`,
  `ci-push-checks-lint-changed.ts` and its `monochromatic-lint` invocation,
  the three `file-enforcer` and `chromapm` drift checks,
  `catalog-specifiers-negative-control.ts`,
  the `fs-id` host evidence programs,
  `ci-push-checks-status.ts` and the job's `outputs:` wiring.
- The tool setup:
  `task-cli-setup` installs Node and pnpm,
  `repo-tools-setup` installs `chromapm`,
  `file-enforcer`,
  `git-policy-cli`,
  `monochromatic-lint`,
  `nextest` and `cargo-shadow`,
  and the heavy job installs `pkg-config` and the Rust toolchain with `rust-src`,
  `clippy` and `rustfmt`.
  Pants does not supply those.
- GitHub Actions itself:
  the triggers,
  concurrency groups,
  checkouts,
  permissions,
  secrets,
  the status job's single status,
  and the cache service with its cap and pruning.
- The plugin-bundle comparison after a build:
  Pants can run the build target,
  but the check still has to compare the working tree's built files with the commit.
- Host evidence outside Pants' supported runners:
  Windows has no `scie-pants` asset and no installed WSL distribution,
  so `semantic-bridge-windows` stays outside Pants;
  `fs-id` on macOS and Windows is a direct Node program anyway.
  On macOS arm64 Pants starts but a `system_binary` shim calling `node` failed in the probe run.
- Issue 1658's build guard:
  the owner's answer of 2026-11-10 is "Hold until Pants (Recommended)",
  and issue 1658 stays open
  (`doc/handover/questions-for-the-owner.md`,
  "Build guard on unit tests that read built output (issue 1658)";
  `package/monorepo-task/core-exec/README.md`).
  The eight packages outside `GUARDED_PACKAGES` remain unguarded until the owner revisits it.

## What a run would cost in minutes, before and after

I took the last ten finished runs of `push-checks.yml`
that ran to a conclusion rather than being replaced as cancelled:
nine pushes and one daily schedule,
from `49985490703` (2026-12-17T05:39:59Z) to `50081955386` (2026-12-17T14:57:14Z).
The newer completed runs before and after them in the list were cancelled replacements
that ran only part of the quick job.
All ten failed in the final status job,
which named failed checks
(`lint`,
`git-policy-cli-fuzz`,
`plugin-bundles`,
`unit-container-limit-core` or `semantic-bridge-windows`);
their jobs ran to completion,
so their times are what a push costs.

Minutes below round each job's wall time up to a whole minute,
as GitHub bills a runner,
counting every runner as paid.

Before,
per run and in total:

- `49985490703`:
  51 minutes (quick 3,
  Linux host evidence 2,
  Oxlint 26,
  heavy Linux 19,
  status 1).
- `50001592294`:
  41 minutes (quick 3,
  Oxlint 18,
  heavy Linux 19,
  status 1).
- `50008215781`:
  31 minutes (quick 3,
  heavy Linux 19,
  Linux host evidence 3,
  Oxlint 5,
  status 1).
- `50020377309`:
  30 minutes (quick 3,
  heavy Linux 5,
  Oxlint 21,
  status 1).
- `50024200333`:
  10 minutes (quick 3,
  heavy Linux 3,
  Oxlint 3,
  status 1).
- `50025121258`:
  34 minutes (quick 3,
  Linux host evidence 3,
  heavy Linux 25,
  Oxlint 2,
  status 1).
- `50036503356`:
  58 minutes (quick 3,
  heavy Linux 19,
  semantic bridge Windows 4,
  Linux host evidence 3,
  Oxlint 21,
  semantic bridge macOS 2,
  fs-id macOS 2,
  fs-id Windows 3,
  status 1).
- `50045884310`:
  10 minutes (quick 3,
  heavy Linux 6,
  status 1).
- `50081081028`:
  10 minutes (quick 3,
  heavy Linux 6,
  status 1).
- `50081955386`:
  11 minutes (quick 3,
  Oxlint 2,
  heavy Linux 5,
  status 1).

The ten total 286 billed runner-minutes,
from 10 to 58 minutes a run,
with the two middle values 11 and 30.
By job across the ten:
heavy Linux 126 minutes,
Oxlint 98,
quick 30,
Linux host evidence 11,
status 10,
Windows semantic bridge 4,
macOS semantic bridge 2,
macOS fs-id 2,
Windows fs-id 3.
The work inside the steps that start tasks through `task-run` is most of the time:
11,748 seconds of step time across the ten,
with all other steps 3,635 s,
including the plan step 238 s and the record steps 5 s.

After Pants,
with the realistic case today where no result is restored across runs:

- Keep the task bodies at their current times.
  Every Pants job pays the launcher and bootstrap:
  the cold Linux probe measured a launcher download under one second and `pants --version` 13 s (`49975441767`);
  the warm probe restored 174 MB in 4 s and bootstrapped in 2 s.
  Add the pilot's first Pants invocation startup of 5 to 6 s
  (a first command took 5.13 s with the daemon against 5.87 s without).
  Using 19 s for a cold Pants job and 11 s for a cached one,
  and leaving every other step unchanged,
  the ten runs bill 293 minutes cold and 288 minutes with the bootstrap cache.
  Against 286 that is a rise of 7 or 2 minutes across ten runs;
  the cached case crosses a minute boundary in two runs and the cold case in four.
- Removing the plan step and the record steps does not lower any of the ten runs' bill:
  those steps take seconds and the minute rounding absorbs them,
  so the result stays 288 or 293 minutes.
- Pants' measured first-run overhead with a warm daemon is small for small tasks
  (model-pool `lint:oxlint` 2.66 s against `task-run` 2.71 s,
  `lint:types` 2.89 against 0.82 s,
  `test:unit` 2.38 against 2.79 s) and larger for a large lint (subagent-driver `lint:oxlint` 26.38 against 16.77 s).
  It pays 0.40 to 0.44 s of `node_modules` setup in each new sandbox,
  which the ten runs' task-run steps do not pay per task.
  That overhead is not included in 293 or 288 minutes;
  applying it to the eleven-task heavy loops or the many-package Oxlint runs would raise them further,
  not lower them.
- A result hit takes 0.14 to 0.25 s with a warm daemon,
  so a run in which tasks hit a restored store would bill less than 286 minutes.
  No such store exists between GitHub runs,
  its size for the whole repository is unmeasured,
  and a GitHub cache entry has a 10 GB repository cap with 8.08 GB already in use.
  I therefore cannot give a measured after number lower than 288 minutes;
  the lower cost waits for a persisted result store and its measurement.

## An order of steps, each reversible alone

Each step below can be reverted by its own commit without undoing the steps before it.
The generated `BUILD` files are disposable and `task-run` stays until the last step.

1. Bring Pants into the locked tools and the Pants job setup.
   Before:
   the tool row is in `chromapm.lock.json` with its archive and SHA-256,
   the launcher version is pinned,
   and `pants.toml` disables anonymous telemetry and sets the local store.
   Change:
   add the tool row and a setup step that installs the launcher and caches only `~/.cache/nce`
   under a key of the Pants version,
   launcher version,
   runner OS and architecture and `pants.toml` hash;
   add the cache family to `doc/decision/ci-caching.md` and `cache-prune.yml` before saving it on `main`.
   Undo:
   remove the step and tool row;
   no check calls Pants yet.
   Evidence for the cache shape:
   probe run `49975441767`,
   174 MB compressed entry,
   restore 4 s.
2. Generate `BUILD` files from the `mise.toml` corpus for the simplest package tasks and add a
   Pants invocation beside `task-run`.
   Before:
   the generator covers the chosen package's task names,
   the build dependency that reads built output is declared,
   `.gitignore` is a root input,
   and the dual-run diff of the chosen package matches Mise and `task-run`
   (the pilot's nine model-pool tasks passed and produced byte-identical `index.mjs` and `.d.mts`).
   Change:
   commit generated `BUILD` files and a manifest of their inputs;
   `task-run` still runs every check,
   and a test or workflow variable switches one check to Pants.
   Undo:
   switch the variable back;
   delete the generated files and generator commit.
3. Move the quick job's one Pants task (`//package/container-limit/core:test.unit`) and the root `//:prepare.pnpm` gap.
   Before:
   the generator emits root tasks including `//:prepare.pnpm`,
   and the quick job's Pants bootstrap and sandbox `node_modules` setup work on a fresh runner.
   Change:
   replace only those two `task-run` lines with Pants targets,
   keeping the same step outcome and record.
   Undo:
   restore the two `task-run` lines;
   the bootstrap cache may stay or go with step 1.
4. Move the Oxlint job's package builds and `lint.oxlint` targets.
   Before:
   the generator emits the selected packages' `build` and `build.js` and `lint.oxlint` targets,
   declares the oxlint config and plugin build inputs,
   and declares the workspace dependencies the lint reads;
   the Oxlint check still judges exit status and summary lines from Pants' stderr capture,
   whose `[INFO]` framing differs from child streams.
   Change:
   `ci-push-checks-oxlint-changed.ts` invokes the Pants targets in place of `task-run` builds
   and the wrapper spawn.
   Undo:
   restore the old runner functions;
   each target is independent.
5. Move the heavy Linux fast-subset loop.
   Before:
   the eleven targets exist with their declared inputs and cross-package edges,
   task argument forwarding is not needed here,
   and the loop's per-task outcomes and records still work;
   `--timeout` above the default 30 s is emitted on every generated target.
   Change:
   `ci-push-checks-heavy-linux.ts` calls Pants per selected target
   and publishes the same `<check-id>-outcome` lines.
   Undo:
   restore the loop's `task-run` program;
   the targets stay unused if desired.
6. Move the three fuzz and conformance steps' task lists.
   Before:
   argument forwarding (`-- --budget 3000`),
   `fuzz:coverage` and the conformance target are generated
   and the dual-run outputs match;
   the `logger.fuzz` file-sink red endures on its own cause.
   Change:
   replace `ci-push-checks-check-tasks.ts`'s `task-run` lines with Pants specs.
   Undo:
   restore the `TASKS` lines to `task-run`.
7. Move the Linux host-evidence task lists and the macOS semantic bridge.
   Before:
   the `buildAndTest`,
   `verify.extension` and `test.container` targets are generated,
   the macOS `system_binary` shim can find `node`,
   and the container limits are passed through the generated environment.
   Change:
   switch `semantic-bridge-linux`,
   `env-local-json-host`,
   `env-local-json-container` and `semantic-bridge-macos` tasks to Pants.
   Undo:
   restore their `TASKS` lists;
   Windows and fs-id stay direct Node programs.
8. Remove the plan's duplicate change analysis.
   Before:
   the generated `BUILD` files declare the shared inputs and workspace/Cargo dependency edges,
   and a check of the plan against Pants' changed-target answers agrees on a sample of pushes,
   including a shallow clone with a missing base commit and a root-config change.
   Change:
   replace the catalogue's `reads` closure,
   per-check ranges and history deepening with Pants' changed-target selection,
   or keep the plan as a shim that asks Pants for targets.
   Undo:
   restore the plan program;
   it is untouched until this step.
9. Remove the passed-run records and carry steps.
   Before:
   a result store persists between GitHub runs,
   its measured size fits the 10 GB cache cap with a policy amendment and prune family,
   and a sandboxed result hit is shown to replace a carried pass for an unchanged target.
   Until then this step stays undone and the records remain.
   Undo:
   restore the record contract and marker version.
10. Remove `task-run` and the `task.ts` mirrors once no workflow line starts them.
    Before:
    every push-checks line uses Pants or a direct program,
    the root tasks (`prepare.pnpm`,
    `buildAndTest`,
    `verify.extension`) exist in Pants,
    Windows semantic bridge has a chosen non-Pants path and no `task-run` remains in other workflows.
    Change:
    delete the CLI,
    the mirrors and the workflow setup's `task-run` shim.
    Undo:
    revert the deletion;
    `mise` remains for people until a separate decision.

## One line for each issue

- Issue 1658,
  "Package test:unit tasks run dist-importing unit tests without a build dependency":
  held by the owner's answer of 2026-11-10,
  "Hold until Pants (Recommended)";
  left as it is and still open.
