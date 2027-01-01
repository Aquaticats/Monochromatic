// Running the archive build's `mvm run-commit` command asynchronously beside the guests.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { open, } from 'node:fs/promises';
import { join, } from 'node:path';

import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  aSuiteStopHasBegun,
  waitPastTheSuiteStop,
} from './the-suites-stop-gate.ts';
import {
  trackChildProgram,
  trackChildThatEndsWithTheArchive,
} from './tracked-child-programs.ts';

//region Constants

/**
 The mode every log this module writes is given.
 */
const LOG_FILE_MODE = 0o600;

//endregion Constants

//region The archive command

/**
 How the archive command ended: with an exit status, or by a signal.
 */
export type ArchiveCommandEnd = {
  readonly kind: 'exited';
  readonly status: number;
} | {
  readonly kind: 'signal';
};

/**
 Run the archive `mvm run-commit` command asynchronously so the test guests' create and prepare start beside it.

 @param options - the run's options, whose log directory receives the command output

 @param args - the words after `mvm`

 @param log - the log name under the run's log directory

 @param timeoutMs - the bound in milliseconds the command is given

 @param workingFolder - the checkout the command runs in

 @returns whether the command exited with a status or a signal ended it

 @example
 ```ts
 await runArchiveCommand({ options, args: ['run-commit'], log: 'archive.log', timeoutMs: 1_800_000, workingFolder: '/repo' });
 ```
 */
export async function runArchiveCommand({
  options,
  args,
  log,
  timeoutMs,
  workingFolder,
}: {
  readonly options: Options;
  readonly args: readonly string[];
  readonly log: string;
  readonly timeoutMs: number;
  readonly workingFolder: string;
},): Promise<ArchiveCommandEnd> {
  /**
   The log file the command's whole output goes into.
   */
  await using output = await open(
    join(
      options.logDir,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   The command process.
   */
  const child = spawn(
    'mvm',
    args,
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
      timeout: timeoutMs,
      cwd: workingFolder,
    },
  );
  trackChildProgram(child,);
  trackChildThatEndsWithTheArchive(child,);
  /**
   What the close event carried: the status first.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  return (typeof closed[0]) === 'number'
    ? {
      kind: 'exited',
      status: closed[0],
    }
    : { kind: 'signal', };
}

//endregion The archive command
