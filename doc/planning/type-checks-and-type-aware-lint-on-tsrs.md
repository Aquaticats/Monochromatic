# What tsrs finds and costs on this repository

Status:
unapproved and non-final report and planning note,
written by a Pi run on 2026-12-17T11:06:20-05:00 at the owner's request.
It changes no code,
no setting and no issue.
Checked against the tracked tree at commit `0342b2aa418cc7446e41e5469e8900dae2d49fa1`,
with `tsrs` v7.1.0-rc.5 downloaded into scratch and never installed into this repository's locked tools.
No other model vendor has reviewed it.
Open:
the owner's decision on the order of the move,
the full-repository lint comparison,
the plugin suites on `tsrs/sync` and `tsrs/ast`,
and the `tsrs --api` check for #6268.
Updated 2026-12-20 with the stable 7.1.0 comparison and the final move below.

## The stable 7.1.0 comparison, 2026-12-20

The repository moved from `tsrs` 7.1.0-rc.5 to `tsrs` 7.1.0 on 2026-12-20,
after the daily update's unused weval patch was removed and `tsrs` 7.1.0 resolved.
`tsrs --version` on npm `tsrs@7.1.0` printed
`Version 7.1.2 (tsrs 7.1.0, microsoft/TypeScript@715a8bf8d11b)`.
The release candidate printed `7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`,
and the workspace `typescript` pin stays `7.1.0-beta` (`pnpm-workspace.yaml`).
The comment beside that pin says to revisit it on 7.1.0 stable;
changing it belongs with the plugin and lint-backend steps,
which this step leaves alone.

