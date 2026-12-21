# Type-aware lint backends and the tsrs API on this repository

Status:
unapproved and non-final report,
written by a Pi run on 2026-12-17T13:04:42-05:00 at the owner's request.
It changes no code,
no setting,
no lock and no issue.
It follows the "What was left out" section of
[type checks and type-aware lint on tsrs](type-checks-and-type-aware-lint-on-tsrs.md).
No other model vendor has reviewed it.
Updated 2026-12-20 with the final sweep in the section "The move landed".

## Issue 6965 and owner words

The issue is open and has no comments.
I searched `doc/decision/`,
`doc/handover/questions-for-the-owner.md`
and `package/**/README.md`
for the issue numbers
`6965`,
`1067`,
`1035`,
`1278`,
`1379` and `6268`,
and for `tsrs`,
`type-aware lint`,
`oxlint-tsgolint`,
`tsgolint`,
`tsgo`,
`no-deprecated`,
`TS5114`,
`TS2589`,
`tanstack`,
`vue` and `defineComponent`.
No owner decision or hold on any of those issues was found.
The only mention of issue 6268 in those places is descriptive:
`package/pi-shared/subagent-driver/README.md:7967`
names the issue that tracks the semantic bridge.
The issue tracker was left untouched and nothing was posted upstream.

## Measurement setup

The clone was a scratch clone of this worktree at commit `874ea019286`
and was never installed into the worktree.
It had `.eslintignore` with the `**/uses` pattern,
the workspace dependencies installed offline,
and the JavaScript packages built with their own `build` tasks
before any lint run.
The one package whose build task was absent
(`package/test-fixture/oxlint-test-import`)
is ignored by the root Oxlint config and takes no part in the sweep.

`tsrs` v7.1.0-rc.5 was downloaded from npm into the scratch area and never
installed into the worktree or its locked tools;
its binary reported
`Version 7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`.
The baseline used `oxlint` 1.98.0,
`oxlint-tsgolint` 7.0.2009,
`typescript` 7.1.0-beta for the JavaScript plugins,
and Node 26.15.0.
Every non-trivial run was inside its own
`systemd-run --user --scope --slice=agent-work.slice`
with `CPUQuota=400%`,
`MemoryMax=12G`,
`TasksMax=1024` and `IOWeight=10`.

## Whole-repository lint comparison

Both backends were run through the repository's own wrapper entry
`package/monorepo-task/core-exec/dist/final/node/oxlint-wrapper.mjs`,
from the clone root,
with the repository's root `oxlint.config.ts`,
which enables `options.typeAware` and `options.typeCheck`.
The wrapper's `--ignore-pattern **/uses` and the clone's `.eslintignore` were in force.
`--format=json` was passed only to capture diagnostics;
the wrapper skips its default format injection for an explicit format.
`OXLINT_TSGOLINT_PATH` named the selected executable:
`node_modules/.bin/tsgolint` for the baseline and the scratch `tsrs-lint` for `tsrs`.

### Findings

Every completed run reported 64,368 diagnostics.
Comparing `code`,
`filename`,
first label line and column,
severity,
and the first line of `message` gives the same set in every run of both backends.
No finding appeared for one backend alone,
and every rule's total was equal.
The sweep's exit status was 1 on both backends because the root sweep reports
pre-existing findings across the repository;
standard error carried only the allowed `project-not-found` warnings,
with no crash line and no `Unexpected EOF` in either backend.

The only difference is in 18 diagnostics whose `message` has additional
related-information continuation lines under `tsrs`:
seven TS2345,
three TS2349,
three TS2322,
two TS2344,
and one each of TS6307,
TS2769 and TS7053.
The finding code,
file,
line,
column and primary message are the same in each pair.
`tsrs` is the right one about the wording:
on a small `string | undefined` argument fixture both `tsc` and `tsrs --noEmit --pretty false`
print the second line `Type 'undefined' is not assignable to type 'string'.`,
while `tsgolint` prints only the primary line.
The other seventeen differences are the same kind of standard TypeScript related
information,
for example `The file is in the program because:`,
`has no call signatures`,
the property that does not exist,
and the subtype line;
`tsgolint` drops those lines and `tsrs` keeps them.
No backend was wrong about a finding.

