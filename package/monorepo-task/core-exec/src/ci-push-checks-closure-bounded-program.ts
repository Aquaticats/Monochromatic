/**
 Running one program for the closure job's Ubuntu install step under a bound, killing its whole process group when
 the bound is reached.

 The step imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import { sayOnStandardError, } from './github-actions-step-support.ts';

//region The words and results this module answers

/**
 How many milliseconds make one second.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 The text of an error value, for a step program that imports no workspace package.

 @param error - the caught value

 @returns the message for an Error, the string itself for a string, and JSON for any other value

 @example
 ```ts
 errorTextOf(new Error('missing sudo')); // 'missing sudo'
 ```
 */
export function errorTextOf(error: unknown,): string {
  if ((typeof error) === 'string') return error;
  if (
    ((typeof error) === 'object') && (error !== null)
      && ('message' in error)
      && ((typeof error.message) === 'string')
  ) return error.message;
  return JSON.stringify(error,)
    ?? 'an unknown error';
}

/**
 What one bounded program run left.

 A program the bound killed ended by signal, so it has no exit status; the variant says which happened instead of a
 status holding null.
 */
export type BoundedRunResult = BoundedProgramExited | BoundedProgramSignalled | BoundedProgramNotStarted;

/**
 A program run that exited on its own, either within the bound or after the bound killed it.
 */
type BoundedProgramExited = {
  /**
   The variant name, which says the program left an exit status.
   */
  readonly kind: 'exited';
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Whether the bound was reached before the program exited.
   */
  readonly timedOut: boolean;
};

/**
 A program run a signal ended, which is how a run past its bound ends.
 */
type BoundedProgramSignalled = {
  /**
   The variant name, which says the program left no exit status.
   */
  readonly kind: 'signalled';
  /**
   Whether the bound was reached.
   */
  readonly timedOut: boolean;
};

/**
 A program run that never started, as when `PATH` holds no such program.
 */
type BoundedProgramNotStarted = {
  /**
   The variant name, which says no program ran.
   */
  readonly kind: 'not-started';
  /**
   The error that kept the program from starting.
   */
  readonly error: unknown;
  /**
   A program that never started cannot have reached the bound.
   */
  readonly timedOut: false;
};

//endregion The words and results this module answers

//region Running one bounded program

/**
 Runs one program in its own process group and kills the whole group when the bound is reached.

 The program's standard output and error go to the step's own, so apt's progress and messages stay in the job log. The
 group is killed with `SIGKILL`. That does not reach a program `sudo` started, which belongs to root: put `timeout`
 behind `sudo` for the bound of such a program, and this one is what ends a `sudo` that does not come back.

 @param file - program to start, found on `PATH`

 @param args - arguments passed without a shell

 @param input - text for standard input, when the program reads one

 @param discardStdout - whether standard output is dropped, as for `tee` writing a mirror list

 @param boundMilliseconds - how long the program may run before its process group is killed

 @returns the status or signal, whether the bound was reached, and any start error

 @example
 ```ts
 const answer = await runBoundedProgram({ file: 'sudo', args: ['apt-get', 'update'], cwd: process.cwd(), boundMilliseconds: 300_000 });
 ```
 */
export async function runBoundedProgram({
  file,
  args,
  input,
  discardStdout = false,
  cwd,
  boundMilliseconds,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly input?: string;
  readonly discardStdout?: boolean;
  readonly cwd: string;
  readonly boundMilliseconds: number;
},): Promise<BoundedRunResult> {
  /**
   The child process, detached into its own process group so a timeout can kill all of it.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      detached: true,
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        discardStdout ? 'ignore' : 'inherit',
        'inherit',
      ],
    },
  );
  /**
   The state the timer changes before the program closes.
   */
  const state = { timedOut: false, };
  /**
   The timer that kills the process group at the bound.
   */
  const timer = setTimeout(
    function stopAtBound(): void {
      state.timedOut = true;
      if (
        (child.pid === undefined)
          || (child.exitCode !== null)
          || (child.signalCode !== null)
      ) return;
      try {
        process.kill(
          -child.pid,
          'SIGKILL',
        );
      }
      catch (error) {
        sayOnStandardError(`::warning::Stopping ${file} at its ${String(boundMilliseconds,)} millisecond bound failed: ${errorTextOf(error,)}`,);
      }
    },
    boundMilliseconds,
  );
  // A child that exits before reading its input closes the pipe; its own status is what the step reports.
  /**
   The pipe to the child's standard input, when this run passes input.
   */
  const inputStream = child.stdin;
  if ((input !== undefined) && (inputStream !== null)) {
    inputStream.on(
      'error',
      function reportClosedInput(error: unknown,): void {
        sayOnStandardError(`::warning::Writing the input of ${file} failed because it closed its standard input: ${errorTextOf(error,)}`,);
      },
    );
    inputStream.end(input,);
  }
  try {
    await once(
      child,
      'close',
    );
  }
  catch (error) {
    clearTimeout(timer,);
    // `once` rejects when the program could not be started (a missing file, no permission to run it, an argument list the
    // kernel refused), and the callers turn the caught value into the step's message.
    sayOnStandardError(`::warning::The program ${file} could not be started: ${errorTextOf(error,)}`,);
    return {
      kind: 'not-started',
      error,
      timedOut: false,
    };
  }
  clearTimeout(timer,);
  if (child.exitCode !== null) {
    return {
      kind: 'exited',
      status: child.exitCode,
      timedOut: state.timedOut,
    };
  }
  return {
    kind: 'signalled',
    timedOut: state.timedOut,
  };
}

//endregion Running one bounded program
