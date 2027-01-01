/**
 Running the package-lock check over one finished run's branch, reporting its line, and adding that line to the run's summary.

 @module
 */

import { addLineToARunsSummary, } from './adding-a-line-to-a-runs-summary.ts';
import {
  type PnpmLockCheckAnswer,
  checkPnpmLockOfABranch,
} from './the-pnpm-lock-a-finished-runs-branch-owes.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 The field a run's summary holds the line this step reports in, which is absent for a branch whose lock agrees.
 */
export const PACKAGE_LOCK_FIELD = 'packageLock';

/**
 Runs the package-lock check over one finished run's branch, reports its line, and adds that line to the run's summary.

 A failure of the check never throws, so the run continues to end as it would have.

 @param request - the run's name and folder, its branch's start and worktree, and where the line is reported

 @returns the line the check answered with, or nothing when there is nothing to say

 @example
 ```ts
 await writeThePnpmLockCheckOfAFinishedRun({ runName: 'copy-route', runFolder: '/runs/copy-route-1', base: 'main', worktree: '/repo/.claude/worktrees/pi-copy-route', readOnlyInMain: false, git, report: console.log, });
 ```
 */
export async function writeThePnpmLockCheckOfAFinishedRun(request: {
  readonly runName: string;
  readonly runFolder: string;
  readonly base: string;
  readonly worktree: string;
  readonly readOnlyInMain: boolean;
  readonly git: GitRunner;
  readonly report: (line: string) => void;
},): Promise<PnpmLockCheckAnswer> {
  /**
   What checking the branch answered.
   */
  const answer = await checkPnpmLockOfABranch({
    base: request.base,
    worktree: request.worktree,
    readOnlyInMain: request.readOnlyInMain,
    git: request.git,
  },);
  if (answer.line !== undefined) {
    request.report(`${request.runName}: ${answer.line}`,);
    /**
     What writing the line into the run's summary answered.
     */
    const written = await addLineToARunsSummary({
      runFolder: request.runFolder,
      line: answer.line,
      field: PACKAGE_LOCK_FIELD,
    },);
    if (written.problem !== undefined) {
      request.report(`${request.runName}: the line for the summary could not be written: ${written.problem}`,);
    }
  }
  return answer;
}
