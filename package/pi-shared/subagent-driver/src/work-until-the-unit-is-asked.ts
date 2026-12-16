/**
 The part of a start that runs after the worktree and the run folder exist and before the run's unit is asked for: the folders a unit
 may write, read once the worktree Git made is there.

 Why it is one function: this step can still refuse, and a refusal leaves a worktree and a run folder behind. A refusal is recorded in
 the run's own folder first, so a person who finds the leftovers and the next start of the same name can read what happened rather
 than guess.

 @module
 */

import {
  type FileSystemOfARun,
  fileSystemOfARun,
} from './file-system-of-a-run.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';
import { recordARefusedStart, } from './what-a-refused-start-kept.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

/**
 What the part of a start after the worktree needs.

 @example
 ```ts
 const fileSystem = await workUntilTheUnitIsAsked({ runName: 'a', checkoutFolder: '/repo', worktree: '/repo/.claude/worktrees/pi-a', runFolder: '/runs/a-1', branch: 'fix/a', readOnlyInMain: false, git, });
 ```
 */
export type StartAfterTheWorktree = {
  /**
   The run's name.
   */
  readonly runName: string;

  /**
   The checkout the run's launcher works in.
   */
  readonly checkoutFolder: string;

  /**
   Where the run works.
   */
  readonly worktree: string;

  /**
   The run's own folder, which the start made.
   */
  readonly runFolder: string;

  /**
   The branch the run's work goes on.
   */
  readonly branch: string;

  /**
   Whether the run works in the checkout itself.
   */
  readonly readOnlyInMain: boolean;

  /**
   How one git question is run.
   */
  readonly git: GitRunner;
};

/**
 Reads the folders the run's unit may write, and records any refusal in the run's own folder before throwing it.

 @param request - the run, its folders, and how one git question is run

 @returns the folders the run's unit may and may not write

 @throws whatever the step refused with, after the refusal is recorded in the run's own folder

 @example
 ```ts
 const fileSystem = await workUntilTheUnitIsAsked({ runName: 'a', checkoutFolder: '/repo', worktree: '/repo/.claude/worktrees/pi-a', runFolder: '/runs/a-1', branch: 'fix/a', readOnlyInMain: false, git, });
 ```
 */
export async function workUntilTheUnitIsAsked(request: StartAfterTheWorktree,): Promise<FileSystemOfARun> {
  try {
    return await fileSystemOfARun({
      git: request.git,
      checkoutFolder: request.checkoutFolder,
      worktree: request.worktree,
      runFolder: request.runFolder,
      worksInTheCheckoutItself: request.readOnlyInMain,
    },);
  }
  catch (error) {
    await recordARefusedStart({
      runFolder: request.runFolder,
      worktree: request.worktree,
      branch: request.branch,
      // A refusal this start records in its own words, whatever was thrown.
      reason: ((Error.isError(error,)) ? error.message : caughtValueText(error,)),
    },);
    throw error;
  }
}