What changed between the two `tsrs` releases,
from `gh api repos/oxc-project/tsrs/compare/v7.1.0-rc.5...v7.1.0`,
is twelve commits:
`feat(port): move to TypeScript 7.1.2` (#1426),
incremental memory changes #1423 and #1424,
lint diagnostic-source prefix #1413,
binder and refactor commits #1407,
#1418,
#1419,
#1420,
#1421 and #1425,
#1415 macOS test fixes and #1428 the release preparation.
The cumulative `gh release view v7.1.0` notes also list #1248,
which gives each `.tsbuildinfo` a `tsrsVersion` and rejects a cache from another tsrs build;
that landed before 7.1.0-rc.1,
not after 7.1.0-rc.5.
`tsrs-filter` still deletes `dist/**/*.tsbuildinfo` and `.cache/typescript/**/*.tsbuildinfo`
before every run (`package/monorepo-task/core-exec/src/tsrs-filter.ts`),
because the stale-cache defect it works around (microsoft/typescript-go#2666)
is not fixed by anything in 7.1.0.

On 7.1.0 every `lint.types` check in the before-update pass of the 2026-12-20 journal was run once,
with its combined `buildAndLint.types` task where the journal used that:
232 checks in all (207 TypeScript-kind and 25 Rust-kind names,
three of which also run tsrs).
Each ran with `pants --no-pantsd --no-local-cache export-codegen` through
`package/environment/launcher/src/bin/launcher.ts exec -- pants ...`.
All 232 ran (every output carried a `Starting: Running the` line naming its adhoc_tool) and all 232 passed.
Two results differ from the before-update pass:

- `package/logger/core.fuzz`:
failed TS2307 before,
  passed after.
The main checkout's TS2307 was already red in both passes of the journal;
the same 7.1.0-rc.5 binary run directly in the worktree also passes,
so I did not reproduce that missing-module failure and it is not a 7.1.0 finding.
- `package/terminal/app`:
timed out at 610.3 s before,
  passed in 204.0 s after.
The same journal's second pass also passed it on 7.1.0-rc.5 in 108.5 s,
so that difference is the time bound and not a compiler finding.

No other check differed from the before pass.
A planted `number = 'string'` error in `package/container-limit/core/src/index.ts`
made `//package/container-limit/core:lint.types` fail with TS2322 on 7.1.0,
and the line was removed again.

The cache key was measured on 2026-12-20:
`pants --no-pantsd dependencies --transitive //package/logger/core.fuzz:lint.types`
lists only `//.gitignore` and that package's own files,
with no lockfile,
no `node_modules` and no other package's built files.
A default run of `//package/container-limit/core:lint.types` after this step's lock change
did start the tool rather than answer from cache,
but the listing still shows the compiler and `node_modules` are not inputs in it.
The comparison therefore used `--no-local-cache` on every check and counted the runs.
This note describes the cache key only;
whether the lock or the compiler belongs in it
is open for another round.

## Issue 6965 and what the owner decided

Issue #6965,
"Migrate type checking and type-aware lint to tsrs,
and stop using tsc (tsgo) and oxlint-tsgolint",
is open and has no comments.
I searched `doc/decision/`,
`doc/handover/questions-for-the-owner.md`
and `package/**/README.md`
for `tsrs`,
`6965`,
`type-aware lint` and `oxlint-tsgolint`.
No owner decision or hold about this issue was found.
The only hits are `package/monorepo-task/core-exec/README.md:747` and `:914`,
which describe today's `tsgolint` and TypeScript API server as Go children.
The issue was left untouched.

What the tracked tree runs today:

- Every package `lint:types` extends the root template (`mise.toml:704`),
  which calls `task-tsc` (`mise.toml:710`).
  `package/monorepo-task/core-exec/src/tsc-filter.ts:143` spawns `tsc` with `--build`,
  after deleting `.tsbuildinfo` files (`tsc-filter.ts:82`,
  `:137`).
- `watch:lint:types` runs `tsc --watch` directly (`mise.toml:726`).
- Direct `tsc` tasks also exist in `package/zfs/request-to-openzfs-kernel-device/mise.toml:26`,
  `package/electron-infra/app-counter/mise.toml:25` and its `task.ts:31`,
  `package/file-manager/variant-electron/mise.toml:27` and `:31` and its `task.ts:37` and `:41`,
  and `package/music-player/desktop-app/mise.toml:210` and its `task.ts:32`.
  `package/mutation-test/cli/src/container/tsgo-check.ts:110` checks mutants with baked
  `/baked/node_modules/typescript/lib/tsc.js`.
- The TypeScript catalog version is `7.1.0-beta` (`pnpm-workspace.yaml:212`).
  The installed `tsc --version` is `7.1.0-beta`.
  `118` `package.json` files under `package/` name `typescript`.
  The root manifest names `typescript`,
  `oxlint` and `oxlint-tsgolint` (`package.json:47` to `:51`).
- `package/config/oxlint/src/config-base.ts:34` and `:35` enable `typeAware` and `typeCheck`.
  The root `oxlint` is `1.98.0`.
- `package/oxlint-plugin` holds 469 `.ts` files according to `rg --files package/oxlint-plugin --glob '*.ts'`.
  Of these,
  137 import from `typescript` subpaths,
  127 of them outside `*.unit.test.ts`.
  They import `typescript/sync`,
  `typescript/ast`,
  `typescript/ast/is`,
  `typescript/ast/scanner`,
  `typescript/fs` and the root `typescript` package.
- Two plugin packages use the TypeScript 7 API:
  `package/oxlint-plugin/prefer-readonly-parameter-type`
  and `package/oxlint-plugin/no-restricted-syntax`.
  Both depend on `typescript` (`package/oxlint-plugin/prefer-readonly-parameter-type/package.json:14`,
  `package/oxlint-plugin/no-restricted-syntax/package.json:13`).

## The tsrs project on 2026-12-17

`oxc-project/tsrs` describes itself as the Rust port of the TypeScript 7 type checker.
Its newest release is `v7.1.0-rc.5`,
published 2026-12-15T17:16:07Z.
The release notes say it still targets TypeScript `7.1.1-rc`,
commit `microsoft/TypeScript@752806420946`.
The workspace pins TypeScript `7.1.0-beta` (`pnpm-workspace.yaml:212`).
That version skew is real for this comparison:
the `tsrs` binary reported `7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`,
while `tsc` reported `7.1.0-beta`.
No diagnostic difference appeared in the twenty-package sample,
but the evidence is against a slightly newer compiler pin.

The project had 34 open issues on 2026-12-17.
Issues about correctness that bear on this move include:

- #1375,
  closed:
  `--fast` could drop an error from a cached shared result.
  Release `7.1.0-rc.5` says it is fixed,
  57 of 300 seeded runs before and all 300 after.
- #1371,
  merged in `7.1.0-rc.5`:
  a cross-file error could be kept with `--fast`;
  the release notes still say a separate file-order issue within one checker remains.
- #1067,
  open:
  `tsrs-lint`;
  a TS2589 in one file can silently turn TanStack Form field types into `any` in other files,
  depending on checker assignment.
- #1294,
  open:
  checker reports a false TS2339 on an inherited `export type *` member from a `typeof ns` base.
- #1035,
  open:
  the fast preset reports TS5114 for a finite recursive type and can vary between identical runs.
- #860,
  open:
  updating an existing `--noEmit` incremental server cache can panic with `Diagnostic emitted without context`.
- #1381,
  open:
  `tsrs/sync` crashes on Bun when `SyncRpcChannel` reads `stdout._handle.fd`.
  This repository runs on Node 26 and does not use Bun for these checks.
- #1379 and #1278,
  open:
  `tsrs-lint` `no-deprecated` regressions from #1208.

The upstream documentation relevant to the move says:

- `tsrs-lint` implements 62 of 62 pinned `tsgolint` rules (`docs/COMPATIBILITY.md:63`).
- `--noEmit` type checking has conformance baselines in both histories (`docs/COMPATIBILITY.md:65`).
- Declaration emit (`docs/COMPATIBILITY.md:76`) and incremental `.tsbuildinfo` (`:78`) are supported.
- `--build` project references pass 297 of 300 `tsbuild` and 342 of 365 `tsc` baselines (`docs/COMPATIBILITY.md:79`).
- The Node API server answers 204 of 211 protocol methods (`docs/COMPATIBILITY.md:90`);
  the coverage matrix defines `supported` as covered by a real core test and `partial`
  as implemented but less completely compared (`docs/NODE_API.md:94` to `:98`).
- Oxlint 1.92.0 and later selects `tsrs-lint` when `tsrs` is installed;
  `OXLINT_TSGOLINT_PATH=node_modules/.bin/tsrs-lint` points at it explicitly.
- For compilation,
  `--fast` is opt-in;
  for linting,
  `tsrs-lint` enables it unless `TSRS_FAST=0`.
  The measurements in this report ran the compiler without `--fast`,
  matching today's `tsc` defaults.
- `--singleThreaded` and `--build` work together (`docs/USAGE.md:134`).

## Twenty packages checked

I measured in a scratch clone of the worktree at commit `0342b2aa418`,
with dependencies installed offline in that clone,
not in the worktree.
Packages that have a JavaScript build were built once with `task-run //package/<path>:build` in the clone;
packages with no JavaScript build (`git-policy/cli`,
`deepmerge-ts.fuzz`,
`config/typescript`,
`pnpm-override/stub-silent`,
`typeface/aquaticat`,
`linter/monochromatic-lint`) were checked from source.
For `linter/monochromatic-lint` the TypeScript check is its `lint:scripts:types` task
(`package/linter/monochromatic-lint/mise.toml:24`),
because its `lint:types` is the Rust check.

The twenty packages cover the largest package (`package/git-policy/cli`),
the next largest (`package/pi-shared/subagent-driver`),
the type-check wrapper (`package/monorepo-task/core-exec`),
both TypeScript API plugin consumers,
MDX and a hand-written `.d.ts` (`package/ssg/aquati.cat`),
generated TypeScript checked into the tree
(`package/config/pnpr`,
`package/upstream-fork/deepmerge-ts.fuzz`),
a dual browser and node build (`package/logger/core`),
a small library (`package/async-time/core`,
`package/hyperscript/core`,
`package/mcp/stdio`),
apps (`package/rss/app`,
`package/doodle-widget/app`),
a `noEmit` override (`package/typeface/aquaticat`),
a `files` override (`package/config/typescript`),
a `skipLibCheck` override (`package/pnpm-override/stub-silent`),
a `rootDir` override (`package/linter/monochromatic-lint`),
a desktop helper (`package/plasma/systemtray-two-rows`)
and the mutation-test container owner (`package/mutation-test/cli`).

The tracked tree has no `.tsx`,
`.jsx`,
`.svelte`,
`.vue` or `.astro` files.
The base config sets `"jsx": "preserve"` and `"jsxImportSource": "vue"`
(`package/config/typescript/tsconfig.options.json:118` and `:119`),
but no package uses JSX today.
No tracked `tsconfig*.json` uses `"references"`;
the shared config README likewise says no package uses project references
(`package/config/typescript/README.md:105`).
I therefore checked JSX,
project references and isolated declaration emit with scratch fixtures.

Every run used the package's `tsconfig.json` from the clone,
cleared the package `.cache` and `.tsbuildinfo` files before each run,
and invoked the compilers as `tsc --build --pretty false` and `tsrs --build --pretty false`.
That matches the arguments of `tsc-filter --build`,
apart from the wrapper's output filtering and its own cache deletion.
Each run was in its own `systemd-run --user --scope` under `agent-work.slice` with `CPUQuota=400%`,
`MemoryMax=6G` and `TasksMax=512`.

Findings:

- Nineteen packages exited 0 with no diagnostics from either compiler.
- `package/pnpm-override/stub-silent` exited 2 from both,
  with 512 diagnostics each.
  After normalizing the compiler's installed default-library path,
  the two diagnostic lists are identical:
  codes TS2300,
  TS2374,
  TS2403,
  TS2451 and TS2717 at the same locations with the same text.
  No diagnostic was unique to either compiler.
  This package deliberately runs against mismatched stub declarations;
  the errors are its subject,
  not a new finding.
- In scratch fixtures:
  - A two-project reference graph produced the same TS2322 in `b/src/b.ts` from both,
    and both emitted the same `a/dist/a.d.ts`,
    `a/dist/a.js`,
    `b/dist/b.d.ts`,
    `b/dist/b.js` and build-info files.
  - A `.tsx` file under `"jsx": "preserve"` produced the same clean result from both,
    once the fixture declared its `JSX.IntrinsicElements` globally.
    Without the global declaration both reported the same TS7026.
  - A `declaration: true`,
    `isolatedDeclarations: true`,
    `composite: true` emit fixture exited 0 from both and wrote the same `dist/src/index.d.ts` and `dist/src/index.js`.
  - A planted `string` assigned to `number` produced the same TS2322 at the same location.

Sorting the differences:

- Fault of `tsrs`:
  none observed in the twenty packages or the fixtures.
- Fault of this repository that `tsc` misses:
  none observed.
- Difference in words:
  the only difference is the install path printed for default library
  diagnostics in `package/pnpm-override/stub-silent`.

## What it costs

I ran three alternating rounds per package.
Rounds 1 and 3 ran `tsc` then `tsrs`;
round 2 ran `tsrs` then `tsc`.
Every run was cold.
Wall time,
CPU time from `wait4` (user plus system) and peak RSS from `wait4` are in the per-package entries in this section.
Wall time on small packages has a wide spread from process startup;
CPU time and peak RSS separate the compilers more cleanly.

- `package/async-time/core`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.325 to 0.380 s,
  tsrs 0.219 to 0.257 s,
  ratio 0.58 to 0.70,
  median 0.68;
  CPU ratio 0.36 to 0.38;
  peak RSS tsc 114 to 118 MiB,
  tsrs 59 to 60 MiB,
  ratio 0.50 to 0.52.
- `package/config/pnpr`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.421 to 0.474 s,
  tsrs 0.244 to 0.315 s,
  ratio 0.54 to 0.66,
  median 0.61;
  CPU ratio 0.34 to 0.36;
  peak RSS tsc 141 to 144 MiB,
  tsrs 71 to 72 MiB,
  ratio 0.50 to 0.51.
- `package/config/typescript`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.310 to 0.387 s,
  tsrs 0.186 to 0.376 s,
  ratio 0.51 to 1.21,
  median 0.54;
  CPU ratio 0.34 to 0.39;
  peak RSS tsc 106 to 110 MiB,
  tsrs 56 to 57 MiB,
  ratio 0.52 to 0.53.
- `package/doodle-widget/app`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.567 to 0.635 s,
  tsrs 0.352 to 0.590 s,
  ratio 0.55 to 1.00,
  median 0.97;
  CPU ratio 0.30 to 0.32;
  peak RSS tsc 172 to 177 MiB,
  tsrs 81 to 82 MiB,
  ratio 0.46 to 0.48.
- `package/git-policy/cli`:
  both exit 0/0 with zero diagnostics;
  wall tsc 1.020 to 1.237 s,
  tsrs 0.437 to 0.700 s,
  ratio 0.40 to 0.60,
  median 0.57;
  CPU ratio 0.29 to 0.35;
  peak RSS tsc 403 to 412 MiB,
  tsrs 145 to 147 MiB,
  ratio 0.35 to 0.37.
- `package/hyperscript/core`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.533 to 0.673 s,
  tsrs 0.250 to 0.451 s,
  ratio 0.37 to 0.85,
  median 0.51;
  CPU ratio 0.29 to 0.33;
  peak RSS tsc 155 to 166 MiB,
  tsrs 73 to 74 MiB,
  ratio 0.44 to 0.47.
- `package/linter/monochromatic-lint`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.360 to 0.432 s,
  tsrs 0.196 to 0.537 s,
  ratio 0.45 to 1.29,
  median 1.01;
  CPU ratio 0.34 to 0.41;
  peak RSS tsc 132 to 138 MiB,
  tsrs 67 to 68 MiB,
  ratio 0.49 to 0.52.
- `package/logger/core`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.342 to 0.447 s,
  tsrs 0.204 to 0.268 s,
  ratio 0.48 to 0.69,
  median 0.60;
  CPU ratio 0.34 to 0.34;
  peak RSS tsc 159 to 163 MiB,
  tsrs 79 to 80 MiB,
  ratio 0.49 to 0.50.
- `package/mcp/stdio`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.396 to 0.497 s,
  tsrs 0.246 to 0.420 s,
  ratio 0.51 to 1.06,
  median 0.60;
  CPU ratio 0.31 to 0.37;
  peak RSS tsc 136 to 142 MiB,
  tsrs 71 to 72 MiB,
  ratio 0.51 to 0.52.
- `package/monorepo-task/core-exec`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.920 to 1.071 s,
  tsrs 0.408 to 0.512 s,
  ratio 0.44 to 0.48,
  median 0.48;
  CPU ratio 0.28 to 0.32;
  peak RSS tsc 287 to 294 MiB,
  tsrs 116 to 117 MiB,
  ratio 0.40 to 0.41.
- `package/mutation-test/cli`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.521 to 0.567 s,
  tsrs 0.276 to 0.362 s,
  ratio 0.53 to 0.68,
  median 0.54;
  CPU ratio 0.32 to 0.36;
  peak RSS tsc 148 to 151 MiB,
  tsrs 73 to 74 MiB,
  ratio 0.49 to 0.50.
- `package/oxlint-plugin/no-restricted-syntax`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.517 to 0.615 s,
  tsrs 0.271 to 0.410 s,
  ratio 0.44 to 0.79,
  median 0.54;
  CPU ratio 0.30 to 0.34;
  peak RSS tsc 184 to 188 MiB,
  tsrs 85 to 87 MiB,
  ratio 0.46 to 0.47.
- `package/oxlint-plugin/prefer-readonly-parameter-type`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.646 to 0.726 s,
  tsrs 0.341 to 0.423 s,
  ratio 0.47 to 0.58,
  median 0.53;
  CPU ratio 0.31 to 0.34;
  peak RSS tsc 209 to 219 MiB,
  tsrs 95 to 95 MiB,
  ratio 0.43 to 0.46.
- `package/pi-shared/subagent-driver`:
  both exit 0/0 with zero diagnostics;
  wall tsc 1.463 to 2.005 s,
  tsrs 0.559 to 0.614 s,
  ratio 0.31 to 0.38,
  median 0.35;
  CPU ratio 0.29 to 0.35;
  peak RSS tsc 557 to 579 MiB,
  tsrs 225 to 229 MiB,
  ratio 0.39 to 0.41.
- `package/plasma/systemtray-two-rows`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.388 to 0.445 s,
  tsrs 0.196 to 0.359 s,
  ratio 0.48 to 0.93,
  median 0.49;
  CPU ratio 0.32 to 0.35;
  peak RSS tsc 117 to 122 MiB,
  tsrs 62 to 64 MiB,
  ratio 0.51 to 0.53.
- `package/pnpm-override/stub-silent`:
  both exit 2 with 512 diagnostics each,
  equal after the installed default-library path is normalized;
  wall tsc 0.792 to 0.977 s,
  tsrs 0.436 to 0.735 s,
  ratio 0.46 to 0.82,
  median 0.55;
  CPU ratio 0.30 to 0.35;
  peak RSS tsc 205 to 212 MiB,
  tsrs 91 to 92 MiB,
  ratio 0.43 to 0.44.
- `package/rss/app`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.794 to 0.955 s,
  tsrs 0.305 to 0.479 s,
  ratio 0.33 to 0.56,
  median 0.50;
  CPU ratio 0.28 to 0.30;
  peak RSS tsc 213 to 217 MiB,
  tsrs 97 to 98 MiB,
  ratio 0.45 to 0.46.
- `package/ssg/aquati.cat`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.786 to 1.005 s,
  tsrs 0.360 to 0.450 s,
  ratio 0.39 to 0.51,
  median 0.45;
  CPU ratio 0.29 to 0.32;
  peak RSS tsc 276 to 281 MiB,
  tsrs 121 to 123 MiB,
  ratio 0.43 to 0.44.
- `package/typeface/aquaticat`:
  both exit 0/0 with zero diagnostics;
  wall tsc 0.317 to 0.413 s,
  tsrs 0.300 to 0.519 s,
  ratio 0.78 to 1.64,
  median 0.83;
  CPU ratio 0.34 to 0.40;
  peak RSS tsc 114 to 117 MiB,
  tsrs 58 to 60 MiB,
  ratio 0.50 to 0.52.
- `package/upstream-fork/deepmerge-ts.fuzz`:
  both exit 0/0 with zero diagnostics;
  wall tsc 1.079 to 1.267 s,
  tsrs 0.403 to 0.641 s,
  ratio 0.37 to 0.59,
  median 0.45;
  CPU ratio 0.24 to 0.25;
  peak RSS tsc 359 to 363 MiB,
  tsrs 112 to 114 MiB,
  ratio 0.31 to 0.32.

Across the twenty packages,
summing each package's minimum and maximum:

- wall time:
  `tsc` 12.50 to 15.21 s,
  `tsrs` 6.19 to 9.42 s,
  a ratio of 0.50 to 0.62 of `tsc`.
- CPU time:
  `tsc` 20.94 to 22.27 s,
  `tsrs` 6.48 to 7.22 s,
  a ratio of 0.31 to 0.32 of `tsc`.
- Per-package median-of-rounds ratios ran from 0.35 to 1.01 for wall time,
  0.24 to 0.39 for CPU time,
  and 0.32 to 0.52 for peak RSS.
- The largest single-package peak RSS was 579 MiB for `tsc`
  and 229 MiB for `tsrs`.

Three packages also ran three alternating rounds with `--singleThreaded` added to both:

- `package/logger/core`:
  CPU medians `tsc` 0.41 s and `tsrs` 0.18 s;
  peak RSS `tsc` 135 to 137 MiB and `tsrs` 61 to 63 MiB.
- `package/git-policy/cli`:
  CPU medians `tsc` 1.66 s and `tsrs` 0.58 s;
  peak RSS `tsc` 332 to 354 MiB and `tsrs` 124 to 125 MiB.
- `package/pi-shared/subagent-driver`:
  CPU medians `tsc` 2.32 s and `tsrs` 0.95 s;
  peak RSS `tsc` 495 to 529 MiB and `tsrs` 199 MiB.

All single-threaded runs exited 0.
Wall times there were noisy on the first round under host load,
for example `logger/core` ranged 0.36 to 2.92 s for `tsc` and 0.17 to 3.93 s for `tsrs`,
so I rely on the CPU and RSS readings for that comparison.

What this means for the Pants move:

- [The Pants decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)
  records a type check of a small package at 0.8 s through `task-run`,
  2.9 s for a first run under Pants,
  and 0.2 s for an unchanged stored result,
  with a first type check taking about 2 s longer.
- The direct compiler checks I measured were 0.3 to 2.0 s wall across the sample.
  That is below the package task and Pants start costs for the small packages,
  so for small packages the runner and the stored result dominate,
  not the compiler.
  The benefit is larger on the bigger packages,
  where `pi-shared/subagent-driver` fell from 1.46 to 2.00 s wall and 557 to 579 MiB
  to 0.56 to 0.61 s and 225 to 229 MiB.
- `tsc-filter` deletes `.tsbuildinfo` before every run (`tsc-filter.ts:82` and `:137`),
  so Pants' unchanged-result cache is what saves repeat checks,
  not a warm compiler cache.
  If the move keeps that deletion,
  tsrs build caches cannot help either.
  If it removes the deletion,
  tsrs rejects build info written by another compiler build
  (`docs/COMPATIBILITY.md:78`),
  so switching compilers still forces one fresh check.
- The Pants decision's own numbers are medians in one container:
  `task-run` 0.8 s,
  a first run with Pants running 2.9 s,
  and an unchanged repeat 0.2 s
  for a small package's type check
  ([the Pants decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)).
  The measured compiler time is a minority of that small-package cost;
  Pants' first-run overhead and the stored-result rate decide whether the move is felt there.
- All sampled type checks finished far below Pants' default 30 second task timeout,
  and the proposal of 900 seconds in
  [`task-slice-pants-migration.md`](task-slice-pants-migration.md) is not challenged by them.

## What is missing before the move

### `--build`, the wrapper and direct tasks

`tsrs` supports `--build`,
project references and `--singleThreaded` with `--build`
(`docs/COMPATIBILITY.md:79`,
`docs/USAGE.md:120` and `:134`).
The scratch reference fixture and all twenty package checks succeeded with `--build`.
No missing `tsrs` feature was found here.

The missing part is this repository's code and names:

- `package/monorepo-task/core-exec/src/tsc-filter.ts:143` hardcodes `spawn('tsc', ...)`.
  Replacing it with `tsrs` also touches its error messages and the wrapper's name.
- `package/monorepo-task/core-exec/src/tsc-args.ts:32` names `TSC_SINGLE_THREADED`,
  and `:42` injects `--singleThreaded`.
- The root `lint:types` template (`mise.toml:704` to `:710`) and its fanout environment
  `TSC_SINGLE_THREADED=1` (`mise.toml:1407`) carry the old name.
- `watch:lint:types` runs `tsc --watch` directly (`mise.toml:726`).
- The direct `tsc` tasks listed under issue 6965 on the tracked tree
  (`package/zfs/request-to-openzfs-kernel-device/mise.toml:26`,
  `package/electron-infra/app-counter/mise.toml:25`,
  `package/file-manager/variant-electron/mise.toml:27` and `:31`,
  `package/music-player/desktop-app/mise.toml:210`) and their `task.ts` twins in the Electron packages and music player
  all need changing.
- The wrapper also recognizes Go crashes in Oxlint only through
  `package/monorepo-task/core-exec/src/oxlint-analysis-crash.ts:62` to `:85`
  (`panic:`,
  `fatal error:`,
  `goroutine ... [`,
  and Go signal lines).
  `tsrs` is a Rust binary:
  a Rust panic prints `thread ... panicked at ...` instead.
  Moving the linter backend without updating this detector would let a crashed
  `tsrs-lint` look like a clean run in the same way a Go panic used to.

### Declaration files

The shared TypeScript config sets `noEmit: true`,
`declaration: true`,
`isolatedDeclarations: true`,
`composite: true` and `skipLibCheck: true`
(`package/config/typescript/tsconfig.options.json:82`,
`:84`,
`:85`,
`:146` and `:158`).
Within this repository `tsc` only checks diagnostics;
`rolldown` writes the shipped declarations.
`tsrs` reports declaration emit and incremental builds as supported
(`docs/COMPATIBILITY.md:76` and `:78`).
The isolated-declaration emit fixture produced the same declarations and exit status as `tsc`.
No missing feature was found for this repository's current usage.

Limits that remain:

- The fixture was a two-file project,
  not declaration emit over every package.
  This repository never asks `tsc` to write declarations,
  so the comparison did not cover that path.
- `rolldown-plugin-dts` declares a peer dependency on `typescript`
  (`pnpm-workspace.yaml:595` to `:601`).
  The root catalog and `typescript` install may stay for it until that peer changes,
  as issue 6965 notes.

### The linter backend and its crash detection

`tsrs-lint` implements 62 of 62 pinned `tsgolint` rules (`docs/COMPATIBILITY.md:63`),
and `oxlint` 1.98.0 can use it in place of `oxlint-tsgolint`.
What this repository needs to change:

- Remove `oxlint-tsgolint` from `package.json:48` and from the catalog
  (`pnpm-workspace.yaml:159`) once the backend is tested.
- Point Oxlint at `tsrs-lint` and rerun the whole repository comparison in issue 6965,
  including the 62 rules' findings.
  I did not run that sweep.
- Update the Oxlint crash detector for Rust panics as described under the wrapper.
- Update the wrapper's documentation and any comments that call both analysis children Go programs
  (`package/monorepo-task/core-exec/README.md:914` and `oxlint-analysis-crash.ts:7`).
- The open lint issues #1067,
  #1379 and #1278 and the fast-preset TS5114 issue #1035
  are correctness risks to measure against this repository before cutover.
  The linter turns `--fast` on by default,
  unlike the compiler.

### The API the Oxlint plugins call

Counts over `package/oxlint-plugin` with `rg --files ... --glob '*.ts'`:

- 469 `.ts` files exist;
  137 import from `typescript` subpaths,
  127 of them outside `*.unit.test.ts`.
  Across all plugin `.ts` files,
  import statement occurrences are 101 from `typescript/sync`,
  99 from `typescript/ast`,
  70 from `typescript/ast/is`,
  6 from the root `typescript`,
  and 1 each from `typescript/ast/scanner` and `typescript/fs`.
- Non-test source files contain these receiver property accesses:
  146 `project.`,
  110 `type.`,
  64 `checker.`,
  61 `snapshot.`,
  17 `program.`,
  7 `api.`.
  Restricted to calls with an argument list:
  57 `checker.`,
  31 `type.`,
  4 `program.`,
  3 `snapshot.`,
  1 `api.`.
  There are 30 distinct called method names.

What `tsrs` provides for them:

- The `tsrs` package exports the matching subpaths `tsrs`,
  `tsrs/sync`,
  `tsrs/ast`,
  `tsrs/ast/is`,
  `tsrs/ast/scanner` and `tsrs/fs`.
  A scratch fixture importing the enum and helper values the plugins use compiled cleanly under both `tsc` and `tsrs`.
- Every method name the plugins call exists in `tsrs/dist/api/sync/api.d.ts` and `types.d.ts` at release `7.1.0-rc.5`.
- The protocol matrix marks all 14 checker methods used by the plugins as `partial`:
  `getTypeAtLocation`,
  `getTypeArguments`,
  `getSignaturesOfType`,
  `getResolvedSignature`,
  `getBaseConstraintOfType`,
  `typeToString`,
  `getTypeOfSymbolAtLocation`,
  `getSymbolAtLocation`,
  `getShorthandAssignmentValueSymbol`,
  `isArrayType`,
  `getPropertiesOfType`,
  `getIndexInfosOfType`,
  `isTypeAssignableTo` and `getNonNullableType`.
  The two program methods (`getSourceFile`,
  `getSourceFileNames`) and `api.createSnapshot` are marked `supported`.
  `checker.isTupleType`,
  the `type.*` methods and `snapshot.dispose` and
  `snapshot.getConfiguredProject` are client-side methods rather than protocol matrix rows.
- The plugin code also relies on private shapes:
  `assertTypeScriptSeven` reads the root `version` major (`typescript-sync-native-shutdown.ts:67` to `:81`);
  `nativeApiChild` walks `api.client.channel.child` and replaces `child.kill` with `SIGKILL`
  (`typescript-sync-native-shutdown.ts:97` to `:165`);
  `semantic-request-memo` wraps `api.client.apiRequest` (`semantic-request-memo.ts:455`).
  In `tsrs` rc.5 those properties exist in the installed JavaScript:
  `API` sets `this.client = new Client(...)` (`dist/api/sync/api.js:75`),
  `Client` sets `this.channel = channel` (`dist/api/sync/client.js:33`),
  `SyncRpcChannel` declares `child` (`dist/api/syncChannel.js:74` and `:145`),
  and `TransportClient` defines `apiRequest` (`dist/api/sync/transportClient.js:15`).
  These are still private details of the installed client,
  not promised by the public API.
- `SyncRpcChannel` reads `stdout._handle.fd` (`dist/api/syncChannel.js:150`),
  which is the cause of open issue #1381 on Bun.
  The repository's Node 26 runs it.
  `tsrs` requires Node 20.16 or later (`docs/NODE_API.md:80`).

What is still missing:

- Change the plugin imports and package dependencies from `typescript` subpaths to `tsrs` subpaths,
  then run both plugin suites
  (`test:unit`,
  `test:semantic-bridge-host`,
  `test:external-consumer-host`,
  `test:external-channel-workers` in `prefer-readonly-parameter-type`,
  and `test:unit` in `no-restricted-syntax`).
  I did not run those suites against `tsrs`.
- The plugin cache keys include the root `typescriptVersion` string
  (`semantic-request-memo.ts:17`,
  `effect-summary-cache-identity.ts:22`).
  Switching packages changes that string from `7.1.0-beta` to `7.1.0-rc.5`,
  which is correct for cache invalidation but changes stored keys.
- Whether `tsrs --api` avoids the #6268 panic is untested here.
  The recorded #6268 panic is in the Go `dirty.SyncMapEntry` cleanup path
  (`doc/troubleshooting/typescript-7-config-registry-nil-panic.md`),
  and tsrs documents that 15 malformed checker requests that panic pinned Go get error answers
  (`docs/COMPATIBILITY.md:90`),
  but that does not establish the same result for this config-cleanup panic.

### Other `tsc` and `typescript` users

Beyond the wrapper and plugins:

- `package/mutation-test/cli/src/container/tsgo-check.ts:107` to `:115` spawns
  `node /baked/node_modules/typescript/lib/tsc.js --noEmit --project .`
  and its README states the same path (`package/mutation-test/cli/README.md:72`).
- `package/ide/app` starts the TypeScript language server through
  `node_modules/typescript/bin/tsc --lsp --stdio` (`package/ide/app/README.md:938`)
  and copies store packages `typescript` and `@typescript/typescript-linux-x64`
  (`package/ide/app/bin/typescript-in-store.ts:20` and `:21`).
  Moving this path needs `tsrs --lsp -stdio` and store package names changed.
- `package/config/typescript/src/tsconfig-options.unit.test.ts:50` and the
  `package/pnpm-override` suites (`shim-node-domexception/index.unit.test.ts:57` and `:59`,
  `shim-readable-stream/index.unit.test.ts:129` and `:131`,
  `stub-throwing/index.unit.test.ts:50` and `:52`,
  `stub-silent/index.unit.test.ts:52` and `:54`) resolve `typescript/package.json` and `tsc`.
  These tests would need the `tsrs` package name or must keep `typescript` with a named reason.
- 118 `package.json` files under `package/` declare `typescript`.
  Issue 6965 asks that whatever still installs `typescript` be named with its reason.

## What was left out

- The whole-repository `tsrs-lint` versus `oxlint-tsgolint` finding,
  time and memory comparison from issue 6965 step 2 was not run.
  This page covers type checking on the twenty-package sample and reads the upstream linter and API sources.
- The two plugin packages' test suites were not run against `tsrs/sync` and `tsrs/ast`;
  that needs the source imports changed first,
  which this task does not do.
- The standalone #6268 reproduction was not run against `tsrs --api`.
- Declaration emit was checked on a small fixture,
  not over every package.
- The compiler `--fast` mode was not measured;
  the sample used default compiler mode,
  matching today's `tsc`.
- No Windows or macOS probe was run;
  they are out of scope for this repository's checks.
- No container check was run and no repository tool,
  lockfile or setting was changed.

## What I would do

I would move type checking first,
in one small change:
make `task-tsc` invoke `tsrs` and rename what names `tsc` or `tsgo`,
update `watch:lint:types` and the direct `tsc` tasks,
and keep `typescript` installed for the plugin API,
the IDE language server,
the mutation-test container and the `rolldown-plugin-dts` peer until their own changes land.
The twenty-package sample found no diagnostic difference and showed about a third of the CPU time
and about half the peak memory of `tsc`,
with lower wall time on every larger package.
I would leave the type-aware lint and plugin move for a second change:
first run the whole-repository `tsrs-lint` comparison,
run the plugin suites on `tsrs/sync` and `tsrs/ast`,
check #6268 on `tsrs --api`,
and add Rust panic recognition to the Oxlint wrapper's crash detector.
The owner's issue 6965 is a plan,
not a recorded decision to move everything at once.

What would change my mind:

- A real `tsrs` diagnostic difference on a package outside the sample,
  especially in `--fast` mode or on declaration or project-reference output.
- A reproduced #6268 panic or any crash on `tsrs --api`,
  including a Rust panic the wrapper misses.
- Plugin suite failures on the API methods the coverage matrix marks `partial`,
  or private `api.client.channel.child` shape changing in a future `tsrs` release.
- A whole-repository lint run where #1067,
  #1294,
  #1035,
  #1379 or #1278 changes findings in this repository.
- Pants timings showing that a faster compiler does not reduce first-run or sandbox time enough to matter,
  or that keeping the `.tsbuildinfo` deletion removes the tsrs cache benefit.

## The move landed, 2026-12-20T16:44:47-05:00

Status:
complete on this branch for issue 6965;
the measurements and recommendations above record the earlier rounds.

The remaining callers and names were swept:

- Every workspace package manifest under `package/` dropped its `typescript` declaration,
  as did the runtime dependencies of `package/config/oxlint` and `package/monorepo-task/pants-build`.
- `package/monorepo-task/core-exec`'s `lint.parse` task now resolves `tsrs/sync` and calls its `API`,
  so no repository task imports TypeScript's API.
- `package/mvm/cli` no longer treats `tsc` as a workspace tool,
  and `monochromatic.code-workspace` points VS Code at `node_modules/tsrs/tsdk`.
- Root `README.md`,
  `package/forbidden-strings/cli/README.md`,
  `package/config/typescript/README.md`,
  and the task comments name `tsrs` for current behaviour and keep `tsc` only in historical records.

`typescript` stays only as the optional peer of `rolldown-plugin-dts`:
root `package.json` declares it from the catalog at 7.1.2.
Upstream `rolldown-plugin-dts` main at 0.31.3 on 2026-12-20 still declares the optional `typescript` peer
(and adds a `tsrs` peer);
the catalog entry and root dependency can go when upstream drops that peer.
The real consumers kept are the pinned old release comparisons in `package/upstream-fork/deepmerge-ts.fuzz`
(surface probes and the mutation-test container) and that root peer pin.

`pnpm-lock.yaml` and `sandbox-deps.json` were regenerated;
`package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts` guards that a new caller
appears only where one of those real consumers is listed.

## One line for each issue

- Issue #6965:
  implemented on this branch with the sweep above;
  the issue was not posted to or closed.
