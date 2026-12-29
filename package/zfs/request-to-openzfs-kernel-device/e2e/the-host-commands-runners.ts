// The end of one bounded host child and the refusal sentences a failed host command writes.

import type {
  ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';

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
 Wait for one child process, killing it when its bound runs out.

 @param child - the started child process

 @param boundMs - milliseconds the child may run before this call kills it

 @returns the status, timeout mark and failure message of the ended child

 @example
 ```ts
 await waitForChildEnd({ child, boundMs: HOST_COMMAND_TIMEOUT_MS });
 ```
 */
export async function waitForChildEnd({
  child,
  boundMs,
}: {
  readonly child: ChildProcess;
  readonly boundMs: number;
},): Promise<ChildEnd> {
  /**
   The bound state, held in one object so the function root carries no `let`.
   */
  const state = { timedOut: false, };
  /**
   The signal the bound aborts when it passes.
   */
  const bound = new AbortController();
  /**
   The timer that holds the child's bound.
   */
  const timer = setTimeout(
    function killPastBound(): void {
      state.timedOut = true;
      child.kill();
      bound.abort();
    },
    boundMs,
  );
  /**
   The timer that kills the child at its bound, cleared when the child ends first.
   */
  using armed = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  try {
    /**
     The child's exit or the bound passing.
     */
    const closed: readonly unknown[] = await Promise.race([
      (async function childExited(): Promise<readonly unknown[]> {
        /**
         What the child's exit event carried.
         */
        const exit: readonly unknown[] = await once(
          child,
          'exit',
        );
        return exit;
      })(),
      (async function boundPassed(): Promise<readonly unknown[]> {
        await once(
          bound.signal,
          'abort',
        );
        throw new Error('the child bound passed',);
      })(),
    ],);
    if (state.timedOut) {
      return {
        status: NO_EXIT_STATUS,
        timedOut: true,
        failure: '',
      };
    }
    return {
      status: ((typeof closed[0]) === 'number') ? closed[0] : NO_EXIT_STATUS,
      timedOut: false,
      failure: '',
    };
  }
  catch (error: unknown) {
    if (state.timedOut) {
      return {
        status: NO_EXIT_STATUS,
        timedOut: true,
        failure: '',
      };
    }
    if (Error.isError(error,)) {
      return {
        status: NO_EXIT_STATUS,
        timedOut: false,
        failure: error.message,
      };
    }
    return {
      status: NO_EXIT_STATUS,
      timedOut: false,
      failure: String(error,),
    };
  }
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
