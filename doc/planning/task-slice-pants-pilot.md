# Pants task-slice pilot

Status:
unapproved,
non-final;
rewritten for the pilot's second stage on 2026-12-16,
with the one-place comparison added on 2026-12-17
and the cold-run split and `.gitignore` fix added on 2026-12-17 (America/Toronto).
Checked:
the measurements below,
the one-place four-task comparison,
the split of the two first runs and the `.gitignore` cause,
the 75,014 agent bash commands of 2026-12-15 and 2026-12-16,
the merged package corpus,
the nine model-pool sandbox tasks,
and a ten-checkout Beam run.
Owner acceptance:
none recorded.
The owner decided on 2026-12-16 that Pants takes over the tasks
([decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)):
agents use `task-run` until each package switches,
and nothing on `main` switches in this round.
Pants runs only in a `podman` container on this computer.

## Method

Pants 2.33.2 came from its release asset and source commit `d8a3214603f98ff9685f0d34eeb0625ad9543584`.
Container runs used 4 CPUs,
12 GiB,
2,048 processes and `[anonymous-telemetry] enabled = false`.
PSS and RSS came from `/proc/smaps_rollup`,
CPU from the cgroup's `cpu.stat`,
and wall time from a monotonic clock.
Host commands ran in `systemd-run --user --scope --slice=agent-work.slice`.
The ten-checkout run used a Beam machine with prefix `wp`,
8 vCPUs and 16 GiB on spot;
it was destroyed,
and the prefix listing afterwards named no machine.
Host load made wall times noisy;
interleaved comparisons use both arms in one round.

## Sandboxed tasks build their own `node_modules`

`pnpm-workspace.yaml` sets `virtualStoreType: global`,
so 299 workspace links leave the checkout and point into the shared store.
Pants refuses those links as declared sources:
`Globs may not traverse outside of the buildroot`.
The pilot instead runs every task in the default local sandbox
and has its first step create `node_modules` inside the sandbox.

`package/pi-shared/model-pool` ran in a copy with 27 workspace packages in its closure.
A manifest from `pnpm-lock.yaml` and the installed links names each package's direct
dependencies,
workspace targets and `.bin` entries.
The setup step creates absolute store links,
relative workspace links and `.bin` shims,
and checks that every store folder exists.
A bare name and version can have several store digests:
`browserslist@4.29.6` has 18 and `typescript@7.1.0-beta` has 2;
resolve the actual link from the lockfile or store index,
not the first digest.

### The nine tasks

All nine finite tasks exited 0 in the sandbox:
`build`,
`build:js`,
`build:js:node`,
`lint`,
`lint:types`,
`lint:oxlint`,
`test:unit`,
`buildAndLint:types`,
and `format:oxlint`.
`dist/final/node/index.mjs` and `.d.mts` were byte-identical to the Mise and `task-run`
builds by `sha256sum`.
These declared inputs were needed to pass:

- `lint:types` and `buildAndLint:types` needed the package build output as a dependency,
  because the unit test imports `dist/final/node/index.mjs`.
- `lint:oxlint` and `format:oxlint` needed `oxlint.config.ts`,
  `package/config/oxlint` sources,
  `package/oxlint-plugin` packages and prebuilt `config/oxlint/dist` as declared sources.
  The mtime rebuild check called `mise` until the prebuilt outputs were newer in the sandbox;
  Pants must declare that build dependency instead.
- `tsc-filter` and `oxlint-wrapper` came from prebuilt workspace `dist` inputs;
  `tsc` and `oxlint` shims came from the setup step's root `.bin`.
  Oxlint reported no errors but a `project-not-found` warning for `task.ts`.

## Result reuse across checkouts

A second checkout at another path took the output over through Pants' shared local cache.
Checkout A and B were separate;
B had no `dist` and used the same cache.
B logged `Writing generated files to dist/codegen` without `Starting: Running the adhoc_tool`,
and its exported `index.mjs` and `.d.mts` matched A's hashes.
Pants does not write sandbox outputs into the checkout:
`export-codegen` wrote `dist/codegen/package/pi-shared/model-pool/dist/final/node/...`,
so a materializer must copy
`dist/codegen/<package>/dist` to `<package>/dist`.
Exporting `:build` produced no files;
exporting `:build.js.node` did.
With a successful result cached:

