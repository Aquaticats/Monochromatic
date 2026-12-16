/**
 Runs one command for a matrix cell under the caller's logger and optional time bound.

 Captured stdout and stderr are kept in the thrown error when the command fails, so the harness failure record carries
 the output that explains a failed cell. A cell that outlives its timeout is killed with SIGKILL by an abort deadline,
 and its error names the bound and still carries the output captured before the kill.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

/**
 Runs one cell's command and returns its stdout when it exits successfully.

 A successful run forwards its stderr to `l` as a warning. A failed run's captured stdout and stderr are placed in the
 thrown error's message, and a command that outlives its timeout is killed with SIGKILL and its error names the bound.

 @param file - executable or command path

 @param args - executable arguments

 @param l - logger tagged with the backend that runs the cell

 @param timeout - milliseconds the command may run before it is killed; absent means no time bound

 @returns stdout from the execution

 @throws Error when the command fails or the timeout kills it, with captured output and any bound in the message

 @example
 ```ts
 await runCellCommand({ file: 'podman', args: ['run', '--rm', 'ubuntu:latest'], l, timeout: 60_000 });
 ```
 */
export async function runCellCommand({
  file,
  args,
  l,
  timeout,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly l: Logger;
  readonly timeout?: number;
},): Promise<string> {
  /**
   Deadline signal that kills a cell with SIGKILL when the bound passes; Node's spawn `timeout` only sends SIGTERM,
   which a child can handle or ignore and outlive the bound
   (`doc/troubleshooting/nano-spawn-timeout-is-not-a-hard-deadline.md`).
   */
  const deadline = timeout === undefined ? undefined : AbortSignal.timeout(timeout,);
  /**
   Spawn options; a fresh abort signal marks only this cell's own deadline.
   */
  const options = deadline === undefined
    ? {}
    : {
      signal: deadline,
      killSignal: 'SIGKILL' as const,
    };

  try {
    /**
     Successful spawn result, carrying stdout and stderr.
     */
    const result = await spawn(
      file,
      [...args,],
      options,
    );
    if (result.stderr !== '') l.warn(result.stderr,);
    return result.stdout;
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError)) throw error;
    /**
     Captured streams nano-spawn attaches to its failure, in stream order, skipping empty ones.
     */
    const output = [
      error.stdout,
      error.stderr,
    ]
      .filter(function isNotBlank(part: string,): boolean {
        return part !== '';
      },)
      .join('\n',);
    if ((timeout !== undefined) && (deadline?.aborted === true)) {
      /**
       Message naming the bound that ended this cell, with any output captured before the kill.
       */
      const timeoutMessage = `matrix cell timed out after ${String(timeout,)} ms and was killed`;
      throw new Error(
        output === '' ? timeoutMessage : `${timeoutMessage}\n${output}`,
        { cause: error, },
      );
    }
    if (output === '') throw error;
    throw new Error(
      `${error.message}\n${output}`,
      { cause: error, },
    );
  }
}
