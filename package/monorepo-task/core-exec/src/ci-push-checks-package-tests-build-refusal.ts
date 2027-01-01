/**
 Judging whether one step before a package's tests keeps them from running.

 Imports only `node:` builtins and sibling modules that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OxlintProgramAnswer, } from './ci-push-checks-oxlint-program.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Judging one step before the tests

/**
 Why one package's tests cannot run after one of its builds.
 */
export type BuildRefusal = {
  /**
   Whether the build failed or could not be done here at all.
   */
  readonly verdict: 'failed' | 'not-looked-at';
  /**
   Why, in words a reader acts on.
   */
  readonly reason: string;
  /**
   What the build printed.
   */
  readonly output: string;
  /**
   The task reference that does the step again.
   */
  readonly task: string;
};

/**
 Whether one step before a package's tests keeps them from running.

 @param built - what the step left

 @param named - what was built or run, as the package under test would call it

 @param task - the task reference that does the step again

 @returns why the tests cannot run, or nothing

 @example
 ```ts
 buildRefusalOf({ built: { status: 1, stdout: '' }, named: 'it', task: '//package/a/core:build' });
 ```
 */
export function buildRefusalOf({
  built,
  named,
  task,
}: {
  readonly built: OxlintProgramAnswer;
  readonly named: string;
  readonly task: string;
},): Absence<BuildRefusal> {
  if (built.unavailable !== undefined) {
    return present({
      verdict: 'not-looked-at',
      reason: `${named} cannot be built here: ${built.unavailable}`,
      output: built.stdout,
      task,
    },);
  }
  if (built.status === 0) return NOTHING_FOUND;
  return present({
    verdict: 'failed',
    reason: `${named} failed with exit status ${String(built.status,)}`,
    output: built.stdout,
    task,
  },);
}

//endregion Judging one step before the tests
