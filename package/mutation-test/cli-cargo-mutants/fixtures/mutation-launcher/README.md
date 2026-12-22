# Captured TypeScript behavior of the parallel mutation launcher CLI

These fixtures hold the reference behavior of
`package/mutation-test/cli-cargo-mutants/bin/mutation-parallel.ts`
before its Rust port.
The Rust test executable and library replay the captured launch and refusal rows
with inert stand-ins and native test helpers.

Unapproved and non-final:
the capture ran twice with byte-equal output,
the Rust replay reads these rows without starting real units,
images or Podman,
and no owner acceptance is recorded.

## Source commit

The capture ran at
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`
(`2026-12-22T05:53:21-05:00`).

The captured modules are
`bin/mutation-parallel.ts`,
`src/options.ts`,
`src/plan.ts`,
`src/unit-images.ts`,
`src/launch-units.ts`,
`src/start-units.ts`,
`src/launcher-main.ts`,
`src/unit-environment.ts`,
`src/names.ts`,
`src/task-arguments.ts`,
`src/shell-body.ts`,
`src/systemd-run-arguments.ts`,
`src/report.ts`,
`src/error.ts`,
`src/constants.ts`,
`src/validate.ts` and
`src/campaign-files.ts`.
Those files were last changed before the capture commit.

## Files

- `launcher-cli.json`:
  the real `bin/mutation-parallel.ts` entry point with inert stand-in programs on `PATH`.
  Rows cover a successful two-unit launch,
  environment fallbacks and extra `--setenv` entries,
  existing log and temporary directories,
  `--from-tag` tagging and a moved tag line,
  a refused unit start,
  a unit start interrupted by `SIGTERM`,
  a missing image tag refusal,
  a Podman tag failure refusal,
  a wrong tag landing refusal,
  log and temporary directory creation failures,
  a parent that is not a directory,
  and the launcher itself interrupted by `SIGTERM` while a stand-in unit start sleeps.
  Each row records the process exit code or signal,
  normalized standard output and standard error,
  the requested path kinds,
  Podman calls,
  systemd-run calls,
  the final fake image registry,
  and whether the sleeping stand-in child survived the launcher's signal.
- `launcher-refusals.json`:
  every rejected option row of
  `fixtures/mutation-arguments/options.json`,
  plus a duplicate unit name plan refusal and a tag template without `{index}`.
  Each row records the input arguments and environment,
  the rejection kind,
  the status,
  the normalized standard error or parser error line,
  the requested path kinds,
  and the empty Podman and systemd-run call lists.

## Reproduction steps

The capture driver ran outside the repository with Node `v26.15.1`
and invoked the launcher with `node bin/mutation-parallel.ts`.
It wrote stand-in `podman` and `systemd-run` Node programs into each disposable
case root under `$HOME/temp/agent`,
used a fixed environment with `PATH` starting at the case stand-in folder,
and wrote standard output and standard error to files so output written before a signal is kept.
It wrote the same rows twice into two separate output folders,
and `diff -rq` compared the folders byte for byte.
Both runs produced identical files.
The driver was not committed,
because the recorded rows and outcomes are the durable oracle.

## Normalization limits

No real system manager,
systemd unit,
Podman,
cargo-mutants campaign,
container or host service ran.
The stand-ins only recorded calls,
read or updated a JSON image registry in the case folder,
and answered with fixed statuses and text.

- The disposable case root path is replaced by `<root>` in every recorded string.
- Environment objects are recorded with sorted keys,
  and the Rust replay compares them as maps without depending on key order.
- Podman calls stay in call order because image preparation runs sequentially.
- systemd-run calls are read from one file per unit and sorted by unit name
  because units start together and call order is not defined.
- The two unexpected directory creation rows keep the first `Error:` line
  and a boolean saying whether Node printed a stack frame.
  The Rust binary prints its unexpected error on the first line without JavaScript stack frames.
- Parser refusal rows keep only the first `TypeError` line and its Node code,
  without the Node preamble,
  stack frames or version banner.
  The Rust binary uses `clap` and reports a parser error as `TypeError: ...`,
  so its wording differs as recorded for `fixtures/mutation-arguments/README.md`.
- The launcher interruption row records the process ending by `SIGTERM`,
  the output already written,
  the recorded stand-in call,
  the created directories,
  and that the sleeping stand-in child was still running just after the launcher ended.
  The stand-in then exits on its own;
  no signal is sent to that child.
  No clocks or durations are recorded.
- The stand-in call environments include only the fixed launcher environment,
  the inspection replacement environment and the case root replacement.