- `touch package/pi-shared/model-pool/src/index.ts` kept the cache hit and ran no task.
- Changing its content,
  or `package/config/rolldown/src/index.node.ts` (a workspace package
  the build reads),
  ran `build.js.node` again and exited 0.
- Changing `@types/node` in `pnpm-lock.yaml` from 26.6.12 to 26.6.11 ran it again and exited 0;
  updating the matching manifest link also ran it again and exited 0.
Pants keyed these on declared file contents,
  not mtimes:
  the lockfile,
  the package `package.json`,
its sources,
  the closure workspace sources and the manifest were declared inputs.

When the manifest named a missing store folder and the task had to run,
Pants exited 1 with:

```text
store folder named by sandbox-deps.json is missing: ... (for @types/node from package/pi-shared/model-pool)
```

A cached result still hit with the store not mounted at all,
while a forced cache miss failed
with the same message naming `@changesets/cli` from the root manifest.
Missing store folders break uncached work,
not cached reuse.

### Tasks that write into the checkout

A sandboxed `format.oxlint` added a semicolon inside its sandbox copy
while the checkout file hash stayed unchanged.
A probe confirmed the boundary:
a sandbox task's `written-by-sandbox.txt` was absent from the checkout,
while a workspace-environment task's `written-by-workspace.txt` was there.
Formatters and committed-file generators need the workspace environment,
where writes land in the checkout,
or declared output files plus a materializer.
Workspace cache scope defaults to `session`;
`cache_scope = "success"` across checkouts skipped the side effect without restoring output,
so a workspace side-effect task must stay out of a cross-checkout success cache
or use `workspace_invalidation_sources`.

### Reused result before the `.gitignore` fix

The stage-3 numbers in this subsection were taken before the cause below was found;
keep them only as the before measure for the split and the new numbers.
The earlier comparison here was taken off the page:
it timed a cached build with `--no-pantsd` against `task-run`
for a build of about half a second,
and its logs named neither container nor host.
The comparison below ran both sides in one `podman` container
(`localhost/wp-pants-base:2.33.2`,
4 CPUs,
12 GiB,
2,048 processes) on a bind mount of this computer's ZFS home pool:
`task-run` in one checkout of the merged tree,
Pants in two other checkouts A and B sharing one fresh local store per round.
Each cold round used a new local store and `--pants-workdir`,
so no task result survived a round;
the image's Pants interpreter and tool caches were reused.
A warm `pantsd` lived in a third checkout whose store already held A's result.
Five rounds ran the four arms in turns.
Medians (minimum to maximum) of wall and CPU seconds:

- `package/pi-shared/model-pool:lint:oxlint`:
  `task-run` 11.21 (2.46 to 21.29) wall,
  5.51 (4.33 to 7.18) CPU;
  Pants cold 21.41 (9.51 to 43.07) wall,
  15.52 (14.32 to 20.58) CPU;
  Pants hit `--no-pantsd` 7.62 (4.35 to 14.91) wall,
  5.26 (4.32 to 6.10) CPU;
  Pants hit warm 0.48 (0.27 to 0.78) wall,
  0.43 (0.40 to 0.53) CPU.
- `package/pi-shared/model-pool:lint:types`:
  `task-run` 3.78 (1.91 to 9.30) wall,
  2.30 (2.01 to 2.89) CPU;
  Pants cold 12.00 (10.05 to 25.04) wall,
  11.82 (10.68 to 12.95) CPU;
  Pants hit `--no-pantsd` 9.46 (5.55 to 28.38) wall,
  6.65 (6.28 to 8.47) CPU;
  Pants hit warm 0.51 (0.21 to 0.70) wall,
  0.49 (0.45 to 0.55) CPU.
- `package/pi-shared/model-pool:test:unit`:
  `task-run` 8.89 (6.38 to 30.02) wall,
  5.88 (5.44 to 6.37) CPU;
  Pants cold 17.14 (7.68 to 24.70) wall,
  11.16 (10.07 to 13.28) CPU;
  Pants hit `--no-pantsd` 7.93 (4.15 to 11.14) wall,
  6.14 (5.40 to 6.33) CPU;
  Pants hit warm 0.52 (0.38 to 1.05) wall,
  0.44 (0.38 to 0.57) CPU.
