# @monochromatic-dev/monorepo-task-pants-build

Writes and checks `sandbox-deps.json`,
the manifest Pants sandbox setup reads to link workspace packages and store packages into a sandbox `node_modules`.

The committed Pants `BUILD` files are the repository's task definitions.
This package no longer compiles task files into `BUILD` files;
it keeps only the small manifest writer and checker that Pants sandbox tasks still need.

## What it does

The recordings use an invented workspace at `~/Projects/sandbox-demo` with the invented package `@invented/widget`.
The command typed in these recordings is `pants-build`,
the package's bin for `dist/final/node/generate.mjs`.

Rewrite `sandbox-deps.json` from `pnpm-lock.yaml`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/write-repaired-manifest.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/write-repaired-manifest-still-light.svg">
<img src="asset/readme/write-repaired-manifest-animated-light.svg" width="1024" height="332" alt="pants-build --write repairs the workspace path in sandbox-deps.json and a check then matches pnpm-lock.yaml.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Check that `sandbox-deps.json` matches the manifest built from `pnpm-lock.yaml`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/check-stale-manifest.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-stale-manifest-still-light.svg">
<img src="asset/readme/check-stale-manifest-animated-light.svg" width="1024" height="398" alt="pants-build --check reports that sandbox-deps.json differs from the manifest built from pnpm-lock.yaml and exits 1.">
</picture>
</a>

## Commands

```sh
# write sandbox-deps.json from pnpm-lock.yaml
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps
node package/monorepo-task/pants-build/src/generate.ts --write --sandbox-deps-only

# compare sandbox-deps.json with the manifest built from pnpm-lock.yaml
pants --no-pantsd run //package/monorepo-task/pants-build:check.builds
node package/monorepo-task/pants-build/src/generate.ts --check
```

`--root <path>` selects another repository root.
`write` and `check` are also accepted as the first word.
`--all` is accepted for compatibility with older callers and changes nothing.
`check` exits 1 and names `sandbox-deps.json` when it is missing or differs from the manifest built from the lockfile.

`builtFiles` in `monochromatic-git-policy-cli.config.jsonc` names
`write:sandbox-deps` for `/sandbox-deps.json` so the wrapper can rebuild the manifest after a merge conflict.

The built command is `dist/final/node/generate.mjs` (`pants-build`).

## BUILD task guards

Since 2026-12-19 the committed `BUILD` files are the task source and the task generator retired
([owner answer](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)).
The unit tests in `src/build-cache-scope.unit.test.ts` guard the committed targets:
every checkout-writing build,
Cargo,
generator and build-chain target must not use a
cross-checkout `cache_scope="success"`,
and a stand-in package in two checkouts must write its
built file in both.
The same test checks the committed targets whose responses stay cached across checkouts.

`src/no-task-lists-a-folder-while-it-is-built.unit.test.ts` guards the lists a task names.
No task may name a `files` list holding what one of its build steps writes,
because Pants reads the listed files while that step runs
([why](../../../doc/troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md)).
A list that leaves a built folder out is allowed only where the task rebuilds that folder in every run
and declares what the rebuild reads.
A task that runs in a sandbox takes a built folder from a step that copies it after the build.
The test names the task,
the build step and the list.
A new kind of build step is taken to write its package's whole `dist`
until `src/what-a-step-writes-fixture.ts` says otherwise.

The root `//:check.files` target runs `file-enforcer check --outputs committed`,
so its gate judges only tracked generated outputs and ignores gitignored local outputs.
The gitignored files (`.cache/package-bin-dirs.json`,
`.cache/path.bash`,
`.cache/path.fish` and the skill mirrors)
are per-checkout state,
written by `//:sync.files`,
the login watch and the session-start hooks.
A merge in a linked worktree therefore leaves the gate green without writing them,
while a drifted tracked generated file still fails the gate.

## The manifest

`sandbox-deps.json` records each lockfile importer's direct dependencies:

- a workspace dependency holds `kind: "workspace"` and its repository-relative target path;
- a store dependency holds `kind: "store"` and its locked version.

The manifest is built from `pnpm-lock.yaml` alone,
so it does not depend on an installed `node_modules` folder or on a store graph hash.
Pants sandbox setup reads the manifest,
links the packages,
and runs the wrapped task with the workspace bin folders on `PATH`.

`write:sandbox-deps` writes the manifest,
and the daily update's dependency group
runs it after the lock and install are final so the file lands in the same commit
as the lock.

## Checks

```sh
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:build
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:test.unit
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:lint.oxlint
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:lint.types
```

## Lint suppressions

The runtime manifest helpers and their tests use scoped oxlint disable directives
for variable TSDoc,
per-line call formatting and method-signature style.
These files follow the earlier generator pattern:
a single-pass filesystem helper
whose local values are named by their role beside the code,
and the directives keep the source at the repository's 1000-line ceiling without changing what it does.
The type check and tests run without those directives.

Status:
unapproved and non-final;
updated for step 5 of [`doc/planning/the-end-of-mise.md`](../../../doc/planning/the-end-of-mise.md)
and issue 7129.
