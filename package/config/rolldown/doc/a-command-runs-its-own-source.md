# What a Node command runs from a worktree

Status:
implemented on 2026-12-17 for issue 6660,
with the owner's note in [`questions-for-the-owner.md`](../../../../doc/handover/questions-for-the-owner.md)
under "`mvm`:
what a published copy runs".
No owner hold or decision overrides issue 6660.

## The defect

A worktree made by this repository's wrapper inherits the checkout's ignored `dist` folders
and `node_modules/.bin` shims.
A command whose manifest `bin` names a built file runs that copy even after a merge changed its source,
and its own file times cannot reveal this because the inherited copy carries its own timestamps (issue 6655,
issue 6660).

Reading every workspace manifest's `bin` found commands in three shapes:

- checkout-only packages whose manifest can name TypeScript source in `bin`;
- packages that keep another loadable export in the generated pnpr registry config,
  so they keep their built `bin` and need a stale-copy warning;
- Claude Code plugin bundles under `package/claude-code-plugin/*/bundle/node/`,
  which are committed and checked by their own build and comparison step.

## The fix

### A source `bin` gets a launcher

`theCommandRunsTheSourceBesideItPlugin` in
[`../src/the-command-runs-the-source-beside-it.ts`](../src/the-command-runs-the-source-beside-it.ts)
runs for Node builds into `dist/final/node`.
When the manifest `bin` names TypeScript source,
the emitted chunk for that entry is replaced with a launcher that sets `process.argv[1]` to the
source path and imports the source beside the build.
The launcher re-exports the source's names when the chunk exported any,
so imports of the old built path keep their bindings.
A shim written by an older install still names the built path and reaches the source.

These packages name their TypeScript source in `bin`:

- `package/android-exempt-unused/cli`
- `package/fy/cli`
- `package/git-clone-size/cli`
- `package/mcp/mvm`
- `package/monorepo-task/core-exec`
- `package/rgffplay/cli`
- `package/search-fetch/cli`
- `package/search-fetch/mcp`
- `package-paused/vm-builder/cli`
- `package-paused/vmsync/cli`
- `package/wg/cli-allowedips`

Every one is `"private": true`.
Its manifest names TypeScript source in `bin` for a checkout,
and names a built program in `publishConfig.bin` for a packed archive.
pnpm hoists `bin` from `publishConfig` onto the packed manifest root:
pnpm 12.29.0 lists `"bin"` in `PUBLISH_CONFIG_WHITELIST` in `pnpm/crates/exportable-manifest/src/create.rs`,
and a packed tarball made with the repository's pnpm names the built file in its `bin`.
The generated pnpr config therefore keeps all eleven packages,
because the packed manifest offers a built file;
see [`private-npm-registry.md`](../../../../doc/decision/private-npm-registry.md)
and the selection change in `package/config/pnpr`.

### A published archive gets the built file

When `publishConfig.bin` names a built target,
`theCommandRunsTheSourceBesideItPlugin` emits the bundled program at that path while the checkout
entry chunk stays a launcher.
The published copy carries neither the launcher marker nor the stale-copy guard,
so a registry install runs the bundled program without source beside it.
Each of the eleven archives was installed in an empty npm project outside the repository and its command started there;
neither the launcher marker nor the stale-copy warning appeared in the output.

Direct-launch guards in these entries accept both the source entry and the built launcher an older shim names,
so a command started either way still runs its main function.
`search-fetch` and `search-fetch/mcp` also locate `package.json` from either the source entry or the built entry.

### A built `bin` names itself when stale

`theCommandNamesAStaleBuiltCopyPlugin` in
[`../src/the-command-names-a-stale-built-copy.ts`](../src/the-command-names-a-stale-built-copy.ts)
prepends a start-time guard to every chunk whose manifest `bin` target lies under `dist/final/node`.
The guard records the package-relative source paths the build bundled and a SHA-256 digest over
each path and its bytes.
At start it reads those files and compares the digest.
When at least one source file is present and one is missing or changed,
it writes a warning on standard error naming the built file and the rebuild task
(for example `pants --no-pantsd export-codegen //package/css/cli:build`).
It is silent when an installed package carries no source files.

The check names the stale copy instead of refusing to run:
the copy already runs in the window before a rebuild,
and refusing would stop every checkout command that is usable despite being one build behind
(`BKU` in `AGENTS.md`).

The guard is tested and measured through the shared build;
the control for a stale copy on `build-css` changed `package/css/cli/src/cli.ts` without rebuilding and got:

```text
warning: <worktree>/package/css/cli/dist/final/node/cli.mjs is a built copy whose source has changed since it was built, so this command runs code older than the source beside it. Run `mise run //package/css/cli:build` to rebuild it.
```

The warning was captured on 2026-12-17 when the guard printed that Mise command.
The rebuild command the guard names now is `pants --no-pantsd export-codegen //package/css/cli:build`,
changed on 2026-12-19 with the end of Mise.

