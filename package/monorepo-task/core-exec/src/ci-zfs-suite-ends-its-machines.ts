#!/usr/bin/env node

/**
 Ends every machine one run of the ZFS worktree tests made, after the run was cancelled or ended red.

 The suite builds its archive on a machine of `mvm run-commit`, named after the suite with `-archive` behind it, and runs
 each share on a guest of `mvm create`, named after the suite as well. `mvm destroy --by run-name` ends the first kind
 only, so the others are taken from the listing.

 @example
 ```bash
 MACHINE_NAME=zfs-suite-53161438941-1 node package/monorepo-task/core-exec/src/ci-zfs-suite-ends-its-machines.ts
 ```
 */

import { machinesOfTheSuite, } from './ci-rented-machine-rules.ts';
import {
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The words every call of `mvm` begins with: its program, which runs from its source, and the place.
 */
const MVM_AT_GOOGLE = [
  'package/mvm/cli/src/cli.ts',
  '--backend',
  'gcloud',
] as const;

/**
 Ends the suite's machines, and the step red when one of them may still stand.

 @throws {@link StepExitError} When `mvm` could not end a machine or could not say so

 @example
 ```ts
 await endTheMachinesOfTheSuite();
 ```
 */
async function endTheMachinesOfTheSuite(): Promise<void> {
  /**
   The suite's name, which the job gives.
   */
  const name = requiredEnvironment('MACHINE_NAME',);
  /**
   How ending the archive machine went, a create still on its way at Google included.
   */
  const archive = await runProgram({
    file: process.execPath,
    args: [
      ...MVM_AT_GOOGLE,
      'destroy',
      '--by',
      'run-name',
      `${name}-archive`,
    ],
    cwd: process.cwd(),
  },);
  /**
   What still stands of this suite, and whether `mvm` could say so.
   */
  const {
    status: listed,
    stdout: listing,
  } = await runProgram({
    file: process.execPath,
    args: [
      ...MVM_AT_GOOGLE,
      'list',
      '--prefix',
      `${name}-`,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  /**
   The guests to end.
   */
  const guests = machinesOfTheSuite({
    listing,
    name,
  },);
  say(`${String(guests.length,)} guests of ${name} still stand`,);
  /**
   How ending each went, all at once, because a cancelled job has five minutes.
   */
  const ended = await Promise.all(guests.map(async function endOne(guest,) {
    return await runProgram({
      file: process.execPath,
      args: [
        ...MVM_AT_GOOGLE,
        'destroy',
        '--by',
        'name',
        guest,
      ],
      cwd: process.cwd(),
    },);
  },),);
  /**
   Whether every call ended well, so none of the suite's machines stands any more.
   */
  const isAllGone = (listed === 0) && [
    archive,
    ...ended,
  ].every(function endedWell({ status, },): boolean {
    return status === 0;
  },);
  if (!isAllGone) throw new StepExitError(1,);
}

await runStep(endTheMachinesOfTheSuite,);
