#!/usr/bin/env node
/**
 Rents one large machine at Google that runs every check, hands it the results stored so far, and stores the new ones.

 The job of `.github/workflows/checks-through-pants-test.yml` runs it, after it has signed in at Google. It ends with the
 status of the checks. The machine itself is signed in nowhere.

 - `STORED_RESULTS`: address of the stored results
 - `MACHINE_NAME`: name the machine gets, by which the job ends it when this program is cut off
 - `THE_RUN_OF_THE_NIGHT`: `true` lets every check run, also the long ones and those that passed before

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

/**
 File the results travel in, here and on the machine.
 */
const PACKED = 'check-results.tar.zst';

/**
 Places of the machine: processors, GiB of memory and GiB of disk. The run of 2027-01-02 on 64 processors used 29 of them
 on average, 98 GiB of memory and less than 50 GiB of disk.
 */
const SIZE = {
  disk: '200',
  memory: '128',
  processors: '32',
} as const;

/**
 What the checks need on the machine, as `mvm run-commit --needs` names it.
 */
const NEEDS = [
  'npm',
  'rust',
  'android',
  'android-ndk',
  'windows-target',
  'qml',
  'desktop',
  'pinned-tools',
] as const;

/**
 Seconds `mvm` waits when Google has no room for the machine.
 */
const WAIT_FOR_ROOM_SECONDS = '300';

/**
 Runs a program with this program's own output.

 @param file - program's name

 @param args - its arguments

 @returns status it ended with, 1 when a signal ended it

 @throws Error when it could not be started
 */
async function run({
  file,
  args,
}: {
  readonly file: string;
  readonly args: readonly string[];
},): Promise<number> {
  /**
   The running program.
   */
  const child = spawn(
    file,
    args,
    { stdio: 'inherit', },
  );
  await once(
    child,
    'exit',
  );
  return child.exitCode ?? 1;
}

/**
 Reads a variable the job sets.

 @param name - its name

 @returns its value

 @throws Error when the job did not set it
 */
function setByTheJob(name: string,): string {
  /**
   The value, when there is one.
   */
  const value = process.env[name];
  if ((value === undefined) || (value === ''))
    throw new Error(`${name} is not set. .github/workflows/checks-through-pants-test.yml sets it.`,);
  return value;
}

/**
 Where the results are stored.
 */
const stored = setByTheJob('STORED_RESULTS',);
/**
 Name of the machine.
 */
const machine = setByTheJob('MACHINE_NAME',);

/**
 Whether the results of earlier runs could be fetched.
 */
const fetched = await run({
  file: 'gcloud',
  args: [
    'storage',
    'cp',
    stored,
    PACKED,
  ],
},);
if (fetched !== 0) {
  console.log('The stored results could not be fetched, so every check runs.',);
  // `mvm` refuses to push a file that is not there.
  await run({
    file: 'tar',
    args: [
      '--create',
      '--zstd',
      `--file=${PACKED}`,
      '--files-from=/dev/null',
    ],
  },);
}
/**
 How the checks ended: 0 when all of them are green.
 */
const status = await run({
  file: process.execPath,
  args: [
    'package/mvm/cli/src/cli.ts',
    '--backend',
    'gcloud',
    'run-commit',
    '--again-when-taken-away',
    '--as-normal-user',
    '--name',
    machine,
    '--keep-no-disk',
    '--vcpus',
    SIZE.processors,
    '--memory',
    SIZE.memory,
    '--disk-gib',
    SIZE.disk,
    '--quota-wait-seconds',
    WAIT_FOR_ROOM_SECONDS,
    ...NEEDS.flatMap(function asOption(need,): readonly string[] {
      return [
        '--needs',
        need,
      ];
    },),
    '--push',
    PACKED,
    '--pull',
    PACKED,
    `THE_RUN_OF_THE_NIGHT=${(process.env
      .THE_RUN_OF_THE_NIGHT
      === 'true') ? 'true' : 'false'} node package/monorepo-task/pants-build/src/run-every-check-with-the-stored-results.ts`,
  ],
},);
// Also after a red check, so the green ones do not run again.
/**
 Whether the new results were stored.
 */
const kept = await run({
  file: 'gcloud',
  args: [
    'storage',
    'cp',
    PACKED,
    stored,
  ],
},);
if (kept !== 0) console.log('The new results could not be stored, so the next run does this work again.',);
process.exitCode = status;
