# Sidecar command check reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript sidecar entry points at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
Open:
the Rust bindings in Pants and the removal of the old TypeScript.

## Boundary

These fixtures freeze the command behavior of:

- `package/git-policy/cli/bin/native-sidecar-locks.ts`
- `package/git-policy/cli/bin/native-sidecar-compiles.ts`
- `package/git-policy/cli/bin/native-sidecar-compile-check.ts`
- the shared lock reading and Pants command naming in
  `package/git-policy/cli/bin/native-sidecar-lock-check.ts`,
  `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts` and
  `package/git-policy/cli/bin/native-verification-process.ts`

The fixtures cover the two entry points as processes,
their standard output,
standard error,
exit status,
and the Cargo working directories and argument arrays they run,
plus the compile refusal and problem functions of `native-sidecar-compile-check.ts`.

No real Cargo runs in these fixtures.
No registry is read,
no download is made and no lock file is written.
The stand-in Cargo program replays recorded exit status,
signal and output,
and records each invocation.

## Capture and stability

The capture used Node `v26.15.1`.
The same capture ran twice in separate disposable roots and the two outputs were
byte-identical.

The capture driver was a temporary file outside the repository and is not committed.
The committed corpus holds only inputs,
expected outputs and materialized fixture crate sources.

## Reproduction

Materialize one tree from `crates/<tree>/` under `<root>/package/git-policy/`,
copy each `*.fixture` file to the same name without `.fixture`,
and copy the TypeScript files named beside `sources` into
`<root>/package/git-policy/cli/bin/`.
Copy `package/git-policy/cli/package.json` into `<root>/package/git-policy/cli/`,
and link `<root>/package/git-policy/cli/node_modules` to the workspace package's
`node_modules`.

For a case with `"cargo": "standin"`,
place an executable `cargo` first on `PATH` that reads the case's `plan.json`,
writes the recorded status,
signal and output for the working directory's base name,
and writes `{ cwd, args }` to a record file under `SIDECAR_STANDIN_RECORD`.
For a case with `"cargo": "missing"`,
give `PATH` only an empty directory that holds no `cargo`.
Run the entry named by `program`:

```sh
# package/git-policy/cli.container-tests/fixtures/check-sidecar-programs/README.md
node <root>/package/git-policy/cli/bin/native-sidecar-locks.ts
node <root>/package/git-policy/cli/bin/native-sidecar-compiles.ts
```

Compare the entry's standard output,
standard error,
exit status and recorded invocations with the case's `expected` object.
Replay `compile-cases.json` by importing
`package/git-policy/cli/bin/native-sidecar-compile-check.ts`
from the repository root and calling the operation named in each case.

## Normalization limits

- The disposable fixture root path is replaced by `<fixture>` in stdout,
  stderr,
  invocation `cwd` and invocation arguments.
- For an uncaught entry point refusal,
  stderr keeps only the error's first line (`<name>: <message>`).
  The Node code frame,
  stack frames and version banner are omitted.
- Invocation records are keyed by the directory name Cargo ran in,
  so concurrent sidecar calls have no order.
- The Cargo refusal and progress text in a plan is a recorded stand-in outcome,
  not a capture from a real Cargo binary.

## Fixture groups

- `command-cases.json`:
  entry point process cases for both scripts,
  including stale and refused locks,
  refused subject locks,
  missing Cargo,
  compiling and broken sidecars,
  fallback refusal lines,
  silent status and signal refusals,
  and sidecar ordering.
- `compile-cases.json`:
  pure `compileRefusalLine` and `describeCompileProblem` cases,
  and stand-in `compileRefusal` and `sidecarCompileProblems` cases.
- `crates/`:
  sample manifests and Rust sources with the `.fixture` suffix.
  The sources include a compiling crate and a broken crate.

## Limitations

- The compile check's thirty minute timeout is not captured,
  because no case waits for the deadline.
- The TypeScript entry points leave an uncaught error as a Node crash.
  The Rust binaries print the same error line without the JavaScript stack.
- Hard lock errors from malformed metadata keep the TypeScript `SyntaxError` class in the
  existing `fixtures/sidecar-lock-checks` corpus;
  the Rust reader keeps its own parser message there.
