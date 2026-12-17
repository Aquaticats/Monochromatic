# Pants task-slice pilot

Status:
unapproved,
non-final,
written by the Pi run for the stage-zero pilot on 2026-12-16
(America/Toronto).
Checked:
the measurements below,
the generator run on `package/pi-shared/model-pool`,
and the command comparisons.
Owner acceptance:
none recorded;
the migration decision remains open.

## What was measured and how

Pants 2.33.2 was taken from its GitHub release asset
and its source at commit `d8a3214603f98ff9685f0d34eeb0625ad9543584`.
It never ran on this computer:
its runs were in a `podman` container limited to 4 CPUs,
12 GiB and 2,048 processes,
with `[anonymous-telemetry] enabled = false` in its `pants.toml`.
Memory was sampled from `/proc` (`smaps_rollup` PSS and RSS),
processor time from the container cgroup's `cpu.stat`,
and wall time with a monotonic clock around each client.
Host timing commands ran in `systemd-run --user --scope --slice=agent-work.slice`.
The ten-checkout run used a Beam machine with prefix `wp`,
8 vCPUs and 16 GiB on the spot tier;
it was destroyed,
and the prefix listing afterwards named no machine.
The container host was busy with other agents,
so wall times are context;
two-arm ratios use interleaved runs.

## One daemon for every checkout

Pants keeps one `pantsd` for every workspace.
That is source, not an inference:
`ProcessManager` puts its metadata under `pants_subprocessdir`,
whose default is `<buildroot>/.pants.d/pids`
(`src/python/pants/option/bootstrap_options.py`),
and `PantsDaemonProcessManager` locks `.lock.pantsd` there.
`pants_daemon.py` sets the process title to `pantsd [<buildroot>]`.
Two checkouts therefore start two daemons;
ten checkouts started ten.

The default `pantsd_max_memory_usage` is 4 GiB per daemon.
Each daemon is checked against that cap by its RSS,
not by the sum of all workspaces.
After one fixture run the daemon stayed at about 138 MiB PSS (133 MiB RSS);
after ten checkout runs the ten daemons stayed at 1,136 MiB PSS
(1,410 MiB RSS) at zero, ten and sixty seconds after the last run.
The source has no idle exit:
the daemon's loop only ends on invalidation globs,
the memory limit,
a pidfile disagreement,
`kill-pantsd`, `clean-all` or restart.
At about twenty agents,
one Pants run per checkout leaves twenty daemons resident,
about 2.3 GiB PSS idle,
with a 4 GiB cap each and an 80 GiB worst-case ceiling.
On this memory-short host that is the first thing the plan must state.

## One checkout: cold, warm, no daemon, concurrent

Fixture task:
one `adhoc_tool` in a local-workspace environment running a small Node build.
Cold means the first run in a fresh container;
warm is the next invocation.

- Cold with `pantsd`: 5.451 s wall, 2.637 s CPU,
  236.4 MiB peak PSS, 138.4 MiB PSS left as `pantsd`.
- Warm with `pantsd`: 0.217 s wall, 0.145 s CPU,
  143.6 MiB peak PSS, 140.5 MiB PSS left as `pantsd`.
  The workspace task ran again in both invocations.
- Cold with `--no-pantsd`: 3.981 s wall, 2.338 s CPU,
  175.8 MiB peak PSS, 0 MiB left.
- Warm with `--no-pantsd`: 2.704 s wall, 1.990 s CPU,
  140.2 MiB peak PSS, 0 MiB left.
- `--concurrent` alone bypasses `pantsd`:
  cold 18.196 s wall, 3.380 s CPU, 402.5 MiB peak PSS, 0 left;
  warm 4.577 s wall, 2.490 s CPU, 135.1 MiB peak PSS, 0 left.
  The cold wall was inflated by host contention;
  the CPU and PSS are the stable part.

The warm daemon is much faster than a fresh process,
but it is also the memory that never leaves.

## Two runs in one checkout

With `pantsd` the second client waits on `.lock.pantsd`.
Its message says another invocation is running and it will wait up to 60 seconds.
Two simultaneous runs of a three-second task serialized:
the loser logged waiting lines and then ran after the winner.
Setting `--pantsd-timeout-when-multiple-invocations=2` made the second exit 1
after the wait.
With `--concurrent` or `--no-pantsd` both clients overlapped and both tasks ran,
writing the same workspace output concurrently.
Workspace execution has no output lock:
`context.rs` has a TODO about limiting in-workspace concurrency,
and the task wrote the same `dist` file from both runs.

## Ten checkouts at once

Ten checkouts on the Beam machine each changed one source file
and ran the same local-workspace fixture task simultaneously.
All ten exited 0 in 2.55 to 2.56 s wall.
Peak memory with all ten clients and children was 1,726.9 MiB PSS
(2,258.0 MiB RSS) over 150 processes.
Afterward the ten `pantsd` processes stayed at 1,135.9 MiB PSS
(1,409.7 MiB RSS) at zero seconds,
1,135.9 MiB at ten seconds and 1,135.6 MiB at sixty seconds.
Nothing stopped them;
only destroying the machine ended them.

