# A daily update that finishes within a minute

Status:
unapproved and non-final,
written by the round of 2026-12-20,
citing no owner acceptance and building nothing.
The owner's answer in [the owner answers of 2026-12-19][owner-answers]
section "A daily update finishes within a minute" settles that "Each whole run" must finish in about a minute,
and that the redesign is written up and waits for a yes before anything is built.
The same answer leaves "what the update moved" and "already failing" named by label alone,
so this page explains each and puts it to the owner as a question.
The measurements are in issue 7117 and in the journal cited under "Measurements".

## What a run does today

`package/monorepo-task/core-exec/systemd/toolchain-daily-update.timer` fires daily,
with `Persistent=true` and `RandomizedDelaySec=2h`,
and starts `toolchain-daily-update.service`.
The service is a oneshot with no `[Install]` section,
runs the checkout's own `package/monorepo-task/core-exec/src/daily-update.ts` through the environment launcher,
and its caps come from `SERVICE_LIMITS` in `daily-update-timer-install-logic.ts`.
The owner's words that started it are in [the toolchain plan](toolchain-always-latest.md),
section "Owner's words":
"Make the plan file always track latest and set up a systemd cronjob to update EVERYTHING (not just rust) daily."
and "Move anyway,
fix forward".

### Start-up

`daily-update-process.ts` takes the run lock `.cache/toolchain-daily-update.lock`,
so a second run exits at once rather than writing over a live one
(the toolchain plan,
section "Failure,
dirty files and reporting",
"One run at a time").
`runUpdateWithChecks` retries issues kept in `.cache/chromapm-daily-update-pending-issues.json`
by a `gh` failure of an earlier run,
so an offline or failed publish arrives later instead of being lost
(the plan,
section "The issue").
`checkBeforeUpdate` then reads the head commit,
the files outside the repository,
the pnpm lock before the update,
and calls `listPantsTasks` in `daily-update-pants-tasks.ts`:
one `pants --no-pantsd list --filter-target-type=adhoc_tool package::`
and `pants --no-pantsd peek` in batches of 100,
to learn every package check and the build each check runs first.
`checksWithBuilds` in `daily-update-package-built-file.ts` decides from each package's own declarations,
whether its check reads a built file,
so a stale or absent `dist` is not reported as a type error
(the toolchain plan,
section "The build a check runs first").
The run logs `checking N package checks before the update`:
274 on 2026-12-20.

### The pass before the update

