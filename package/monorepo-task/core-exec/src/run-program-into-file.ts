/**
 Runs a program with its standard output written to a file byte for byte, the `command > file` of a shell step.

 `runProgram` of the step support decodes captured output as text, which would change the bytes of a release file; this
 hands the program the open file itself.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node before any workspace
 dependency is installed. It closes the file without `await using`, which the Node of a runner image before 24 cannot
 parse.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { open, } from 'node:fs/promises';

import {
  COMMAND_NOT_FOUND_STATUS,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs one program with the file as its standard output and ends the step with its status when it is not zero.

 @param file - Program name or path

 @param args - Arguments passed without a shell

 @param outputFile - File truncated and then written by the program

 @param cwd - Folder the program runs in

 @param input - Text for the program's standard input; the program gets none when it is left out

 @throws {@link StepExitError} With the program's status, 127 when it could not be started

 @example
 ```ts
 await runProgramIntoFileOrEnd({ file: 'sha256sum', args: ['--', 'a',], outputFile: 'SHA256SUMS', cwd: 'assets', },);
 ```
 */
export async function runProgramIntoFileOrEnd(
  {
    file,
    args,
    outputFile,
    cwd,
    input,
  }: {
    readonly file: string;
    readonly args: readonly string[];
    readonly outputFile: string;
    readonly cwd: string;
    readonly input?: string;
  },
): Promise<void> {
  /**
   The open file the program writes to.
   */
  const handle = await open(
    outputFile,
    'w',
  );
  /**
   The program, with standard error shared with the step.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        handle.fd,
        'inherit',
      ],
    },
  );
  // A program that exits before it reads its input closes the pipe; its own status is what the step reports.
  child.stdin
    ?.on(
    'error',
    function ignoreClosedInput() {
        // Nothing to do: the status below says how the program ended.
    },
    )
    .end(input,);
  /**
   Whether the program ran at all: `once` rejects when it could not be started.
   */
  const [ended,] = await Promise.allSettled([once(
    child,
    'close',
  ),],);
  await handle.close();
  if (ended.status === 'rejected') {
    process.stderr
      .write(`::error::The program ${file} could not be started (${String(ended.reason,)}). Install it on the runner or put it on PATH before this step.\n`,);
    throw new StepExitError(COMMAND_NOT_FOUND_STATUS,);
  }
  if (child.exitCode !== 0)
    throw new StepExitError(child.exitCode ?? 1,);
}