The full output is in the scratch record named in the round's report.

### Packages whose `bin` stays a built copy

These packages keep another loadable entry after the pnpr selection strips TypeScript-source commands,
so they keep the built `bin` and gain the start-time warning:

- `package/claude-code-plugin/statusline`
- `package/config/opensnitch-ebpf-module-rebuild`
- `package/css/cli`
- `package/dependency-catalog/cli-cube`
- `package/env-local-json/core`
- `package/firewall/ivpn-ipv6-rule-repair`
- `package/llm/image-diff`
- `package/llm/token-count`
- `package/monorepo-task/cli`
- `package/mutation-test/cli`
- `package/mutation-test/cli-unused-export`
- `package/open-code-review-issue/cli`
- `package/pi-plugin/spawn`
- `package/pi-shared/subagent-driver`
- `package/repository-link/check`
- `package/repository-move/cli`
- `package/terminal-exec/cli`
- `package/test-harness/core-matrix`
- `package-paused/watch-restart/cli`
- `package/wg/cli-quicker`

## Cost per start

Measured on 2026-12-17 with the worktree's Node,
alternating the guarded command and the same built program with the guard removed in 24 interleaved rounds per command.
Every command had the same exit status in both arms.

The control pairs the guarded file against an unchanged copy of the guarded file over the same rounds;
excluding a step from only one arm measures the finite host noise.

Unchanged copy control,
median ratio and range:

- `build-css`:
  0.989 (0.857 to 1.262)
- `image-diff`:
  0.991 (0.889 to 1.044)
- `open-code-review-issue`:
  1.014 (0.757 to 1.125)
- `spawn-pi`:
  0.981 (0.908 to 1.112)
- `terminal-exec`:
  0.983 (0.801 to 1.809)
- `wg-quicker`:
  1.029 (0.860 to 1.203)

Guarded file against the copy without the guard,
median ratio and range:

- `build-css`:
  1.030 (0.767 to 1.131),
  medians 82.93 ms and 82.01 ms
- `image-diff`:
  0.975 (0.716 to 1.189),
  medians 84.26 ms and 86.40 ms
- `open-code-review-issue`:
  1.014 (0.821 to 1.147),
  medians 61.06 ms and 59.93 ms
- `spawn-pi`:
  1.008 (0.879 to 1.161),
  medians 82.32 ms and 81.19 ms
- `terminal-exec`:
  1.065 (0.697 to 1.695),
  medians 31.66 ms and 30.08 ms
- `wg-quicker`:
  1.068 (0.899 to 1.402),
  medians 50.50 ms and 47.72 ms

Every guarded ratio lies inside its command's unchanged-copy range,
so the guard's start-time
digest costs no measurable time above the noise of a Node start (the `QNB` check in `AGENTS.md`).
Raw timings are in the round's scratch `keep/start-timing-with-guardcopy-control-2026-12-17.json`.

The launcher hop was also measured over twelve interleaved rounds against running the TypeScript source directly:

- `git-clone-size`:
  ratio 1.071 (0.343 to 1.529),
  medians 359.16 ms and 345.98 ms
- `search-fetch`:
  ratio 0.976 (0.880 to 1.630),
  medians 147.83 ms and 148.35 ms
- `wg-allowedips`:
  ratio 0.928 (0.815 to 1.130),
  medians 91.66 ms and 97.12 ms
- `task-append`:
  ratio 0.973 (0.857 to 1.100),
  medians 118.14 ms and 117.59 ms

The launcher adds no measurable start cost.

## What guards it

`package/config/rolldown/src/the-command-runs-the-source-beside-it.unit.test.ts` holds both plugins' behavior:
a launcher imports and runs source,
re-exports names,
the published built copy is emitted at `publishConfig.bin` and runs without its source beside it,
both config flavors install both plugins,
the guard warns with the built file and rebuild task after a source change and is silent after rebuild,
and the guard is silent when no source is installed.

`package/monorepo-task/core-exec/src/every-command-of-the-repository-runs-its-own-source.unit.test.ts`
reads every workspace manifest and requires every command to be one of:
TypeScript source that exists,
a committed Claude Code plugin bundle,
or a built command under `dist/` carrying a launcher or stale-copy marker.
For every command whose package the pnpr registry publishes,
it also requires the packed manifest's `publishConfig.bin` (or unchanged built `bin`) to name an
existing built file rather than TypeScript source or a launcher.
It fails naming the command,
manifest and remedy when a new command has the old shape.

## Known limit

A worktree made before a command's first launcher build still holds the old shim and old bundle
until that command is built once in the checkout,
as issue 6660 states.
No guard inside a bundle can see a build that has not happened yet;
the code that would compare would itself be the stale copy.
