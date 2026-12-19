/**
 Starts one program with the computed environment and waits for its exit.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import { constants, } from 'node:os';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 Shell status reported for a program that could not be found.
 */
const NOT_FOUND_EXIT_CODE = 127;

/**
 Shell status reported for a program that was found but could not start.
 */
const NOT_EXECUTABLE_EXIT_CODE = 126;

/**
 Shell status offset for death by signal number.
 */
const SIGNAL_EXIT_CODE_OFFSET = 128;

/**
 Known signal numbers keyed by their signal names.
 */
const SIGNAL_NUMBERS: Readonly<Record<string, number>> = {
  ...constants.signals,
};

//endregion Constants

//region Running

/**
 Runs a program with the computed environment and returns its shell status.

 @param program - program name or path to start

 @param args - arguments passed to the program

 @param env - complete environment of the child

 @returns child exit status, signal status or a start-failure status

 @example
 ```ts
 const status = await runProgram({
   program: 'node',
   args: ['--version'],
   env: computed.environment,
 });
 ```
 */
export async function runProgram(
  {
    program,
    args,
    env,
  }: {
    readonly program: string;
    readonly args: readonly string[];
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<number> {
  /**
   Spawned child process.
   */
  const child = spawn(
    program,
    args,
    {
      env,
      stdio: 'inherit',
    },
  );
  try {
    /**
     Exit tuple carrying the status code and signal.
     */
    const exited: readonly unknown[] = await once(
      child,
      'exit',
    );
    /**
     Exit status reported by Node, or null when a signal ended the child.
     */
    const code: unknown = exited[0];
    /**
     Signal name reported by Node, or null on a normal exit.
     */
    const signal: unknown = exited[1];
    if ((typeof code) === 'number')
      return code;
    if ((typeof signal) === 'string') {
      /**
       Shell signal number of the signal that ended the child.
       */
      const signalNumber = SIGNAL_NUMBERS[signal];
      if (signalNumber !== undefined)
        return SIGNAL_EXIT_CODE_OFFSET + signalNumber;
    }
    return NOT_FOUND_EXIT_CODE;
  }
  catch (error) {
    console.error(
      `launcher: cannot start ${program}: ${caughtValueText(error,)}`,
    );
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')) {
      return NOT_FOUND_EXIT_CODE;
    }
    return NOT_EXECUTABLE_EXIT_CODE;
  }
}

//endregion Running
