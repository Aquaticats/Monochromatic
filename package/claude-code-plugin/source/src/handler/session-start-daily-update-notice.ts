/**
 Reads the daily update's state for a session that is starting, so a timer left off or a toolchain lock nobody has moved
 reaches the session without anyone asking for it.

 The reading itself belongs to the daily update's own package: this module only runs its status entry from source (the way
 the daily update runs its own entry, never a built copy) and relays what it printed. The entry does the walking from a
 linked worktree to its main checkout, so the history read describes the tree the timer updates; this module passes the
 workspace it was given and nothing else.

 A workspace that holds no such entry is another repository, or a checkout older than the entry, and answers silence. A
 failed run names what it could not read and calls nothing a fault.

 The surface is `readDailyUpdateNotice`; tests script the runner it takes.

 @module
 */

import { execFile, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

//region Constants

/**
 The status entry, relative to the workspace root. The Claude Code hooks run with the workspace as their working folder,
 and a linked worktree holds the same path, so the entry is found by walking from there to the main checkout only when
 the workspace is itself a worktree of this repository.
 */
export const DAILY_UPDATE_STATUS_ENTRY = 'package/monorepo-task/core-exec/src/daily-update-status.ts';

/**
 Longest the status entry may take before the answer is dropped. The entry bounds each of its own three reads at ten
 seconds, and nothing here may wait forever.
 */
export const NOTICE_TIMEOUT_MS = 40_000;

/**
 Bytes the entry may print. A sentence is a few hundred bytes; this bound only stops a runaway answer filling memory.
 */
export const NOTICE_MAXIMUM_BYTES = 1_000_000;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

//endregion

//region Running the entry

/**
 What running the status entry gave.
 */
export type NoticeRun =
  | {
    readonly ok: true;
    /**
     What the entry printed.
     */
    readonly stdout: string;
  }
    | {
      readonly ok: false;
    /**
     What the failed run printed on standard error.
     */
      readonly stderr: string;
    };

/**
 Runs one status entry and answers with what it printed, never throwing.

 @param input - the entry's path and the workspace to read

 @returns the entry's answer
 */
export type NoticeRunner = (input: {
  /**
   Absolute path of the status entry.
   */
  readonly entry: string;
  /**
   The workspace root the entry reads.
   */
  readonly workspace: string;
},) => Promise<NoticeRun>;

/**
 The runner a real session start uses: the running Node, the entry, and the workspace as `--repository`.

 @param entry - absolute path of the status entry

 @param workspace - the workspace root the entry reads

 @returns the entry's answer, or what the failed run printed on standard error
 */
async function runNodeEntry({
  entry,
  workspace,
}: {
  /**
   Absolute path of the status entry.
   */
  readonly entry: string;
  /**
   The workspace root the entry reads.
   */
  readonly workspace: string;
},): Promise<NoticeRun> {
  try {
    /**
     The child's own output, when it exits successfully.
     */
    const result = await promisifyExecFile(execFile,)(
      process.execPath,
      [
        entry,
        '--repository',
        workspace,
      ],
      {
        timeout: NOTICE_TIMEOUT_MS,
        maxBuffer: NOTICE_MAXIMUM_BYTES,
        windowsHide: true,
      },
    );
    return {
      ok: true,
      stdout: result.stdout,
    };
  }
  catch (error) {
    return {
      ok: false,
      stderr: standardErrorOf(error,),
    };
  }
}

/**
 Reads a failed child's own standard error, whatever the run threw.

 @param error - the value the run rejected with

 @returns the child's standard error, or the empty string when the failure carries none
 */
function standardErrorOf(error: unknown,): string {
  if ((typeof error) !== 'object')
    return '';
  if (error === null)
    return '';
  if (!('stderr' in error))
    return '';
  /**
   The child's standard error, when the failure carries one as text.
   */
  const { stderr, } = error;
  return ((typeof stderr) === 'string') ? stderr : '';
}

/**
 Tells whether a failed filesystem call found nothing there.

 @param error - the value the call rejected with

 @returns true only for the operating system's own "no such file or directory"
 */
function isMissingPath(error: unknown,): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  return error.code === 'ENOENT';
}

/**
 Takes the first non-empty line of a program's standard error, so a sentence stays readable.

 @param text - the program's standard error

 @returns its first non-empty line, trimmed, or the empty string
 */
function firstLine(text: string,): string {
  /**
   Every line the program printed, in order.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    /**
     The line without the spaces a program may pad it with.
     */
    const trimmed = line.trim();
    if (trimmed !== '')
      return trimmed;
  }
  return '';
}

//endregion

/**
 How a session start asks for the daily update's sentence: the workspace it runs in, and nothing else.
 */
export type NoticeReader = (input: {
  /**
   The workspace root the session runs in.
   */
  readonly start: string;
},) => Promise<string>;

/**
 Reads the sentence a session should meet at its start, and nothing when there is nothing to say.

 @param start - the workspace root the session runs in

 @param run - the runner that reaches the entry; a test scripts its own

 @returns the daily update's sentence, the sentence naming what could not be read, or the empty string

 @example
 ```ts
 await readDailyUpdateNotice({ start: '/r' }); // '' when the timer runs and the lock is fresh
 ```
 */
export async function readDailyUpdateNotice({
  start,
  run = runNodeEntry,
}: {
  /**
   The workspace root the session runs in.
   */
  readonly start: string;
  /**
   The runner that reaches the entry; a test scripts its own.
   */
  readonly run?: NoticeRunner;
},): Promise<string> {
  /**
   The status entry this workspace holds, or nothing when the workspace is another repository.
   */
  const entry = join(
    start,
    DAILY_UPDATE_STATUS_ENTRY,
  );
  try {
    await access(entry,);
  }
  catch (error) {
    // A workspace of another repository, or a checkout older than the entry, has nothing to say.
    if (isMissingPath(error,))
      return '';
    throw error;
  }
  /**
   What running the entry gave.
   */
  const answer = await run({
    entry,
    workspace: start,
  },);
  if (!answer.ok) {
    /**
     What the failed run said, or a plain statement when it said nothing.
     */
    const reason = firstLine(answer.stderr,)
      || 'the status entry failed without printing anything';
    return `The daily update's state could not be read: ${reason}. Nothing is known about it here, and that is not counted as a fault.`;
  }
  return answer.stdout
    .trim();
}
