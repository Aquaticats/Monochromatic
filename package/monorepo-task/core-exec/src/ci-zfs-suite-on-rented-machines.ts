#!/usr/bin/env node

/**
 Runs the ZFS worktree-add suite on machines `mvm` rents at Google, from the GitHub job that holds the Google sign-in.

 The suite builds its archive on one rented machine and runs every plan share on a guest of its own, writing
 `suite-share-<index>/step10-suite.log` under the log folder. When mvm ends with its no-machine status, the suite ran
 no test, so this step says so through `no-machine=true` and lets the caller run the parts on GitHub's machines.

 @example
 ```bash
 MACHINE_NAME=zfs-suite-by-hand SUITE_LOGS_DIRECTORY=/tmp/suite-logs ADD_TESTS_BUILD_DIRECTORY=/tmp/add LIBRARY_TESTS_BUILD_DIRECTORY=/tmp/library node package/monorepo-task/core-exec/src/ci-zfs-suite-on-rented-machines.ts
 ```
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  NO_MACHINE_STATUS,
} from './ci-rented-machine-rules.ts';

/**
 The recipe entry point the suite runs through.
 */
const RUN_FIXTURE = 'package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts';

/**
 The longest a rented create waits for room at Google before its suite goes back to GitHub's machines. The same wait
 another rented check uses: on 2027-01-01 Google was full for at least four minutes (`doc/decision/ci-provider.md`,
 "How a branch run rents its machine").
 */
const QUOTA_WAIT_SECONDS = '300';

/**
 Runs the ZFS add suite on machines rented at Google and hands its no-machine answer to the caller.

 @throws {@link StepExitError} With the suite's own status when its tests or build failed

 @example
 ```ts
 await runZfsSuiteOnRentedMachines();
 ```
 */
async function runZfsSuiteOnRentedMachines(): Promise<void> {
  /**
   The suite's log folder, where every share writes its own log folder.
   */
  const logDirectory = requiredEnvironment('SUITE_LOGS_DIRECTORY',);
  /**
   The folder the rented archive machine pulls its files into.
   */
  const buildDirectory = requiredEnvironment('ADD_TESTS_BUILD_DIRECTORY',);
  /**
   The folder the split library plan is written into.
   */
  const libraryBuildDirectory = requiredEnvironment('LIBRARY_TESTS_BUILD_DIRECTORY',);
  /**
   The narrowing word the workflow passed, empty for the whole suite.
   */
  const suiteOnly = process.env
    .SUITE_ONLY
    ?? '';
  /**
   The repeat count the workflow passed, empty for once.
   */
  const suiteRepeat = process.env
    .SUITE_REPEAT
    ?? '';
  /**
   The rental kind the workflow passed, empty to keep mvm's own order.
   */
  const rental = process.env
    .RENTAL
    ?? '';
  /**
   The name of the suite's machines, unique to this run and attempt. The job gives it, because its last step ends the
   machines of this name when the run is cancelled.
   */
  const name = requiredEnvironment('MACHINE_NAME',);
  /**
   The words the recipe reads, naming the one command that rents every machine of the suite.
   */
  const args = [
    RUN_FIXTURE,
    'zfs-add-suite',
    '--backend',
    'gcloud',
    '--name',
    name,
    '--log-dir',
    logDirectory,
    '--add-tests-build-dir',
    buildDirectory,
    '--library-tests-build-dir',
    libraryBuildDirectory,
    '--wrapper-repository',
    process.cwd(),
    '--quota-wait-seconds',
    QUOTA_WAIT_SECONDS,
    ...((suiteOnly === '') ? [] : [
      '--suite-only',
      suiteOnly,
    ]),
    ...((suiteRepeat === '') ? [] : [
      '--suite-repeat',
      suiteRepeat,
    ]),
    ...((rental === '') ? [] : [
      '--rental',
      rental,
    ]),
  ];
  /**
   How the suite ended: its own status, or mvm's status when it rented no machine.
   */
  const { status, } = await runProgram({
    file: process.execPath,
    args: [
      ...args,
    ],
    cwd: process.cwd(),
  },);
  if (status === NO_MACHINE_STATUS) {
    say('::notice::No machine could be rented at Google just now, so nothing ran there. The ZFS tests run on GitHub\'s machines instead, which takes longer.',);
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: 'no-machine=true\n',
    },);
    return;
  }
  if (status !== 0)
    throw new StepExitError(status,);
}

await runStep(runZfsSuiteOnRentedMachines,);