- `package/pi-shared/subagent-driver:lint:oxlint`
  (the chosen package taking over 30 s here):
  `task-run` 36.14 (24.44 to 59.77) wall,
  32.09 (28.79 to 35.74) CPU;
  Pants cold 105.36 (83.84 to 131.00) wall,
  127.36 (111.13 to 135.82) CPU;
  Pants hit `--no-pantsd` 10.85 (6.88 to 13.27) wall,
  6.43 (5.72 to 8.43) CPU;
  Pants hit warm 0.64 (0.30 to 1.04) wall,
  0.47 (0.45 to 0.51) CPU.

Let `t` be `task-run`'s time,
`c` the cold Pants time,
`h` a hit time,
and `p` the share of starts that find a finished result from another checkout.
A miss costs `c - t` more than `task-run`;
a hit saves `t - h`.
Average Pants time is `(1 - p) c + p h`,
so it comes out even at
`p* = (c - t) / (c - h)` when `h < t < c`,
and a task gains at `p` when `t > (1 - p) c + p h`.
A hit with `--no-pantsd` takes 7.6 to 10.8 s,
so only tasks longer than that save;
a warm hit takes 0.5 to 0.6 s and saves on any longer task.
With the wall medians above (`--no-pantsd` hit;
warm hit):

- `lint:oxlint`:
  miss +10.20 s,
  hit saves 3.59 / 10.73 s,
  break-even `p*` 0.739 / 0.487.
- `lint:types`:
  miss +8.21 s,
  hit saves -5.68 (slower) / 3.28 s,
  break-even none / 0.715.
- `test:unit`:
  miss +8.26 s,
  hit saves 0.96 / 8.36 s,
  break-even `p*` 0.896 / 0.497.
- `subagent-driver lint:oxlint`:
  miss +69.22 s,
  hit saves 25.29 / 35.50 s,
  break-even `p*` 0.732 / 0.661.
In CPU time the break-even shares are 0.975,
  none,
  0.896 and 0.732
with `--no-pantsd`,
  and 0.663,
  0.840,
  0.493 and 0.751 warm.

## How often agents can find a result

A script read the Pi session files of 2026-12-15 and 2026-12-16 (America/Toronto),
pairing each bash tool call's command with its duration
and reading no message text or tool output.
Of 75,014 bash calls,
5,021 carried 7,354 literal `//package/<package>:<task>` starts
(1,466 carried more than one),
2,479 were single-task start commands,
and those 5,021 commands took 40.6 hours in all.
The most started tasks were
`package/git-policy/cli:format:rust` (252 starts,
8,177 s),
`package/monorepo-task/core-exec:test:unit` (240,
3,727 s),
`core-exec:build` (201,
6,000 s),
`core-exec:lint:oxlint` (120,
1,496 s),
`core-exec:lint:types` (119,
2,023 s),
`package/pi-shared/subagent-driver:build` (97,
3,323 s),
`git-policy/cli:native:test:host` (88,
10,492 s),
`subagent-driver:test:unit` (79,
3,849 s),
`subagent-driver:lint:types` (69,
1,543 s),
`done/app:build` (68,
1,740 s) and `subagent-driver:lint:oxlint` (64,
1,623 s).

A start could take another checkout's result if its package closure
(the package,
its transitive workspace dependencies,
the lockfile,
and oxlint configuration for lint tasks)
matched a closure that another checkout had already run it on.
For 216 of 308 worktree paths a branch or surviving worktree gave a commit;
92 paths did not,
and uncommitted edits are not visible from commands alone.

- Lower bound:
  84 of 2,044 single-task direct starts with a known commit
  (4.1%),
  43.3 minutes of 15.1 hours,
  had an earlier start of the same package task in another checkout
  with the same closure tree fingerprint.
  Counting every direct no-argument start with a known commit gives 140 of 4,786 (2.9%).
- Upper bound:
  4,514 of 7,354 starts (61.4%),
  30.1 of 40.6 hours,
  had any earlier start of the same package task in another checkout,
  ignoring closure,
  arguments and unknown worktrees.
Of the 6,461 known-commit starts,
  219 (3.4%) had an earlier start in another checkout
with the same closure fingerprint.

### Where a first run goes

One first run of each task was timed on 2026-12-17 with `--no-pantsd`,
a fresh local store and `--pants-workdir`,
`--keep-sandboxes=always` and `--stats-log`.
Phases come from Pants' work-unit timestamps,
the process clock,
and a separate clock of `setup-node-modules.ts` (0.40 s on a fresh directory).
The graph phase holds the system-binary and tool-candidate probes.
Sandbox creation is the gap before `Starting: Running`;
its node_modules setup is that
clock;
outputs back is `Writing generated files to dist/codegen`;
storing the result and exit is the time after the last work-unit line.

