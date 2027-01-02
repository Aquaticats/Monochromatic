/**
 The program-running half of the workflow step support: the step exit error, the program request and status, and the
 `runProgram` wrappers every step program uses.

 Imports only `node:` modules, because a step runs on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { Buffer, } from 'node:buffer';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { constants, } from 'node:os';

import { windowsProgramLaunch, } from './github-actions-step-support-windows-program.ts';

//region Ending a step with a given status

/**
 Thrown to end a step with a status, the way `exit N` ends a shell step; `runStep` in the support module turns it into
 the exit status.

 @example
 ```ts
 throw new StepExitError(1,);
 ```
 */
export class StepExitError extends Error {
  /**
   The exit status the step ends with.
   */
  readonly status: number;

  /**
   Creates the ending.

   @param status - The exit status the step ends with
   */
  constructor(status: number,) {
    super(`The step ends with status ${String(status,)}.`,);
    this.name = 'StepExitError';
    this.status = status;
  }
}

/**
 Exit status of a program the shell cannot find, which `bash` reports as 127.
 */
export const COMMAND_NOT_FOUND_STATUS = 127;

/**
 Added to a signal number to make the status a shell reports for a program a signal ended.
 */
const SIGNAL_STATUS_BASE = 128;

//endregion Ending a step with a given status

//region Running programs

/**
 What a program run left behind.
 */
export type ProgramResult = {
  /**
   Exit status; 127 when the program could not be started, 128 plus the signal number when a signal ended it.
   */
  readonly status: number;
  /**
   Standard output decoded as UTF-8, when it was captured rather than passed through to the step's own output;
   otherwise empty.
   */
  readonly stdout: string;
  /**
   Standard output as the exact bytes it wrote, when the caller asked for bytes; otherwise absent.
   */
  readonly stdoutBytes?: Buffer;
  /**
   Standard error, when it was captured rather than passed through to the step's own output; otherwise empty.
   */
  readonly stderr: string;
  /**
   The error code that kept the program from starting at all, as `ENOENT` for a program `PATH` does not hold and `E2BIG`
   for an argument list the kernel refused, or nothing when it started.
   */
  readonly startErrorCode?: string;
};

/**
 What to run: the program, its arguments, where, and what to give and keep.
 */
export type ProgramRequest = {
  /**
   Program name, found on `PATH`, or a path.
   */
  readonly file: string;
  /**
   Arguments, passed as they are with no shell between; a Windows batch shim is the one exception, since
   `cmd.exe` starts it with escaping.
   */
  readonly args: readonly string[];
  /**
   Text for the program's standard input; the program gets no standard input when it is left out.
   */
  readonly input?: string;
  /**
   Whether to return standard output instead of printing it, or `'bytes'` to also return the exact bytes it wrote.
   */
  readonly captureStdout?: boolean | 'bytes';
  /**
   Directory to run in.
   */
  readonly cwd: string;
  /**
   Whether a program that could not be started is reported as an error annotation; a caller that reads the failure code
   itself passes false and says its own line.
   */
  readonly reportStartFailure?: boolean;
  /**
   Environment variables added to this process's own for the child; undefined leaves the environment inherited.
   */
  readonly env?: Readonly<Record<string, string>>;
  /**
   Whether to return standard error instead of printing it.
   */
  readonly captureStderr?: boolean;
  /**
   Whether standard error is discarded, like `2>/dev/null`.
   */
  readonly discardStderr?: boolean;
  /**
   Whether what is captured is also printed to the step's own output as it arrives, like `tee`, so a program that hangs
   until the job's time ends has still shown what it did.
   */
  readonly echoCaptured?: boolean;
};

/**
 Runs a program and waits for it.

 Standard error passes through to the step's own unless captured or discarded. Standard output passes through unless
 `captureStdout` is set, which is `$(...)`. A program that cannot be started prints a message naming it and gives status
 127, like `bash`.

 @param file - Program name, found on `PATH`, or a path

 @param args - Arguments, passed as they are with no shell between

 @param input - Text for the program's standard input; the program gets no standard input when it is left out

 @param captureStdout - Whether to return standard output instead of printing it

 @param cwd - Directory to run in

 @param reportStartFailure - Whether a program that could not be started is reported as an error annotation

 @param env - Environment variables added to this process's own for the child

 @param captureStderr - Whether to return standard error instead of printing it

 @param discardStderr - Whether standard error is discarded

 @param echoCaptured - Whether what is captured is also printed as it arrives

 @returns The status and, when captured, the standard output and error

 @example
 ```ts
 const { status, } = await runProgram({ file: 'tar', args: ['--version',], cwd: process.cwd(), },);
 ```
 */
