# package-paused

Packages here are paused:
temporarily set aside,
not abandoned.
They are kept in the repository for reference and easy resumption,
but they are not part of the active workspace.

This differs from `package-deprecated/`,
which is for packages that stay installable for outside consumers,
but are no longer maintained
(see `doc/howto/deprecate-package.md`).
Paused means the team intends to come back to it,
and deprecated means it is done.

## What "paused" means operationally

Unlike `package/*/*`,
both the `package-paused/` and `package-deprecated/` trees are deliberately not wired into:

- `pnpm-workspace.yaml` globs,
  so paused packages are not workspace members:
  pnpm does not install or link them,
  and their `workspace:*` dependencies do not resolve.
- the search of `mise.toml` for packages (`task.monorepo_exclude_dirs` names this folder),
  so their mise tasks are not discoverable,
  and they drop out of the `//package/...` build,
  lint and test fan-out.

A package may be paused only when nothing in the active workspace depends on it.
Verify with a reverse-dependency search before moving one in.

## How to pause a package

1. Confirm no active package depends on it
   (`rg '"@monochromatic-dev/<name>"' package/*/*/package.json`).
2. `git mv package/<category>/<name> package-paused/<category>/<name>`
   (or move a whole `<category>` directory at once).
3. Remove any root-level convenience tasks, env entries, or deploy config that
   reference the moved package, then regenerate derived files
   (`pants --no-pantsd export-codegen //:prepare.pnpm.install` to reconcile the lockfile,
   `file-enforcer write` to regenerate the files it manages).

## How to un-pause a package

1. `git mv package-paused/<category>/<name> package/<category>/<name>`.
2. Recreate any root-level convenience tasks that were removed when it was paused
   (for example the `forge:*` and `prepare:garage` tasks for `webapp-forge`).
3. `pants --no-pantsd export-codegen //:prepare.pnpm.install` to relink it as a workspace member,
   then `file-enforcer write`.

## How to verify a change without un-pausing

A paused package is not linked into the workspace,
and mise's package search leaves it out
(`task.monorepo_exclude_dirs` names it),
so `mise run //package-paused/<category>/<name>:test:unit` answers
`no task found`,
its test files fall outside the root `test:unit` fan-out,
and Oxlint's `ignorePatterns` skips the tree.
No gate runs or lints this tree,
so a change here is verified by a run the round starts itself:

1.  Copy the package's `src`, `package.json` and `tsconfig.json` into a scratch
    folder under `${HOME}/temp/agent`.
2.  In that folder's `node_modules`, link each workspace package the file imports
    from its own directory (`package/test-harness/core` answers
    `@monochromatic-dev/test-harness-core`),
    and each third-party package and `@types` entry from an active sibling's
    `node_modules` (`package/pi-plugin/auto-mode/node_modules` links
    `@earendil-works`, `typebox` and `type-fest`; the worktree root links
    `@types/node`).
3.  Run the test file the way the root `test:unit` task runs it, from that
    folder: `node src/<name>.unit.test.ts`.
4.  Type check the same folder:
    `tsc --noEmit --project <scratch folder>/tsconfig.json`.

A declared dependency that no active sibling links
cannot be reached this way,
because restoring it means an install this tree does not get.
Name it in the report instead of installing it.

## Currently paused

Each entry is a package directory relative to `package-paused/`.

- `desktop-daemon/editord`
- `dev-script/inference-canary`
- `dev-script/inference-canary-viewer`
- `hall-monitor/daemon`
- `module/es`
- `pi-plugin/morph-compact`
- `stylesheet/monochromatic`
- `translation-repair/adjudication`
- `translation-repair/archive`
- `translation-repair/artifact`
- `translation-repair/artifact-pool`
- `translation-repair/assembly`
- `translation-repair/bench`
- `translation-repair/consistency`
- `translation-repair/consolidate`
- `translation-repair/corpus-pass`
- `translation-repair/corpus-source`
- `translation-repair/coverage-census`
- `translation-repair/document-structure`
- `translation-repair/glossary`
- `translation-repair/house-rule`
- `translation-repair/insertion`
- `translation-repair/lane-contest`
- `translation-repair/markup`
- `translation-repair/page-check`
- `translation-repair/page-pass`
- `translation-repair/probe`
- `translation-repair/provider`
- `translation-repair/provider-stream`
- `translation-repair/reference`
- `translation-repair/rendering-audit`
- `translation-repair/repair`
- `translation-repair/run`
- `translation-repair/shared-contract`
- `translation-repair/slice-cache`
- `translation-repair/slice-reading`
- `translation-repair/source-scan`
- `translation-repair/stage`
- `translation-repair/test-fixture`
- `translation-repair/translate-floor`
- `translation-repair/translate-lane`
- `translation-repair/translate-stage`
- `translation-repair/typography`
- `web-demo/glass`
- `webapp-content/messages-demo`
- `webapp-edu/paper2vn`
- `webapp-forge/seed`
- `webapp-forge/server`
- `webapp-forge/stress`
- `webapp-search/ai-tree`
- `webapp-search/exa-search`

`hall-monitor/daemon` was paused since 2026-11-16T04:25:31-05:00,
by the owner's word:
"Move hall-monitor to package-paused altogether."
Records under `doc/` that name `package/hall-monitor/` or `package/desktop-daemon/hall-monitor/` mean this folder.
Three things wait for it when it comes back.
`package/config/pnpr/src/generated-config-settings.ts` had `@monochromatic-dev/hall-monitor-daemon` in `PNPR_EXCLUDED_PACKAGES`,
an exclusion that names no workspace package throws,
so the entry returns and `package/config/pnpr/config.yaml` takes the package's name again from its `generate:config` task.
`.gitignore` ignores `/package-paused/hall-monitor/daemon/**/hall-monitor` and the autostart entry launches the paused path,
so both change back with the move.
The root `README.md` lists the package under `package-paused/` and no longer cites its compile task as a Bun island,
so both move back too.

The 36 `translation-repair/` packages were paused since 2026-12-15T18:18:33-05:00,
by the owner's word:
"Put any translation repair work in package-paused."
Records under `doc/` that name `package/translation-repair/` mean this folder.
Two things wait for it when it comes back.
`typography/src/semantic-wrap-binary-constants.ts` pins `monochromatic-lint` 0.5.2-alpha.31,
the project installs a newer release,
and the wrapping rule changed between them,
so compare the two over the pinned pages before the pin moves.
`.changeset/config.json` had `"@monochromatic-dev/translation-repair-*"` in its `ignore` list,
and `package/config/pnpr/config.yaml` takes the packages' names again from its `generate:config` task.
