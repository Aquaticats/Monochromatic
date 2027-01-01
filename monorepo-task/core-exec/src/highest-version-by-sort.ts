/**
 The newest of several dotted version texts, as GNU `sort --version-sort` orders them, which the release step programs
 compare versions with, as the shell steps they replaced did.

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
 Orders versions with `sort --unique --version-sort` and returns the last one.

 @param versions - Version texts without line breaks, at least one

 @returns The newest of them

 @throws {@link StepExitError} With `sort`'s own status when it fails

 @example
 ```ts
 const newest = await highestVersion(['2.4', '2.39',],); // '2.39'
 ```
 */
export async function highestVersion(versions: readonly string[],): Promise<string> {
  /**
   What `sort` printed, one version per line, oldest first.
   */
  const sorted = await runProgram({
    file: 'sort',
    args: [
      '--unique',
      '--version-sort',
    ],
    input: versions.map(function line(version: string,): string {
      return `${version}\n`;
    },)
      .join('',),
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (sorted.status !== 0)
    throw new StepExitError(sorted.status,);
  return withoutTrailingLineBreaks(sorted.stdout,)
    .split('\n',)
    .at(-1,)
    ?? '';
}
