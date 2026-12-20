# `tsrs` Rust panic prints a thread line and ends a check with status 5

**Status:
unapproved and non-final.**
Written by the 2026-12-17 type-check migration run from its own runs and the
published source,
and verified again on `7.1.0` by the 2026-12-20 tsrs 7.1.0 run.
No other model vendor has reviewed it.

## Current state: verified on `tsrs` 7.1.0, 2026-12-20

`tsrs --version` on npm `tsrs@7.1.0` printed
`Version 7.1.2 (tsrs 7.1.0, microsoft/TypeScript@715a8bf8d11b)`.
The panic status is unchanged from `7.1.0-rc.5`:
`TSRS_CHECKER_ASSIGNMENT=bogus tsrs --noEmit -p tsconfig.json` printed the same `thread 'tsrs'` panic from
`crates/tsrs_compiler/src/checkerpool.rs:2242:9`
on standard error,
left standard output empty,
and exited with status 5.
`TSRS_CHECKER_ASSIGNMENT=go` and a run with the variable unset both exited 0;
a planted assignment error exited 2 with `a.ts(1,14): error TS2322: Type 'string' is not assignable to type 'number'.`
Running `tsrs --lsp -stdio` in a deleted working directory still printed the panic from
`crates/tsrs_cli/src/lsp.rs:43:21`
and exited 101.
A server started in an existing folder whose folder is then deleted under it keeps answering
from its open in-memory project (hover,
diagnostics,
`didChange`,
`didOpen` and watched-file notifications),
with no standard error and no exit (`platform::get_current_directory()` at startup is what reads the folder).
The IDE reports either unexpected end as a crash with the last standard-error lines
(`package/ide/app/README.md`,
"Why a feature is missing").
The source still passes `tsc::ExitStatus::NotImplemented as i32` to `signals::run_with_signals`
(`crates/tsrs_cli/src/main.rs:115`),
where `NotImplemented` is 5 (`crates/tsrs_execute/src/tsc/compile.rs:173`),
and `catch_unwind` substitutes that status (`crates/tsrs_cli/src/signals.rs:156-157`);
`--lsp` passes 101 and `--api` passes 1 (`crates/tsrs_cli/src/main.rs:104` and `:109`).

Through Oxlint,
the type-aware backend `tsrs-lint` (`tsrs --lint`) with
`TSRS_CHECKER_ASSIGNMENT=bogus` printed two Rust panic headers on standard error,
left standard output carrying only `Error running type-aware linter: "exit status: exit status: 1"`,
and made Oxlint exit 1:

```text

thread 'lint-program-0' (1705693) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:
unknown checker assignment "bogus" (locality, go, file:<path>, random:<seed>)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'tsrs-lint' (1705639) panicked at crates/tsrs_lint/src/engine.rs:472:5:
a scoped thread panicked
tsrs-lint panicked
```

With `RUST_BACKTRACE=1`,
`TSRS_CHECKER_ASSIGNMENT=bogus tsrs --noEmit -p tsconfig.json`
printed the same first header followed by `stack backtrace:` and
``note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.``,
and exited 5.

The record from 2026-12-17,
written on `7.1.0-rc.5`,
follows with its text unchanged.

## Symptom

`tsrs` 7.1.0-rc.5 on a type check with an invalid internal checker assignment prints a Rust panic on standard error,
nothing on standard output,
and exits with status 5 (not Rust's usual 101):

```text

thread 'tsrs' (2795519) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:
unknown checker assignment "bogus" (locality, go, file:<path>, random:<seed>)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

A language-server panic ends with status 101 instead:
running `tsrs --lsp -stdio` in a deleted working directory
printed `thread 'tsrs' ... panicked at crates/tsrs_cli/src/lsp.rs:43:21: No such file or directory (os error 2)` and
exited 101.

## Root cause

[`crates/tsrs_cli/src/main.rs:114-116`](https://github.com/oxc-project/tsrs/blob/8cccc0afe54cc4181678d31091ff628fa9c30d21/crates/tsrs_cli/src/main.rs#L114-L116) runs compiler commands through `signals::run_with_signals` with
`tsc::ExitStatus::NotImplemented as i32` as its panic status:

```rust
let status =
    signals::run_with_signals(512 << 20, tsc::ExitStatus::NotImplemented as i32, move |ctx| {
```

[`crates/tsrs_cli/src/signals.rs:156-157`](https://github.com/oxc-project/tsrs/blob/8cccc0afe54cc4181678d31091ff628fa9c30d21/crates/tsrs_cli/src/signals.rs#L156-L157) catches a panic from the command thread and substitutes that status:

```rust
let status = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&ctx)))
    .unwrap_or(panic_status);
