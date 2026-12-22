# Captured TypeScript behavior of the shared mutation arguments

These fixtures hold the reference behavior of the pure argument helpers in
`package/mutation-test/cli-cargo-mutants/src` before the Rust port.

## Source commit

The capture ran on the TypeScript sources at
`ce365d5d720bc7de3d96568c809fa2a108bbd734`
(`2026-12-21T21:55:39-05:00`) of `package/mutation-test/cli-cargo-mutants`:
`options.ts`,
`validate.ts`,
`names.ts`,
`task-arguments.ts`,
`launcher-usage.ts` and
`campaign-options.ts`.

## Files

- `options.json`:
  calls of `parseLauncherOptions` with the input arguments,
  environment,
  home,
  package directory,
  fixed working directory and outcome.
- `validate.ts` cases live in `validate.json` for every exported validator.
- `names.json`:
  calls of `stemOf`,
  `buildUnitName`,
  `buildLogBase` and
  `buildImageTag`.
- `task-arguments.json`:
  calls of `buildTaskArguments`.
- `campaign-options.json`:
  calls of `examinePatternOf`,
  `passesOf`,
  `parseTimeoutAndExamine`,
  `parseFileScopes` and
  `baselineSkipArguments`.
- `launcher-usage.json`:
  the exact usage text exported by `launcher-usage.ts`.

Every row records an `id`,
its inputs and its `expected` outcome.
A successful call records `{"ok":true,"value":...}`.
A rejected call records `{"ok":false,"kind":...,"name":...,"message":...}`.

## Reproduction steps

The capture driver ran outside the repository with Node v26.15.1,
using `node --experimental-strip-types` to import the package's TypeScript sources.
It evaluated each row's inputs through the named exported function and serialized the outcomes with
`JSON.stringify(data, null, 2)` plus a trailing newline.
The driver wrote the same rows twice into two separate folders,
and `diff -rq` compared the folders byte for byte.
Both runs produced identical files.
The driver was not committed,
because the recorded rows and outcomes are the durable oracle.

`parseLauncherOptions` calls Node's `path.resolve`,
which reads the process working directory.
The capture changed the process working directory to `/` for every options row,
recorded that directory as `workingDirectory`,
and restored it afterwards.
The Rust entry point takes the working directory as an explicit input so no test changes process state.

## Normalization limits

No clocks,
random values,
host names or temporary paths enter these helpers.
All inputs and expected values are fixed literals.
The only recorded field not compared byte for byte by the Rust tests is a parser rejection message:
Node's `parseArgs` throws `TypeError` with its own wording,
while the Rust port uses `clap`.
For a `parser_error` row the Rust tests check that the call is rejected as a parser error,
and keep the emitted input and error kind;
for every `tooling_error` row the Rust tests compare the tool name and exact message bytes.
The capture also records the original TypeScript `TypeError` message for reference.

Path strings are compared as the Node POSIX results with the working directory fixed at `/`.
No other normalization is applied.
