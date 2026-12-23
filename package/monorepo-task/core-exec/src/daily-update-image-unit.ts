/**
 Runs one backend's `mvm update` inside the transient unit the daily update
 starts for it, and records a failed run for the next daily update to report.

 The daily update does not wait for this unit. On a failing run it writes a
 small record beside the daily update's state files, and the next run reads that
 record as one of its problems before starting a fresh attempt.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { parseArgs, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { ImageUpdateFailureRecord, } from './daily-update-image-update-failures.ts';

//region Constants

/**
 Exit status reported when the `mvm` command could not be started, the shell
 convention for "command not found".
 */
const START_FAILURE_EXIT_CODE = 127;

/**
 Exit status reported when the command ended by a signal without a status.
 */
const SIGNAL_EXIT_CODE = 128;

//endregion Constants

//region Waiting

/**
 How one update command ended, or that it could not start.
 */
type CommandEnding =
  | {
    /**
     Exit status the command ended with.
     */
    readonly exitCode: number;
    /**
     Whether the command could not be started.
     */
    readonly kind: 'ended';
    /**
     Signal that ended the command, empty when it exited by itself.
     */
    readonly signal: string;
  }
    | {
    /**
     Why the command could not be started.
     */
      readonly kind: 'unstarted';
    /**
     Sentence naming the start failure.
     */
      readonly reason: string;
    };

/**
 Waits for a spawned command to end or report that it could not start.

 @param child - the spawned command

 @returns how the command ended

 @example
 ```ts
 const ending = await waitForCommand(child,);
 ```
 */
function waitForCommand(child: ReturnType<typeof spawn>,): Promise<CommandEnding> {
  // oxlint-disable-next-line promise/avoid-new -- bridges the child_process event API, resolving once on close or start error
  return new Promise(function wait(resolve,) {
    child.once(
      'error',
      function onError(error: unknown,) {
        resolve({
          kind: 'unstarted',
          reason: caughtValueText(error,),
        },);
      },
    );
    child.once(
      'close',
      function onClose(
        code,
        signal,
      ) {
        resolve({
          exitCode: code ?? SIGNAL_EXIT_CODE,
          kind: 'ended',
          signal: signal ?? '',
        },);
      },
    );
  },);
}

//endregion Waiting

//region Running

/**
 Writes one backend's failure record beside the daily update's state files.

 @param backend - backend whose update failed

 @param exitCode - exit status the update ended with

 @param failureFile - absolute path of the record

 @param signal - signal that ended the update, empty when it exited by itself

 @example
 ```ts
 await writeFailure({ backend: 'podman', exitCode: 1, failureFile: '/r/f.json', signal: '', },);
 ```
 */
async function writeFailure({
  backend,
  exitCode,
  failureFile,
  signal,
}: {
  readonly backend: string;
  readonly exitCode: number;
  readonly failureFile: string;
  readonly signal: string;
},): Promise<void> {
  /**
   The record written to disk.
   */
  const record: ImageUpdateFailureRecord = {
    backend,
    exitCode,
    signal,
  };
  await mkdir(
    dirname(failureFile,),
    { recursive: true, },
  );
  /**
   Temporary path in the same folder, renamed into place once whole.
   */
  const temporary = `${failureFile}.${String(process.pid,)}.tmp`;
  await writeFile(
    temporary,
    `${JSON.stringify(record,)}\n`,
  );
  await rename(
    temporary,
    failureFile,
  );
}

/**
 Runs `mvm --backend <backend> update --only-what-changed` and records a failing
 exit status.

 @param argv - arguments after the program name

 @returns the exit status the unit ends with

 @throws Error when the arguments name no backend or failure file

 @example
 ```ts
 process.exitCode = await main(['--backend', 'libvirt', '--failure-file', '/r/.cache/failure.json',]);
 ```
 */
export async function main(argv: readonly string[],): Promise<number> {
  /**
   Options after `--backend` and `--failure-file`.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      backend: { type: 'string', },
      'failure-file': { type: 'string', },
    },
    strict: true,
  },);
  /**
   Backend kind whose update runs.
   */
  const backend = values.backend ?? '';
  /**
   File where a failed run is recorded for the next daily update.
   */
  const failureFile = values['failure-file'] ?? '';
  if ((backend === '') || (failureFile === ''))
    throw new Error('the image update unit needs --backend and --failure-file',);
  /**
   The mvm update command, with its output kept in the unit's journal.
   */
  const child = spawn(
    'mvm',
    [
      '--backend',
      backend,
      'update',
      '--only-what-changed',
    ],
    { stdio: 'inherit', },
  );
  /**
   How the mvm update ended.
   */
  const ending = await waitForCommand(child,);
  if (ending.kind === 'unstarted') {
    process.stderr
      .write(`daily-update: the mvm image update for ${backend} could not be started: ${ending.reason}\n`,);
    await writeFailure({
      backend,
      exitCode: START_FAILURE_EXIT_CODE,
      failureFile,
      signal: '',
    },);
    return START_FAILURE_EXIT_CODE;
  }
  if (ending.exitCode === 0) {
    await rm(
      failureFile,
      { force: true, },
    );
    return 0;
  }
  await writeFailure({
    backend,
    exitCode: ending.exitCode,
    failureFile,
    signal: ending.signal,
  },);
  return ending.exitCode;
}

//endregion Running

process.exitCode = await main(process.argv
  .slice(2,),);