- `package/pi-shared/model-pool:lint:types`,
  before the fix,
  9.81 s wall:
  starting Pants 2.99 s,
  graph and probes 3.35 s,
  dependency `build.js.node` 1.25 s and `build.js` 0.66 s,
  target `lint.types` workunit 1.04 s,
  of which node_modules setup about 0.44 s and the tsc-filter wrapper 0.60 s;
  outputs back 0.00 s,
  storing and exit 0.43 s.
  After the fix,
  5.89 s wall:
  2.10,
  1.74,
  0.75 and 0.39,
  0.57 (setup about 0.44,
  tool 0.13),
  0.00 and 0.26 s.
  Pants stats recorded 11 cold local executions and 5.03 s process time before the fix,
  and 2.28 s of process time after.
- `package/pi-shared/subagent-driver:lint:oxlint`,
  before the fix,
  84.31 s wall:
  starting Pants 2.32 s,
  graph and probes 3.00 s,
  dependency `build.js.node` 9.63 s,
  target `lint.oxlint` workunit 68.95 s,
  of which node_modules setup about 0.45 s and the tool 68.5 s
  (Oxlint itself reported 67.2 s),
  outputs back 0.00 s,
  storing and exit 0.31 s.
  After the fix,
  27.86 s wall:
  1.22,
  1.26,
  1.52,
  23.52 (setup about 0.45,
  tool 23.07,
  Oxlint 22.9 s),
  0.01 and 0.29 s.
  Pants stats recorded 10 cold local executions and 71.6 s process time before the fix,
  and 24.7 s after.

### What made the tool slow: the missing `.gitignore`

The tool command run by hand inside a kept sandbox and in the checkout differed in one
input that decides how much Oxlint walks:
the repository root `.gitignore` was not declared as a sandbox input.
Oxlint honors `.gitignore` (its `--no-ignore=vcs` option documents the default),
and the root file's `node_modules/` line prunes the workspace `node_modules` symlink
graphs.
Without it,
the sandbox walk entered those symlink cycles:
`strace -c` over the first 8 s showed 26,991 `openat`,
16,448 `getdents64` and 20,197 `statx` in the sandbox,
against 3,719,
96 and 1,840 in the checkout,
and system CPU was 59.8 s against 3.9 s.
Both linted the same 696 files,
the TypeScript file list was the same 2,710 lines,
both used the same 4 Oxlint threads (container `cpu.max` 400000/100000),
store links resolved to the same store paths,
both caches existed and telemetry showed 474 shared-cache hits in each,
both used the same `HOME`,
and both paths were on the same ZFS dataset.
Putting `.gitignore` back into the sandbox root brought the hand-run command
from 80.4 s wall and 106.8 s CPU (59.8 s system)
to 17.2 to 23.4 s wall and 23.6 to 27.9 s CPU (3.3 to 4.0 s system),
matching the checkout's 15.2 to 19.2 s wall and 24.1 to 28.2 s CPU in the same turns.
Taking `.gitignore` away from the checkout made it 45.5 s wall,
81.2 s CPU and 41.3 s system.
Declaring `.gitignore` in the root `extras` inputs puts it into every task cache key:
a cache hit after the fix ran no task,
and changing `.gitignore` made the next run miss and rebuild the task.

### Reused result after the `.gitignore` fix

Five interleaved rounds ran the four arms on 2026-12-17 in the same container,
with `.gitignore` declared in the sandbox root inputs.
Medians (minimum to maximum) of wall and CPU seconds:

- `package/pi-shared/model-pool:lint:oxlint`:
  `task-run` 2.13 (1.80 to 2.25) wall,
  4.04 (3.55 to 4.73) CPU;
  Pants cold 5.54 (4.84 to 5.84) wall,
  10.39 (9.23 to 10.99) CPU;
  Pants hit `--no-pantsd` 2.96 (2.54 to 3.22) wall,
  4.68 (4.11 to 5.05) CPU;
  Pants hit warm 0.14 (0.13 to 0.16) wall,
  0.40 (0.36 to 0.43) CPU.