### Time, processor time and peak memory

All readings are from the run's cgroup `cpu.stat` and `memory.peak`;
wall time is from the Node runner around the wrapper plus Oxlint and its children.
Five runs completed after baseline run r1 was stopped by a 1800 s timeout
before it wrote a result;
that stopped run is retained as a failed measurement.

- `tsgolint`,
  run r2,
  partial persistent plugin cache:
  exit 1,
  wall 1194.8 s,
  CPU 715.7 s,
  peak 9,523,580,928 bytes (8.87 GiB).
- `tsrs`,
  run r1,
  full warm plugin cache:
  exit 1,
  wall 404.6 s,
  CPU 432.9 s,
  peak 8,759,631,872 bytes (8.16 GiB).
- `tsgolint`,
  run r3,
  full warm plugin cache:
  exit 1,
  wall 428.0 s,
  CPU 453.1 s,
  peak 8,439,435,264 bytes (7.86 GiB).
- `tsrs`,
  run r2,
  full warm plugin cache:
  exit 1,
  wall 320.8 s,
  CPU 402.1 s,
  peak 8,771,981,312 bytes (8.17 GiB).
- `tsgolint`,
  run r4,
  full warm plugin cache:
  exit 1,
  wall 396.3 s,
  CPU 448.9 s,
  peak 8,775,667,712 bytes (8.17 GiB).

The first stopped baseline run reached 1768.95 s CPU and 9,315,098,624 bytes
peak before the 1800 s timeout,
with 50 persistent cache project directories written;
the completed r2 used that partial cache,
and the full-cache runs used the completed warm cache.
That cache state difference,
not the linter backend,
explains r2's longer time.

With full warm cache,
the adjacent `tsgolint` then `tsrs` pair r3 then r2 gave
ratios 0.750 for wall time,
0.887 for CPU time and 1.039 for peak memory.
The reversed adjacency r2 then r4 gave
0.810,
0.896 and 0.9996;
the full-cache `tsrs` run r1 against r3 gave
0.945,
0.955 and 1.038.
The within-arm control spread was
1.080 for `tsgolint` wall and 1.009 for its CPU,
1.261 for `tsrs` wall and 1.077 for its CPU.
Peak memory was essentially the same,
with 7.86 to 8.17 GiB across the full-cache runs.
The peak memory is dominated by the two Go TypeScript API servers and Oxlint itself;
the backend replacement does not show the twice-memory regression of
oxc-project/oxc#29152 here,
nor a large memory win.
The CPU ratio favored `tsrs-lint` in every full-cache comparison (0.887 to 0.955),
with about one tenth saved in the adjacent pair.

## Risks named by the planning page

### Issue #1067

This repository does not meet it today.
No package manifest or workspace file depends on `@tanstack`,
and no source file names `createFormHook` or `useAppForm`;
the only `TanStack` text in the tree is
`doc/planning/type-checks-and-type-aware-lint-on-tsrs.md`.
Neither linter run reported TS2589 or TS5114,
and neither backend reported any unique `typescript(no-unsafe-*)` finding.
The trigger file described by the issue does not exist here.

### Issue #1035

This repository does not meet it today.
The whole-repository `tsrs-lint` runs,
which enable the fast preset by default,
reported no TS5114 and gave the same findings across both `tsrs` runs.
The issue's own fixture does reproduce the compiler defect on this release:
`tsrs --fast` reported
`error TS5114: Instantiations of type 'Unbox' appear infinitely circular.`
in five of five runs,
while `tsrs --fast false` and
`TSRS_CHECKER_ASSIGNMENT=go tsrs --fast` both exited 0.
The repository has no finite recursive instantiation of that shape in its linted tree.

### Issue #1278

