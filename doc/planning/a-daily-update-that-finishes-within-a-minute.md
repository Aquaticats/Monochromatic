# A daily update that finishes within a minute

Status:
unapproved and non-final.
Written by the round of 2026-12-20 and corrected the same day by its gate read,
by a Claude Sonnet subagent of the coordinating session
([the gate reading](gate-read-of-a-daily-update-that-finishes-within-a-minute-2026-12-20.md)).
The proposal sections cite no owner acceptance;
the four-point design the owner accepted on 2026-12-20 is built in
`package/monorepo-task/core-exec` (`src/daily-update-check-selection.ts`,
`src/daily-update-check-state.ts`,
`src/daily-update-check-comparison.ts`).
The owner's answer in [the owner answers of 2026-12-19][owner-answers]
section "A daily update finishes within a minute" settles the requirement and the redesign below,
and section "The daily update checks only what it moved,
and the design is to be built" records the yes.
The measurements are in issue 7117 and in the journal cited under "Measurements".

## The plain answer first

The option the owner chose says:

> "One daily update,
> start to end,
> finishes in about a minute.
> Checking every package twice cannot do that,
> so the run would check only what the update moved and take "already failing" from results recorded earlier;
> that is a redesign I would write up for your yes before building.
> Gives up:
> a full re-check of untouched packages on every run."

The checks are inside that run.
By the page's own numbers,
no listed combination reaches one minute.
The shortest measured path with no checks at all is about 157 s:
39.5 s start-up,
33.3 s repository toolchain group and 84.7 s dependency group,
with the machine-global group moved to another schedule.
Those figures do not share one condition:
the 39.5 s start-up ran under the old 200% CPU cap,
and the groups ran after the cap was raised by hand.
The groups alone total 144.9 s,
and the dependency group alone is 84.7 s.
The machine-global group was 26.9 s in the same run.
No option that moves the checks into a second unit meets the option the owner chose;
each such option below says so in its own text.
The questions for the owner therefore ask in plain words how far over a minute still counts as "about a minute",
and whether checks run in a second unit count as part of "one daily update,
start to end".

## What the gate read changed

The gate reading is in `doc/planning/gate-read-of-a-daily-update-that-finishes-within-a-minute-2026-12-20.md`.
Reading its findings in order:

1. Plain answer,
   the owner's chosen option and the effect of moving checks out:
   this section and Question 1 now state them first and in the option's own text.
2. Numbers:
   the publishing time is corrected to about 0.2 s for 2026-12-20,
   the 2026-12-18 baseline numbers now include the 346.9 s check,
   the run lock is `.cache/chromapm-daily-update.lock`,
   the update commit touched 31 package folders and the root `rust-catalog.toml`,
   the Cargo fetch overlaps the second pass,
   the three failed runs of 2026-12-20 are named as Pants store failures with the troubleshooting record.
3. Conditions kept apart:
   the launcher change from `mise` to Pants is stated,
   the start-up range and its missing log lines are stated,
   the 8G memory cap and 4.9G swap peak are stated for the pass called unthrottled,
   the 5 s pnpm update is named as a failure,
   and the pool arithmetic is corrected.
4. Recorded-red design:
   a verdict is defined,
   a tooling failure is unknown and never red,
   and the `package/logger/core.fuzz` example records the paired test and its open issue 7119.
5. Selection:
   the 2026-12-20 example now shows that the Rust nightly move selected every Rust check,
   past nights are replayed from Git history,
   and `daily-update-lock-moves.ts` and the tool-row effect are named.
6. Missing options are added and marked unmeasured;
   the trigger that fires only after the daily unit is distinguished from a watch on every move of `main`;
   the live checkout hazard is stated;
   and rankings no longer use "each piece fits a minute".
7. What the record and the repository's precedent settle is adopted without asking,
   and the questions that stay say which depend on which.
8. The cache finding is limited to cacheable checks,
   and the checks that always run are named.

One gate finding is corrected rather than adopted:
the gate said five combined-check chains are never cached.
A repeat run showed the actual `_lint.types_step_0` check of `pi-plugin/vercel-token-pass` was answered from the cache,
so this page names only the always-run checks its own repeat runs showed.

## What a run does today

`package/monorepo-task/core-exec/systemd/toolchain-daily-update.timer` fires daily,
with `Persistent=true` and `RandomizedDelaySec=2h`,
and starts `toolchain-daily-update.service`.
The service is a oneshot with no `[Install]` section,
runs the checkout's own `package/monorepo-task/core-exec/src/daily-update.ts` through the environment launcher,
and its caps come from `SERVICE_LIMITS` in `daily-update-timer-install-logic.ts`.
`MemoryMax` is 8G,
and `CPUQuota` is now rendered from the installing machine's thread count less four
(`daily-update-cpu-quota.ts`,
main commit `781f8752150`);
the installed unit showed `CPUQuota=2800%` on 2026-12-20 at 09:41:34.
The measured 08:40 run had the old `CPUQuota=200%` until it was raised by hand at 09:12:16.
The owner's words that started the update are in [the toolchain plan](toolchain-always-latest.md),
section "Owner's words":
"Make the plan file always track latest and set up a systemd cronjob to update EVERYTHING (not just rust) daily."
and "Move anyway,
fix forward".

### Start-up

`daily-update-process.ts` takes the run lock `.cache/chromapm-daily-update.lock`,
so a second run exits at once rather than writing over a live one
(`cache-folder-paths.ts`;
the toolchain plan,
"One run at a time").
`runUpdateWithChecks` retries issues kept in `.cache/chromapm-daily-update-pending-issues.json`
by a `gh` failure of an earlier run,
so an offline or failed publish arrives later instead of being lost.
`prepareBeforeUpdate` then reads the head commit,
the files outside the repository,
the pnpm lock before the update,
the recorded failed package list in `.cache/chromapm-daily-update-failed-packages.json`,
and calls `listPantsTasks` in `daily-update-pants-tasks.ts`:
one `pants --no-pantsd list --filter-target-type=adhoc_tool package::`
and `pants --no-pantsd peek` in batches of 100,
to learn every package check and the build each check runs first.
`checksWithBuilds` in `daily-update-package-built-file.ts` decides from each package's own declarations,
whether its check reads a built file,
so a stale or absent `dist` is not reported as a type error.
Measured start-up from service start to the `checking N package checks` line:
4.6 s on 2026-12-19,
23.8 s on 2026-12-18,
32.0 s on 2026-12-17,
39.5 s on the 08:40 run of 2026-12-20,
and 40.6,
41.2 and 43.5 s on its other runs.
The 08:40 start-up ran under the old 200% CPU cap.
The journal logs nothing inside that span.
Only `pants list` was timed alone,
at 4.4 s;
the four `pants peek` batches that the list of 4212 targets queues were not timed,
so "most of start-up is the listing" is not claimed.
Between the run of 2026-12-19 and the runs of 2026-12-20 the daily update also changed its launcher:
2026-12-19 logged `mise run ...` and `mise exec -- ...`,
while 2026-12-20 logged `pants --no-pantsd ...` and `launcher exec -- ...`
(commit `ccf2d920db0` switched the daily update and timer from Mise to Pants on 2026-12-19;
the committed BUILD files became the task source on 2026-12-18 and 2026-12-19).

### Checks only for what the update moved (built 2026-12-20)

There is no check pass before the update.
`prepareBeforeUpdate` discovers every check from the task listing and reads the recorded failed package list,
and runs no check.
After the groups commit,
`selectChecksForUpdate` in `src/daily-update-check-selection.ts` selects:

- the checks of packages whose `Cargo.lock`,
  `Cargo.toml` or pnpm importer block moved in the update's own commits,
  and every package that depends on them through the workspace graph of the after commit;
