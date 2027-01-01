#!/usr/bin/env node

/**
 One leg of the Rust tests on a machine `mvm` rents for it, in place of the machine the job runs on.

 The job that runs it holds the note that signs it in at Google, so it tests nothing on its own machine
 (doc/decision/ci-provider.md).

 @example
 ```bash
 PACKAGES='package/fy/cli-rust' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-rented-rust-tests.ts
 ```
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isSafeInACommandLine,
  valuesOfRunnerFile,
  withoutAResult,
} from './ci-rented-machine-rules.ts';
import {
  appendToRunnerFile,
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The program of `mvm`, which runs from its source.
 */
const MVM = 'package/mvm/cli/src/cli.ts';

/**
 The file in which the last step on the machine leaves its outputs, from the root of its checkout. `mvm` puts it into the
 folder it was called in.
 */
const OUTPUTS_ON_THE_MACHINE = '.cache/ci-runner-temp/GITHUB_OUTPUT';

/**
 The memory of the machine. All 107 crates together, six at once, used at most 44 GiB on 2027-01-01.
 */
const MEMORY_GIBIBYTES = '64';

/**
 The disk of the machine, as large as the volume this check has on Namespace. All 107 crates together used 61 GB on
 2027-01-01, and each leg says at its end what it used.
 */
const DISK_GIBIBYTES = '100';

/**
 The output that says which crates are red.
 */
const RECORD_STATE = 'record-state';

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
 Hands the state the machine's tests left to this job, as if they had run here.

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
  /**
   Which crates are red, as the record of this commit carries it. Nothing else of what the machine wrote is taken over,
   because its tests could have written anything and this job is signed in at Google.
   */
  const { [RECORD_STATE]: recordState, } = valuesOfRunnerFile(await readFile(
    path,
    'utf8',
  ),);
  await rm(path,);
  if (recordState === undefined) return false;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `${RECORD_STATE}=${recordState}\n`,
  },);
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
async function testOnARentedMachine(): Promise<void> {
  /**
   Which of the leg's shards this is, as it can stand in a name.
   */
  const shardName = wordsOf('SHARD',)
    .replace(
    '/',
    '-of-',
    );
  /**
   The name of the disk `mvm` keeps of a run. It is this leg's alone, so that two runs never share one.
   */
  const disk = `ci-rust-tests-${wordsOf('GITHUB_RUN_ID',)}-${shardName}`;
  /**
   Removes the disk however the leg ends: it would cost money until it expires, and no later run knows its name.
   */
  await using _keptDisk = {
    [Symbol.asyncDispose]: async function removeTheDisk(): Promise<void> {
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
    },
  };
  /**
   What the machine runs in its checkout.
   */
  const command = [
    `PACKAGES='${wordsOf('PACKAGES',)}'`,
    `SHARD='${wordsOf('SHARD',)}'`,
    `GITHUB_EVENT_NAME='${wordsOf('GITHUB_EVENT_NAME',)}'`,
    'node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts',
  ].join(' ',);
  /**
   How the leg ended. When a provider takes the machine back, `mvm` starts the command again on another spot machine and
   after that on one nobody takes back. The place is named, because left to itself `mvm` would ask this computer first.
   */
  const { status, } = await runProgram({
    file: process.execPath,
    args: [
      MVM,
      '--backend',
      'gcloud',
      'run-commit',
      '--again-when-taken-away',
      '--as-normal-user',
      '--name',
      disk,
      '--vcpus',
      '16',
      '--memory',
      MEMORY_GIBIBYTES,
      '--disk-gib',
      DISK_GIBIBYTES,
      '--quota-wait-seconds',
      '120',
      '--pull',
      OUTPUTS_ON_THE_MACHINE,
      command,
    ],
    cwd: process.cwd(),
  },);
  /**
   Whether the tests ran to their end.
   */
  const tested = await takeOverTheOutputs();
  if (status === 0) return;
  if (!tested) say(withoutAResult(status,),);
  throw new StepExitError(status,);
}

await runStep(testOnARentedMachine,);
