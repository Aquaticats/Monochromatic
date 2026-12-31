/**
 How long each check of the heavy Linux jobs takes on a GitHub-hosted runner, which says whether a job has grown past what
 the others need. A sharded check sizes its own legs from times like these; the heavy Linux jobs are split by hand, and
 `ci-push-checks-heavy-linux-times.unit.test.ts` holds each to ten minutes.

 Measured on 2026-12-26 in run 51982897923 of `push-checks.yml`, the first with the jobs apart: the heavy Linux checks
 took 366 s and the cargo-shadow suite 441 s. The setup is the longest of the jobs'.

 A check's time is its Pants task, for a task of the fast-subset loop as the step's log times it, and for any other check
 the steps that exist for it alone. Each job's own setup is counted once, in
 {@link HEAVY_LINUX_SETUP_MILLISECONDS}.

 Measured on 2026-12-30 in run 52862258670 of `push-checks.yml`,
 the `expensive-unit-tests` step ran in 93 s.

 Measured on 2026-12-31 in run 53041201515, the first whose cargo-shadow tests were not compiled for release: the steps of
 the cargo-shadow suite took 143 s, where they took 333 s before.

 @module
 */

/**
 What a heavy Linux job spends before its first check: the checkout, the prerequisites, the toolchain and the tools.
 */
export const HEAVY_LINUX_SETUP_MILLISECONDS = 107_000;

/**
 The longest a heavy Linux job may take: ten minutes, the limit the owner set on 2026-12-26 so no heavy job outlasts the
 checks beside it.
 */
export const HEAVY_LINUX_JOB_TARGET_MILLISECONDS = 600_000;

/**
 Each check's time in milliseconds, by check id.
 */
export const HEAVY_LINUX_CHECK_MILLISECONDS: Readonly<Record<string, number>> = {
  'build-logger-core': 2_000,
  'build-p-map': 2_000,
  'build-toml-edit-core': 2_000,
  'cargo-shadow-suite': 143_000,
  'expensive-unit-tests': 93_000,
  'logger-fuzz': 44_000,
  'rust-frozen-lockfile': 45_000,
  'toml-edit-fuzz': 111_000,
  'unit-logger-core': 7_000,
  'unit-p-map': 5_000,
  'unit-toml-edit-core': 10_000,
};
