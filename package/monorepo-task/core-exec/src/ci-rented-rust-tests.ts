/**
 One leg of the Rust tests on a machine `mvm` rents for it, in place of the machine the job runs on. A provider may take
 such a machine back at any moment; `mvm` then ends with a status of its own, and the leg rents the next one.

 The step that tests the crates calls it when the workflow says `RENTED` (doc/decision/ci-provider.md).

 @module
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  afterAMachine,
  isSafeInACommandLine,
  MACHINE_GONE_STATUS,
  MOST_MACHINES,
} from './ci-rented-machine-rules.ts';
import {
  appendToRunnerFile,
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgram,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The program of `mvm`, which runs from its source.
 */
const MVM = 'package/mvm/cli/src/cli.ts';

/**
 The file in which the last step on the machine leaves its outputs. `mvm` puts it into the folder it was called in.
 */
const OUTPUTS_ON_THE_MACHINE = '/home/ci/runner-temp/GITHUB_OUTPUT';

/**
 Reads a value that goes into the command line and refuses anything a shell could read as more than words.

 @param name - the environment variable

 @returns its value

 @example
 ```ts
 wordsOf('SHARD'); // '1/1'
 ```
 */
function wordsOf(name: string,): string {
  /**
   The value as it came.
   */
  const value = requiredEnvironment(name,);
  if (!isSafeInACommandLine(value,))
    failWith({
      message: `::error::${name} holds more than words, so it does not go into a command line.`,
      status: 1,
    },);
  return value;
}

/**
 Hands the outputs of the machine's last step to this job, as if the step had run here.

 @returns whether the machine left any, which it does once its tests have ended

 @example
 ```ts
 await takeOverTheOutputs();
 ```
 */
async function takeOverTheOutputs(): Promise<boolean> {
  /**
   Where `mvm` put the file.
   */
  const path = join(
    process.cwd(),
    'GITHUB_OUTPUT',
  );
  if (!(await pathFacts(path,)).isFile) return false;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: await readFile(
      path,
      'utf8',
    ),
  },);
  await rm(path,);
  return true;
}

/**
 Rents machines until one finishes the leg, and ends with the tests' own status.

 @throws {@link StepExitError} With the status of red tests, or of a leg that found no machine

 @example
 ```ts
 await testOnARentedMachine();
 ```
 */
export async function testOnARentedMachine(): Promise<void> {
  /**
   The name of the disk `mvm` keeps of a run. It is this leg's alone, so that two runs never share one.
   */
  const disk = `ci-rust-tests-${wordsOf('GITHUB_RUN_ID',)}-${wordsOf('SHARD',).replace('/', '-of-',)}`;
  /**
   What the machine runs in its checkout.
   */
  const command = [
    `PACKAGES='${wordsOf('PACKAGES',)}'`,
    `SHARD='${wordsOf('SHARD',)}'`,
    `GITHUB_EVENT_NAME='${wordsOf('GITHUB_EVENT_NAME',)}'`,
    'node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts',
  ].join(' ',);
  try {
    /* oxlint-disable eslint/no-await-in-loop -- the next machine is rented only when this one is gone. */
    for (let machine = 1; machine <= MOST_MACHINES; machine += 1) {
      /**
       How the leg ended on this machine.
       */
      const { status, } = await runProgram({
        file: process.execPath,
        args: [
          MVM,
          '--backend',
          'gcloud',
          'run-commit',
          '--name',
          disk,
          '--vcpus',
          '16',
          '--memory',
          '32',
          '--quota-wait-seconds',
          '120',
          '--pull',
          OUTPUTS_ON_THE_MACHINE,
          command,
        ],
        cwd: process.cwd(),
      },);
      if (afterAMachine({
        status,
        machine,
      },) === 'ended') {
        /**
         Whether the tests ran to their end.
         */
        const tested = await takeOverTheOutputs();
        if (status === 0) return;
        if (!tested)
          say('::error::No test result came back from the rented machine, so this leg says nothing about the crates. Start the run again, or set the repository variable BRANCH_RUNS_ON_RENTED_MACHINES to false to use the other machines.',);
        throw new StepExitError(status,);
      }
      say(`::notice::Rented machine ${String(machine,)} of at most ${String(MOST_MACHINES,)} was taken back before the tests ended.`,);
    }
    /* oxlint-enable eslint/no-await-in-loop */
    failWith({
      message: `::error::${String(MOST_MACHINES,)} rented machines in a row were taken back before the tests ended.`,
      status: MACHINE_GONE_STATUS,
    },);
  }
  finally {
    // The disk would cost money until it expires, and no later run knows its name.
    await runProgram({
      file: process.execPath,
      args: [
        MVM,
        '--backend',
        'gcloud',
        'remove-template',
        disk,
      ],
      cwd: process.cwd(),
    },);
  }
}