export async function runProgram(
  {
    file,
    args,
    input,
    captureStdout = false,
    cwd,
    reportStartFailure = true,
    env,
    captureStderr = false,
    discardStderr = false,
    echoCaptured = false,
  }: ProgramRequest,
): Promise<ProgramResult> {
  /**
   Environment the child starts with, which Windows program lookup also searches.
   */
  const environment = env === undefined ? process.env : {
    ...process.env,
    ...env,
  };
  /**
   The program, its arguments and whether Windows starts it through `cmd.exe`.
   */
  const launch = await windowsProgramLaunch({
    file,
    args,
    cwd,
    environment,
  },);
  /**
   The child, with standard error shared with the step unless captured or discarded.
   */
  const child = spawn(
    launch.file,
    [...launch.args,],
    {
      cwd,
      ...(env === undefined ? {} : { env: environment, }),
      ...(launch.shell ? { shell: true, } : {}),
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        captureStdout === false ? 'inherit' : 'pipe',
        discardStderr ? 'ignore' : captureStderr ? 'pipe' : 'inherit',
      ],
    },
  );
  /**
   Pieces of captured standard output.
   */
  const pieces: Buffer[] = [];
  child.stdout
    ?.on(
    'data',
    function collectStdout(chunk: Buffer,) {
      pieces.push(chunk,);
      if (echoCaptured) process.stdout
        .write(chunk,);
    },
    );
  /**
   Pieces of captured standard error.
   */
  const errorPieces: string[] = [];
  child.stderr
    ?.setEncoding('utf8',)
    .on(
    'data',
    function collectStderr(chunk: string,) {
      errorPieces.push(chunk,);
      if (echoCaptured) process.stderr
        .write(chunk,);
    },
    );
  // A child that exits before it reads its input closes the pipe; its own status is what the step reports.
  child.stdin
    ?.on(
    'error',
    function ignoreClosedInput() {
        // Nothing to do: the status below says how the child ended.
    },
    )
    .end(input,);
  /**
   What the program left, with its captured standard output decoded as text and, when asked for, as its bytes.

   @param status - the status the program ended with

   @returns what the program left
   */
  function answerOf(status: number,): ProgramResult {
    /**
     The captured standard output as bytes.
     */
    const stdoutBytes = Buffer.concat(pieces,);
    return {
      status,
      stdout: stdoutBytes.toString('utf8',),
      stderr: errorPieces.join('',),
      ...(captureStdout === 'bytes' ? { stdoutBytes, } : {}),
    };
  }
  try {
    /**
     How the child ended.
     */
    await once(
      child,
      'close',
    );
    /**
     The status the child ended with.
     */
    const status = child.exitCode
      ?? (SIGNAL_STATUS_BASE + (constants.signals[child.signalCode ?? 'SIGTERM'] ?? 0));
    return answerOf(status,);
  }
  catch (error) {
    // `once` rejects when the program could not be started (a missing file, no permission to run it, an argument list the
    // kernel refused), and the error's own `code` says which.
    /**
     The error code of a program that never started, when the failure carries one.
     */
    const startErrorCode = ((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && ((typeof error.code) === 'string')
      ? error.code
      : undefined;
    if (reportStartFailure) {
      process.stderr
        .write(`::error::The program ${file} could not be started (${String(error,)}). Install it on the runner or put it on PATH before this step; the step ends with status ${String(COMMAND_NOT_FOUND_STATUS,)}, as a shell does for a missing command.\n`,);
    }
    return {
      status: COMMAND_NOT_FOUND_STATUS,
      stdout: '',
      stderr: '',
      ...(startErrorCode === undefined ? {} : { startErrorCode, }),
    };
  }
}

/**
 Runs a program and ends the step with its status when that is not 0, like a command under `set -e`.

 @param request - What {@link runProgram} takes; the program's standard output passes through to the step

 @throws {@link StepExitError} With the program's own status when it is not 0

 @example
 ```ts
 await runProgramOrEnd({ file: 'podman', args: ['--version',], cwd: process.cwd(), },);
 ```
 */
export async function runProgramOrEnd(request: ProgramRequest,): Promise<void> {
  /**
   What the program left.
   */
  const { status, } = await runProgram(request,);
  if (status !== 0)
    throw new StepExitError(status,);
}

//endregion Running programs