## What the local store saves

The local store is shared across checkouts by default:
`local_store_dir` defaults to `~/.cache/pants/lmdb_store`
(`bootstrap_options.py`, `DEFAULT_LOCAL_STORE_OPTIONS`).
Whether a second checkout reuses a result depends on the cache scope.

In a local-workspace environment the default cache scope is `session`
(`default_cache_scope` in `core/environments/target_types.py`):
a result lasts one Pants session, which is one invocation.
A second checkout at another path ran the task again,
and a second invocation in the first checkout ran it again.

Setting `cache_scope="success"` on the workspace target changed this badly:

- Checkout B at another path hit the result from checkout A and did not run.
  B had no `pkg/dist/out.txt`;
  the result was reused while the workspace side effect was absent.
- Deleting A's output and running again hit the cache and did not recreate it.
- Touching a file without changing content still hit the cache.
- Changing a declared input's content invalidated and ran the task.
- Adding `workspace_invalidation_sources` made the cache key include
  path, created time and modified time
  (`compute_workspace_invalidation_hash` in `adhoc_process_support.py`).
  Copied checkouts with different creation times missed each other's cache,
  and a `touch` invalidated and re-ran the task.

So the plan's local-workspace mode keeps no results by default,
and opting into persistent results makes Pants skip side-effect work
without restoring its output.
It does not deliver the caching the plan expected from Pants.

## What sandboxed mode needs for pnpm links

Pants globs refuse a symlink whose target leaves the buildroot:

```text
InvalidFieldException: ... While expanding link "node_modules/helper":
Globs may not traverse outside of the buildroot: "node_modules/../../store-helper"
```

That was true for an explicit symlink source and for `node_modules/**`.
A workspace-package link whose target stays inside the buildroot worked:
Pants dereferenced it into real files in the sandbox.
So sandboxed mode needs `node_modules` materialized inside the buildroot
(copying every package per sandbox or declaring real files),
or a named cache/mount at a path Node resolves,
or a pnpm store placed inside the buildroot.
The pnpm store links that point outside the checkout cannot be declared as
Pants sources as they stand.

## Same task through Mise and task-run

Five interleaved rounds of `build` for `package/pi-shared/model-pool`
on this host, with Mise and `task-run` alternating:

- Mise: median 7.090 s wall, median 7.021 s CPU.
  Per-round wall 3.329 to 7.726 s, CPU 5.986 to 7.301 s.
- `task-run`: median 0.593 s wall, median 0.446 s CPU.
  Per-round wall 0.351 to 0.835 s, CPU 0.367 to 0.680 s.
- Paired ratio `task-run` / Mise:
  wall 0.084 to 0.139 (median 0.106),
  CPU 0.056 to 0.097 (median 0.063).

`task-run` is currently the fastest arm and spawns no daemon.
Mise's deprecation warning and monorepo task discovery dominate its CPU.

## What Pants 2.34 would change

The newest 2.34 release at writing is `2.34.0rc2`, a prerelease;
2.33.2 stays the stable line the plan names.
From its release notes and source:

- 2.34 defaults to free-threaded CPython 3.14t.
  Launching it needs a newer `scie-pants` launcher;
  older launchers cannot find the renamed `cp314t` release asset.
- `sandboxer` defaults to true,
  and concurrent runs in one repo no longer preempt each other's sandboxer,
  fixing failed runs and leaked LMDB reader slots.
- Local store options restart `pantsd` when changed;
  an idle `pantsd` no longer rewrites leases every 72 seconds;
  LMDB reader threads are capped below 126.
- Cached outputs removed by garbage collection re-run and re-cache;
  `CreateDigest` renews stale leases;
  a cache-key error panic is fixed.
- The 4 GiB `pantsd` default, one daemon per workspace,
  workspace cache scope and workspace symlink behavior are unchanged.

## One package with both tools

Package:
`package/pi-shared/model-pool`.
Its last commit before the pilot was `8e9698a252f`
on 2026-12-15T17:53:44-05:00,
outside the last day's touched packages.
It has a build, unit tests, type check, Oxlint and workspace dependencies.

### Generator and proposed home

The pilot generator is
`package/monorepo-task/pants-build/generate.ts`.
It reads root and package `mise.toml` with the repository's TOML parser,
resolves `extends` templates,
expands `{{vars.*}}`,
renames `:` to `.`,
and writes root and package `BUILD` files.
It emits a root workspace environment and system binaries,
a package `files` sources target,
and `adhoc_tool` targets with workspace execution,
`execution_dependencies`,
`extra_env_vars`,
a 900-second timeout and log output.
Sequence arrays are chained through hidden step targets so each step waits
for the previous one;
fanout targets depend on their direct children.

Proposed home:
new package `package/monorepo-task/pants-build`.
Why there:
the old TypeScript `file-enforcer` is gone;
the Rust `file-enforcer` is a generic rule engine with JSONC config,
not a task-semantics reader,
and would need a new rule kind and schema;
`monorepo-task/core-exec` and the `task-run` CLI are the stopgap the plan
retires;
root `mise.toml` tasks retire too.
This branch changes no `mise.toml` or `package.json`,
so the pilot keeps the generator as one runnable TypeScript file in that
proposed folder rather than registering a new workspace package and lock entry.

