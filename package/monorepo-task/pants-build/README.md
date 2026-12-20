# @monochromatic-dev/monorepo-task-pants-build

Writes and checks `sandbox-deps.json`,
the manifest Pants sandbox setup reads to link workspace packages and store packages into a sandbox `node_modules`.

The committed Pants `BUILD` files are the repository's task definitions.
This package no longer compiles task files into `BUILD` files;
it keeps only the small manifest writer and checker that Pants sandbox tasks still need.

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

The root `//:check.files` target runs `file-enforcer check --outputs committed`,
so its gate judges only tracked generated outputs and ignores gitignored local outputs.
The gitignored files (`.cache/package-bin-dirs.json`, `.cache/path.bash`, `.cache/path.fish` and the skill mirrors)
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
