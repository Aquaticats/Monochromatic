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
 The steps with which a job of an app's release tests the crates the app is built from.
 */
const APP_RELEASE_TESTS = '.github/actions/release-rust-tests/action.yml';

/**
 The step that reads the speed tasks of every crate an app is built from out of their `BUILD` files and runs them, so no
 workflow names one of them.
 */
const SPEED_TASKS_OF_AN_APP = 'package/monorepo-task/core-exec/src/product-release-speed-tasks.ts';

/**
 The workflow that publishes a crate.
 */
const CRATE_RELEASE = '.github/workflows/cargo-publish.yml';

/**
 The step that runs the speed tasks of the crate being released, so the workflow names none of them.
 */
const SPEED_TASKS_OF_A_CRATE = 'package/monorepo-task/core-exec/src/crate-publish-speed-step.ts';

/**
 The steps with which a release itself looks for the speed tasks of its crates. An entry that names one of them says that
 such a step runs the task, so to these steps it is no reason to leave the task out.
 */
export const RELEASE_SPEED_STEPS: readonly string[] = [
  SPEED_TASKS_OF_AN_APP,
  SPEED_TASKS_OF_A_CRATE,
];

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
  // The music player is built from the audio crates and the sound engine, and its release runs their speed tasks,
  // including the sidecar comparison package beside the shared decoder.
  {
    task: '//package/audio-decode/aac:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/audio-decode/core-rust.bench:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/audio-file-facts/core-rust:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/before-enter/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/browserslist/core-rust:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/chromapm/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/folder-variables/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/forbidden-strings/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/ide/app:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/podman-shadow/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/secret-store/cli:test.speed',
    file: CRATE_RELEASE,
    text: SPEED_TASKS_OF_A_CRATE,
  },
  {
    task: '//package/sound-engine/core-rust:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/browser-selector/desktop-app:test.speed',
    file: APP_RELEASE_TESTS,
    text: SPEED_TASKS_OF_AN_APP,
  },
  {
    task: '//package/system-monitor/core-rust:test.speed',
    file: '.github/workflows/system-monitor-release.yml',
    text: SPEED_TASKS_OF_AN_APP,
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
