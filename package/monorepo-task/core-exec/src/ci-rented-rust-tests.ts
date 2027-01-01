#!/usr/bin/env node

/**
 The step that runs one leg of the Rust tests on a machine `mvm` rents for it. A provider may take such a machine back at
 any moment; `mvm` then ends with a status of its own, and the step rents the next one.

 @example
 ```bash
 PACKAGES='package/fy/cli-rust' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-rented-rust-tests.ts
 ```
 */

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 What `mvm run-commit` ends with when the machine is gone and the command's own status with it, as the trial of
 2026-12-31 showed.
 */
const MACHINE_GONE_STATUS = 121;

/**
 How many machines one leg may use up. Nothing measured yet says how often a second one is taken back too.
 */
const MOST_MACHINES = 3;

/**
 What a package list or shard may hold, since both go into a command line.
 */
const SAFE_WORDS = /^[\w./ -]+$/u;

/**
 Reads one of the two values that go into the command line and refuses anything a shell could read as more than words.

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
  if (!SAFE_WORDS.test(value,))
    failWith({
      message: `::error::${name} holds more than package folders, spaces and a shard, so it does not go into a command line.`,
      status: 1,
    },);
  return value;
}

/**
 Rents machines until one finishes the leg.

 @example
 ```ts
 await testOnARentedMachine();
 ```
 */
async function testOnARentedMachine(): Promise<void> {
  /**
   What the machine runs in its checkout.
   */
  const command = `PACKAGES='${wordsOf('PACKAGES',)}' SHARD='${wordsOf('SHARD',)}' node package/monorepo-task/core-exec/src/ci-rented-machine-leg.ts`;
  for (let machine = 1; machine <= MOST_MACHINES; machine += 1) {
    /**
     How the leg ended on this machine.
     */
    const run = await runProgram({
      file: process.execPath,
      args: [
        'package/mvm/cli/src/cli.ts',
        '--backend',
        'gcloud',
        'run-commit',
        '--name',
        requiredEnvironment('RENTED_MACHINE_NAME',),
        '--vcpus',
        '16',
        '--memory',
        '32',
        '--quota-wait-seconds',
        '120',
        command,
      ],
      cwd: process.cwd(),
    },);
    if (run.status !== MACHINE_GONE_STATUS) throw new StepExitError(run.status,);
    say(`::notice::Rented machine ${String(machine,)} of at most ${String(MOST_MACHINES,)} was taken back before the tests ended.`,);
  }
  failWith({
    message: `::error::${String(MOST_MACHINES,)} rented machines in a row were taken back before the tests ended.`,
    status: MACHINE_GONE_STATUS,
  },);
}

await runStep(testOnARentedMachine,);
