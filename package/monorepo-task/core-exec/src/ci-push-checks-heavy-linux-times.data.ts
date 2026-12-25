/**
 How long each check of the heavy Linux jobs takes on a GitHub-hosted runner, which says whether a job has grown past what
 the others need. A sharded check sizes its own legs from times like these; the heavy Linux jobs are split by hand, and
 `ci-push-checks-heavy-linux-times.unit.test.ts` holds each to the longest leg a sharded check aims for.

 Measured on 2026-12-25 in run 51739747663 of `push-checks.yml`, before the one heavy job was split. The wrapper's
 tests still hold the time of three builds side by side, which fails the limit on purpose until they are measured in
 their own job.

 A check's time is its Pants task, for a task of the fast-subset loop as the step's log times it, and for any other check
 the steps that exist for it alone. Each job's own setup is counted once, in
 {@link HEAVY_LINUX_SETUP_MILLISECONDS}.

 @module
 */

/**
 What a heavy Linux job spends before its first check: the checkout, the prerequisites, the toolchain and the tools.
 */
export const HEAVY_LINUX_SETUP_MILLISECONDS = 97_000;

/**
 Each check's time in milliseconds, by check id.
 */
export const HEAVY_LINUX_CHECK_MILLISECONDS: Readonly<Record<string, number>> = {
  'bash-poke-tui': 10_000,
  'build-forbidden-strings-cli': 193_000,
  'build-logger-core': 3_000,
  'build-monochromatic-lint': 372_000,
  'build-p-map': 3_000,
  'build-toml-edit-core': 4_000,
  'cargo-shadow-suite': 418_000,
  'git-policy-cli-fuzz': 151_000,
  'logger-fuzz': 45_000,
  'rust-cli-fy': 95_000,
  'rust-frozen-lockfile': 157_000,
  'toml-edit-fuzz': 155_000,
  'tsrs-filter': 6_000,
  'unit-forbidden-strings-cli': 151_000,
  'unit-git-policy-cli': 1_419_000,
  'unit-logger-core': 9_000,
  'unit-monochromatic-lint': 342_000,
  'unit-p-map': 7_000,
  'unit-toml-edit-core': 14_000,
};
