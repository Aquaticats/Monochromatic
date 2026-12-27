# package-paused

Packages here are paused:
nobody will probably work on them within 360 days,
but somebody means to come back.
They are kept in the repository for reference and easy resumption,
but they are not part of the active workspace.

[When a package is active, quiet, paused or deprecated](../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md)
says which state fits a package and why.
A package that rests for a shorter time,
or that is still in use,
is marked quiet in its own README and stays in `package/`.

## What "paused" means operationally

Unlike `package/*/*`,
both the `package-paused/` and `package-deprecated/` trees are deliberately not wired into:

- `pnpm-workspace.yaml` globs,
  so paused packages are not workspace members:
  pnpm does not install or link them,
  and their `workspace:*` dependencies do not resolve.
- Pants,
  whose `pants_ignore` in `pants.toml` names both trees,
  so their targets are not discoverable,
  and they drop out of the root build,
  lint and test targets.

A package may be paused only when nothing in the active workspace depends on it.
Verify with a reverse-dependency search before moving one in.

## How to pause a package

1. Confirm no active package depends on it,
   by its npm name (`rg '"@monochromatic-dev/<name>"' package/*/*/package.json`),
   by a path in a `Cargo.toml` (`rg 'path = .*<category>/<name>' package/*/*/Cargo.toml`),
   and by what only a test or an image takes from it
   (`rg '<category>/<name>' package .github BUILD`).
2. `git mv package/<category>/<name> package-paused/<category>/<name>`
   (or move a whole `<category>` directory at once).
3. Remove what names the moved package from the root `BUILD`,
   the root settings files and the data files of `package/monorepo-task/core-exec/src`,
   then regenerate derived files:
   `pants --no-pantsd export-codegen //:prepare.pnpm.install` for the lockfile,
   `//package/monorepo-task/pants-build:write.sandbox-deps`,
   `//package/config/pnpr:generate.config`,
   and `file-enforcer write` for the files it manages.
4. Put a note under the title of its README,
   and list it in this file with what waits for its return.

## How to un-pause a package

1. `git mv package-paused/<category>/<name> package/<category>/<name>`.
2. Recreate any root-level convenience tasks that were removed when it was paused
   (for example the `forge:*` and `prepare:garage` tasks for `webapp-forge`).
3. `pants --no-pantsd export-codegen //:prepare.pnpm.install` to relink it as a workspace member,
   then `file-enforcer write`.

## How to verify a change without un-pausing

A paused package is not linked into the workspace,
and Pants ignores it,
so `pants` finds no target below `package-paused/`,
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
    `node_modules` (`package/pi-plugin/goal/node_modules` links
    `@earendil-works` and `typebox`; the worktree root links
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

- `claude-code-plugin/cost-dismissal`
- `desktop-daemon/editord`
- `dev-script/inference-canary-viewer`
- `dev-script/inference-canary`
- `done/variant-postcss`
- `dsh-plugin/cost-dismissal`
- `electron-infra/app-counter`
- `electron-infra/core`
- `file-manager/app`
- `file-manager/variant-gtk-sticky`
- `hall-monitor/daemon`
- `module/es`
- `pi-plugin/auto-mode`
- `pi-plugin/cost-dismissal`
- `pi-plugin/morph-compact`
- `runtime-error/bun`
- `stylesheet/monochromatic`
- `terminal/app`
- `translation-repair/adjudication`
- `translation-repair/archive`
- `translation-repair/artifact-pool`
- `translation-repair/artifact`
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
- `translation-repair/provider-stream`
- `translation-repair/provider`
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
- `vm-builder/cli`
- `vmsync/cli`
- `watch-restart/cli`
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

The packages of 2026-12-26 were paused by
[the owner's answers of that day](../doc/decision/owner-answers-of-2026-12-26-which-packages-pause-and-which-two-retire.md).
The commits that paused them show each line the active tree lost,
so a return starts from their reverse.
What else waits:

- `electron-infra/core` and `electron-infra/app-counter`:
  `package/nested-wayland-session/cli` now holds the `electron` dependency,
  because its screen reader test opens an Electron window.
- `terminal/app`:
  its images were the base of the images of `package/ide/app`,
  which has complete ones of its own now.
  Its tasks read `package/ide/app/bin/container-bounds.ts`.
  `.cargo/config.toml` had `ZIG_GLOBAL_CACHE_DIR` for it,
  pointing at `target/zig-global-cache` in its folder.
- The three `cost-dismissal` plugins:
  the recorder they share is still in `package/claude-code-plugin/source/src/handler/cost-dismissal/`.
  Recording was off before the pause.
- `vmsync/cli` and `watch-restart/cli`:
  the pictures in their READMEs linked to the recordings page,
  which takes only paths below `package/`.
- `pi-plugin/auto-mode`:
  its module exports nothing until its rebuild,
  whose open questions are in its `doc/planning/rebuild-question-inventory.md`.
