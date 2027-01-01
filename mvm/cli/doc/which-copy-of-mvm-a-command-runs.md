# What the `mvm` command runs

`mvm` runs this package's TypeScript source,
`src/cli.ts`,
and Node strips the types on the way in.
No build output stands between the command and its code,
so a change that lands in the source reaches the next run,
and no worktree runs a build older than the source beside it (issue 6655).
`pants --no-pantsd run //package/mvm/cli:run` runs the same file.

`dist/final/node/cli.mjs` is a launcher for that source,
never a copy of the program:
a `node_modules/.bin/mvm` shim written by an install older than this manifest names that path,
so the build writes a file there that runs the source beside it.
`pnpm install` in a checkout writes a shim naming the source directly,
and `pants --no-pantsd export-codegen //package/mvm/cli:build` refreshes the launcher in a worktree whose build is older than this change.
The ways weighed,
their costs and the measurements:
[`doc/what-the-mvm-command-runs.md`](what-the-mvm-command-runs.md).

## Running `mvm` while this package builds

The build never deletes the launcher in order to write it again.
It writes the whole output into `dist/final/.node.building` and renames each file into `dist/final/node`,
the launcher and the other entry chunks last
(`@monochromatic-dev/config-rolldown`,
`atomic-output-dir.ts`).
So at every instant of a build the path a shim names holds one whole file:
what the previous build left,
or what this build just put there.

What a person running `mvm` in a checkout can rely on,
while `pants --no-pantsd export-codegen //package/mvm/cli:build` or `:test:unit` runs beside them:

- A command that starts keeps running:
  the launcher imports `src/cli.ts`,
  so it reads the source the same way `pants --no-pantsd run //package/mvm/cli:run` does,
  and a build of the output folder does not touch that source.
- A command that starts just as the launch file is replaced runs the previous build's launcher or this build's,
  never a missing or half-written file.
  The two are the same bytes unless the launcher's own text changed.
- A build that fails before it renames anything leaves the previous build's output in place.
  Its staged files stay in `dist/final/.node.building`
  until the next build of this package clears them;
  `dist/` is not tracked,
  so nothing of that reaches a commit.

The window this closed,
its measurement and what is still open:
[`doc/troubleshooting/mvm-cli-a-build-never-leaves-its-command-file-absent.md`](../../../../doc/troubleshooting/mvm-cli-a-build-never-leaves-its-command-file-absent.md).

## Which tasks read the built copy

44 of this package's 47 unit test files read `dist/final/node`,
counted over the import statements on 2026-11-29:
41 import `../dist/final/node/index.mjs`,
one imports the package by its bare name,
which the exports map resolves to the same file,
and two read the built launcher `dist/final/node/cli.mjs`.
A fixture they import,
`src/backend/ovh/fixture.ovh-api-stand-in.ts`,
imports it too.
A test task builds nothing:
`test:unit` and the live provisioners `test:hetzner`,
`test:ovh` and `test:gcloud` declare no build step.
Unit tests import the built `dist`,
and `//:buildAndTest` builds and then tests
(`.agents/skills/testing-practices/SKILL.md`,
section "Test framework").
A caller that needs a fresh copy runs `pants --no-pantsd export-codegen //package/mvm/cli:build` before its test task.
The lint readers keep the build that writes `dist/final/node`:
`lint:oxlint` and `format:oxlint` depend on `build.js.node`,
and `lint` runs its steps one after the other rather than through the shared fanout template,
so one reader never writes `dist` while the other reads it.
`lint:types` builds nothing,
and `buildAndLint.types` depends on `build`.

With a stale copy a worktree whose copy is older than its sources fails on files the branch never touched:
on 2026-11-29 a worktree made from `main` ran `lint:types` against the main checkout's build and got 46 `tsc` errors in 12 files,
every one a name that copy does not export (issue 6707).
The cost is one `build.js.node` per oxlint reader.
Measured in that worktree against the same task with its declaration removed and restored between runs,
eight rounds of each arm interleaved,
each in a scope capped at 3 CPUs,
8 GiB and 1024 tasks:
the check took 2.55 to 3.43 s with the build and 2.22 to 3.03 s without it,
which is 0.87 to 1.45 times as long per round,
median 1.09 and 1.07 over the means of the two arms.
The arm without the build spans 0.81 s of its own,
wider than the 0.19 s the means differ by,
so what the build adds cannot be separated from the spread on this host;
the one part it reports itself is rolldown's own line,
0.10 to 0.17 s across those eight runs.
A `build:js:node` run on its own took 1.99 to 2.57 s in five runs,
almost all of it mise's start-up rather than the build,
and the check does not pay that a second time because the task runner runs the dependency in its own process.
`buildAndTest` still builds before it calls `test:unit`;
`test:unit` itself builds nothing.

## Refreshing an older checkout's shim

A shim written before this package's `bin` named the source still names `dist/final/node/cli.mjs`.
`pnpm install` in that checkout is what rewrites it,
along with every shim under the workspace's `node_modules/.bin`,
the links into each package's dependency folder,
and the install state the lockfile records.
That rests on two shims read on 2026-11-28,
not on a run of the install:
this round's worktree,
whose `node_modules` was linked when the worktree was made that day,
has a `mvm` shim naming `src/cli.ts`,
while the main checkout's,
written 2026-11-17,
names the built file.
After such an install,
`node_modules/.bin/mvm` runs `src/cli.ts` directly and that shim no longer reads the launcher;
the file stays because a build writes it,
and because a checkout whose install is older than this manifest may still name it.
