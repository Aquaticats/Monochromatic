/**
 How long each check of the heavy Linux jobs takes on a GitHub-hosted runner, which says whether a job has grown past what
 the others need. A sharded check sizes its own legs from times like these; the heavy Linux jobs are split by hand, and
 `ci-push-checks-heavy-linux-times.unit.test.ts` holds each to ten minutes.

 Measured on 2026-12-26 in run 51982897923 of `push-checks.yml`, the first with the three jobs apart: the heavy Linux
 checks took 366 s, the linter release build 424 s, and the cargo-shadow suite 441 s. Earlier, in run 51761382025 of
 2026-12-25, the first with the earlier jobs apart, on a runner near the slow end, the linter's release build took 377 s,
 and the two jobs that then held the scanner's and the linter's tasks and the Git wrapper's took 1,069 s there and 648 to
 1,102 s in ten runs of main before. The wrapper fuzz sidecar's type check compiled with nothing restored. The setup is
 the longest of the jobs'.

 A check's time is its Pants task, for a task of the fast-subset loop as the step's log times it, and for any other check
 the steps that exist for it alone. Each job's own setup is counted once, in
 {@link HEAVY_LINUX_SETUP_MILLISECONDS}.

 Measured on 2026-12-30 in run 52862258670 of `push-checks.yml`,
 the `expensive-unit-tests` step ran in 93 s.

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
  'build-monochromatic-lint': 341_000,
  'build-p-map': 2_000,
  'build-toml-edit-core': 2_000,
  'cargo-shadow-suite': 333_000,
  'expensive-unit-tests': 93_000,
  'logger-fuzz': 44_000,
  'rust-frozen-lockfile': 45_000,
  'toml-edit-fuzz': 111_000,
  'unit-logger-core': 7_000,
  'unit-p-map': 5_000,
  'unit-toml-edit-core': 10_000,
};
