/**
 Runs the checks after a landing's merge, answering either the failing checks or one line naming why they could not run, and
 the checks worktree a failed removal left behind.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { runChecksOfALanding, } from './checks-of-a-landing.ts';
import {
  type Report,
  withoutTerminalColors,
} from './landing-report.ts';
import type {
  RunCommand,
} from './run-command.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 Turns a failure after the merge that stopped the checks from running into one line naming why.

 @param error - what the checks work stopped with

 @returns the failure as one line, without terminal colour codes

 @example
 ```ts
 const reason = checksNotRunTextOf({ error: new Error('pnpm could not relink the worktree'), });
 ```
 */
function checksNotRunTextOf({ error, }: { readonly error: unknown },): string {
  return withoutTerminalColors(caughtValueText(error,))
    .split('\n',)
    .join(' ',)
    .trim();
}

/**
 Runs the checks after a merge, answering either the failing checks or one line naming why they could not run.

 @param checks - the checks the settings name

 @param checkoutFolder - the main checkout the checks worktree is made from

 @param commit - the merged commit the checks run on

 @param stateFolder - the folder each check's log goes in

 @param timeoutMilliseconds - the bound on one check

 @param git - how git is asked

 @param run - how a check is run

 @param report - where each check's line goes

 @returns the failing checks when they ran, or the reason they did not run, and the checks worktree left behind when one was

 @example
 ```ts
 const ran = await checksAfterMergeOf({ checks: [], checkoutFolder: '/repo', commit: 'abc123', stateFolder: '/state', timeoutMilliseconds: 60_000, git, run, report, });
 ```
 */
export async function checksAfterMergeOf({
  checks,
  checkoutFolder,
  commit,
  stateFolder,
  timeoutMilliseconds,
  git,
  run,
  report,
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
  readonly commit: string;
  readonly stateFolder: string;
  readonly timeoutMilliseconds: number;
  readonly git: GitRunner;
  readonly run: RunCommand;
  readonly report: Report;
},): Promise<{
  readonly red: readonly string[];
  readonly worktreeLeft?: string;
} | {
  readonly checksNotRun: string;
  readonly worktreeLeft?: string;
}> {
  /**
   What became of the checks worktree's removal, which the disposal sets before this answer is read.
   */
  const removal: { leftBehind?: string } = {};
  try {
    return {
      red: await runChecksOfALanding({
        checks,
        checkoutFolder,
        commit,
        stateFolder,
        timeoutMilliseconds,
        git,
        run,
        report,
        removal,
      },),
      ...((removal.leftBehind === undefined) ? {} : { worktreeLeft: removal.leftBehind, }),
    };
  }
  catch (error) {
    return {
      checksNotRun: checksNotRunTextOf({ error, }),
      ...((removal.leftBehind === undefined) ? {} : { worktreeLeft: removal.leftBehind, }),
    };
  }
}