This repository does not meet it today.
The issue's reproduction,
run in scratch with `typescript/no-deprecated` enabled,
gave two `typescript(no-deprecated)` errors under `tsrs-lint`
and none under `tsgolint`,
confirming the regression exists in this release.
The whole-repository runs reported no `typescript(no-deprecated)` finding from either backend.
The repository's only `@deprecated` text is two tag-name string literals
and one JSDoc comment in
`package/agent-harness-shared/model-selection/src/budget-selection.ts`;
no package source declares a deprecated member that could be reached through generic inference.

### Issue #1379

This repository does not meet it today.
No package manifest in the repository depends on `vue`,
no source file calls `defineComponent`,
and the tree has no `.vue` file;
the base config's `jsxImportSource` setting is not used by any file.
Neither whole-repository run reported `typescript(no-deprecated)`.

## Plugin suites on tsrs subpaths

The two plugins are
`package/oxlint-plugin/prefer-readonly-parameter-type`
and `package/oxlint-plugin/no-restricted-syntax`.
In the scratch clone,
137 source and test files had 278 import specifiers changed:
101 from `typescript/sync`,
99 from `typescript/ast`,
70 from `typescript/ast/is`,
6 from the root `typescript`,
one from `typescript/ast/scanner` and
one from `typescript/fs`,
all moved to the matching `tsrs` subpaths.
The clone has `node_modules/tsrs` and `node_modules/.bin/tsrs` pointing at
the downloaded package.

### Import change alone

Both packages still built with rolldown,
but `tsrs` was bundled instead of staying external because the package manifests
still declared only `typescript`.
The built `prefer-readonly-parameter-type` bundle grew from 370,844 bytes
to 925,587 bytes,
and `no-restricted-syntax` from 182,179 to 737,510 bytes,
because the `tsrs` JavaScript client was inlined.
At test time the bundled `tsrs` launcher resolved its package manifest relative to
its own bundled module path and threw:
`ENOENT: no such file or directory, open '<package>/dist/final/package.json'`.
Both `test:unit` suites failed:
`no-restricted-syntax` failed across its spread rule,
bridge start and bridge failure suites,
and `prefer-readonly-parameter-type` failed its bridge-backed tests,
with `SemanticBridgeError: TypeScript 7.1.0-rc.5 synchronous API failed to start`
wrapped around that missing manifest.
The package dependency must move with the imports.

### After moving the dependency and the external consumer fixture

Changing both package manifests from `"typescript": "catalog:"` to `"tsrs": "catalog:"`
made rolldown externalize `tsrs`;
the bundles returned to their usual size
(370,490 bytes and 181,825 bytes).
`//package/oxlint-plugin/no-restricted-syntax:test:unit` then passed completely.
`//package/oxlint-plugin/prefer-readonly-parameter-type:test:semantic-bridge-host`
and `test:external-channel-workers` passed,
and `test:unit` passed every suite except `external-consumer.unit.test.ts`.

That external consumer test has its own staging fixture:
it wrote a mock catalog with the key `'typescript'`
and asserted that the installed manifest contains `"typescript"`.
With the package manifest asking for `tsrs: catalog:`,
`pnpm pack` in the staging fixture failed with
`ERR_PNPM_CATALOG_ENTRY_NOT_FOUND_FOR_SPEC`
and `No catalog entry 'tsrs' was found for catalog 'default'.`
Changing that fixture's catalog key and manifest assertion to `tsrs`
made `test:external-consumer-host` and the full `test:unit` suite pass.
The test suites exercised `tsrs/sync`,
`tsrs/ast`,
`tsrs/ast/is`,
`tsrs/ast/scanner` and `tsrs/fs`
through the partial checker methods listed by
`doc/planning/type-checks-and-type-aware-lint-on-tsrs.md`
without an unsupported-method error or a failed assertion.
Both packages' `lint:types` tasks also passed after the change.

## Issue 6268 against the tsrs API server

