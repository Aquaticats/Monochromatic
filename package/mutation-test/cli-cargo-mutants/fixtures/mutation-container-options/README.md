# Mutation container options reference fixtures

## Boundary and revision

These fixtures capture the TypeScript behavior of the shared mutation engine container option helpers for issue 6360.
The captured source revision is `f87292823fbc2cbcbb2b0bcd235f6ab8b445d324` at 2026-12-22T02:56:34Z.
`manifest.json` records each captured source file and each fixture file with its SHA-256 digest and size.
The capture used Node `v26.15.1`.

The boundary covers these sources:

- `package/mutation-test/cli-cargo-mutants/src/container-limits.ts`.
- `package/mutation-test/cli-cargo-mutants/src/container-user.ts`.
- `package/mutation-test/cli-cargo-mutants/src/systemd-run-arguments.ts`.
- `package/mutation-test/cli-cargo-mutants/src/task-arguments.ts`.
- The relevant values of `package/mutation-test/cli-cargo-mutants/src/constants.ts`.
- The shared limits that `container-limits.ts` re-exports and calls in
  `package/container-limit/core/src/index.ts`.
- The disk-weight option and cgroup probe modules of `package/container-limit/core/src`.

## Fixture groups

- `limits.json`:
  defaults,
  `memoryBytes`,
  `cpuQuotaMicroseconds`,
  `parallelJobs`,
  `memoryArguments`,
  `buildLimitArguments`,
  `runLimitArguments`,
  `containerLimitArguments`,
  `diskWeightArguments`,
  and `parseContainerLimitOptions` accepted and rejected cases.
- `user.json`:
  `keepIdArguments` numeric,
  empty,
  whitespace,
  named and extra-part cases.
- `systemd_run.json`:
  `buildSystemdRunArguments` inputs and output arrays,
  including the `$` expansion forms and constants.
- `task_arguments.json`:
  `buildTaskArguments` inputs and output arrays,
  plus the recorded `parseTimeoutAndExamine` cross-check output.
- `disk_weight.json`:
  cgroup tree file maps,
  `diskWeightSupportOf` outcomes,
  `diskWeightArguments` and `containerLimitArguments` outputs,
  and the exact standard error note.

## Normalizations

- Wrapper calls that cannot inject cgroup options
  (`runLimitArguments`,
  zero-argument `diskWeightArguments`,
  and `containerLimitArguments` without options)
  ran with `CONTAINER_LIMIT_DISK_WEIGHT=off`.
- Explicit cgroup cases pass an environment map and a control group root.
- A `null` cgroup fixture names a missing root directory.
- Cgroup trees are recorded as relative path to content maps.
- The capture materialized each tree under a disposable scratch directory.
- Outcomes hold no temporary paths,
  host cgroup paths or machine identifiers.
- Rejection outcomes record only the error name and exact message.
- The task parser cross-check is captured from `parseTimeoutAndExamine` at the same revision.

## Limitations and gaps

- Host cgroup calls without an injected root were not recorded as stable oracles.
- The TypeScript capture generator is not committed.
- `parseContainerLimitOptions` values beyond the captured integer range were not probed.
- No container,
  podman command,
  systemd unit,
  network request or campaign was started.

## Reproduction

Run the TypeScript capture from a disposable scratch directory at the source revision.
Import the named source files with Node's TypeScript type stripping,
materialize each recorded cgroup tree from `disk_weight.json`,
and run every recorded input through the matching TypeScript function.
Compare the generated JSON files byte for byte with these files,
including the exact rejection messages and standard error notes.
Running the capture twice into separate output folders produces identical bytes and SHA-256 digests.