```

[`crates/tsrs_execute/src/tsc/compile.rs:167-174`](https://github.com/oxc-project/tsrs/blob/8cccc0afe54cc4181678d31091ff628fa9c30d21/crates/tsrs_execute/src/tsc/compile.rs#L167-L174) maps `NotImplemented` to 5.
The same file's main function passes
101 for `--lsp` and 1 for `--api` in [`crates/tsrs_cli/src/main.rs:100-116`](https://github.com/oxc-project/tsrs/blob/8cccc0afe54cc4181678d31091ff628fa9c30d21/crates/tsrs_cli/src/main.rs#L100-L116).

The panic in the capture comes from [`crates/tsrs_compiler/src/checkerpool.rs:2241-2243`](https://github.com/oxc-project/tsrs/blob/8cccc0afe54cc4181678d31091ff628fa9c30d21/crates/tsrs_compiler/src/checkerpool.rs#L2241-L2243),
which panics when
`TSRS_CHECKER_ASSIGNMENT` holds a value outside `locality`,
`go`,
`random:<seed>` and `file:<path>`:

```rust
parse_checker_assignment(&name).unwrap_or_else(|| {
    panic!("unknown checker assignment {name:?} (locality, go, file:<path>, random:<seed>)")
})
```

## Verification

Version under test:
npm `tsrs@7.1.0-rc.5` (`tsrs --version` printed
`Version 7.1.1-rc (tsrs 7.1.0-rc.5, microsoft/TypeScript@752806420946)`).
Minimal project:
a `tsconfig.json` with `strict: true`,
`noEmit: true` and one clean `a.ts`.

Failing shape:

```sh
TSRS_CHECKER_ASSIGNMENT=bogus tsrs --noEmit -p tsconfig.json
# stderr: the panic block above; stdout empty; status 5
```

Working shapes:

```sh
TSRS_CHECKER_ASSIGNMENT=go tsrs --noEmit -p tsconfig.json
# status 0, no output
tsrs --noEmit -p tsconfig.json
# status 0 on the clean file, status 2 with TS2322 on a planted type error
tsrs --version
# status 0 and the version line
```

The build wrapper `task-tsrs` preserves the status of any failure whose output is not fully accounted for by
suppressed diagnostics,
so this panic stays a failure.
`package/monorepo-task/core-exec/src/tsrs-failure.unit.test.ts`
holds a stand-in compiler that prints this captured shape and exits 5;
the wrapper must exit 5 and forward the panic.

## Verified workarounds

No tsrs workaround is needed for the repository's wrapper:
`task-tsrs` already keeps a non-zero exit and prints
unfamiliar standard error.
A caller that wants a named option failure instead of a panic must validate the
assignment before invoking `tsrs`;
the documented values are the only ones `parse_checker_assignment` accepts.

## What does not work

- Treating a Rust panic as exit 101:
  the CLI catch converts a compiler-thread panic to 5,
  and only `--lsp` returns 101.
- Checking only for Go's `panic:` or `fatal error:` headers:
  Rust writes `thread '...' panicked at ...` and a
  line saying `note: run with RUST_BACKTRACE=1`.
- Reading an empty standard output as a clean check:
  the captured panic wrote nothing to standard output.

## Upstream filing decision

Nothing to file.
`TSRS_CHECKER_ASSIGNMENT` is an undocumented internal tuning variable,
the panic is its only
response to an invalid value,
and this run did not find a defect in the documented compiler interface.
No issue or
comment was posted.