The standalone harness in
[the nil-panic troubleshooting page](../../troubleshooting/typescript-7-config-registry-nil-panic.md)
was run with `tsrs/sync` in place of `typescript/sync`,
against the payloads that panic the TypeScript 7.1.0-beta server.
The panicking layouts were:
`{"files":[]}` in the nearest tsconfig with an opened `./x.ts`,
and a `composite: true` tsconfig with an opened `./x.ts` outside its `include`.
A clean layout with `{"include":["src"]}` and an opened `./src/a.ts` was the control.

With `typescript/sync` both panicking layouts printed the Go panic frames
(`syncmap.go:128`,
`addr=0x8`) and failed with
`Unexpected EOF while reading from child process`,
while the clean layout printed `snapshot created` and exited 0.
With `tsrs/sync` all three layouts,
including the composite one,
printed `snapshot created` and exited 0.
No panic and no dead-channel error appeared from `tsrs --api`.
Issue 6268 was not met on the tsrs server by the reproductions known on this repository.

## One line for each issue

- Issue #6965:
  open with no comments;
  no owner decision or hold on its subject was found in `doc/decision/`,
  `doc/handover/questions-for-the-owner.md` or package READMEs,
  and the issue was left untouched;
  this page answers its step 2 and 3 and the #6268 question,
  and its measurement supports moving the linter backend and both plugins.
- Issue #1067:
  not met here;
  no TanStack Form dependency or use,
  no TS2589 or TS5114 finding,
  and no extra `no-unsafe-*` finding on either backend.
- Issue #1035:
  not met here;
  the compiler's fast mode reproduces TS5114 on the issue fixture in five of five runs,
  while the whole-repository `tsrs-lint` runs report none and match `tsgolint`.
- Issue #1278:
  not met here;
  the issue reproduction gives two `no-deprecated` errors on `tsrs-lint` and none on `tsgolint`,
  and neither whole-repository run reports a `no-deprecated` finding.
- Issue #1379:
  not met here;
  the repository has no `vue` dependency,
  no `defineComponent` call and no `.vue` file.
- Issue #6268:
  not met on `tsrs --api`;
  both layouts that panic the TypeScript 7.1.0-beta server and the clean layout
  returned `snapshot created` with exit 0 on `tsrs/sync`.

## Step three on `tsrs` 7.1.0, 2026-12-20T11:32:57-05:00

Status:
unapproved and non-final,
recorded by the round that switched type-aware lint to `tsrs-lint`.
The owner's decision of 2026-12-19 started the rest of the move stable first and each step on its own.
This section records what differs from the measurements on `7.1.0-rc.5` above.
The installed `tsrs` 7.1.0 reports
`Version 7.1.2 (tsrs 7.1.0, microsoft/TypeScript@715a8bf8d11b)`,
while the release candidate reported
`Version 7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`.
The two plugin packages already run on the tsrs API and the workspace `typescript` pin is 7.1.2,
so this step only removes `oxlint-tsgolint` from the root manifest,
catalog and lock,
points `task-oxlint` at `tsrs-lint`,
and recognizes Rust panic reports from the two Rust analysis children.

The package comparison ran every one of the 207 packages whose `BUILD` declares `lint:oxlint`,
with `OXLINT_TSGOLINT_PATH` naming `tsgolint` before and `tsrs-lint` after.
Both arms exited the same way on every package and reported the same 6 diagnostics in 3 packages;
no package turned red because of the backend and no diagnostic differed in code,
file,
location,
severity,
message or related information.
The 3 diagnostics in `package/monorepo-task/core-exec` were two style warnings in the new detector
and one in its fixture,
present under both backends;
fixing them left both backends at zero there.
The remaining 4 diagnostics were one pre-existing stylistic warning in `package/git-policy/cli`
and two pre-existing stylistic warnings in `package/oxlint-plugin/test-import`,
unchanged by the switch.
A planted type-aware finding,
`export const plantedTypeAwareFinding: string = 42;` in
`package/async-time/core/src/wait.ts`,
failed `//package/async-time/core:lint.oxlint` with
`typescript(TS2322)` under `tsrs-lint`,
and passed again once removed.

