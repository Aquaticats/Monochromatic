/**
 What a built program prints for `--version` in an empty environment, which the release step programs compare with the
 version being released.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node before any workspace
 dependency is installed.

 @module
 */

import {
  runProgram,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

/**
 Runs `env --ignore-environment <program> --version`, so the answer depends on no variable of the runner.

 @param program - Path of the program, relative to the current folder or absolute

 @returns What it printed, without its trailing line breaks

 @throws {@link StepExitError} With the program's status when it fails

 @example
 ```ts
 const line = await versionLineOf('dist/monochromatic-ide',);
 ```
 */
export async function versionLineOf(program: string,): Promise<string> {
  /**
   What the program printed.
   */
  const printed = await runProgram({
    file: 'env',
    args: [
      '--ignore-environment',
      program,
      '--version',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  return withoutTrailingLineBreaks(printed.stdout,);
}
