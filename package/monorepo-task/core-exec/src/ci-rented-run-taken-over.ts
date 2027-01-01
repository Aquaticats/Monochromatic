/**
 How the job of a check takes over what a rented machine found, when the plan sent the check there
 (doc/decision/ci-provider.md).

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  appendToRunnerFile,
  requiredEnvironment,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Takes over the state for the check's record and its red, when this leg stands for a rented machine.

 @param check - the check in words, for the log

 @returns whether the leg stands for a rented machine, so nothing is left to do here

 @throws {@link StepExitError} With status 1 when the check was red there or did not run

 @example
 ```ts
 if (await tookOverTheRentedRun('The Rust tests')) return;
 ```
 */
export async function tookOverTheRentedRun(check: string,): Promise<boolean> {
  if (process.env
    .RENTED
    !== 'true')
    return false;
  /**
   How the job on the rented machine ended, in GitHub's word.
   */
  const result = requiredEnvironment('RENTED_RESULT',);
  /**
   Which crates were red there, empty when the check did not get to them.
   */
  const recordState = requiredEnvironment('RENTED_RECORD_STATE',);
  say(`${check} ran on a rented machine, in the job of this run that names it; it ended with ${result}.`,);
  if (recordState !== '')
    await appendToRunnerFile({
      variable: 'GITHUB_OUTPUT',
      text: `record-state=${recordState}\n`,
    },);
  if (result !== 'success') throw new StepExitError(1,);
  return true;
}
