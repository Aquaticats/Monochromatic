import { spawn } from 'node:child_process';
import { once } from 'node:events';

import { caughtValueText } from '@monochromatic-dev/caught-value-core/ts';

import { failureExitCode } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import { resolveProgramExecutable, } from './program-executable.ts';

/**
 One program call: what to start, with which arguments, and where.
 */
export type ProgramCall = {
  readonly program: string;
  /**
   Arguments, each passed as one argument; no shell reads them.
   */
  readonly args: readonly string[];
  /**
   Absolute working directory.
   */
  readonly cwd: string;
  /**
   Milliseconds after which the running program is ended, when the caller bounds it in time.
   */
  readonly timeoutMilliseconds?: number;
};

/**
 What a finished program left behind.
 */
export type ProgramResult = {
  /**
   Exit status; the failure status when a signal ended the program.
   */
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Run a program to completion without a shell and report how it ended without judging it.

 @param program - executable name or path

 @param args - arguments, each passed as one argument

 @param cwd - absolute working directory

 @param capture - true to collect standard output and error, false to pass the caller's streams through

 @returns the exit status and the captured text (empty when not captured)

 @throws CrateReleaseError when the program cannot be started, for example because it is not installed

 @example
 ```ts
 await spawnProgram({ program: 'cargo', args: ['--version'], cwd: '/repo', capture: true });
 ```
 */
export async function spawnProgram({
  program,
  args,
  cwd,
  capture,
  timeoutMilliseconds,
}: ProgramCall & {
  readonly capture: boolean;
}): Promise<ProgramResult> {
  /**
   Absolute executable resolved without the runner's PATH.
   */
  const executable = await resolveProgramExecutable({
    program,
    cwd,
  },);
  /**
   The running child.
   */
  const child = spawn(
    executable,
    [...args],
    {
      cwd,
      stdio: capture ? [
        'ignore',
        'pipe',
        'pipe',
      ] : 'inherit',
    },
  );
  /**
   Standard output chunks as they arrive.
   */
  const outChunks: Buffer[] = [];
  /**
   Standard error chunks as they arrive.
   */
  const errorChunks: Buffer[] = [];
  child.stdout
    ?.on(
    'data',
    function collectOut(chunk: Buffer) {
      outChunks.push(chunk);
    },
    );
  child.stderr
    ?.on(
    'data',
    function collectError(chunk: Buffer) {
      errorChunks.push(chunk);
    },
    );
  /**
   Whether the caller's bound ended the program, in a cell because the timer callback updates it.
   */
  const boundState = { timedOut: false };
  /**
   Timer that ends a program past the caller's bound.
   */
  const timer = timeoutMilliseconds === undefined
    ? undefined
    : setTimeout(
      function endSlowProgram() {
        boundState.timedOut = true;
        child.kill('SIGKILL');
      },
      timeoutMilliseconds,
    );
  try {
    /**
     Arguments of the close event: the exit code, then the signal, once the streams have closed.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    if (timer !== undefined)
      clearTimeout(timer);
    /**
     Exit code, which is not a number when a signal ended the child.
     */
    const [code] = closed;
    /**
     What the program printed on standard error.
     */
    const stderr = Buffer.concat(errorChunks)
      .toString('utf8');
    return {
      status: (typeof code) === 'number' ? code : failureExitCode,
      stdout: Buffer.concat(outChunks)
        .toString('utf8'),
      stderr: boundState.timedOut && (timeoutMilliseconds !== undefined)
        ? `${stderr}${stderr === '' ? '' : '\n'}timed out after ${String(timeoutMilliseconds)} ms`
        : stderr,
    };
  }
  catch (error) {
    if (timer !== undefined)
      clearTimeout(timer);
    throw new CrateReleaseError(
      `Could not run ${program} in ${cwd}: ${caughtValueText(error)}. Is ${program} installed in the checkout's tool exposure directory or a system program directory?`,
      { cause: error },
    );
  }
}