- `package/pi-shared/model-pool:lint:types`:
  `task-run` 0.95 (0.69 to 1.61) wall,
  1.60 (1.40 to 1.71) CPU;
  Pants cold 5.39 (5.06 to 7.14) wall,
  9.12 (9.00 to 9.79) CPU;
  Pants hit `--no-pantsd` 3.05 (2.70 to 3.22) wall,
  4.51 (4.27 to 4.81) CPU;
  Pants hit warm 0.14 (0.13 to 0.18) wall,
  0.39 (0.39 to 0.43) CPU.
- `package/pi-shared/model-pool:test:unit`:
  `task-run` 2.29 (1.88 to 3.71) wall,
  4.47 (3.64 to 5.53) CPU;
  Pants cold 5.36 (4.86 to 40.86) wall,
  9.35 (8.92 to 14.33) CPU;
  Pants hit `--no-pantsd` 3.41 (2.52 to 11.84) wall,
  5.12 (4.20 to 7.78) CPU;
  Pants hit warm 0.17 (0.11 to 0.37) wall,
  0.44 (0.35 to 0.53) CPU.
- `package/pi-shared/subagent-driver:lint:oxlint`:
  `task-run` 26.71 (12.17 to 28.00) wall,
  26.33 (24.08 to 31.42) CPU;
  Pants cold 40.88 (31.39 to 44.24) wall,
  47.23 (43.19 to 53.50) CPU;
  Pants hit `--no-pantsd` 3.82 (2.56 to 4.93) wall,
  4.59 (3.86 to 4.67) CPU;
  Pants hit warm 0.20 (0.15 to 0.63) wall,
  0.43 (0.37 to 0.44) CPU.

With the same formula and these wall medians (`--no-pantsd` hit;
warm hit):

- `lint:oxlint`:
  miss +3.41 s,
  hit saves -0.83 (slower) / 1.99 s,
  break-even none / 0.631.
- `lint:types`:
  miss +4.45 s,
  hit saves -2.10 (slower) / 0.80 s,
  break-even none / 0.847.
- `test:unit`:
  miss +3.07 s,
  hit saves -1.12 (slower) / 2.12 s,
  break-even none / 0.591.
- `subagent-driver lint:oxlint`:
  miss +14.17 s,
  hit saves 22.88 / 26.51 s,
  break-even 0.382 / 0.348.
In CPU time the break-even shares are none,
  none,
  none and 0.490
with `--no-pantsd`,
  and 0.635,
  0.862,
  0.547 and 0.447 warm.
First runs still cost 1.5 to 5.7 times `task-run` (3.1 to 14.2 s more wall);
the fix removed the tool's threefold slowdown,
  not Pants' startup,
  graph and cache work.

At the lower reuse bound (4.1%) no task clears a break-even share.
At the upper bound (61.4%) only `subagent-driver:lint:oxlint` clears the
`--no-pantsd` share (0.382) and the warm shares of that task and `test:unit`
(0.348 and 0.591) clear warm;
`lint:oxlint` and `lint:types` stay below warm break-even.

## Whole repository

The generator wrote 253 package `BUILD` files and root `BUILD` in a throwaway copy:
2,930 of 3,253 package tasks emitted,
2,232 with no listed restriction (earlier 2,925 of 3,244;
the merge grew the corpus).
Root tasks not generated: 71.
The rest need 425 watch tasks,
306 usage/argument forwarding,
112 unresolved placeholders,
93 `dir`,
82 non-plain array run items,
14 cross-package dependencies,
8 shell syntax,
7 array run object shapes,
5 non-plain command names,
4 `env` tables,
3 missing run bodies and 12 missing task names.

The generator now rejects five non-plain commands instead of naming invalid
`system_binary` targets.
Before that fix,
Pants refused `pants list ::` on generated root `BUILD`
with `InvalidTargetNameError` for names such as `./dist/monochromatic-ide`.
After sanitizing names and rejecting those five,
a minimal 254-`BUILD` copy listed 4,085 targets.

### One checkout

Target `package/pi-shared/model-pool:build` in the whole-repository copy,
fresh cache and `.pants.d` per arm:

- With `pantsd`,
  cold:
  wall 16.699 s,
  CPU 6.685 s,
  peak PSS 299.6 MiB (322.7 RSS),
  processes 7,
  peak `pantsd` PSS 135.3 MiB;
  one daemon left at 143.3 MiB PSS (145.5 RSS).