The timing round ran three packages of different size,
four interleaved rounds each,
with the before arm as the control.
The ratio is after divided by before,
and absolute times are context:

- `package/async-time/core` (small):
  wall 0.757 to 1.507 s before and 0.857 to 1.114 s after,
  ratio 0.569 to 1.153;
  CPU 1.301 to 2.009 s before and 1.311 to 2.236 s after,
  ratio 0.658 to 1.550.
- `package/logger/core` (medium):
  wall 1.419 to 2.737 s before and 1.424 to 2.419 s after,
  ratio 0.808 to 1.004;
  CPU 2.620 to 3.387 s before and 2.372 to 2.735 s after,
  ratio 0.762 to 0.905.
- `package/pi-shared/subagent-driver` (large):
  wall 8.903 to 12.247 s before and 7.985 to 10.506 s after,
  ratio 0.858 to 0.956;
  CPU 14.204 to 16.645 s before and 10.898 to 13.025 s after,
  ratio 0.767 to 0.795.

A provoked Rust panic of `tsrs-lint` through `task-oxlint` was reported as `UnjudgedAnalysisError`
with the captured panic header;
the detector's Rust shape and capture are in
[`doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md`](../troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md).

## What I would do

Nothing observed speaks against moving the type-aware lint backend and the plugin
API today;
the remaining cautions are upstream prerelease status and the narrow whole-tree
lifetime of the #1035 and #1278 defects that this repository does not trigger.
I would move it in this order:

1.  Move both plugins' imports and their `typescript` dependency to `tsrs`,
    update the external-consumer fixture's catalog key and manifest assertion,
    and run `test:unit`,
    `test:semantic-bridge-host`,
    `test:external-consumer-host`,
    `test:external-channel-workers` and `lint:types` for both packages.
2.  Add the chosen `tsrs` release to the catalog and lockfile,
    point the Oxlint wrapper and config at `tsrs-lint`,
    remove `oxlint-tsgolint` from the root manifest and catalog,
    and add Rust panic recognition to the wrapper's crash detector
    because its current detector recognizes only Go panic and goroutine lines.
3.  Rerun the same whole-repository comparison and a cold-cache round
    after the backend change,
    then move the compiler wrapper,
    `watch:lint:types`,
    direct `tsc` tasks,
    the mutation-test container and the IDE language server path
    as listed in issue 6965 and
    `doc/planning/type-checks-and-type-aware-lint-on-tsrs.md`,
    keeping `typescript` only where a peer or a named test still requires it.

What would change this order:
a trigger of #1035 or #1278 appearing in repository code after a future edit,
a `tsrs --api` panic on a new layout,
or a `tsrs` stable release replacing the current prerelease.

## The move landed, 2026-12-20T16:44:47-05:00

Status:
complete on this branch for issue 6965;
the steps in "What I would do" and the measurements above record the earlier plan rounds.

Both Oxlint plugins run on the `tsrs` API,
the linter backend is `tsrs-lint`,
and the compiler wrapper,
direct type check tasks,
mutation-test container and IDE language server use `tsrs`.
The closing sweep removed `typescript` from every workspace package manifest,
from the runtime dependencies of `package/config/oxlint` and `package/monorepo-task/pants-build`,
from the `tsc` tool word in `package/mvm/cli`,
and from the VS Code workspace SDK path.
The `lint.parse` task in `package/monorepo-task/core-exec` now imports `tsrs/sync`.

`typescript` stays only as the optional peer of `rolldown-plugin-dts`:
root `package.json` installs the catalog pin 7.1.2,
and upstream `rolldown-plugin-dts` main at 0.31.3
still declares that optional peer beside its `tsrs` peer on 2026-12-20.
When upstream drops the `typescript` peer,
the catalog entry and root dependency can go.
Pinned old TypeScript releases stay in `package/upstream-fork/deepmerge-ts.fuzz` for its surface probes and mutation image.

A repository guard in `package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts`
fails when a new caller of TypeScript's own compiler appears outside those named real consumers.
