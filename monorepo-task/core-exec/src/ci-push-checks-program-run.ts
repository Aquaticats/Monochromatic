/**
 Running one program the check chooser reads through, without a shell and within its output and time bounds.

 @module
 */

import {
  spawn,
  type ChildProcessWithoutNullStreams,
} from 'node:child_process';
import { once, } from 'node:events';
import { text as readText, } from 'node:stream/consumers';

import { SelectionError, } from './ci-push-checks-error.ts';
import type { ProgramRun, } from './ci-push-checks-types.ts';

//region Running the two programs the check chooser reads through

/**
 The longest a single `git` or `gh` read may take before it is ended, in milliseconds.

 A read that never returns would hold the whole workflow, and the step's own timeout would fail the run without naming
 which read stalled.
 */
const PROGRAM_DEADLINE_MILLISECONDS = 120_000;

/**
 The most one read may answer, in bytes.

 The tree listing of this repository is a few megabytes; the cap is what keeps a runaway answer from filling the runner's
 memory while staying far above anything a real answer reaches.
 */
const MAX_OUTPUT_BYTES = 67_108_864;

/**
 The status a read reports when the program ended without a status of its own, through the deadline, which is a failure.
 */
const UNREADABLE_STATUS = 1;

/**
 Runs one program without a shell, so no value it is given can become shell syntax.

 @param program - the program's own name, which stands once in front of its arguments

 @param args - the arguments after the program's name

 @param input - what is written to the program's standard input, or an empty string for a program that reads none

 @returns its status, its standard output and its standard error

 @throws {@link SelectionError} when the program cannot be started at all, which is not a failed read

 @example
 ```ts
 await runProgram({ program: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runProgram({
  program,
  args,
  input = '',
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<ProgramRun> {
  /**
   The child, whose deadline ends a read that never returns.
   */
  const child = spawn(
    program,
    [...args,],
    {
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      timeout: PROGRAM_DEADLINE_MILLISECONDS,
      windowsHide: true,
    },
  );
  /**
   What writing the child's input raised, if anything. A child that ends before it reads its input closes the pipe, and
   the write then fails with EPIPE; that child's own status and standard error say why it ended. Run 47671491057 lost
   Git's message because the EPIPE had no listener and ended this program before the child's answer was read.
   */
  const inputState: {
    error?: NodeJS.ErrnoException
  } = {};
  child.stdin
    .on(
    'error',
    function keepInputError(error: NodeJS.ErrnoException,): void {
      inputState.error = error;
    },
    );
  child.stdin
    .end(
    input,
    'utf8',
    );
  try {
    /**
     Both of the child's streams, collected as they arrive.
     */
    const [stdout, stderr, closed] = await Promise.all([
      readText(child.stdout,),
      readText(child.stderr,),
      once(
        child,
        'close',
      ),
    ],);
    /**
     The close event's own arguments, which no reader of them narrows for us.
     */
    const outcome: readonly unknown[] = closed;
    /**
     The status the child ended with, which a deadline replaces with no status at all.
     */
    const code = (typeof outcome[0]) === 'number' ? outcome[0] : UNREADABLE_STATUS;
    if ((stdout.length > MAX_OUTPUT_BYTES) || (stderr.length > MAX_OUTPUT_BYTES)) {
      throw new SelectionError(`${program} answered more than ${String(MAX_OUTPUT_BYTES,)} bytes`,);
    }
    /**
     What writing the child's input raised, if anything.
     */
    const inputError = inputState.error;
    if ((inputError !== undefined) && (inputError.code !== 'EPIPE')) {
      throw new SelectionError(`${program} could not be given its input: ${String(inputError,)}`,);
    }
    return {
      code,
      stdout,
      stderr,
    };
  }
  catch (error) {
    if (error instanceof SelectionError) throw error;
    throw new SelectionError(`${program} could not be started: ${String(error,)}`,);
  }
}

//endregion Running the two programs the check chooser reads through
