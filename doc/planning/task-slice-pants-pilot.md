# Pants task-slice pilot

Status:
unapproved,
non-final;
rewritten for the pilot's second stage on 2026-12-16 (America/Toronto).
Checked:
the measurements below,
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

### Reused result against `task-run`

Five interleaved rounds ran cached sandbox `package/pi-shared/model-pool:build`
with `--no-pantsd` against `task-run //package/pi-shared/model-pool:build`.

- Pants cached target:
  median 3.643 s wall (2.548 to 6.928) and 2.747 s CPU (2.489 to 3.432).
- `task-run`:
  median 0.448 s wall (0.295 to 0.590) and 0.365 s CPU (0.327 to 0.771).
- Paired Pants / `task-run` medians:
  wall 9.43 (5.09 to 15.47),
  CPU 7.98 (3.23 to 8.54);
  `task-run` / Pants medians were 0.106 wall and 0.125 CPU.

The reused Pants result still paid Pants startup and graph setup,
about eight times the CPU of `task-run` building the package fresh.
With a warm `pantsd`,
the whole-repository build was 1.869 s wall and 1.098 s CPU,
still slower than `task-run`.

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
   Reused Pants sandbox results with `--no-pantsd` took median 3.64 s wall and 2.75 s CPU
   against `task-run`'s 0.45 s wall and 0.37 s CPU,
   so keeping a daemon only wins if its measured benefit is worth that residency.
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
- the project cannot accept 3.1 GiB PSS idle for twenty checkouts and the bound cannot be
  enforced below that without restarting every run;
- or Pants 2.34's launcher or sandbox changes break the setup step on the repository's images.