`checkBeforeUpdate` runs every package's `lint:types` or `lint:clippy` once,
Rust and TypeScript in separate pools of 2 and 4 workers
(`daily-update-check-bounds.ts`),
with 30 minutes for a Rust check,
10 minutes for a TypeScript check and 90 minutes for the pass.
It exists because the first daily run moved the nightly and the zbus floor,
broke `package/nested-wayland-session/cli` and `package/music-player/desktop-app`,
and nobody was told
(the toolchain plan,
section "Checking every package after the update",
added for the owner's 2026-11-07 "Move anyway,
fix forward").
Without this pass a check that was already red before the update would be reported as newly red;
with it the comparison calls "passed before and failed after" newly red and "failed before and after" already red
(`daily-update-check-comparison.ts`).

### The update groups

Three groups run one after another.
Each group snapshots its files,
restores them on a hard failure from the text read before it began,
and commits everything it still changed as one commit
(`daily-update-run.ts`,
`daily-update-run-steps.ts`).
A group whose owned files are already dirty is skipped and named,
so the update never mixes with another session's work
(the toolchain plan,
section "Failure,
dirty files and reporting").

The **repository toolchain group** runs `pants --no-pantsd run //:chromapm.update`,
`pants --no-pantsd run //:chromapm.install`,
`pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file`,
and `pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-bun-pin`.
It moves rows of `chromapm.lock.json`,
installs the tools,
writes the Dylint library's `rust-toolchain.toml` from the lock's Rust row,
so the library and its compiler are one commit,
and rewrites `playwright.Dockerfile`'s bun arguments,
because a Docker build of a root file cannot read the lock
(the toolchain plan;
the owner's 2026-12-07 choice in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's answers on `playwright.Dockerfile`").
It commits the lock and both generated files together.
A tool whose lookup fails is held rather than losing the whole night:
`chromapm update` keeps that row,
writes the rest and ends with its held status,
and the update reads the held lines and opens or comments on one issue per held tool
(`daily-update-update-report.ts`,
`daily-update-held-tool-issue.ts`;
the toolchain plan,
section "A tool whose lookup fails is held" and the package README).

The **machine-global toolchain group** runs `pants --no-pantsd run //:chromapm.update.global` and
`pants --no-pantsd run //:chromapm.install.global` on the lock under `~/.config/monochromatic-dev/toolchain`.
Nothing is committed because the files are outside the repository;
a failed group puts them back.
A machine with no global plan runs no step and says so
(the toolchain plan,
section "A machine with no machine-global toolchain").

The **dependency locks group** runs `pants --no-pantsd export-codegen //:deps.update` (soft),
`launcher exec -- cargo-shadow update` (soft),
then the hard tail:
`pants --no-pantsd run //:catalog.tighten`,
`pants --no-pantsd export-codegen //:sync.files`,
`launcher exec -- pnpm install`,
`launcher exec -- pnpm install --frozen-lockfile`,
`launcher exec -- cargo-shadow install`,
`launcher exec -- cargo-shadow install --frozen-lockfile`,
`pants --no-pantsd export-codegen //:check.files`,
and `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps`.
The updates move `pnpm-lock.yaml` inside the catalog ranges,
and every `Cargo.lock` under the release-age and trust policy;
the tail raises the catalog floors,
renders the Rust catalog into manifests,
installs,
and runs the frozen installs and generated-file check before anything lands.
Those frozen steps exist for this reason:
a lock left out of step with the catalog or manifests would otherwise fail a release or CI days later
(`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`;
issue 6398 for the Cargo check;
the toolchain plan,
section "The order and why").
A peer conflict names a package whose version the lock records:
the update puts that one package back for one retry and writes the declared value back afterwards,
so the family that cannot move does not cost the night the whole dependency group
(commit `e547e4f2bd`,
2026-11-30;
`doc/troubleshooting/the-daily-updates-dependency-group-fails-whole-on-one-peer-conflict-luma-gl-10-against-deck-gl-9-4.md`).
A hard failure after a pnpm install runs `pnpm install` again from the restored lock,
so `node_modules` is not left ahead of `pnpm-lock.yaml`
(`daily-update-run-steps.ts`;
the same troubleshooting record).
A day that held a package writes it in `.cache/chromapm-daily-update-holds.json`,
and removes the file on a day that held nothing.

The mirror step runs
`launcher exec -- pnpm install --lockfile-only --config.optimisticRepeatInstall=false --config.referenceTime=<write>`,
`pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin`,
and `launcher exec -- pnpm install --lockfile-only --offline` with two fixed reference times and `--reporter=ndjson`.
The two reference times are fixed and one second apart,
so the write reaches the verifier instead of the repeat-install shortcut,
and the proof cannot be answered from the write's cached verdict.
It exists because the namespace a night's resolutions write differs,
from the namespace an offline lockfile regeneration reads,
so a merge owner could not regenerate the moved lock offline
(recorded 2026-12-06;
`doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md`).
The Playwright image pin follows the owner's 2026-12-15 choice
(`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
section "The daily update moves the Playwright image"),
with the same cost that merging it publishes a new image tag.

### After the groups

When any group committed,
or the machine-global lock moved,
`checkAfterUpdate` runs the second pass over the same checks,
fetching the changed Cargo locks first with
`package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts`
so the offline Rust checks see what the new locks name
(the toolchain plan,
section "Checking every package after the update";
`src/daily-update-fetch-changed-cargo-locks.ts`).
It compares each check with its result before the update:
newly red gets one issue,
already red is never reported,
a check stopped at its bound after printing an error counts as red,
and a stop without an error or a check that never ran is unknown and opens no issue.
After the second pass,
a fuzz package whose original moved runs its `test:unit` suite,
which catches a semantic break that still compiles
(issue 6984;
commit for 2026-12-15;
`src/daily-update-fork-test-issues.ts`),
and when the linter packages moved,
every package declaring `lint:oxlint` runs it,
with the list of known red packages in `src/known-red-oxlint-packages.ts`
(issue 6986;
2026-12-16).

An issue is opened through `gh`,
labeled `needs-triage`,
with the update commits,
what moved in each lock,
the first error,
the reproduce command and a hidden marker;
an open issue with the same package,
task and cause gets a comment instead
(the toolchain plan,
section "The issue").
A `gh` failure is logged,
told to the owner and kept for the next run.
The owner gets at most one desktop notification per run,
bounded to 30 seconds,
and the journal keeps the whole text.
The exit status is 1 only for a failed group;
a failed check or a failed `gh` never changes it
(the toolchain plan,
section "Failure,
dirty files and reporting").

### A check red before and after

The measured run of 2026-12-20 had two checks red in both passes.
`package/git-policy/cli` `lint:clippy` was a real break on main,
failed in 125.5 s before the update and in 90.0 s after it,
and was fixed on main at 09:31:04 (commit `21c2270dcb4`).
`package/logger/core.fuzz` `lint:types` failed in 5 s and then 1.7 s with `TS2307`,
each time about a second before `package/logger/core`'s own check passed;
the same check passes alone now
(`pants --no-pantsd export-codegen //package/logger/core.fuzz:lint.types` exited 0 in 1.4 s),
and its cause is not shown.
The run opened with two lines
`a package declaration did not parse, so no import of its name can read a built file: SyntaxError: Unexpected end of JSON input`,
which name no file,
and every tracked `package.json` parses now.
Both checks got no issue because each failed before and after.
A design should keep that rule:
record the run's own verdict as red and open no issue,
keep the check in the red record so a later run cannot call it newly red,
re-run it when its inputs move,
clear the red record if it passes,
and never overwrite the run's red verdict with a lone passing run.
It should also fix the declaration warning to name its file,
because an unreadable declaration must not be silent about which package it was.
The cause of the fuzz check's double failure stays open.

## Measurements

All journal times below come from this command,
split at its own `daily-update: group: ...`,
`daily-update: running: ...`,
`daily-update: check ... in ... s` and systemd start/end lines:

```sh
# Repository root
journalctl --user --unit=toolchain-daily-update.service \
  --since=2026-12-17 --until=2026-12-21 \
  --output=short-iso --no-hostname
```

The run of 2026-12-20 started at 08:40:19 and finished at 09:24:05.
systemd's `Consumed` line reports 2h 52min 51.915s of CPU time over 43min 46.194s of wall clock,
with 8G memory peak and 4.9G swap peak.
The unit's CPU cap was raised by hand at 09:12:16 to 2600% (issue 7117);
the cap in the source before that was `CPUQuota=200%` in `SERVICE_LIMITS`.
The split by its own lines:

- Start-up:
  08:40:19 to 08:40:58,
  39 s.
- Pass before the update:
  08:40:58 to 09:13:17,
  32 min 19 s (1939 s).
  274 checks logged:
  271 passed,
  2 failed,
  1 timed out.
  208 took under 10 s,
  49 took 10 to 60 s,
  17 took 60 s or more.
  Their own times sum to 6278.6 s.
  The slowest were `package/terminal/app` `lint:types` timed out at 610.3 s,
  `package/forbidden-strings/core.bench` `lint:clippy` 564.8 s,
  and `package/file-manager/variant-qt` `lint:clippy` 459.9 s.
  Almost all of this pass ran under the 200% cap;
  issue 7117 measured it throttled in 17,935 of 18,313 periods.
- Repository toolchain group:
  09:13:17 to 09:13:51,
  34 s.
  `chromapm.update` 26 s,
  `chromapm.install` 3 s,
  `chromapm.rust-toolchain-file` 1 s,
  `chromapm.playwright-dockerfile-bun-pin` 3 s.
- Machine-global toolchain group:
  09:13:51 to 09:14:18,
  27 s.
  `chromapm.update.global` 22 s and `chromapm.install.global` 5 s.
- Dependency locks group:
  09:14:18 to 09:15:42,
  84 s (1 min 24 s).
  `deps.update` failed in 5 s with `ERR_PNPM_UNUSED_PATCH` and was put back;
  `cargo-shadow update` 47 s;
  `catalog.tighten` 6 s;
  `sync.files` 2 s;
  `pnpm install` 1 s;
  `pnpm install --frozen-lockfile` 1 s;
  `cargo-shadow install` 7 s;
  `cargo-shadow install --frozen-lockfile` 6 s;
  `check.files` 1 s;
  `write.sandbox-deps` 2 s;
  the mirror write 2 s;
  the image pin 1 s;
  the offline proof 3 s.
- Fetch of changed Cargo locks:
  09:15:42 to 09:15:52,
  10 s.
- Second pass and finish:
  09:15:45 to 09:24:05,
  503 s (8 min 23 s).
  The check lines span 09:15:45 to 09:23:49 and sum to 1661.4 s.
  274 checks logged:
  272 passed,
  2 failed.
  248 took under 10 s,
  22 took 10 to 60 s,
  4 took 60 s or more.
  The slowest were `package/terminal/app` `lint:types` 108.5 s,
  `package/git-policy/cli` `lint:clippy` 90.0 s,
  `package/ide/app` `lint:clippy` 70.2 s and `package/forbidden-strings/core.bench` `lint:clippy` 68.5 s.
  The last check line is 09:23:49 and the service ends at 09:24:05,
  so publishing and notification took 16 s.

The complete run of 2026-12-18 started at 01:11:29 and finished at 02:26:18,
1h 14min 49.069s wall and 2h 11min 25.945s CPU,
under the 200% cap.
Its split:

- Start-up:
  23 s.
- Pass before the update:
  01:11:52 to 01:32:35,
  20 min 43 s (1243 s).
  259 checks logged:
  256 passed,
  3 failed.
  86 took under 10 s,
  160 took 10 to 60 s,
  13 took 60 s or more.
  Their own times sum to 5837.5 s.
- Repository toolchain group:
  81 s.
  `chromapm.update` 28 s,
  `chromapm.install` 49 s,
  `rust-toolchain-file` 1 s and `bun-pin` 3 s.
- Machine-global toolchain group:
  225 s.
  `update:global` 22 s and `install:global` 203 s.
- Dependency locks group:
  221 s.
  `deps:update` 20 s,
  `cargo-shadow update` 160 s,
  `catalog:tighten` 7 s,
  `sync:files` 2 s,
  `pnpm install` 6 s,
  `pnpm install --frozen-lockfile` 1 s,
  `cargo-shadow install` 8 s,
  `cargo-shadow install --frozen-lockfile` 7 s,
  `check:files` 2 s,
  mirror write 3 s,
  image pin 1 s,
  offline proof 3 s.
- Second pass:
  01:41:22 to 02:26:18,
  2696 s (44 min 56 s);
  the check lines span 01:41:55 to 02:26:10 and sum to 9062.4 s.
  260 checks logged:
  253 passed,
  7 failed.
  84 took under 10 s,
  153 took 10 to 60 s,
  23 took 60 s or more.
  The issue publishing is the 8 s between the last check and the finish.
- The earlier run of 2026-12-17 matches issue 7117's figures:
  1h 34min 13.774s wall and 2h 30min 0.337s CPU,
  with 32 s start-up,
  25 min 46 s before,
  506 s groups,
  64 s fetching changed Cargo locks and 58 min 50 s of second pass.

The dependency group's pnpm update failed and was put back in the runs since 2026-12-19:
the 2026-12-19 run and the 08:40 run both ended `deps.update` with `ERR_PNPM_UNUSED_PATCH`
for `@bytecodealliance/weval@0.5.1` (issue 7118),
and the dependency group failed in all four runs of 2026-12-20 in the journal.
So the 08:40 run moved no npm dependency,
and its two passes compared the same `node_modules`.

### Other timed commands

```sh
# Repository root
pants --no-pantsd list --filter-target-type=adhoc_tool package::
```

took 4.4 s real and printed 4212 adhoc targets.
That is the listing alone,
before any `peek` batch.

```sh
# Repository root
pants --no-pantsd --changed-since=3ca700c4dd4^ --changed-dependents=transitive list
```

took 35.9 s real inside a scope capped at 400% CPU.
It printed 870 targets,
of which 39 were `lint.types` or `lint.clippy` targets across 30 packages,
for the dependency update commit `3ca700c4dd4` that changed 40 files in 32 package folders
and `rust-catalog.toml`.
The same commit changed 31 `Cargo.lock` files and 8 `Cargo.toml` files.

```sh
# Repository root
time node --input-type=module-typescript -e '
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const packages = [];
for (const category of readdirSync("package")) {
  for (const name of readdirSync(join("package", category))) {
    try {
      const manifest = JSON.parse(readFileSync(join("package", category, name, "package.json"), "utf8"));
      packages.push({
        name: manifest.name,
        deps: Object.keys({
          ...manifest.dependencies,
          ...manifest.devDependencies,
          ...manifest.peerDependencies,
        }),
      });
    } catch {}
  }
}
const names = new Set(packages.map(p => p.name));
let edges = 0;
for (const p of packages) for (const d of p.deps) if (names.has(d)) edges++;
console.log(packages.length, edges);
'
```

took 79 ms and printed 228 package manifests and 1095 workspace dependency edges.
No command in this section ran a check pass or the daily update.

### The Pants cache and what a check is cached on

A check's Pants target is an `adhoc_tool` with `environment="workspace"` and `cache_scope="success"`
(for example `package/logger/core.fuzz/BUILD:73-85`),
and the daily update passes no `--no-local-cache`.
The cache is therefore on today.
Measured on `//package/pi-plugin/current-time-context:lint.types`:

- With no source change the second run printed no line starting `Starting: Running the adhoc_tool` and exited 0.
- With `--no-local-cache` it printed that line and ran the check.
- Editing a file outside the package that its check imports,
  `package/agent-harness-shared/current-time-context/src/index.ts`,
  to rename the exported `formatTimeContext`,
  made the next run print the starting line and fail with `TS2460`,
  both with the cache and with `--no-local-cache`.
- Editing a root file named in the same `workspace_invalidation_sources` list,
  `chromapm.plan.jsonc`,
  also made a run start and run the check;
  after restoring it,
  the first run ran again because its metadata changed,
  and the next run was answered from the cache with no starting line.

The installed Pants 2.34.0 help for `adhoc_tool` says
`workspace_invalidation_sources` is used only for cache invalidation:
Pants computes a digest of the files matched by those globs and injects it into the process environment as
`__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`;
the installed source does exactly that in `.../site-packages/pants/core/util_rules/adhoc_process_support.py:758-803`
and hashes each file's metadata,
not only its contents.
The same help page says environment variables are part of a process's cache key.

Read from every `package/*/*/BUILD`:
257 of 270 package BUILD files name both `../../../pnpm-lock.yaml` and `../../../chromapm.lock.json`
in `workspace_invalidation_sources`
(`rg --files package --glob BUILD | wc -l` printed 270,
and the intersection of the two `rg -l` lists printed 257).
The four step-style `lint.types` targets name the list in their `_lint.types_step_0` target instead,
where the check command runs (for example `package/pi-plugin/vercel-token-pass/BUILD:124-132`).
Every one of the 274 lint targets therefore carries both root locks,
in the invalidation sources of the process that does the check.
`pants dependencies --transitive //package/logger/core.fuzz:lint.types`
lists only `//.gitignore` and that package's own files,
because these globs are not materialisation dependencies,
only cache-invalidation globs;
the installed help states that difference.

The consequence settles the cache question:
a run that changes `pnpm-lock.yaml` or `chromapm.lock.json` changes the metadata hash in every lint check's cache key,
so the pass after the update cannot be answered from the cache for a TypeScript check whose own files did not change.
The cache will miss and the check will run,
so an npm bump cannot hide behind a cache hit.
Conversely,
a check whose own files,
recorded dependency globs and both root locks did not change can be answered from the cache and will not run again;
that is safe only because every one of those files is in its key.
On the 2026-12-20 run the repository toolchain commit `6c73d9a463f` changed `chromapm.lock.json`,
so every check's key changed and the second pass was a cache-miss pass.
Its 8 min 23 s is therefore the measured time of a pass with no throttle and no cache hits,
under the 2-Rust and 4-TypeScript worker pools,
not evidence of cache hits and not a prediction for another pass shape.

The same key also explains why Pants caching alone does not narrow the nightly run:
a lock move invalidates all 274 checks rather than only the moved packages,
and Pants caches a success,
never a failure,
so a red check runs again on every night its key changes.

## The budget

Fits inside a minute alone,
as measured:

- Start-up 39 s on 2026-12-20 and 23 s on 2026-12-18.
  It is 65% of a minute on the later run.
  Most of it is the check task listing:
  `pants list` alone took 4.4 s,
  and the source queues 330 targets needing command text into four `pants peek` batches of 100,
  counted from the 4212-target list.
- Each single update step:
  on 2026-12-20 unthrottled,
  the longest was `cargo-shadow update` at 47 s;
  all others were 26 s or less.
  Under the 200% cap on 2026-12-18,
  `chromapm.install:global` took 203 s and `cargo-shadow update` 160 s,
  so those do not fit under that cap.
- Fetch of changed Cargo locks:
  10 s on 2026-12-20;
  64 s on 2026-12-17,
  which does not fit.
- Issue publishing and notification:
  8 s on 2026-12-18 with four issues created,
  and 16 s on 2026-12-20 with none.
  A `gh` call may take up to 60 s by its bound (`GH_CALL_TIMEOUT_MS`).
- Most single checks,
  but not all:
  four checks took 60 s or more in the unthrottled second pass,
  the longest 108.5 s and `package/git-policy/cli` `lint:clippy` 90.0 s.

Cannot fit inside a minute as measured:

- The pass before the update:
  32 min 19 s on 2026-12-20 under the cap until 09:12:16,
  and 20 min 43 s on 2026-12-18 under the cap.
- The second pass:
  8 min 23 s on 2026-12-20 without the cap and without cache hits,
  and 44 min 56 s on 2026-12-18 under the cap.
- The three update groups as one run:
  145 s on 2026-12-20 unthrottled,
  527 s on 2026-12-18 under the cap.
  Even start-up plus the repository toolchain group is 39 s + 34 s = 73 s on 2026-12-20.
- A single moved check whose code must recompile or recheck cold:
  `package/git-policy/cli` `lint:clippy` took 90.0 s in the unthrottled second pass.
- The machine-wide tool build measured in the 2026-11-07 rehearsal:
  14 min 34 s for the machine-global group,
  almost all of it building tools from source;
  the unchanged group still took 203 s under the cap on 2026-12-18 and 27 s unthrottled on 2026-12-20.
- Two full passes with no selection and no record cannot meet a minute by adding CPU alone:
  the sum of check times in the unthrottled second pass is 1661.4 s;
  dividing it by the 26 threads the raised cap granted in issue 7117 gives 64 s before start-up,
  group work and publishing,
  and a single check can still exceed a minute.
  This is an arithmetic limit from measured sums,
  not a forecast of another run.

## Concepts the options rest on

**What the update moved.**
Measured fact:
the update's groups commit only files under their `owns` selectors
(`daily-update-plan-paths.ts`):
`chromapm.lock.json`,
its plan,
`package/linter/monochromatic-lint-closure/rust-toolchain.toml`,
`playwright.Dockerfile`,
`pnpm-lock.yaml`,
`pnpm-workspace.yaml`,
every `Cargo.lock`,
`Cargo.toml`,
`rust-catalog.toml`,
and `sandbox-deps.json`.
Commit `3ca700c4dd4` on 2026-12-20 changed 31 `Cargo.lock` files,
8 `Cargo.toml` files,
`rust-catalog.toml` and 40 files in total.
The before commit and the last update commit are already recorded by `checkBeforeUpdate` / `checkAfterUpdate`
(`updateCommits` in `daily-update-check-after-update.ts`),
so a diff of those two commits is available without another pass.
Assumption:
only these commits count as moved;
a commit another session lands during the run is not the update's move.
Limit:
a root lock file belongs to no package folder,
so path-to-package mapping alone would select nothing or everything;
the mapping has to read `pnpm-lock.yaml` importer blocks and each package's own `Cargo.lock`.

**Already failing.**
Today it is measured by the pass before the update in the same checkout and is discarded when the run ends
(the toolchain plan,
section "Before and after,
in the same checkout").
The push-check precedent already records state:
`package/monorepo-task/core-exec/src/ci-push-checks-oxlint-package-selection.ts`
selects the packages changed since the record,
their workspace dependents,
shared lint inputs,
and the packages the record says were red.
The record state is carried in the workflow step name
(`ci-push-checks-oxlint-record-state.ts`:
`state=0` or `state=<count>:<folder>,...`),
and a lost,
unreadable or malformed record selects every package.
That answer was landed by commit `aa7a52a8e43` on 2026-12-16
(`doc/planning/toolchain-always-latest.md`,
section "The Oxlint package check").
The repository already keeps machine-local update state in `.cache`:
`.cache/chromapm-daily-update-holds.json` and `.cache/chromapm-daily-update-pending-issues.json`,
and the unaccepted baseline proposal names `.cache/toolchain-daily-update-baseline.json`.
`src/known-red-oxlint-packages.ts` is a static list only for Oxlint after its own move.
Assumption:
a recorded verdict holds while a package's files,
its resolved dependencies and its toolchain locks are unchanged;
the cache-key evidence shows exactly which files those are.
Limit:
`.cache` is not committed,
so a deleted cache loses the record and the safe fallback is to check every package once.

**Pants selection and caching.**
Installed Pants 2.34.0 provides `--changed-since=<git spec>` and `--changed-dependents=none|direct|transitive`
(`pants help-all`,
scope `changed`),
and has a `_lockfile` target type documented for making `--changed-since --changed-dependents` follow lockfiles;
no package here declares a `_lockfile` target.
Measured:
the changed-since list over the 2026-12-20 dependency commit took 35.9 s and selected 39 lint targets in 30 packages.
Pants caching is on and works (evidence under "The Pants cache and what a check is cached on"),
but the cache key holds the metadata digest of `workspace_invalidation_sources`,
which lists both root locks for all 274 lint checks,
so a lock move changes every key and a failed check is not cached.
`task-tsrs` also deletes `dist/**/*.tsbuildinfo` before each invocation
(the package README,
section "task-tsrs"),
so the TypeScript compiler's own incremental cache is not reused either.

**Separate schedules and work off the path.**
The repository ships other systemd user units,
including `package/pi-shared/subagent-driver/systemd/pi-plugins-refresh.path` and its service.
The path unit watches the reflog of `main`,
and started its oneshot 398 ms after a commit in a measured trial on 2026-11-30
(the subagent-driver README,
section on the unit that rebuilds plugins);
`package/monorepo-task/core-exec/systemd` holds the only daily-update timer.
The push checks already put their slow Oxlint job in a job of its own so no other check waits behind it
(the core-exec README,
"The Oxlint package check").
The daily update already commits before it checks:
"The move never waits on the check and is never undone by it" (the toolchain plan,
section "Before and after,
in the same checkout").
Limits:
a second unit needs its own lock or a share of the update lock,
its exit status and notification are outside the daily service's,
and no second unit exists or has been timed.

## Options for the steps that cannot fit

### The check passes

**Check option C1:
commit-diff selection with a recorded state.**

How it works:
after the update commits,
compare the before commit with the last update commit;
for Rust,
every changed `*/Cargo.lock` selects its package and its Cargo dependents;
for TypeScript,
read `pnpm-lock.yaml` importer blocks before and after to find each package whose resolved dependency moved,
then add its workspace dependents from the `package.json` graph;
a move of the Rust nightly selects every Rust check because the compiler changed for all crates;
a move of the linter packages keeps the existing linter-move rule;
a missing or unreadable diff selects every check.
Read each selected package's last verdict from `.cache/toolchain-daily-update-state.json`;
treat a missing record as unknown and check that package.
Stores or changes:
that state file,
per package and check,
with the verdict,
the commit and the input digest;
no repository file,
matching the holds and pending-issues files.
Gives up:
the same-checkout baseline for packages not selected;
a break in an untouched package from another session is not attributed to this update;
a deleted state file triggers a full pass.
With `package/git-policy/cli` whose lock moved `zbus` 6.6.0 to 6.7.0 in `3ca700c4dd4`:
selected as a changed `Cargo.lock`;
its `lint:types` passed in 5.2 s after the update,
and its `lint:clippy` failed in 90.0 s after the update (and 125.5 s before it).
So C1 alone still cannot put that one measured check inside a minute.

**Check option C2:
Pants changed-since selection and its result cache.**

How it works:
pass `--changed-since=<before> --changed-dependents=transitive` to the same `pants` invocation or a `list`,
then run only the selected lint targets and let Pants' local store answer unchanged ones.
Stores or changes:
nothing new in the repository;
the shared local Pants store at `~/.cache/pants/lmdb_store` is already in use.
Gives up:
nothing directly,
but it depends on Pants' target graph:
measured,
the list alone took 35.9 s and selected 39 lint targets of 274 for `3ca700c4dd4`;
package workspace dependencies in `package.json` are not Pants target dependencies for most packages,
and root lock files are not `_lockfile` targets in this repository,
so it does not find a pnpm workspace dependent on its own.
With `package/git-policy/cli`:
both `lint.types` and `lint.clippy` were in the 39 selected targets,
but `chromapm.lock.json` changed in that run's repository toolchain commit and is in every check's cache key,
so its key changed and its 90.0 s failure ran again;
the cache cannot skip a moved package's check and cannot skip a red check at all.

**Check option C3:
keep both passes as today.**

How it works:
run 274 checks before the update and again after it,
compare the two in one checkout.
Stores or changes:
nothing new beyond the run.
Gives up:
the minute,
outright.
With `package/git-policy/cli`:
the same check ran 125.5 s before and 90.0 s after,
and the whole run took 43 min 46 s on 2026-12-20 and 1 h 14 min on 2026-12-18.
It also hides breaks that start inside a check already red before the update.

**Check option C4:
move the selected check pass to a follow-up unit.**

How it works:
the daily unit commits the update and ends;
a second oneshot,
started by a path unit watching the update commit or by a timer as `pi-plugins-refresh.path` is,
reads the update commits and the recorded state,
runs the selected checks with C1,
fetches changed Cargo locks,
runs the moved-original suites and linter-move pass,
publishes issues and sends one notification.
Stores or changes:
a second service and path or timer unit,
its own run lock and the same state file;
the daily unit's exit status remains the groups' status as today.
Gives up:
one run's notification and exit status no longer carry the check verdict;
the check unit can run while the next day's update moves locks unless its lock orders them;
"whole run" then means the daily commit unit unless the owner says both units count.
With `package/git-policy/cli`:
the daily unit commits at 09:15:42 and exits without waiting;
the follow-up unit runs the selected two checks,
and its 90.0 s `lint:clippy` failure becomes an issue after the daily unit has already finished.
Measured precedent for the trigger delay:
398 ms from commit to service start on the path unit of 2026-11-30.

**Check option C5:
give the checks more threads.**

How it works:
keep the selected pass,
render `CPUQuota` near the machine's threads as main commit `781f8752150` now does,
and raise the pools or Cargo jobs per check.
Stores or changes:
caps and pool constants in `daily-update-check-bounds.ts`.
Gives up:
no extra storage,
but the measured sum 1661.4 s over 26 threads is 64 s before start-up and groups,
and the single moved `package/git-policy/cli` check measured 90.0 s with `CARGO_BUILD_JOBS=2`.
How that check scales with more jobs was not measured,
so no forecast is offered.

**Check option C6:
run the checks on Beam or another machine after the commit.**

How it works:
commit the update locally and send the check pass to a rented machine through `mvm --backend beam run-commit`.
Stores or changes:
a pushed commit and a machine per run;
no local check state.
Gives up:
local-only execution and offline operation;
the brief records template overhead of 160 to 170 s for a first template run and 40 to 55 s for a later one,
already beyond a minute before any check time.
No check time on a machine was measured,
so no forecast is offered.
With `package/git-policy/cli`:
its 90.0 s `lint:clippy` would run on a rented machine after the update commit is pushed,
and its result would arrive after 40 to 55 s of template overhead at best;
no machine run was measured.

**Check option C7:
stop running type and clippy checks after the update.**

How it works:
commit the locks and let push checks and agents find breaks.
Stores or changes:
removes the check phase and its state.
Gives up:
the fix-forward report that the checks were added for in 2026-11-07;
issue 6921 records breaks hidden for days when a check was already red.
With `package/git-policy/cli`:
its `zbus` 6.6.0 to 6.7.0 move in `3ca700c4dd4` would land with no check and no issue;
that failure was seen only because the second pass ran.

Ranking of the check options:
C4 with C1 > C1 > C5 > C2 > C6 > C7 > C3.
C4 with C1 is first,
because its daily unit need not wait for a single measured check of 90.0 s;
C1 alone is next,
because it removes the before pass and most of the second pass,
but still leaves 90.0 s in the run;
C5 can shorten a selected pass,
but its measured sum divided by 26 threads is 64 s before anything else,
and a single check has no measurement;
C2 is below C5 because its selection list alone is 35.9 s and its cache misses on every lock move,
so it neither selects workspace dependents nor avoids the measured lock-invalidated run;
C6 is below C2 because its measured template overhead alone is 40 to 55 s and it loses local operation;
C7 is below C6 because it stops checking,
which is the job the checks exist for;
C3 is last because it is the present design,
measured at 43 min 46 s,
and no evidence puts it near a minute.

### The update groups and the slow parts that are not checks

**Update option U1:
give the machine-global toolchain its own schedule.**

How it works:
a second daily user timer at another time runs the machine-global `update:global` and `install:global`;
the repository toolchain and dependency groups stay in their existing order.
Stores or changes:
a timer and service pair in `package/monorepo-task/core-exec/systemd`,
and the existing global lock outside the repository.
Gives up:
one timer and one notification for all updates;
the machine-global tools are as fresh as that timer's schedule,
which keeps daily freshness only if it is also daily.
With the measured runs it removes 27 s from 2026-12-20 and 225 s from 2026-12-18,
and the 14 min 34 s rehearsal build leaves the daily unit entirely.
With `package/git-policy/cli`:
its moved Cargo lock belongs to the dependency group and is not affected by this split;
the removed 27 s belongs to the machine-global group,
which never touches that package.

**Update option U2:
split the repository toolchain,
pnpm and Cargo locks into separate units.**

How it works:
one unit runs the repository toolchain group and its commit,
one runs the pnpm lock and its proofs,
one runs the Cargo locks and their proofs,
each on its own timer;
a shared lock or order keeps catalog floors from seeing an old sibling lock.
Stores or changes:
several units and timers,
and per-family state.
Gives up:
the guarantee in the toolchain plan's order that each lock is consistent with the others when it lands;
the dependency group is coupled by `catalog:tighten`,
`sync:files` and `sandbox-deps.json`.
With `package/git-policy/cli`:
its `Cargo.lock` and `Cargo.toml` move in the Cargo unit,
which has the measured `cargo-shadow update` 47 s and `cargo-shadow install` steps 7 s and 6 s,
but no unit of this shape was run,
so its total is not known.

**Update option U3:
commit first and install tools in a follow-up unit.**

How it works:
the daily unit resolves and commits locks;
a follow-up unit installs the repository and machine-global toolchains,
and does any verification moved out of the commit path.
Stores or changes:
a second unit and its outputs.
Gives up:
the frozen installs and check:files proofs that currently stop a stale lock from landing (issue 6398;
the pnpm drift record),
and temporarily leaves installed tools behind the committed lock.
With the 2026-12-20 run it removes at most the install steps of 3 s,
5 s and the 13 s Cargo installs from a 145 s group body,
which still leaves more than a minute before start-up;
no measured arrangement of this option fits.
With `package/git-policy/cli`:
its moved lock could land before the toolchain install its later check needs,
so its check would either wait or run against tools older than the lock.

**Update option U4:
keep the three groups in one run as today.**

How it works:
unchanged.
Stores or changes:
nothing.
Gives up:
the minute,
measured at 145 s unthrottled and 527 s capped;
the toolchain plan's order and proofs stay intact.
With `package/git-policy/cli`:
its moved `Cargo.lock` and `Cargo.toml` land in the 84 s dependency group of 2026-12-20,
inside a 145 s update body.

**Update option U5:
run the independent groups concurrently.**

How it works:
start the repository toolchain,
machine-global toolchain and dependency groups side by side,
since their file sets do not overlap.
Stores or changes:
a concurrency change in `runGroups`.
Gives up:
the repository toolchain install replaces tools the dependency group's next steps use,
and the groups share the working tree and one commit path;
no ordering proof exists.
With 2026-12-20 times the longest group is 84 s,
still over a minute,
and with 2026-12-18 it is the 225 s global group.
With `package/git-policy/cli`:
its dependency group would run beside the repository toolchain group,
whose install may replace the toolchain `cargo-shadow` uses mid-run;
no concurrent run was measured.

Ranking of the update options:
U1 > U2 > U5 > U4 > U3.
U1 is first,
because it removes the one measured 14 min 34 s machine-wide build and 203 s capped group,
while keeping the repository order and its frozen proofs;
U2 is next,
because it can make individual measured pieces shorter than a minute (repository toolchain 34 s,
Cargo update 47 s,
pnpm update 5 to 34 s),
but it gives up the one ordered landing and the dependency tail is coupled;
U5 is below U2,
because its measured longest group is 84 s,
still over a minute,
and concurrent groups share tools and checkout without an ordering proof;
U4 is below U5,
because it keeps every guarantee but cannot fit a minute at 145 s measured;
U3 is last,
because it still leaves more than a minute of lock work,
and gives up the frozen proofs that stop a stale lock landing.

## Combined recommendation and what is still open

Recommended combination for the owner's yes:
C1 for what moved and what is already failing,
C4 to move the selected check unit off the daily unit's path,
U1 to move the machine-global toolchain and its slow builds to their own schedule,
and either U2 or a shorter start-up,
because even after removing the checks and machine-global group,
the measured daily path on 2026-12-20 would still be 39 s start-up,
plus 34 s repository group plus 84 s dependency group,
157 s in all.
No design measured here puts those three parts into one minute.
The start-up of a unit that only moves locks is not measured:
`checkBeforeUpdate`'s Pants task listing is what dominates the 39 s,
and a lock-only unit would not need that listing,
but no such unit exists yet and no forecast is given.
The 200% cap that throttled the measured run is already replaced on main by a rendered quota of threads less four
(commit `781f8752150`,
2026-12-20T09:34:21-05:00),
which is not part of the measured run and whose effect is not measured here.
The pnpm lock update's failure is issue 7118 and is not changed by this proposal.

## Questions only the owner can answer

### Question 1: What does "the whole run" include?

- **Option 1C:
  a short daily commit unit followed by a check unit (Recommended).**
  Pros:
  the daily timer's run can end after the commit,
  and a slow check such as the measured 90.0 s one does not hold it;
  the order commit first then checks already holds,
  and a path unit started in 398 ms is on record.
  Cons:
  two units and two notifications;
  the daily run's exit status no longer tells whether the update broke a package;
  the lock update itself still measures 157 s with start-up unless U2 or shorter start-up is also chosen.
  Why it ranks first:
  it is the only option that leaves a daily unit,
  whose timed body can be under a minute without betting on unmeasured check speed.
- **Option 1B:
  each part on its own timer.**
  Pros:
  repository toolchain 34 s,
  machine-global group 27 s,
  pnpm update 5 to 34 s and Cargo update 47 s each fit a minute alone as measured;
  failures isolate to one part.
  Cons:
  no single daily update;
  atomic lock consistency across groups is lost;
  several timers,
  state files and notifications;
  the measured start-up and per-unit totals are not measured.
  Why it ranks second:
  it can make each piece short but gives up the one ordered update and its consistency guarantee.
- **Option 1A:
  one unit waits for the update and the selected checks.**
  Pros:
  one run,
  one notification,
  one exit status;
  no second unit.
  Cons:
  start-up 39 s,
  update groups 145 s and a slowest moved check 90.0 s already exceed a minute separately from the rest;
  making it fit needs unmeasured improvements to start-up,
  update steps and check speed.
  Why it ranks last:
  no measured route puts one unit inside a minute today.

Ranking for Question 1:
1C > 1B > 1A.
1C beats 1B because it keeps one ordered commit and moves only the checks off the path;
1B beats 1A because its measured pieces can each fit a minute,
while 1A has no measured route inside one.

### Question 2: How is "what the update moved" found?

- **Option 2A:
  Node selection from the update commits,
  lock importers and workspace graph (Recommended).**
  Pros:
  uses the before and last update commits the run already has;
  reads per-package `Cargo.lock` changes and `pnpm-lock.yaml` importer blocks;
  follows workspace dependents from `package.json` with the function family of the push-check precedent;
  can select all Rust checks when the compiler nightly moves and all packages when the linter moves;
  reading 228 manifests and 1095 edges took 79 ms.
  Cons:
  new lock parsing and graph logic to maintain;
  a shared root lock change can still select every package;
  the update's own commits exclude another session's concurrent commit.
  Why it ranks first:
  it finds the moved packages including workspace dependents at negligible measured cost.
- **Option 2B:
  Pants `--changed-since` and `--changed-dependents=transitive`.**
  Pros:
  uses Pants' target graph with no new lock parser;
  measured 39 lint targets across 30 packages for `3ca700c4dd4`.
  Cons:
  35.9 s for the list alone;
  package workspace dependencies are not Pants target dependencies for most packages;
  root locks are not `_lockfile` targets here,
  so a pnpm lock move is not mapped to importers.
  Why it ranks second:
  it knows Pants targets but not the pnpm workspace graph and costs most of a minute before checks.
- **Option 2C:
  map changed paths under `package/` to their package folders.**
  Pros:
  simplest;
  every changed package file maps directly.
  Cons:
  root `pnpm-lock.yaml` and `chromapm.lock.json` belong to no package folder;
  a root lock change would select every package or none;
  misses workspace dependents.
  Why it ranks last:
  it cannot answer the root lock moves that the update makes on most nights.

Ranking for Question 2:
2A > 2B > 2C.
2A beats 2B because it reads lock importers and workspace dependents in 79 ms,
while 2B costs 35.9 s and lacks both;
2B beats 2C because Pants' changed-since at least maps package targets,
while 2C cannot map a root lock at all.

### Question 3: Where is "already failing" recorded?

- **Option 3A:
  a machine-local state file in `.cache` (Recommended).**
  Pros:
  follows the push-check precedent's per-package red set and its lost-record rule;
  sits beside `.cache/chromapm-daily-update-holds.json` and `.cache/chromapm-daily-update-pending-issues.json`;
  no network;
  can be updated by the check unit.
  Cons:
  not shared across machines or checkouts;
  deleting `.cache` loses it and triggers a full pass;
  it can disagree with a check run by hand,
  as the `package/logger/core.fuzz` case showed.
  Why it ranks first:
  it is the only option that records all package verdicts cheaply and locally without a fresh pass.
- **Option 3B:
  the open issues carrying the update's hidden marker.**
  Pros:
  lives in the tracker and survives local cache loss;
  the search is already how issues are deduplicated.
  Cons:
  requires `gh` and a network call bounded at 60 s;
  issues are closed and reopened independently of check results;
  it records failures,
  not the passing verdicts needed to know what is unchanged.
  Why it ranks second:
  it records failures off-machine but cannot answer which packages were already green and costs a network round trip.
- **Option 3C:
  a static list in the repository such as `src/known-red-oxlint-packages.ts`.**
  Pros:
  reviewable in a commit;
  no local state to lose.
  Cons:
  needs an edit whenever a package breaks or recovers;
  the daily update's discovery deliberately reads declarations rather than a list of names;
  a stale list hides or overchecks packages.
  Why it ranks third:
  it is manual and stale,
  though it needs no network or cache.
- **Option 3D:
  keep measuring the baseline in the same run,
  as today.**
  Pros:
  exact same-checkout attribution;
  no state to lose.
  Cons:
  measured 32 min 19 s on 2026-12-20 and 20 min 43 s on 2026-12-18;
  cannot fit any minute budget.
  Why it ranks last:
  it is the present pass and its measured cost is far above a minute.

Ranking for Question 3:
3A > 3B > 3C > 3D.
3A beats 3B because it records passing and failing verdicts locally without a 60 s network call;
3B beats 3C because it updates as issues are opened rather than needing a hand edit;
3C beats 3D because a static list is cheap even though manual,
while 3D costs 32 min 19 s measured.

### Question 4: Where does the machine-global toolchain update and install run?

- **Option 4A:
  its own daily timer at another time (Recommended).**
  Pros:
  removes 27 s unthrottled and 225 s capped from the daily run;
  removes the 14 min 34 s rehearsal build from the daily path;
  keeps daily freshness if its timer is daily.
  Cons:
  a second timer and notification;
  ordering between global and repository tools needs a written rule;
  concurrency was not measured.
  Why it ranks first:
  it keeps daily freshness while taking the measured slow non-check work off the daily path.
- **Option 4B:
  resolve in the daily unit,
  install in a follow-up unit.**
  Pros:
  keeps the 22 s resolution in the daily update;
  takes the long install out of its path.
  Cons:
  two units and a possible race on shared global tools;
  a failed install can go unseen unless the follow-up notifies.
  Why it ranks second:
  it keeps daily resolution but still leaves 22 s on the daily path and adds a second failure surface.
- **Option 4C:
  its own weekly timer.**
  Pros:
  the slow 14 min 34 s build is rare and fully off the daily path.
  Cons:
  gives up the owner's 2026-11-07 "update EVERYTHING (not just rust) daily" for machine-global tools.
  Why it ranks third:
  it fits the minute by weakening the daily requirement.
- **Option 4D:
  keep it in the daily unit as today.**
  Pros:
  one run and one notification;
  preserves today's order.
  Cons:
  203 s capped on 2026-12-18 and 27 s unthrottled on 2026-12-20,
  over a minute together with the rest;
  the slow build stays on the path.
  Why it ranks last:
  it is the measured group that does not fit.

Ranking for Question 4:
4A > 4B > 4C > 4D.
4A beats 4B because it keeps daily freshness and moves both resolution and install off the daily path;
4B beats 4C because it keeps the 22 s resolution daily rather than giving up daily updates;
4C beats 4D because it fits the minute by moving the slow group off the daily path,
while 4D cannot fit it at all.

### Question 5: How does the lock update itself fit a minute?

- **Option 5A:
  separate daily units per lock family,
  keeping each family's proofs with it (Recommended).**
  Pros:
  each measured piece fits alone:
  repository toolchain 34 s,
  pnpm update 5 to 34 s,
  Cargo update 47 s,
  proofs 19 s;
  keeps U1's date for the global tools separate.
  Cons:
  loses the one ordered landing;
  `catalog:tighten`,
  `sync:files` and `sandbox-deps.json` couple pnpm and Cargo;
  needs per-unit start-up measurements that do not exist yet.
  Why it ranks first:
  it is the only option whose measured pieces are each under a minute.
- **Option 5B:
  run the independent groups concurrently.**
  Pros:
  with 2026-12-20 times the longest group is 84 s instead of 145 s;
  no replica of the state.
  Cons:
  the repository toolchain install changes tools the dependency group uses;
  groups share the checkout and commit path;
  still over a minute at 84 s and 225 s on 2026-12-18.
  Why it ranks second:
  it shortens the body but not below a minute and needs an ordering proof.
- **Option 5C:
  keep the three groups in one run as today.**
  Pros:
  preserves the measured order and all frozen proofs;
  one commit path and one notification.
  Cons:
  measured 145 s unthrottled and 527 s capped,
  over a minute.
  Why it ranks third:
  correct but cannot meet the minute.
- **Option 5D:
  run the lock resolution on Beam or another machine.**
  Pros:
  uses outside capacity and leaves local state alone.
  Cons:
  template overhead measured at 160 to 170 s first and 40 to 55 s later already exceeds or consumes the minute;
  requires network and push;
  no lock resolution time was measured there.
  Why it ranks last:
  its measured overhead alone leaves no room and no remote run was measured.

Ranking for Question 5:
5A > 5B > 5C > 5D.
5A beats 5B because its measured pieces can each fit a minute while 5B still measures 84 s and lacks an ordering proof;
5B beats 5C because 84 s is closer to a minute than 145 s;
5C beats 5D because 5C keeps all proofs and local state,
while 5D's measured overhead consumes the minute.

### Question 6: Is a check recorded red run again every run or only when its inputs move?

- **Option 6A:
  re-run recorded-red checks every run,
  as the push checks do (Recommended).**
  Pros:
  finds recovery and a second break inside an already-red check;
  matches the push-check precedent's red selection.
  Cons:
  costs the check unit time on every run;
  a red package such as `package/git-policy/cli` measured 90.0 s.
  Why it ranks first:
  it does the reporting job most fully in the check unit that no longer holds the daily minute.
- **Option 6B:
  re-run a recorded-red check only when its inputs move.**
  Pros:
  avoids repeated slow red checks;
  still notices a new dependency move.
  Cons:
  a second break inside an already-red check stays hidden until an input moves;
  issue 6921 is the record of such hidden breaks;
  recovery is noticed only when an input moves.
  Why it ranks second:
  it saves time but can hide a break in a package already red.
- **Option 6C:
  never re-run a recorded-red check until the owner clears it.**
  Pros:
  no repeated red work.
  Cons:
  forgets recovery and any new cause;
  no evidence for when to clear.
  Why it ranks last:
  it loses both recovery and new-cause detection.

Ranking for Question 6:
6A > 6B > 6C.
6A beats 6B because it finds recovery and a second break inside a red check,
which issue 6921 showed hiding;
6B beats 6C because it still re-runs when an input moves,
while 6C never learns of recovery.

## What was assumed

- "Whole run" was read as the run of the daily update's service from start to exit,
  as the owner's decision says "One daily update,
  start to end";
  whether a follow-up check unit counts is Question 1.
- A package's recorded verdict remains valid while its own files,
  its resolved dependency globs and both root locks are unchanged;
  the cache-key control and the BUILD invalidation lists are the evidence.
- The update's own commits are what "the update moved" means;
  commits by other sessions during the run are outside it.
- State may live in `.cache` uncommitted,
  as the existing holds and pending-issues files and the unaccepted baseline proposal do;
  no owner answer records that choice for check state.
- Pants 2.34.0's workspace invalidation hash and its inclusion in the cache key stay as the installed source says,
  and as the help describes;
  a Pants upgrade would need this re-read.
- Single observations from one host under varying load are used;
  no run-to-run spread was measured and no synthetic load was generated.
- The CPU quota change on main (commit `781f8752150`) is current code but was not active for the measured 08:40 run;
  no effect of it is measured here.
- No forecast is made where the page says a thing was not measured.

[owner-answers]: ../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
