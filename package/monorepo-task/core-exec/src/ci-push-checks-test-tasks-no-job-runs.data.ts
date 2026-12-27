/**
 The test, lint and inspection tasks no job runs, one group for each thing that keeps tasks out, and the test tasks a job
 runs without naming them.

 The quick job fails for a task that no job runs and no group names, for a member of a group that a job runs or that names
 no task any more, and for a program entry whose text is gone. The package tests job runs every test, check and verify
 task of a package that does no work with Cargo, that no group names and that the container tests job does not run, so
 this file is where one is left out. A crate test task that the Rust tests check leaves out by name stands in
 `ci-push-checks-rust-tests-exemptions.data.ts` with its reason, and counts as listed.

 A member is a Pants address or a glob over addresses: `*` stands for any characters but `/`, and `{a,b}` for either.
 A group whose reason is that no job runs its members yet keeps a `needs` entry for each member saying what it would
 need to run in a job.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { TEST_TASKS_NO_JOB_RUNS_GROUPS, } from './ci-push-checks-test-tasks-no-job-runs-groups.data.ts';
import { TEST_TASKS_NO_JOB_RUNS_LINT_AND_INSPECT, } from './ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts';
import type { TestTasksNoJobRuns, } from './ci-push-checks-test-tasks-no-job-runs.ts';

export { TEST_TASKS_RUN_AS_A_PROGRAM, } from './ci-push-checks-test-tasks-run-as-program.data.ts';

//region The tasks no job runs

/**
 The groups.
 */
export const TEST_TASKS_NO_JOB_RUNS: readonly TestTasksNoJobRuns[] = [
  ...TEST_TASKS_NO_JOB_RUNS_GROUPS,
  ...TEST_TASKS_NO_JOB_RUNS_LINT_AND_INSPECT,
];

//endregion The tasks no job runs
