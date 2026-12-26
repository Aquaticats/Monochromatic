/**
 Forwards a guest command's captured streams and exit status, kept apart from
 the run command so the command line can call it without loading a run's report
 modules.

 @module
 */

import type { ExecResult, } from './guest-exec.ts';

//region Forwarding

/**
 Write each captured stream once and set `process.exitCode` only for a guest command failure.

 @param result - guest command output to forward unchanged for exec and run

 @example
 ```ts
 forwardBackendResult({ stdout: 'done', stderr: '', exitCode: 0 });
 ```
 */
export function forwardBackendResult(result: Readonly<ExecResult>,): void {
  if (result.stdout
    .length
    > 0)
    process.stdout
      .write(result.stdout,);
  if (result.stderr
    .length
    > 0)
    process.stderr
      .write(result.stderr,);
  if (result.exitCode
    !== 0)
    process.exitCode = result.exitCode;
}

//endregion Forwarding