- With `pantsd`,
  warm:
  wall 1.869 s,
  CPU 1.098 s,
  peak PSS 249.3 MiB (257.2 RSS),
  processes 4,
  peak `pantsd` PSS 146.4 MiB;
  one daemon left at 147.1 MiB PSS (148.9 RSS).
  The workspace task ran again in the second invocation.
- With `--no-pantsd`,
  cold:
  wall 8.985 s,
  CPU 4.058 s,
  peak PSS 237.1 MiB (241.0 RSS),
  processes 2,
  no process left.
- With `--no-pantsd`,
  warm:
  wall 2.735 s,
  CPU 1.807 s,
  peak PSS 225.5 MiB (229.1 RSS),
  no process left.

### Ten checkouts at once

Ten Beam checkouts each ran `pants list ::` on the whole-repository copy at once.
All ten exited 0 in 3.837 to 3.841 s wall (3.842 s for the batch).
Peak memory was 2,096.2 MiB PSS (2,697.4 MiB RSS) over 27 processes,
with peak `pantsd` PSS 1,604.7 MiB.
Afterward the ten daemons stayed at 1,606.9 MiB PSS (1,968.9 MiB RSS) and 17 processes at 0 s,
1,605.8 MiB PSS (1,968.1 MiB RSS) at 10 s,
and 1,605.6 MiB PSS (1,968.1 MiB RSS) at 60 s.
That is about 160.6 MiB PSS and 196.8 MiB RSS per idle daemon on Beam.
Memory available was 13.68 GiB of 16.16 GiB at the 0 s sample.
Nothing stopped the daemons;
only destroying the machine ended them.

### Idle cost and the smallest bound

Pants source has no idle exit:
`pantsd` ends only on invalidation globs,
its memory limit,
a pidfile disagreement,
`kill-pantsd`,
`clean-all` or restart.
Left idle 60 s,
one whole-repository daemon used 0.455 s CPU and held 143.3 MiB PSS (145.5 MiB RSS).
With container swap disabled,
a 300 s idle kept 139.7 MiB PSS (141.5 MiB RSS),
0 swap and 2.766 s CPU;
with swap available it fell from 143.3 to 39.2 MiB PSS at 300 s on a swapping host.
Over an hour an unused daemon stays alive,
keeps about 140 to 147 MiB of memory
(possibly in swap) and spends about 33 CPU-seconds,
0.9% of one core,
extending leases.

The default `pantsd_max_memory_usage` is 4 GiB per daemon,
checked against RSS,
not a sum.
On the whole-repository build target,
152 MiB worked cold and warm (daemon RSS 148.9 MiB)
and 148 MiB failed after warm at 150.19 MiB;
144,
128 and 96 MiB failed and restarted a scheduler,
while 160,
192 and 256 MiB worked.
For full-graph `list ::` (4,085 targets),
the cold daemon held about 205 MiB RSS:
256 MiB worked cold and warm,
while 248,
240,
232,
224,
208,
192,
176 and 160 MiB failed
and restarted a scheduler on the next run.
The 4 GiB default is a bound nobody reaches,
and an 80 GiB ceiling for twenty daemons is not a cost.

## How far the generator reaches and what Pants 2.34 changes

The pilot generator is `package/monorepo-task/pants-build/generate.ts`.
It reads root and package `mise.toml` with the repository's TOML parser,
resolves `extends`,
expands `{{vars.*}}`,
renames `:` to `.`,
and writes `BUILD` files with `--all --write`.
Its proposed home is a new `package/monorepo-task/pants-build` package;
this branch changes
no `mise.toml` or `package.json`,
so it stays one runnable TypeScript file.
The old TypeScript `file-enforcer` is gone;
the Rust one is a generic rule engine,
not a task reader.

The 2.34 release at writing is `2.34.0rc2`;
2.33.2 stays the stable line.
2.34 defaults to free-threaded CPython 3.14t and needs a newer `scie-pants` launcher;
`sandboxer` defaults to true;
local store options restart `pantsd`;
an idle `pantsd` no longer
rewrites leases every 72 s;
LMDB reader threads are capped below 126;
garbage-collected outputs re-run and re-cache;
a cache-key panic is fixed.
The 4 GiB default,
one daemon per workspace,
workspace cache scope and symlink behavior stay.

## What it means for the plan and the recommendation

### Memory against today

