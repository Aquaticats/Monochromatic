// The end of one bounded host child and the refusal sentences a failed host command writes.

import type {
  ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import type { Readable, } from 'node:stream';
import { finished, } from 'node:stream/promises';

//region Constants

/**
 How many trailing non-empty lines a failed host command repeats in its refusal.
 */
const FAILED_COMMAND_TAIL_LINES = 10;

/**
 Sentinel saying a child ended on a signal or never started, so no exit status exists.
 */
export const NO_EXIT_STATUS: unique symbol = Symbol('child ended without an exit status',);

//endregion Constants

//region Child end

/**
 What one bounded child ended with: its status when it exited, its timeout mark and any error its start gave.
 */
export type ChildEnd = {
  /**
   The exit status the close event carried, or {@link NO_EXIT_STATUS} when a signal ended the child or it never started.
   */
  readonly status: number | typeof NO_EXIT_STATUS;
  /**
   Whether this call's own bound killed the child.
   */
  readonly timedOut: boolean;
  /**
   The error the child's start or close gave, empty when it ended without one.
   */
  readonly failure: string;
};

/**
 Wait for one child process to end, asking it to end when its bound runs out.

 A child past its bound is waited for until it has really ended, as `spawnSync` waits:
 a create that is still ending could otherwise make its machine after the caller has cleaned up behind it.
 Pipes are given up at the bound, because a grandchild that holds one would keep it open for as long as it runs.

 @param child - the started child process

 @param boundMs - milliseconds the child may run before this call asks it to end

 @param pipes - the child's output streams this call also waits for, none when its output goes to a file

 @returns the status, timeout mark and failure message of the ended child

 @example
 ```ts
 await waitForChildEnd({ child, boundMs: HOST_COMMAND_TIMEOUT_MS });
 ```
 */
export async function waitForChildEnd({
  child,
  boundMs,
  pipes = [],
}: {
  readonly child: ChildProcess;
  readonly boundMs: number;
  readonly pipes?: readonly Readable[];
},): Promise<ChildEnd> {
  /**
   Aborted when the bound passes, which ends the wait for the pipes.
   */
  const bound = new AbortController();
  /**
   The timer that holds the child's bound.
   */
  const timer = setTimeout(
    function endPastBound(): void {
      bound.abort();
      child.kill();
    },
    boundMs,
  );
  /**
   The end of the timer, whichever way this call ends.
   */
  using armed = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  /**
   The child's own exit, or the error its start gave, once its pipes have ended or been given up too.
   */
  const [exit,] = await Promise.allSettled([
    once(
      child,
      'exit',
    ),
    ...pipes.map(async function pipeEnded(pipe: Readable,): Promise<void> {
      await finished(
        pipe,
        { signal: bound.signal, },
      );
    },),
  ],);
  if (bound.signal
    .aborted) {
    for (const pipe of pipes)
      pipe.destroy();
    return {
      status: NO_EXIT_STATUS,
      timedOut: true,
      failure: '',
    };
  }
  if (exit.status === 'rejected') {
    return {
      status: NO_EXIT_STATUS,
      timedOut: false,
      failure: Error.isError(exit.reason,)
        ? exit.reason
          .message
        : String(exit.reason,),
    };
  }
  /**
   The exit status, which is no number when a signal ended the child.
   */
  const status: unknown = exit.value[0];
  return {
    status: ((typeof status) === 'number') ? status : NO_EXIT_STATUS,
    timedOut: false,
    failure: '',
  };
}

//endregion Child end

//region Failed command text

/**
 Read one log file's whole text, treating a missing file as no text.

 @param logPath - the log file the command wrote

 @returns the log's text, or an empty string when no such file exists

 @throws Error for any read failure other than a missing file

 @example
 ```ts
 const written = await readTheLog({ logPath: '/logs/mvm-list.log' });
 ```
 */
async function readTheLog({ logPath, }: { readonly logPath: string },): Promise<string> {
  try {
    return await readFile(
      logPath,
      'utf8',
    );
  }
  catch (caught) {
    if ((Error.isError(caught,)) && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return '';
    throw caught;
  }
}

/**
 The last non-empty trimmed lines of one command's log.

 @param logPath - the log file the command wrote

 @returns the tail, or no lines when the log cannot be read

 @example
 ```ts
 const tail = await lastLinesOfLog({ logPath: '/logs/mvm-list.log' });
 ```
 */
async function lastLinesOfLog({ logPath, }: { readonly logPath: string },): Promise<readonly string[]> {
  /**
   The log's whole text, empty when the file is not there.
   */
  const written = await readTheLog({ logPath, },);
  return written.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .slice(-FAILED_COMMAND_TAIL_LINES,);
}

/**
 The refusal sentence for one failed host command, with the log tail it wrote.

 @param headline - the command and status sentence

 @param logPath - the log file the command wrote

 @param log - the log file's name in the run's log folder

 @returns the headline, its last lines and the log name

 @example
 ```ts
 await failedHostCommand({ headline, logPath, log });
 ```
 */
export async function failedHostCommand({
  headline,
  logPath,
  log,
}: {
  readonly headline: string;
  readonly logPath: string;
  readonly log: string;
},): Promise<Error> {
  /**
   The last non-empty lines the failed command wrote.
   */
  const tail = await lastLinesOfLog({ logPath, },);
  /**
   The log tail sentence the refusal adds, empty when the log holds no text.
   */
  const detail = (tail.length === 0)
    ? ''
    : `, and the last lines it wrote are:\n${tail.join('\n',)}`;
  return new Error(`${headline}${detail}; see ${log}`,);
}

//endregion Failed command text