- every check of a package on the recorded failed list;
- every Rust check when the last full Rust pass is seven days old or older;
- every TypeScript check when the TypeScript compiler moved in the root pnpm importer;
- and the linter-move step keeps selecting every package declaring `lint:oxlint`.

A move of the Rust compiler row alone selects no Rust check.
The state file `.cache/chromapm-daily-update-failed-packages.json` holds only failed package folders and
`lastFullRustPassAt`,
is written by renaming a fresh file into place,
needs no lock,
and a missing or unreadable file selects every check once to rebuild it
(`src/daily-update-check-state.ts`).
A package on the list is checked on every run;
red before and red after opens no new issue,
and all checks passing removes it from the list.

A verdict is a check that ran its own command and printed its own diagnostic.
A store failure,
a check that never started,
a timeout of the tool's start and a stop without an error are unknown,
never red,
enter no list and open no issue (`daily-update-check-comparison.ts`).
The report and the journal carry what was selected and why,
what was skipped,
what is unknown,
and when the last full Rust pass ran on every run;
a notification fires only for the reasons it fires on `main`,
stays silent on a clean night,
and when it fires it carries those same four things.

The measurement of the earlier before-the-update pass below is kept as history of that design.

### The update groups

Three groups run one after another.
Each group snapshots its files,
restores them on a hard failure from the text read before it began,
and commits everything it still changed as one commit
(`daily-update-run.ts`,
`daily-update-run-steps.ts`).
A group whose owned files are already dirty is skipped and named,
so the update never mixes with another session's work.

