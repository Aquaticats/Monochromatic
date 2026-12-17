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
  makeTheFoldersAToolMakesIn,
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
   Whether the unit may write the whole checkout, so that nothing is closed to it.

   Why: a unit with closed folders works in a user namespace of its own, where `gh` finds no login (issue 6998), and it holds a copy
   of every worktree's mount (issue 6992). The owner, 2026-12-16: "Protection: prefer allow when something useful has to be blocked
   too."
   */
  readonly theCheckoutStaysOpen?: boolean;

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
    // The checkout's `.cache` is where this repository's tools install their launchers and guards, and systemd leaves a writable
    // path that is not there out of the unit's namespace, so a tool that made the folder under the run's read-only checkout would
    // be refused. The folder is made here, right before the unit is asked for, so a start refused earlier makes nothing.
    await makeTheFoldersAToolMakesIn({ checkoutFolder: request.checkoutFolder, },);
    if (request.theCheckoutStaysOpen === true) {
      return {
        foldersAUnitCannotWrite: [],
        foldersAUnitMustWrite: [],
      };
    }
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
