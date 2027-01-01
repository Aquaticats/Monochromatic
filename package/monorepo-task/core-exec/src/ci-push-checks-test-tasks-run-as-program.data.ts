/**
 The test tasks a job runs without naming them.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { TestTaskRunAsAProgram, } from './ci-push-checks-test-tasks-no-job-runs.ts';

//region The tasks a job runs as a program

/**
 The workflow that publishes the site.
 */
const SITE_PUBLISH = '.github/workflows/site-publish.yml';

/**
 The program of the drift checks of the quick job.
 */
const DRIFT_CHECKS_PROGRAM = 'package/monorepo-task/core-exec/src/ci-push-checks-drift-check-logic.ts';

/**
 Each task a job runs without naming it.
 */
export const TEST_TASKS_RUN_AS_A_PROGRAM: readonly TestTaskRunAsAProgram[] = [
  {
    task: '//:check.files',
    file: DRIFT_CHECKS_PROGRAM,
    text: 'name: \'committed-file-outputs\'',
  },
  {
    task: '//:chromapm.lock.check',
    file: DRIFT_CHECKS_PROGRAM,
    text: 'name: \'toolchain-plan-and-lock\'',
  },
  {
    task: '//package/async-prompt/cli:test.speed',
    file: '.github/workflows/async-prompt-speed.yml',
    text: '--test how_fast_a_prompt_is',
  },
  {
    task: '//package/browser-selector/desktop-app:test.speed',
    file: '.github/actions/release-rust-tests/action.yml',
    text: 'product-release-speed-tasks.ts',
  },
  {
    task: '//package/ssg/aquati.cat:publish.verify',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/publish/verify-task.ts',
  },
  {
    task: '//package/ssg/aquati.cat:test.sweep',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts',
  },
  {
    task: '//package/ssg/aquati.cat:test.sweep.control',
    file: SITE_PUBLISH,
    text: 'package/ssg/aquati.cat/sweep/run-the-control-of-the-sweep.ts',
  },
];

//endregion The tasks a job runs as a program