The **repository toolchain group** runs `pants --no-pantsd run //:chromapm.update`,
`pants --no-pantsd run //:chromapm.install`,
`pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file`,
and `pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-bun-pin`.
It moves rows of `chromapm.lock.json`,
installs the tools,
writes the Dylint library's `rust-toolchain.toml` from the lock's Rust row,
and rewrites `playwright.Dockerfile`'s bun arguments because a Docker build of a root file cannot read the lock
(the owner's 2026-12-07 choice in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's answers on `playwright.Dockerfile`").
It commits the lock and both generated files together.
A tool whose lookup fails is held rather than losing the whole night;
`chromapm update` keeps that row,
writes the rest and ends with its held status,
and the update reads the held lines and opens or comments on one issue per held tool.

The **machine-global toolchain group** runs `pants --no-pantsd run //:chromapm.update.global` and
`pants --no-pantsd run //:chromapm.install.global` on the lock under `~/.config/monochromatic-dev/toolchain`.
Nothing is committed because the files are outside the repository;
a failed group puts them back.
A machine with no global plan runs no step and says so.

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
Those checks exist so a lock left out of step with the catalog or manifests does not fail a release or CI days later
(`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`;
issue 6398).
A peer conflict puts one package back for one retry and writes the declared value back afterwards
(commit `e547e4f2bd`,
2026-11-30;
the peer-conflict troubleshooting record under `doc/troubleshooting/`).
A hard failure after a pnpm install runs `pnpm install` again from the restored lock,
so `node_modules` is not left ahead of `pnpm-lock.yaml`.
A day that held a package writes it in `.cache/chromapm-daily-update-holds.json`,
and removes the file on a day that held nothing.

The mirror step runs
`launcher exec -- pnpm install --lockfile-only --config.optimisticRepeatInstall=false --config.referenceTime=<write>`,
`pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin`,
and `launcher exec -- pnpm install --lockfile-only --offline` with two fixed reference times and `--reporter=ndjson`.
It exists because the namespace a night's resolutions write differs,
from the namespace an offline lockfile regeneration reads,
so a merge owner could not regenerate the moved lock offline
(`doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md`,
recorded 2026-12-06).
The Playwright image pin follows the owner's 2026-12-15 choice
in the owner answers of 2026-12-15 under `doc/decision/`,
section "The daily update moves the Playwright image".

### After the groups

`checkAfterUpdate` runs only the selected checks after the groups' commits.
When it selected none it runs no check and still reports what was skipped and when the last full Rust pass ran.
It fetches the changed Cargo locks of selected Rust checks first with
`package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts`.
That fetch overlaps the check pass:
on 2026-12-20 the fetch ran from 09:15:42.9 to 09:15:52.5,
TypeScript checks started at 09:15:42.9,
and the first clippy check started at 09:15:52.5.
A fuzz package whose original moved runs its `test:unit` suite
(issue 6984;
commit for 2026-12-15;
`package/monorepo-task/core-exec/src/daily-update-fork-test-issues.ts`),
and when the linter packages moved every package declaring `lint:oxlint` runs it,
with the list of known red packages in `package/monorepo-task/core-exec/src/known-red-oxlint-packages.ts`
(issue 6986;
2026-12-16).

An issue is opened through `gh`,
labeled `needs-triage`,
with the update commits,
what moved in each lock,
the first error,
the reproduce command and a hidden marker.
An open issue with the same package,
task and cause gets a comment instead.
A `gh` failure is logged,
told to the owner and kept for the next run.
The owner gets at most one desktop notification per run,
bounded to 30 seconds,
only for the reasons it fires on `main`,
so a clean night sends nothing;
when it fires it says what was selected and why,
what was skipped,
what is unknown,
and when the last full Rust pass ran.
The journal keeps the whole text,
every selected and skipped check,
every unknown check and every last full Rust pass time on every run.
The exit status is 1 only for a failed group;
a failed check or a failed `gh` never changes it.

### A check red before and after, and what counts as a verdict

A **verdict** here is a check that started,
ran its package's own type or clippy command,
and returned its own exit status with its own compiler or test diagnostic.
A check that never started,
a Pants store or snapshot failure,
a command that could not start,
a check stopped without printing an error,
or a pass where the tooling failed and checks failed in seconds is **unknown**,
never red.
The 2026-12-20 Pants store failures made every check fail in about two seconds;
those failures are unknown and must never be recorded as red
(`doc/troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md`).

The measured run of 2026-12-20 had two checks red in both passes.
`package/git-policy/cli` `lint:clippy` was a real break on main,
failed in 125.5 s before the update and 90.0 s after it,
and was fixed on main at 09:31:04 (commit `21c2270dcb4`).
`package/logger/core.fuzz` `lint:types` failed in 5 s and 1.7 s with `TS2307`,
and passes alone at the same commit
(`pants --no-pantsd export-codegen //package/logger/core.fuzz:lint.types` exited 0 in 1.4 s).
Both passes started it in the same instant as the check that builds what it reads:
first pass,
`core.fuzz` started at about 08:43:48.7 and `logger/core` at 08:43:48.6;
second pass,
both started at about 09:16:42.1.
A cheap paired test ran those two uncached checks together twice,
once under a 400% CPU cap and once under 200%;
both pairs passed,
including one where the fuzz check overlapped the build's file writes.
So starting together did not reproduce the failure here;
the cause remains open and issue 7119 records it.
The run also opened with two lines "a package declaration did not parse,
so no import of its name can read a built file:
SyntaxError:
Unexpected end of JSON input",
which name no file;
every tracked `package.json` parses now.

A design should therefore:
record a check red only when it returned its own verdict;
treat a tooling failure as unknown and open no issue;
for a check red before and after,
open no issue as already failing;
but when the same check passes alone at the same commit,
record it as unknown pending issue 7119 rather than red,
so a real break in that package is not hidden behind a false red;
and fix the declaration warning to name its file.

## Measurements

### Conditions and journal command

All journal figures come from this command,
split at its own group,
step,
check and systemd lines:

```sh
# Repository root
journalctl --user --unit=toolchain-daily-update.service \
  --since=2026-12-17 --until=2026-12-22 \
  --output=short-iso-precise --no-hostname
```

The comparisons below keep their conditions apart:
2026-12-17 to 2026-12-19 ran their steps through `mise`,
2026-12-20 ran them through Pants and the launcher;
2026-12-20 ran at `CPUQuota=200%` until 09:12:16 and later at 2600% by hand,
with `MemoryMax=8G` unchanged throughout;
the installed unit has shown `CPUQuota=2800%` since 09:41:34;
start-up varies several-fold;
and the 5 s pnpm update in the 08:40 run was a failure,
not real pnpm work.

### The run of 2026-12-20, 08:40:19 to 09:24:05

Wall clock 43 min 46.194 s,
CPU 2 h 52 min 51.915 s,
memory peak 8G and swap peak 4.9G,
from the systemd `Consumed` line.
Start-up 08:40:19.452 to 08:40:58.968 = 39.5 s,
under the 200% cap.
Pass before the update 08:40:58.968 to 09:13:17.997 = 32 min 19 s (1939.0 s):
274 checks,
271 passed,
2 failed,
1 timed out,
208 under 10 s,
49 from 10 to 60 s,
17 at 60 s or more,
sum of check times 6278.6 s.
Repository toolchain group 33.3 s:
`chromapm.update` about 26 s,
`chromapm.install` 3 s,
`rust-toolchain-file` 1 s,
`bun-pin` 3 s.
Machine-global group 26.9 s:
`update.global` 22 s,
`install.global` 4.4 s (unchanged).
Dependency locks group 84.7 s:
`deps.update` failed in 5 s with `ERR_PNPM_UNUSED_PATCH` and was put back,
so that 5 s is not a pnpm update measurement;
`cargo-shadow update` 47.6 s;
`catalog.tighten` 6 s;
`sync.files` 2 s;
`pnpm install` 1 s;
`pnpm install --frozen-lockfile` 1 s;
`cargo-shadow install` 7 s;
`cargo-shadow install --frozen-lockfile` 6 s;
`check.files` 1 s;
`write.sandbox-deps` 2 s;
mirror write 2 s;
image pin 1 s;
offline proof 3 s.
Fetch of changed Cargo locks 09:15:42.9 to 09:15:52.5 = 9.6 s,
overlapping the second pass;
the group end at 09:15:42.866 is the second pass start for timing.
Second pass and finish 09:15:42.866 to 09:24:05.647 = 503 s (8 min 23 s):
274 checks,
272 passed,
2 failed,
248 under 10 s,
22 from 10 to 60 s,
4 at 60 s or more,
sum of check times 1661.4 s.
The last check line is at 09:24:05.450,
the notice at 09:24:05.462,
and the service finish at 09:24:05.647,
so publishing and notification took about 0.2 s.
The second pass ran with the CPU cap lifted,
but the unit still had the 8G memory cap and sits at 8G peak with 4.9G swap peak,
so it is not a clean unthrottled figure.
The repository toolchain commit `6c73d9a463f` changed `chromapm.lock.json`,
so every cacheable check's key changed and the pass was a cache-miss pass.
Its slowest checks were `package/terminal/app` `lint:types` 108.5 s,
`package/git-policy/cli` `lint:clippy` 90.0 s,
`package/ide/app` `lint:clippy` 70.2 s and `package/forbidden-strings/core.bench` `lint:clippy` 68.5 s.
The dependency group failed in the other three runs of 2026-12-20 (01:29,
08:02 and 08:08) because the shared Pants store was damaged,
in `doc/troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md`;
the 08:08 run logged failed checks in seconds,
and opened 56 issues (numbers 7059 to 7114) from checks that examined nothing,
all later closed as not planned.
The 08:40 run's dependency group landed 40 files;
the pnpm step itself failed soft and was put back,
so no npm dependency moved and both passes compared the same `node_modules`,
as on 2026-12-19 (issue 7118).

### The complete run of 2026-12-18, 01:11:29 to 02:26:18

Wall clock 1 h 14 min 49.069 s,
CPU 2 h 11 min 25.945 s,
memory peak 8G,
swap peak 476.9M,
under the 200% CPU cap and the `mise` launcher.
Start-up 23.8 s.
Pass before the update 01:11:52.941 to 01:32:35.147 = 20 min 42 s (1242.2 s):
260 checks,
257 passed,
3 failed,
86 under 10 s,
160 from 10 to 60 s,
14 at 60 s or more,
sum 6184.4 s,
including `package/terminal/app` `lint:types` at 346.9 s.
Repository toolchain group 81 s:
`chromapm.update` 28 s,
`chromapm.install` 49 s,
`rust-toolchain-file` 1 s,
`bun-pin` 3 s.
Machine-global group 225 s:
`update.global` 22 s,
`install.global` 202.8 s.
Dependency locks group 221 s:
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
Second pass 01:41:22.963 to 02:26:18.203 = 2695 s (44 min 55 s),
checks from 01:41:55.647 to 02:26:10.094:
260 checks,
253 passed,
7 failed,
84 under 10 s,
153 from 10 to 60 s,
23 at 60 s or more,
sum 9062.4 s.
The last check was 02:26:10.094,
the notice 02:26:17.766,
so publishing and notification took about 7.7 s.

### The runs of 2026-12-17 and 2026-12-19

2026-12-17,
00:32:38.115 to 02:06:51.891:
wall 1 h 34 min 13.774 s,
CPU 2 h 30 min 0.337 s,
memory peak 8G and swap peak 866.1M,
under the 200% cap and `mise`.
Pass before:
00:33:10.072 to 00:58:56.456,
250 checks,
249 passed,
1 failed,
sum 8511.9 s,
21 at 60 s or more.
Groups 506 s.
Second pass:
checks 01:07:52.630 to 02:06:42.844,
250 checks,
245 passed,
5 failed,
sum 11117.8 s,
34 at 60 s or more.

2026-12-19,
01:02:17.433 to 02:24:31.229:
wall 1 h 22 min 13.795 s,
CPU 2 h 29 min 40.040 s,
memory peak 8G and swap peak 1.5G,
under the 200% cap and `mise`;
the service ended failed.
Start-up 4.6 s.
Pass before:
267 checks,
266 passed,
1 failed,
sum 6068.2 s,
10 at 60 s or more.
Second pass:
checks 01:26:39.537 to 02:24:30.487,
267 checks,
266 passed,
1 failed,
sum 11350.1 s,
32 at 60 s or more.

### Other timed commands

```sh
# Repository root
pants --no-pantsd list --filter-target-type=adhoc_tool package::
```

took 4.4 s real and printed 4212 adhoc targets.

```sh
# Repository root
pants --no-pantsd --changed-since=3ca700c4dd4^ --changed-dependents=transitive list
```

took 35.9 s real inside a scope capped at 400% CPU.
It printed 870 targets,
of which 39 were `lint.types` or `lint.clippy` targets across 30 packages,
for the dependency update commit `3ca700c4dd4`.
That commit changed 40 files:
31 package folders each with a changed `Cargo.lock` or `Cargo.toml`,
and the root `rust-catalog.toml`.
It changed 31 `Cargo.lock` files and 8 `Cargo.toml` files,
and did not change `pnpm-lock.yaml`.

```sh
# Repository root
time node --input-type=module-typescript -e '<reads package/*/*/package.json>'
```

took 79 ms and printed 228 package manifests and 1095 direct workspace dependency edges
when run with the manifest-reading script;
the repository now has 234 tracked `package.json` files.
That script read only manifests;
it parsed no `pnpm-lock.yaml` and no `Cargo.lock`,
and computed no transitive dependents.

### Install step across the launcher change

The machine-global install step took:
153.7 s on 2026-12-17,
202.8 s on 2026-12-18,
62.8 s on 2026-12-19,
and 4.4 s on 2026-12-20.
The first three ran under the 200% cap and `mise`;
the last ran under the raised CPU cap and Pants.
So the drop from 202.8 s to 4.4 s mixes the CPU cap,
the launcher and an unchanged tool set.
The slow 14 min 34 s figure is the 2026-11-07 rehearsal building tools from source,
a one-off condition,
not a daily unchanged run.

### The Pants cache and what it caches

A check's Pants target has `environment="workspace"`.
Since 2026-12-20,
workspace tasks that write the checkout (builds,
Cargo targets including every `lint.clippy`,
generators and build chains) have `cache_scope="session"` and run on every invocation;
a workspace success cache hit replayed the log without writing or restoring checkout files.
Read-only checks (`lint.types`,
`lint.oxlint`,
`test.unit` and the type-check step of a combined chain) keep `cache_scope="success"`
(for example `package/logger/core.fuzz:lint.types`),
and the daily update passes no `--no-local-cache`.
A second run of an unchanged read-only check can therefore print no `Starting: Running the adhoc_tool` line and exit 0,
while `--no-local-cache` prints it and runs.
That was measured on `//package/pi-plugin/current-time-context:lint.types`:
the unmodified repeat exited 0 with no starting line;
`--no-local-cache` ran it;
editing a file outside the package that its check imports,
`package/agent-harness-shared/current-time-context/src/index.ts`,
made the next run start and fail with `TS2460`,
both with the cache and with `--no-local-cache`;
editing a root file in every check's `workspace_invalidation_sources`,
`chromapm.plan.jsonc`,
also made a run start and run the check;
after restoring it the first run ran again because file metadata changed,
and the next run hit the cache with no starting line.

Installed Pants 2.34.0 help for `adhoc_tool` says `workspace_invalidation_sources` is cache-invalidation only:
Pants computes a digest of the files matched by those globs and injects it as
`__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`.
Installed source `pants/core/util_rules/adhoc_process_support.py:758-803` computes that hash.
It hashes each matched file's metadata,
including created and modified times,
so a `touch` or a rewrite with equal content invalidates the key too.
The same help says environment variables are part of a process's cache key.
Installed source `pants/backend/adhoc/target_types.py:364-401` lists the cache scopes
(`from_environment`, `success`, `success_per_pantsd_restart`, `session`),
and `pants/core/environments/target_types.py:409-414` gives workspace environments default `session`.
A workspace cache hit does not restore or rewrite outputs in the checkout;
`pants/core/environments/target_types.py:416-420` turns off
`use_working_directory_as_base_for_output_captures` for workspace environments.

Read from all 276 BUILD files:
263 name both `../../../pnpm-lock.yaml` and `../../../chromapm.lock.json` in `workspace_invalidation_sources`,
and the step-style `lint.types` targets carry the list in their `_lint.types_step_0` target.
Every lint check therefore carries both root locks in the invalidation sources of its check process.
`pants dependencies --transitive //package/logger/core.fuzz:lint.types` lists only `//.gitignore`,
and that package's own files,
because these globs are not materialisation dependencies.
Read-only workspace checks also list their own `:build_outputs` target and the root
`//:workspace_sources_<package>` files target in `execution_dependencies`,
so the input digest changes when a built file changes even if its sources do not.
That was measured on `//package/async-time/core:test.unit`:
with its built `dist/final/neutral/index.mjs` replaced by a file that throws,
the cached check exited 0 before the dependency was added;
after it was added the check started and failed,
and rebuilding the package made it pass.

Read from the same BUILD files:
201 `lint.types`, 202 `lint.oxlint` and 185 `test.unit` targets carry `cache_scope="success"`;
187 combined `buildAndLint.types` chains keep success on their type-check step
while the chain wrapper and build targets run every time;
all 44 `lint.clippy` targets are `cache_scope="session"` through the Cargo rule.
A lock move changes the metadata hash in every cacheable check's key;
so the post-update pass is not answered from the cache for a cacheable check whose own files did not change,
and an npm bump cannot hide behind a cache hit.
A check whose files,
dependency globs,
both root locks,
built inputs and metadata are unchanged can be answered from the cache.
A changed built input now makes the check miss instead of replaying another checkout's result.

## The budget

Fits inside a minute alone,
measured:

- Start-up:
  4.6 to 43.5 s across the runs;
  it varies several-fold and was 39.5 s on the 08:40 run under the 200% cap.
- Single update steps on 2026-12-20 after the cap lift:
  `cargo-shadow update` 47.6 s is the longest,
  `chromapm.update` about 26 s,
  all others 7 s or less.
  On the capped `mise` runs,
  `install:global` was 202.8 s on 2026-12-18 and `cargo-shadow update` 160 s,
  which do not fit under that condition.
- Fetch of changed Cargo locks:
  9.6 s on 2026-12-20 and 64 s on 2026-12-17;
  it overlaps the pass and is not a sequential block.
- Publishing and notification:
  about 0.2 s on 2026-12-20 and 7.7 s on 2026-12-18;
  a `gh` call has a 60 s bound.
- Most single checks:
  four checks took 60 s or more in the 2026-12-20 second pass,
  the longest 108.5 s and `package/git-policy/cli` `lint:clippy` 90.0 s.

Cannot fit inside a minute as measured:

- The pass before the update:
  32 min 19 s on 2026-12-20 under the cap until 09:12:16,
  20 min 42 s on 2026-12-18 under the cap,
  25 min 46 s on 2026-12-17,
  and 19 min 10 s (1150.2 s) on 2026-12-19.
- The second pass:
  8 min 23 s on 2026-12-20 with CPU cap lifted but memory cap at 8G and 4.9G swap,
  44 min 55 s on 2026-12-18 under the cap,
  58 min 50 s on 2026-12-17,
  and 57 min 51 s (3471 s) on 2026-12-19.
- The three update groups as one run:
  144.9 s on 2026-12-20 after the CPU cap lift,
  527 s on 2026-12-18 under the cap and `mise`.
  Start-up plus the repository and dependency groups alone is 39.5 + 33.3 + 84.7 = 157.5 s;
  those terms mix conditions as stated above.
- The dependency group alone:
  84.7 s on 2026-12-20;
  even its `cargo-shadow update` is 47.6 s
  and its Cargo family with proofs (47.6 + 6.9 + 5.6) is about 60.1 s before catalog tightening,
  file sync and start-up.
- A single moved check that must recompile or recheck cold:
  `package/git-policy/cli` `lint:clippy` 90.0 s and `package/terminal/app` `lint:types` 108.5 s.
- The machine-wide tool build measured in the 2026-11-07 rehearsal:
  14 min 34 s building from source;
  the unchanged machine-global group took 26.9 s on 2026-12-20,
  and 202.8 s install step on 2026-12-18 under different conditions.
- One pass cannot meet a minute by adding threads alone:
  the checks whose package has a clippy check number 63 and sum to 969.3 s;
  at the 2-worker Rust pool that is at least about 485 s if perfectly balanced,
  against the 503 s pass measured;
  the remaining 211 checks sum to 692.1 s and at the 4-worker TypeScript pool are about 173 s
  (the journal's own split is 67 Rust and 207 TypeScript,
  so this classification is approximate).
  The floor is the longest check (90 to 108.5 s) and the pool size;
  memory is 8G with swap in use,
  so adding workers is not free.
  This is arithmetic from the journal,
  not a forecast of another run.

## Concepts the options rest on

**What the update moved.**
The update's groups commit only files under their `owns` selectors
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
The before commit and the last update commit are already recorded by `checkAfterUpdate`.
The repository already reads moves of these files in `src/daily-update-lock-moves.ts`:
`cargoLockMoves` for one crate lock,
`pnpmImporterMoves` for one package's importer block in `pnpm-lock.yaml`,
`toolchainLockMoves` for tool rows of the toolchain lock,
and `movesFor` uses them for issue text;
`daily-update-linter-move.ts` already selects linter moves in the root importer.
A selection can reuse those readers;
what is new is choosing which checks to run and following workspace dependents.

Replayed from Git with `git log --all --grep='daily update of the'`
and `git show` of each update commit and its parent,
by the same readers:
2026-12-13 moved 34 `Cargo.lock` files and 230 of 242 importer blocks and no tool row;
2026-12-14 moved 4 locks and 1 importer;
2026-12-15 moved 15 locks and 1 importer,
with tool rows `cargo-binstall`,
`cargo:cargo-dylint`,
`cargo:cargo-nextest`,
`cargo:dylint-link`,
`dprint`,
`npm:agent-browser`,
`rust`,
`uv`,
`watchexec`;
2026-12-16 moved 29 locks,
9 importers,
rows `betterleaks`,
`rust`,
`uv`;
2026-12-17 moved 25 locks,
4 importers,
rows `betterleaks`,
`cargo:cargo-dylint`,
`cargo:dylint-link`,
`npm:socket`,
`npm:wrangler`,
`rust`,
`uv`;
2026-12-18 moved 0 locks,
25 importers,
rows `node`,
`npm:wrangler`,
`opentofu`,
`rust`,
`uv`;
2026-12-19 moved 0 locks,
0 importers,
rows `bun`,
`cmake`,
`marksman`,
`pnpm`,
`rust`,
`tombi`;
2026-12-20 moved 31 locks,
0 importers,
row `rust`.
Earlier nights ranged from 4 to 45 changed `Cargo.lock` files and from 0 to 224 changed importer blocks.
In the 17 toolchain commits from 2026-11-28 to 2026-12-20 the `rust` row moved on every one.
So a rule that the nightly move selects every Rust check would select 67 Rust checks on every nightly night,
not only on rare nights.
Which tool rows change a check's own command:
`rust` changes the compiler used by every `lint:clippy` and every container Rust check,
and writes the Dylint toolchain file;
`pnpm-lock.yaml` root importer moves of the TypeScript compiler or linter packages,
change all TypeScript or all Oxlint checks;
a package's own `Cargo.lock` or pnpm importer block changes that package's own check and its workspace dependents;
other toolchain rows do not change these checks' commands,
but the whole `chromapm.lock.json` sits in every check's cache key,
so Pants invalidates all of them anyway.

**Already failing.**
The push-check precedent keeps only the red set:
`ci-push-checks-oxlint-record-state.ts` encodes `state=0` or `state=<count>:<folder>,...`,
and `ci-push-checks-oxlint-package-selection.ts` selects changed packages,
their workspace dependents,
shared inputs and the red packages;
a package that passed and has not changed is not looked at again.
A lost or unreadable record selects every package.
The repository already keeps local update state in `.cache`:
`.cache/chromapm-daily-update-holds.json` and `.cache/chromapm-daily-update-pending-issues.json`,
and the unaccepted baseline proposal named `.cache/toolchain-daily-update-baseline.json`.
`package/monorepo-task/core-exec/src/known-red-oxlint-packages.ts` is a static list only for Oxlint after its move.
A recorded verdict remains valid while its check's own inputs are unchanged:
the package's own files,
its own `Cargo.lock` or its pnpm importer block,
the compiler and linter rows it uses (Rust nightly for Rust checks,
TypeScript/tsrs and linter rows from the root pnpm importer for TypeScript checks).
It does not require both whole root locks;
that was a mistake in the first page,
and the cache-key evidence shows why Pants currently invalidates more than the selection needs.
Limit:
`.cache` is not committed,
so a deleted cache loses the record and checking every package once is the safe fallback.

**Pants selection and caching.**
Installed Pants 2.34.0 provides `--changed-since` and `--changed-dependents=none|direct|transitive`
(`pants help-all`,
scope `changed`),
and `_lockfile` target type;
no package here declares a `_lockfile` target.
Measured:
changed-since list took 35.9 s and selected 39 lint targets in 30 packages.
Pants caching is on and works for cacheable checks,
but the key holds the metadata digest of `workspace_invalidation_sources`,
which lists both whole root locks for all 274 checks,
so a lock move changes every cacheable key;
session-scoped and no-invalidation checks always run,
as named above.

**Separate schedules and work off the path.**
The repository ships `package/pi-shared/subagent-driver/systemd/pi-plugins-refresh.path` and its service.
That path unit watches the reflog of `main` with `PathChanged=`,
so it fires on every move of `main` by any session,
and the measured 398 ms start after a commit was for that trigger.
It is not a trigger that fires only after the daily unit;
a unit that starts only after the update would need `OnSuccess=` (which does not start on a failed group)
or a marker file the daily unit writes,
and neither exists or was measured.
The push checks already put their slow Oxlint job in a job of its own,
and the daily update commits before it checks.
A second unit needs its own lock or a share of the update lock,
its exit status and notification are outside the daily service's,
and no second unit exists or has been timed.
The checks also run in the live main checkout,
where other sessions edit files while they run;
the first page only said another session's commit is not the update's move.
Any selection or follow-up unit must either accept that live-checkout hazard or use a snapshot or worktree,
which changes its cost and was not measured.

## Options for the steps that cannot fit

All numbers in the options are measured under the conditions stated above.
Options marked unmeasured have no time figure and give no forecast.

### The check work

**Option C1:
select checks from the update's own commits.**

How it works:
after the update commits,
compare the before commit with the last update commit using `daily-update-lock-moves.ts`;
for Rust,
every changed `Cargo.lock` selects its package and its Cargo dependents;
for TypeScript,
read each package's importer block before and after to find resolved dependency moves,
then follow workspace dependents from the `package.json` graph;
a Rust nightly move selects every Rust check by the literal rule "what moved";
a linter move keeps the existing linter rule;
a missing or unreadable diff selects every check.
Read each selected package's last verdict from a state file;
treat a missing record as unknown and check that package.
Stores or changes:
a local state file in `.cache`,
per package and check,
with the red set and its input digest;
no repository file.
Gives up:
the same-checkout baseline for packages not selected;
a break in an untouched package from another session is not attributed to this update;
a deleted state file triggers a full pass.
With the 2026-12-20 update:
`package/git-policy/cli` moved `zbus` 6.6.0 to 6.7.0 in `3ca700c4dd4`,
but the repository toolchain commit also moved the Rust nightly from `nightly-2026-12-19` to `nightly-2026-12-20`.
Under C1's own rule every Rust check is selected,
not two checks:
the 63 checks whose package has a clippy check sum to 969.3 s,
about 485 s at the two-worker Rust pool before TypeScript checks.
The page's earlier two-check example was wrong.

**Option C2:
Pants changed-since selection and its result cache.**

How it works:
pass `--changed-since=<before> --changed-dependents=transitive`,
and let Pants answer unchanged checks from its local store.
Stores or changes:
nothing new;
the shared local Pants store at `~/.cache/pants/lmdb_store` is already used.
Gives up:
it depends on Pants' target graph;
the list alone took 35.9 s and selected 39 lint targets of 274 for `3ca700c4dd4`;
package workspace dependencies in `package.json` are not Pants target dependencies for most packages,
and root locks are not `_lockfile` targets here,
so it misses a package that depends on a changed package through the workspace;
a lock move invalidates every cacheable key anyway.
With `package/git-policy/cli`:
both `lint.types` and `lint.clippy` were selected,
but `chromapm.lock.json` changed and is in every cache key,
so its 90.0 s failure ran again;
Pants also never caches a failure.

**Option C3:
keep both passes as today.**

How it works:
run all 274 checks before the update and again after it.
Stores or changes:
nothing new beyond the run.
Gives up:
the minute,
and it still hides breaks that start inside a check already red before the update.
With `package/git-policy/cli`:
the same check ran 125.5 s before and 90.0 s after,
and the whole run took 43 min 46 s on 2026-12-20 and 1 h 14 min on 2026-12-18.

**Option C4:
move the selected check pass to a second unit.**

How it works:
the daily unit commits the update and ends;
a second oneshot reads the update commits and the recorded red set,
runs selected checks with C1,
fetches changed Cargo locks,
runs moved-original suites and the linter pass,
publishes issues and sends one notification.
The trigger must fire only after the daily unit:
`OnSuccess=` does not fire on a failed group,
and a watch on every move of `main` is what `pi-plugins-refresh.path` does and is not that;
a marker file written by the daily unit and a path unit on it is one unbuilt option.
Stores or changes:
a second service and its trigger,
its own run lock and the same state file;
the daily unit's exit status remains the groups' status.
Gives up:
this changes what the owner chose:
the option says the checks are inside the run;
it gives up one notification and an exit status that includes check verdicts;
the check unit can run while the next day's update moves locks,
and it shares the live checkout with other sessions.
With `package/git-policy/cli`:
the daily unit commits and exits;
the follow-up unit runs the selected checks;
its failure is already red before the update too,
so it opens no issue under the already-red rule;
a newly red check would get an issue after the daily unit ended.

**Option C5:
give the checks more threads.**

How it works:
keep both passes or selected checks and render `CPUQuota` near the machine's threads,
as main commit `781f8752150` now does,
and raise pools or Cargo jobs per check.
Stores or changes:
caps and pool constants in `daily-update-check-bounds.ts` and `SERVICE_LIMITS`.
Gives up:
no extra storage,
but the CPU cap was not the binding limit after 09:12:16:
the second pass's checks whose package has a clippy check sum to 969.3 s,
which is about 485 s at the two-worker Rust pool and matches the 503 s pass,
while the other 211 checks sum to 692.1 s,
about 173 s at four TypeScript workers.
The floor is the longest check (90 to 108.5 s) and the pool size;
the unit was at its 8G memory cap with 4.9G swap peak,
so raising pools must first raise memory or measure what fits.
How a single check scales with more jobs was not measured,
so no forecast is offered.

**Option C6:
run the checks on Beam or Google Cloud after the commit.**

How it works:
commit the update locally and send checks to a rented machine under the owner's standing allowance,
which names Google Cloud as well as Beam.
Stores or changes:
a pushed commit,
a machine or job per run,
and no local check state.
Gives up:
local-only and offline operation;
the brief records Beam template overhead of 160 to 170 s first and 40 to 55 s later,
already beyond a minute before check time;
Google Cloud start-up was not measured,
and the daily update would need a credential and network path it does not have.
No remote check time was measured,
so no forecast is offered.

**Option C7:
stop running type and clippy checks after the update.**

How it works:
commit the locks and let push checks and agents find breaks.
Stores or changes:
removes the check phase and its state.
Gives up:
the fix-forward report that the checks were added for in 2026-11-07;
the 2026-12-17 run opened issues #7014 to #7017 from newly red checks,
and issue 6921 records breaks hidden for days when a check was already red.
With `package/git-policy/cli`:
its `zbus` move was not the cause of its failure;
it was already red before the update and would get no issue either way,
so it does not show what C7 hides.

**Option C8:
no pass before the update;
rerun only failing checks at the old commit.**

How it works:
run the selected after-update checks only;
for each check that fails,
rerun that one check at the pre-update commit in a throwaway worktree under `.claude/worktrees/`.
Stores or changes:
no recorded state and no red rule are needed for the baseline;
the worktree is removed after the reruns.
Gives up:
the check's dependencies and installed toolchain are not at the old state
(`node_modules` and global tools are shared or current),
so a failure cannot always be attributed;
it creates a worktree and pays a build for each red check;
cost was not measured.
With `package/git-policy/cli`:
the two red checks on 2026-12-20 (both passes red) would be rerun at the old commit;
the already-red check would be confirmed or disputed there.

**Option C9:
narrower cache keys.**

How it works:
generate a per-package invalidation list
(the package's own files,
its own `Cargo.lock` or pnpm importer block,
and the tool rows its check uses) instead of both whole root locks;
then Pants' own cache can answer checks whose own inputs did not move.
Stores or changes:
invalidation lists in generated BUILD files and the generator that writes them.
Gives up:
it is larger than C1's selection because it changes the build generator and every check target's key;
it must get the input set exactly right,
or a real input move is cached away;
it is unmeasured.

**Option C10:
one Pants invocation for many targets.**

How it works:
ask Pants for many selected check targets in one command instead of 274 separate `pants --no-pantsd` processes.
Stores or changes:
a batch runner and a way to read each check's verdict from one Pants run.
Gives up:
the current per-check process boundary and simple timestamps;
timeouts and pools need per-target control;
a typical 2026-12-20 second-pass TypeScript check took 2.3 to 3.8 s,
mostly process start,
but the saving from one invocation was not measured.

**Option C11:
shorten the long update steps themselves.**

How it works:
measure and cut `cargo-shadow update` (47.6 s of the 84.7 s dependency group)
and `chromapm.update` (about 26 s of the 33.3 s repository group),
for example by resolving only what moved or with a warmed cache.
Stores or changes:
depends on the change chosen in `cargo-shadow` or `chromapm`.
Gives up:
no measurement exists of whether either tool is serial or can run in parallel;
the first page never examined either.
With `package/git-policy/cli`:
its moved Cargo lock is resolved inside the 47.6 s step,
so a shorter resolution would shorten that package's path.

### The lock update and slow non-check parts

**Option U1:
give the machine-global toolchain its own daily schedule.**

How it works:
a second daily user timer at another time runs the machine-global update and install;
the repository toolchain and dependency groups keep their order.
Stores or changes:
a timer and service pair in `package/monorepo-task/core-exec/systemd`,
and the existing global lock outside the repository.
Gives up:
one timer and one notification for all updates;
ordering between global and repository tools needs a written rule;
the evidence for separating it is the 26.9 s normal group and the 14 min 34 s rehearsal build from source,
not the launcher-mixed 203 s versus 27 s comparison.
With `package/git-policy/cli`:
its moved Cargo lock belongs to the dependency group and is unaffected;
the removed group never touches that package.

**Option U2:
split the repository toolchain,
pnpm and Cargo locks into separate units.**

How it works:
one unit runs the repository toolchain group and its commit,
one the pnpm lock and its proofs,
one the Cargo locks and their proofs,
each on its own timer;
a shared lock or order keeps catalog floors from seeing an old sibling.
Stores or changes:
several units and timers,
per-family state.
Gives up:
the one ordered landing;
`catalog:tighten`,
`sync:files` and `sandbox-deps.json` couple pnpm and Cargo;
the Cargo family with its proofs is about 60.1 s
(47.6 + 6.9 + 5.6) before catalog tightening,
file sync and start-up,
so "each piece fits a minute" was false for that piece.
With `package/git-policy/cli`:
its lock and manifest move in the Cargo unit,
whose measured steps still exceed a minute before the shared tail.

**Option U3:
commit first and install tools in a follow-up unit.**

How it works:
the daily unit resolves and commits locks;
a follow-up unit installs the repository and machine-global toolchains,
and does verification moved out of the commit path.
Stores or changes:
a second unit and its outputs.
Gives up:
the frozen installs and `check:files` proofs that currently stop a stale lock from landing (issue 6398;
the pnpm drift record),
and temporarily leaves installed tools behind the committed lock.
With the 2026-12-20 run it removes at most the install steps of 3 s,
4.4 s and 13 s from a 144.9 s update body,
which still leaves more than a minute before start-up.

**Option U4:
keep the three groups in one run as today.**

How it works:
unchanged.
Stores or changes:
nothing.
Gives up:
the minute,
measured at 144.9 s after the CPU cap lift and 527 s under the cap and `mise`;
the order and proofs stay intact.
With `package/git-policy/cli`:
its moved lock and manifest land in the 84.7 s dependency group,
inside the 144.9 s update body.

**Option U5:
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
With 2026-12-20 times the longest group is 84.7 s,
still over a minute,
and on 2026-12-18 the 225 s global group dominates;
no concurrent run was measured.

**Option U6:
shorten the long update steps themselves.**

How it works:
measure and cut `cargo-shadow update` (47.6 s) and `chromapm.update` (about 26 s).
Stores or changes:
changes in those tools and their inputs.
Gives up:
whether `cargo-shadow update` is serial was not checked,
and no measured saving exists;
with the 2026-12-20 steps,
cutting `cargo-shadow update` to nothing still leaves 39.5 + 33.3 + 37.1 = 109.9 s,
before the rest of the dependency group.
With `package/git-policy/cli`:
its moved Cargo lock is inside that 47.6 s step.

### Measuring first

The daily update of 2026-12-21 runs at about 00:14 UTC-5,
under the installed `CPUQuota=2800%` and still under `MemoryMax=8G`.
It will replace the page's figures for:
start-up under the corrected CPU cap,
the before pass without CPU throttling,
the second pass with the corrected CPU cap and the same memory cap and cache validity,
and whether the pnpm lock step moved anything again.
At the time of this correction that run has not happened;
its journal is
`journalctl --user --unit=toolchain-daily-update.service --since=2026-12-21 --output=short-iso-precise --no-hostname`.

## Rankings

### Check options ranked by doing the chosen job

Ranking:
C1 + C8 + C9 + C10 + C11 with C5 only after memory measurement
> C4 with both units counted in one start-to-end update
> C4 with checks counted separately
> C2
> C6
> C5 alone
> C3
> C7.

- The first combination is first because it keeps the owner's chosen option of checks inside one run,
  uses the existing lock-move readers for C1,
  and is the only route with a path to a one-run minute.
  It is unmeasured as a whole:
  C8,
  C9,
  C10,
  C11 and a raised pool await trials or builds,
  and tonight's run supplies the missing baseline.
- C4 with both units counted is second because it still reports what broke as one update,
  but same total elapsed time in two units and two notifications,
  and it changes the chosen option's wording;
  it ranks above counting separately because that still describes one daily update.
- C4 counted separately is third because it meets a minute only by redefining what the daily update includes;
  the owner sees success before breaks are known;
  it ranks above C2 because C4 still runs selected checks and reports breaks.
- C2 is fourth because its own selection costs 35.9 s,
  misses workspace dependents and the root lock move,
  and its cache misses every cacheable check when a lock moves;
  it ranks above C6 because C2 stays local and needs no push.
- C6 is fifth because remote capacity might offload the run,
  but measured Beam overhead is already 40 to 55 s and Google Cloud start-up is unmeasured,
  and it loses local-only operation;
  it ranks above C5 alone because C6 can run checks elsewhere while C5 alone still runs both full passes.
- C5 alone is sixth because more threads cannot select checks,
  the two-worker Rust pool alone is about 485 s from 969.3 s of check time,
  the longest check is 108.5 s,
  and the 8G memory cap binds;
  it ranks above C3 because it can shorten a selected pass once pools and memory are sized.
- C3 is seventh because it keeps the full check job but is measured at 43 min 46 s and 1 h 14 min;
  it ranks above C7 because it still reports what broke.
- C7 is last because it gives up the check job altogether;
  the examples in the first page did not show what it hides.

C8,
C9,
C10 and C11 are pieces of the first combination or alternatives to C1;
their costs are unmeasured and they are not ranked above measured whole strategies.

### Update options ranked by doing the chosen job

Ranking:
U1 > U2 > U6 > U5 > U4 > U3.

- U1 is first because it removes the 26.9 s machine-global group and the one measured 14 min 34 s tool build,
  while keeping the repository order and its proofs;
  its evidence no longer rests on the launcher-mixed capped comparison.
- U2 is next because separation could shorten measured pieces,
  but the Cargo family with proofs is already about 60.1 s and the dependency tail couples the locks,
  so it gives up the one ordered landing without yet fitting a minute.
- U6 is next because shortening `cargo-shadow update` and `chromapm.update` is the only option that reduces work,
rather than rescheduling it,
  but no measurement exists and even removing the Cargo update leaves about 109.9 s before the rest.
- U5 is next because its longest group is 84.7 s,
  still over a minute,
  and concurrent groups share tools and checkout without an ordering proof.
- U4 is next because it keeps every guarantee but measures 144.9 s and 527 s.
- U3 is last because it still leaves more than a minute of lock work,
and gives up the frozen proofs that stop a stale lock landing.

## What is adopted from the record and the repository's precedent

These are adopted without asking,
because the record or the repository's precedent settles them:

- The checks stay inside the daily update unless the owner answers Question 1 otherwise;
  the chosen option says the run checks what moved and takes already failing from recorded earlier results.
- What moved is found in Node from the update's own before and after commits,
  using the existing readers in `daily-update-lock-moves.ts` and the workspace dependents graph,
  because the gate read measured 2B costing 35.9 s for its list alone and missing pnpm workspace dependents,
  and 2C cannot map a root lock.
  Only the scope of a nightly move and of dependents stays in Questions 2 and 3.
- The record keeps only the red set,
  not all verdicts:
  unchanged packages that passed are not looked at again,
  matching `ci-push-checks-oxlint-package-selection.ts` and `ci-push-checks-oxlint-record-state.ts`.
- A check recorded red is run again on every check pass,
  as the push checks select red packages on every push;
  the first page's Question 6 is taken out because the precedent settles it.
- A verdict is a check that ran its own package command and produced its own diagnostic;
  a tooling failure,
  store failure,
  never-started check or stop without an error is unknown,
  never red.
- A check red before and after gets no issue;
  one that passes alone at the same commit is recorded unknown pending issue 7119,
  not red.
- The cache finding holds for cacheable checks;
  the always-run checks named under "The Pants cache and what it caches" are not cached.

## Questions only the owner can answer

Question 1 settles what the minute counts and how far over it can go;
Questions 2,
3,
4 and 5 depend on Question 1 for whether a cost over a minute is acceptable.
Question 3 also depends on Question 2.
Questions 4 and 5 are otherwise independent of the check questions.

### Question 1: What counts in the minute, and how far over a minute still counts?

The option the owner chose puts the checks inside one daily update.
The gate read and the page's numbers show that no listed option reaches a minute today:
the shortest measured no-check lock path is about 157 s in mixed conditions,
and the dependency group alone is 84.7 s.
The owner must say how far over a minute still counts as "about a minute",
and whether checks in a second unit count as part of "one daily update,
start to end".

- **Option 1A:
  keep the checks inside the same daily run,
  as chosen (Recommended).**
  Pros:
  one run,
  one notification and one exit status that includes checked breakage;
  it is what the owner's option text says.
  Cons:
  no measured combination reaches a minute;
  the update's own steps that change locks already take over a minute,
  and a nightly move selects all 67 Rust checks,
  whose check time alone is at least about 485 s with two Rust checks at once;
  making it fit needs the unmeasured C8,
  C9,
  C10,
  C11 and a memory measurement.
  Why it ranks first:
  it is the only option that keeps the job the owner chose,
  namely a daily update start to end that reports what the move broke.
- **Option 1B:
  checks run in a second unit,
  and both units count as one daily update start to end.**
  Pros:
  the lock commit can land in a short first unit and checks still report as part of the same update.
  Cons:
  two units and two notifications;
  the owner sees the lock unit end before the checks finish;
  end-to-end elapsed time is the same or longer;
  it changes the chosen option's words.
  Why it ranks second:
  it keeps the end-to-end reporting job but not the one-run choice.
- **Option 1C:
  checks run in a second unit and only the lock unit counts as the daily update.**
  Pros:
  the lock unit can be measured on its own.
  Cons:
  it meets a minute only by redefining what "one daily update,
  start to end" is;
  the owner sees success before breaks are known;
  it changes the chosen option's words most.
  Why it ranks last:
  it gives up the end-to-end report that the chosen option asked for.

These options rank by keeping the owner's chosen job.
If the owner weights the minute above the chosen option's end-to-end report,
1C is the one that shrinks the counted run;
the page does not assume that choice.

### Question 2: Does a Rust nightly move select every Rust check?

Adopted without asking:
the selection itself uses the update commits and `daily-update-lock-moves.ts`.
This question is only how far the Rust nightly row reaches.

- **Option 2A:
  a nightly move selects every Rust check (Recommended by the literal rule).**
  Pros:
  "what the update moved" includes the compiler for every crate,
  so a compiler-only break in an unchanged crate is reported;
  it matches the repository's first daily-update failure,
  where the nightly move broke crates.
  Cons:
  the nightly row moved on every one of the 17 toolchain update nights from 2026-11-28 to 2026-12-20,
  so this selects 67 Rust checks nearly every night,
  and the 63 clippy-bearing checks sum to 969.3 s,
  about 485 s with two Rust checks at once,
  far over a minute even before TypeScript.
  Why it ranks first:
  it does the checking job faithfully,
  but it is the strongest evidence that a minute and full Rust checking cannot both hold as measured.
- **Option 2B:
  a nightly move by itself selects no Rust check;
  only crates whose own lock,
  manifest or dependency moved are selected.**
  Pros:
  a normal night selects the 4 to 35 crates whose locks moved plus dependents,
  a fraction of the 67 Rust checks and far closer to a minute;
  this is what the 2026-12-20 31-lock move would select without the nightly rule.
  Cons:
  a nightly compiler that breaks an unchanged crate is not reported by the daily update;
  the first page and issue 6921 record compiler-related breaks that a red check hid.
  Why it ranks second:
  it fits the time goal much better but gives up compiler-only coverage.

### Question 3: How far should dependents of a moved package reach?

- **Option 3A:
  transitive workspace dependents (Recommended).**
  Pros:
  catches a package that depends on a moved package through another package;
  matches the push-check selection's transitive dependency graph.
  Cons:
  selects more checks than direct dependents on nights a shared low-level package moves.
  Why it ranks first:
  it does not miss the indirect consumers that a workspace dependency change can break.
- **Option 3B:
  direct workspace dependents only.**
  Pros:
  fewer checks on a shared package move.
  Cons:
  a package two steps away is not checked even though its resolved dependency changed.
  Why it ranks second:
  cheaper than transitive but misses indirect dependents.
- **Option 3C:
  the moved package itself only.**
  Pros:
  smallest selection.
  Cons:
  a workspace dependent whose dependency moved is missed,
  which is the kind of break the workspace graph is meant to catch.
  Why it ranks last:
  it gives up the dependents job.

### Question 4: Where is "already failing" recorded?

The owner's option says results recorded earlier;
this question is where and in what form.

- **Option 4A:
  a machine-local state file in `.cache` listing the packages that failed (Recommended).**
  Pros:
  follows the push-check precedent's list of failed packages and lost-record rule;
  sits beside `.cache/chromapm-daily-update-holds.json` and `.cache/chromapm-daily-update-pending-issues.json`;
  no network;
  unchanged passing packages are not looked at again.
  Cons:
  not shared across machines or checkouts;
  deleting `.cache` loses it and triggers a full pass;
  it records only failures,
  not a list of every package that passed.
  Why it ranks first:
  it matches the precedent's red-only record and existing local state.
- **Option 4B:
  issues in the tracker with the update's hidden comment.**
  Pros:
  survives local cache loss and is visible off-machine.
  Cons:
  needs `gh` and a network call;
  issues are closed and reopened independently of check results;
  it does not give a local list of failed packages the selection can read without parsing issue bodies.
  Why it ranks second:
  it survives cache loss but needs network and is not a clean verdict record.
- **Option 4C:
  a static list in the repository such as `package/monorepo-task/core-exec/src/known-red-oxlint-packages.ts`.**
  Pros:
  reviewable in a commit and no local state to lose.
  Cons:
  manual edit whenever a package breaks or recovers;
  the update's discovery deliberately reads declarations rather than a list of names.
  Why it ranks third:
  it is manual and stale.
- **Option 4D:
  keep measuring the baseline pass in the same run,
  as today.**
  Pros:
  exact same-checkout attribution.
  Cons:
  contradicts the owner's chosen "results recorded earlier";
  measured 32 min 19 s and 20 min 42 s in the passes before the update.
  Why it ranks last:
  it contradicts the chosen option and cannot fit a minute.

### Question 5: Where does the machine-global toolchain update and install run?

- **Option 5A:
  its own daily timer at another time (Recommended).**
  Pros:
  removes the 26.9 s normal group from the daily path and removes the 14 min 34 s rehearsal build when tools compile;
  keeps daily freshness;
  its evidence is the unchanged normal cost and the one-off build,
  not the mixed capped comparison.
  Cons:
  a second timer and notification;
  ordering between global and repository tools needs a written rule;
  concurrency was not measured.
  Why it ranks first:
  it takes the slow non-check work off the daily path without dropping daily updates.
- **Option 5B:
  resolve in the daily unit and install in a follow-up unit.**
  Pros:
  keeps the 22 s resolution in the daily update;
  takes a long install out of the path.
  Cons:
  two units and a possible race on shared global tools;
  a failed install can go unseen.
  Why it ranks second:
  it keeps daily resolution but leaves 22 s on the daily path and adds a failure surface.
- **Option 5C:
  its own weekly timer.**
  Pros:
  the slow build is rare and off the daily path.
  Cons:
  gives up the owner's 2026-11-07 "update EVERYTHING (not just rust) daily" for machine-global tools.
  Why it ranks third:
  it fits by weakening the daily requirement.
- **Option 5D:
  keep it in the daily unit as today.**
  Pros:
  one run and one notification and today's order.
  Cons:
  26.9 s normal and 202.8 s install step when capped or `mise`;
  26.9 s alone fits a minute,
  but with the rest it is over and the slow build stays on the path.
  Why it ranks last:
  it is the measured group that does not fit with the rest.

## What was assumed

- "Whole run" was read as the daily service run from start to exit,
  as the owner's chosen option says "One daily update,
  start to end";
  Question 1 asks whether a second unit counts.
- A recorded verdict remains valid only for the check's own inputs:
  its package files,
  its own lock or importer block,
  its compiler and linter inputs;
  not for both whole root locks.
- The update's own commits are what "the update moved" means;
  commits by other sessions during the run are outside it,
  and checks run in a live checkout those sessions may edit.
- State may live in `.cache` uncommitted,
  as existing holds and pending-issues files and the unaccepted baseline proposal do;
  no owner answer records that choice for check state.
- Pants 2.34.0's workspace invalidation hash,
  its metadata hashing and session cache scope stay as the installed source and help describe;
  a Pants upgrade needs this re-read.
- Single observations from one host under varying load are used;
  no run-to-run spread was measured and no synthetic load was generated.
- The CPU quota fix was installed at 09:41:34 on 2026-12-20 and was not active for the measured 08:40 run;
  the 2026-12-21 run at about 00:14 is the first complete run under it if it runs as scheduled,
  and had not happened at the time of this correction.
  Its journal will replace the start-up,
  before-pass and second-pass figures under the corrected CPU cap.
- No forecast is made where the page says a thing was not measured.

[owner-answers]: ../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
