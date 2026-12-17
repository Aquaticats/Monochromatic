# Type-aware lint backends and the tsrs API on this repository

Status:
unapproved and non-final report,
written by a Pi run on 2026-12-17,
in progress:
whole-repository lint comparison,
plugin suites on `tsrs` subpaths,
and the issue lines are being measured.
This task changes no code,
no setting,
no lock and no issue.
It follows the "What was left out" section of
[type checks and type-aware lint on tsrs](type-checks-and-type-aware-lint-on-tsrs.md).
No other model vendor has reviewed it.

## Measurement setup

The clone is a scratch clone of this worktree at commit `874ea019286`.
It has `.eslintignore` with `**/uses`,
the repository's dependencies installed offline,
and the JavaScript packages built with their own `build` tasks.
`tsrs` v7.1.0-rc.5 was downloaded from npm into scratch and never installed into
the worktree or its locked tools;
its binary reported
`Version 7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`.
The baseline uses `oxlint` 1.98.0 and `oxlint-tsgolint` 7.0.2009,
with `typescript` 7.1.0-beta for the JavaScript plugins.

## Whole-repository lint comparison

In progress.

## Risks named by the planning page

In progress.

## Plugin suites on tsrs subpaths

In progress.

## Issue 6268 against the tsrs API server

The standalone harness in
[troubleshooting the TypeScript 7 config registry nil panic](../../troubleshooting/typescript-7-config-registry-nil-panic.md)
was run with `tsrs/sync` in place of `typescript/sync`.
Both layouts that panic the TypeScript 7.1.0-beta server
(`{"files":[]}` with an opened `./x.ts`,
and the `composite: true` tsconfig that excludes `./x.ts`)
printed `snapshot created` and exited 0 against `tsrs`,
as did the clean layout.
The same harness with `typescript/sync` reproduced the panic on both panicking layouts,
with the same `syncmap.go:128` frame and `addr=0x8`,
so the control shows the harness can report both answers.
No panic and no `Unexpected EOF while reading from child process` appeared on `tsrs`.
The whole-repository lint with the plugins still moves to `tsrs/sync` only after the plugin import change.

## One line for each issue

In progress.
