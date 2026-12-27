/**
 Ending and checking the stand-in of the ffprobe session, and reading the app's exit code.

 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';

import { runCommand, } from './command.ts';
import { expect, } from './errors.ts';
import {
  processIsAlive,
  standInPidFrom,
  waitForStandInPid,
} from './ffprobe-stand-in.ts';
import { pathExists, } from './files.ts';
import { pollUntilDeadline, } from './poll.ts';
import {
  STATE_POLL_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';

/**
 Reads the app's exit code recorded by the wrapper.

 @param statusFile - file the wrapper writes into

 @returns the exit code text, or the empty string when the file did not appear in time

 @example
 ```ts
 await recordedExitCode({ statusFile: '/work/run/ffprobe-app-exit-status', },);
 ```
 */
export async function recordedExitCode(
  {
    statusFile,
  }: {
    readonly statusFile: string;
  },
): Promise<string> {
  /**
   Whether the status file appeared in time.
   */
  const appeared = await pollUntilDeadline({
    timeoutMs: STATE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function statusWritten(): Promise<boolean> {
      return await pathExists(statusFile,);
    },
  },);
  if (!appeared)
    return '';
  return (await readFile(
    statusFile,
    'utf8',
  )).trim();
}

/**
 Ends the stand-in when a check failed before the app could end it.

 @param pidFile - file the stand-in writes its process id into

 @example
 ```ts
 await endStandInIfAlive({ pidFile: '/work/run/ffprobe-stand-in-pid', },);
 ```
 */
export async function endStandInIfAlive(
  {
    pidFile,
  }: {
    readonly pidFile: string;
  },
): Promise<void> {
  /**
   The stand-in's process id, or empty when none was written.
   */
  const pid = await standInPidFrom({ pidFile, },);
  if (pid === '')
    return;
  if (!(await processIsAlive({ pid, },)))
    return;
  await runCommand({
    command: 'kill',
    args: [
      '-s',
      'SIGKILL',
      pid,
    ],
  },);
}

/**
 Reads the stand-in's process id after waiting for it, and checks that it is still running.

 @param pidFile - file the stand-in writes its process id into

 @param when - words naming the moment before which it must run

 @returns the process id

 @throws CheckFailureError when the stand-in wrote no process id or is not running

 @example
 ```ts
 await runningStandInPid({ pidFile, when: 'before Ctrl+Q', },);
 ```
 */
export async function runningStandInPid(
  {
    pidFile,
    when,
  }: {
    readonly pidFile: string;
    readonly when: string;
  },
): Promise<string> {
  /**
   Process id of the running stand-in.
   */
  const pid = await waitForStandInPid({ pidFile, },);
  expect({
    condition: await processIsAlive({ pid, },),
    message: `the stand-in ffprobe ${pid} is not running ${when}`,
  },);
  return pid;
}