On 2026-12-16,
with about fifteen agents,
62 to 72 `mise` processes held 7.1 GiB together,
about 100 MiB each (62 processes,
median 99 MiB,
largest 218 MiB),
and 26 starting `mise`
processes kept 76 threads ready to run on a 32-core machine;
the busiest had waited 10 to 35 s
([plan](task-slice-pants-migration.md),
"Where the plan stands on 2026-12-16").

Pants holds memory when no task runs:
143 to 147 MiB PSS per daemon after a build,
about 205 MiB RSS after a full-graph `list ::`,
and 160.6 MiB PSS (196.8 MiB RSS) on Beam.
Ten checkouts left 1.57 GiB PSS (1.92 GiB RSS) idle,
so twenty would leave about 3.14 GiB PSS
(3.85 GiB RSS) idle.
Active peak was 2.05 GiB PSS (2.63 GiB RSS) for ten checkouts at once,
and 0.29 GiB PSS (0.32 GiB RSS) for one whole-repository checkout;
with `--no-pantsd` nothing is left.
Compared with the 7.1 GiB of `mise` processes under fifteen agents,
twenty idle daemons at 3.1 GiB PSS are lower,
but they stay per checkout rather than only
while a task runs,
and a 4 GiB cap each obscures the real 3.1 GiB resident cost.

### First, second and third

1. Make sandboxed execution the default migration path,
   with the setup step building
   `node_modules` from the lockfile and package `package.json`,
   declared outputs,
   and a materializer from `dist/codegen`.
   Reason:
   it is the only tested mode that reuses results
   across checkouts without skipping side effects,
   and all nine model-pool tasks passed.
   The generator must also declare the build dependencies and oxlint build that mtime checks
   and `mise` calls hid.
2. Set `pantsd = false` by default,
   or cap it near 256 MiB if a daemon is kept,
   instead of the 4 GiB default.
   Reason:
   an idle daemon never exits and keeps about 140 to 160 MiB of memory per checkout;
   the smallest tested working bound was 152 MiB for the build target and 256 MiB for the full graph,
   while 4 GiB is never reached.
   A warm hit took 0.14 to 0.20 s wall and 0.39 to 0.44 s CPU;
   a hit with `--no-pantsd` took 2.96 to 3.82 s wall
   (slower than `task-run` for the three model-pool tasks);
   its break-even reuse share is unreachable for those three and 0.382 for
   `subagent-driver:lint:oxlint`;
   a warm daemon's break-even is 0.348 to 0.847,
   met at the 0.61 upper bound by two tasks and at the 0.04 lower bound by none.
   First runs stay slower than `task-run` for all four tasks even after the `.gitignore` fix
   (1.5 to 5.7 times),
   so the migration does not remove first-run cost.
3. Keep side-effect tasks such as formatters and committed-file generators
   in the workspace environment with session scope or invalidation sources,
   and migrate the remaining 323 tasks only after the generator handles
   argument forwarding,
   `dir`,
   `env`,
   timeouts,
   root tasks and cross-package dependencies.
   Reason:
   sandbox writes are discarded,
   and 2,930 of 3,253 tasks are emitted
   with 2,232 having no listed restriction;
   moving package by package without these leaves agents with two task systems longer.

### What would stop it

Stop or hold the migration if any of these becomes true:

- a required package cannot resolve its lockfile links from the shared store here or on CI,
  or any of the nine model-pool tasks cannot pass in the sandbox;
- the generator cannot cover enough of the 3,253 tasks to remove a package's Mise mirror
  without a second task definition,
  or the migration needs a second source of truth;
- Pants with `pantsd = false` stays slower per task than `task-run` for the work agents run most,
  measured in turns,
  after startup is paid;
  **met for the three model-pool tasks and at the 4.1% lower reuse bound for all four;
  not met for the long `subagent-driver:lint:oxlint` at the 61.4% upper bound;
  not shown for the other work agents run most**:
  with `pantsd = false` a hit is slower than `task-run` for the three model-pool tasks
  and their break-even is unreachable,
  while `subagent-driver:lint:oxlint` has a 0.382 wall / 0.490 CPU break-even share
  below the 0.61 upper bound.
- the project cannot accept 3.1 GiB PSS idle for twenty checkouts and the bound cannot be
  enforced below that without restarting every run;
- or Pants 2.34's launcher or sandbox changes break the setup step on the repository's images.