### Task comparison

Both tools ran the nine finite tasks after a build:
`build`, `build:js`, `build:js:node`, `lint`, `lint:types`, `lint:oxlint`,
`test:unit`, `buildAndLint:types`, `format:oxlint`.
All nine exited 0 with both tools.

- Output files:
  `dist/final/node/index.mjs` and `index.d.mts` were byte-identical
  by `sha256sum` between Mise and Pants.
  `.cache/typescript/tsconfig.tsbuildinfo` differed in size
  (159,868 against 159,739 bytes):
  its JSON `missingPackageJsons` list had 177 against 175 entries because
  the Pants checkout copy lacked two unrelated packages.
- Streams and text:
  Mise writes child output to the child's own stream
  (`rolldown`, Oxlint and test PASS lines on stdout)
  and adds its own deprecation warning and task lines on stderr.
  Pants captures every child stream into its `[INFO]` log lines on stderr,
  adds system-binary probing and `Writing generated files to dist/codegen`,
  and left stdout empty.
- Order and repetition:
  Pants ran the `lint` steps in order after the sequence fix;
  Mise's `lint` also runs `lint:types` then `lint:oxlint`.
  Pants re-ran the build prerequisite for `lint:oxlint` and
  `buildAndLint:types`; Mise did too through its `depends`.

### A build that fails before its tests

With a syntax error appended to `src/index.ts` and a stale `dist` present:

- Mise `test:unit` exited 1 in the build task and did not run the test body.
- Pants `test.unit` exited 1 with
  `ProcessExecutionFailure` for `build.js.node`
  and did not run `test.unit`.
- Mise `buildAndTest -- package/pi-shared/model-pool/src/index.unit.test.ts`
  exited 1 with an aggregate build failure,
  but its test body ran and printed all three PASS lines.
- Pants has no generated root `buildAndTest`;
  under its dependency edge `test.unit` is blocked by a failed `build`.
  The plan's reporter or a body-level tolerance still has to carry
  tests-after-build-failure.

### A task allowed to fail

`package/pi-shared/model-pool` has no tolerant task.
Mise's root `try` task run around the failing build exited 0
and printed the build failure.
A hand-written Pants `adhoc_tool` body that catches the failing
`rolldown` child and exits 0 did the same.
This matches the plan: `adhoc_tool` has no `allowFailure` field,
so tolerance is an in-body concern.

### Watch tasks

Under a three-second timeout,
Mise `watch:build`, `watch:build:js` and `watch:build:js:node` exited 124
and printed rebuilding/waiting lines from `rolldown --watch`;
Pants exited 137 at the forced kill.
The Pants watch target uses the ordinary 900-second timeout,
not a `--loop` watch path;
full watch behavior was not run.

## How far the generator reaches

Report on the active `package/*/*/mise.toml` corpus:

- 2,925 of 3,244 package tasks are emitted as targets.
- 2,234 have no listed restriction.
- Root tasks are not generated: 71.
- The rest need, with overlaps:
  425 watch tasks need long-running handling;
  298 usage/argument tasks need argument forwarding;
  112 have unresolved template placeholders;
  93 use `dir`;
  84 have array run items that are not plain `mise run <task>`;
  14 depend on another package or a root task;
  7 use shell syntax;
  7 use array run object shapes;
  4 set an `env` table;
  3 have no run body;
  12 name missing tasks.

The generator as it stands does not handle argument forwarding,
`dir`, `env`, per-task timeouts, cross-package dependency addresses,
root tasks or non-node shell bodies.

## What it means for the plan and the recommendation

The plan's first question is answered:
one `pantsd` per checkout is real and stays forever,
about 138 MiB PSS each on a small fixture,
4 GiB cap each.
Ten checkouts at once worked in 2.56 s and left 1.1 GiB PSS resident;
twenty would leave about 2.3 GiB PSS idle and up to 80 GiB capped.
With `--no-pantsd` or `--concurrent`, memory left behind is zero.

The bigger finding is that the plan's chosen local-workspace mode
does not keep results by default,
and its persistent-cache switch skips workspace side effects
without restoring them.
Sandboxed mode, where results are captured and cached,
cannot declare pnpm's external `node_modules` symlinks.
Both are project decisions to settle before wave 1.

Recommendation:
do not adopt Pants across the twenty worktrees with the plan's current
`pantsd` default and local-workspace caching assumption.
If the pilot continues, set `pantsd = false` (or a short-lived bounded daemon
per checkout) and keep workspace mode only for side-effect tasks with no
persistent success cache,
or choose sandboxed mode and first give `node_modules` a Pants-accepted home
inside the buildroot or a named cache.
Keep the plan's carry-ins:
a timeout above 30 seconds,
the dependents summary and aggregate exit reporter,
and body-level tolerance.
What would change this recommendation:
a measured per-checkout daemon lifecycle with a low cap,
workspace output capture and safe invalidation across checkouts,
or a sandbox `node_modules` mount that resolves the pnpm links.
