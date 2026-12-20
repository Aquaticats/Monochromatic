/**
 One landing: find the branch whose name equals `find` or is the one whose name holds it, merge it into `main` in the
 main checkout with the settings' subject and body, leave main untouched on a conflict, remove the branch's worktree
 with the unforced `git worktree remove`, run the checks, settle the issues only when every check is green, and print
 `LANDED` or `RED`.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  appendHandledKey,
  branchNamedBy,
  keyOfBranch,
} from './branch-and-key-of-a-landing.ts';
import { runChecksOfALanding, } from './checks-of-a-landing.ts';
import {
  type LandingSettings,
  conflictLinesShownOf,
} from './landing-settings.ts';
import {
  type Report,
  bracketedListTextOf,
  secondsTextOf,
  timedLineOf,
  withoutTerminalColors,
} from './landing-report.ts';
import { withLandingLock, } from './lock-of-a-landing.ts';
import {
  conflictCheckOf,
  isAlreadyOnMain,
  mainCommitOf,
  mainIsFree,
  mergeBranchIntoMain,
  treeEqualsHeadOf,
  undoFailedMerge,
} from './merging-a-finished-branch.ts';
import type { RunCommand, } from './run-command.ts';
import { settleIssuesOfALanding, } from './settling-issues-of-a-landing.ts';
import {
  installPackageLinksIfLockMoved,
  removeWorktreesOfBranch,
  standingWorktreesOf,
} from './worktrees-of-a-finished-branch.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 How many trailing characters of a failed merge's output the refusal shows.
 */
const MERGE_FAILURE_CHARACTERS = 900;

/**
 How many trailing characters of the package-link install's output the line shows.
 */
const LINKS_FAILURE_CHARACTERS = 300;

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

 @returns the failing checks when they ran, or the reason they did not run

 @example
 ```ts
 const ran = await checksAfterMergeOf({ checks: [], checkoutFolder: '/repo', commit: 'abc123', stateFolder: '/state', timeoutMilliseconds: 60_000, git, run, report, });
 ```
 */
async function checksAfterMergeOf({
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
},): Promise<{ readonly red: readonly string[] } | { readonly checksNotRun: string }> {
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
      },),
    };
  }
  catch (error) {
    return { checksNotRun: checksNotRunTextOf({ error, }), };
  }
}

/**
 What one landing was given besides its settings file.
 */
export type LandingContext = {
  /**
   The main checkout the merge and the checks run in.
   */
  readonly checkoutFolder: string;

  /**
   The folder of Pi runs, which the key is read from.
   */
  readonly runsFolder: string;

  /**
   The state folder holding the session's handled and unmerged files and each check's log.
   */
  readonly stateFolder: string;

  /**
   The GitHub repository the issue settlement names.
   */
  readonly repository: string;

  /**
   How long one check may take.
   */
  readonly checkTimeoutMilliseconds: number;

  /**
   The lock directory that serializes the merge onto main and the commit, not the checks.
   */
  readonly lockFolder: string;

  /**
   How long the landing waits for the lock before its merge.
   */
  readonly lockWaitSeconds: number;

  /**
   How one git question is run.
   */
  readonly git: GitRunner;

  /**
   How one other command is run.
   */
  readonly run: RunCommand;

  /**
   Where the command's lines go.
   */
  readonly report: Report;

  /**
   Where a refused landing's line goes.
   */
  readonly errorReport: Report;
};

/**
 What one landing ended with: its process status, whether the branch is on main, and whether a check after the merge was red.
 */
export type LandingOutcome = {
  /**
   The process status: zero when the landing and its checks ended green, one otherwise.
   */
  readonly status: number;

  /**
   Whether the branch is on main after this landing, by this merge or an earlier one.
   */
  readonly landed: boolean;

  /**
   Whether a check after the merge failed, which leaves the branch on main with the verdict `RED`.
   */
  readonly red: boolean;

  /**
   Why the checks after the merge did not run, which leaves the branch on main with its checks not run.
   */
  readonly checksNotRun?: string;

  /**
   Why the issue settlement after a green landing failed, which leaves the branch on main with its issues not all settled.
   */
  readonly settlementFailure?: string;
};

/**
 Lands one branch from its settings.

 @param settings - the landing's settings and the folders, commands and reports it uses
 
 @param context - one of the fields the request names.

 @returns what the landing ended with: its status, whether the branch is on main, and whether a check was red

 @throws BranchSelectionError when `find` names no single branch

 @example
 ```ts
 const outcome = await landOneBranch({ settings, context, });
 ```
 */
export async function landOneBranch({
  settings,
  context,
}: {
  readonly settings: LandingSettings;
  readonly context: LandingContext;
},): Promise<LandingOutcome> {
  /**
   The one branch the settings' text names.
   */
  const branch = await branchNamedBy({
    git: context.git,
    checkoutFolder: context.checkoutFolder,
    find: settings.find,
  },);
  /**
   The key the session's state files name this branch by.
   */
  const key = await keyOfBranch({
    branch,
    runsFolder: context.runsFolder,
    stateFolder: context.stateFolder,
  },);
  /**
   What the merge check against main said.
   */
  const checked = await conflictCheckOf({
    git: context.git,
    checkoutFolder: context.checkoutFolder,
    branch,
  },);
  /**
   The conflicted paths the check named, at most the few the branch line shows.
   */
  const shown = conflictLinesShownOf(checked.conflictLines,);
  /**
   The branch line's conflict part: empty when the merge is clean.
   */
  const conflictPart = (checked.status === 0) ? '' : ` ${bracketedListTextOf(shown,)}`;
  context.report(`${timedLineOf({ line: `${branch} | key ${key} | conflicts ${String(checked.status,)}${conflictPart}`, },)}\n`,);
  // The check above only reports the conflicts on the branch line: the merge is asked anyway, because only the Git
  // wrapper's merge decides whether every conflict is a configured built file it rebuilds, and a real conflict is parked
  // or aborted and taken back there without moving main.
  /**
   What the locked merge step ended with, and the commit the checks read.
   */
  const locked = await withLandingLock({
    lockFolder: context.lockFolder,
    waitSeconds: context.lockWaitSeconds,
    // Reason: only the merge onto main, its commit and the main checkout's package links must not interleave with another
    // landing or commit; the checks worktree, its package links and the checks run beside those of another landing, so this
    // lock is released before them.
    run: async function mergeUnderLandingLock() {
      /**
       Whether main already holds the branch.
       */
      const alreadyLanded = await isAlreadyOnMain({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
        ancestor: branch,
      },);
      if (alreadyLanded) {
        context.report(`${timedLineOf({ line: 'is on main already', },)}\n`,);
        return {
          failed: false as const,
          mergedNow: false as const,
          mergedCommit: await mainCommitOf({
            git: context.git,
            checkoutFolder: context.checkoutFolder,
          },),
        };
      }
      /**
       Whether main is on its own branch with no merge open.
       */
      const free = await mainIsFree({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
      },);
      if (!free) {
        context.errorReport('main is not free\n',);
        return { failed: true as const, };
      }
      /**
       The commit main stood at before the merge.
       */
      const previous = await mainCommitOf({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
      },);
      /**
       When the git merge command began, which its own timing line reports.
       */
      const mergeBegan = Date.now();
      /**
       What the merge answered.
       */
      const merged = await mergeBranchIntoMain({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
        branch,
        subject: settings.subject,
        body: settings.body,
      },);
      /**
       How many seconds the git merge command alone took.
       */
      const mergeSeconds = secondsTextOf(Date.now() - mergeBegan,);
      /**
       The commit main stands at now.
       */
      const current = await mainCommitOf({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
      },);
      if ((merged.status !== 0) || (current === previous)) {
        await undoFailedMerge({
          git: context.git,
          checkoutFolder: context.checkoutFolder,
          branch,
        },);
        /**
         What the merge printed, without colour codes.
         */
        const output = withoutTerminalColors(`${merged.stdout}${merged.stderr}`,);
        if ((merged.status !== 0)
          && output.toLowerCase()
            .includes('conflict',)) {
          context.errorReport('NOT merged: conflicts\n',);
        }
        else {
          context.errorReport(`NOT merged\n${output.slice(-MERGE_FAILURE_CHARACTERS,)}\n`,);
        }
        return { failed: true as const, };
      }
      /**
       What the checkout's index and status say right after the merge.
       */
      const tree = await treeEqualsHeadOf({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
      },);
      context.report(`${timedLineOf({
        line: `merge exit ${String(merged.status,)} | moved | tree equals index: ${String(tree.treeEqualsIndex,)} | status lines ${String(tree.statusLines,)}`,
      },)}\n`,);
      /**
       How many worktrees stand now, which the merge timing line reports for issue 7013.
       */
      const standing = await standingWorktreesOf({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
      },);
      context.report(`git merge alone took ${mergeSeconds} s with ${String(standing,)} worktrees standing (issue 7013)\n`,);
      /**
       What the package-link install answered, when the lock moved.
       */
      const links = await installPackageLinksIfLockMoved({
        git: context.git,
        checkoutFolder: context.checkoutFolder,
        previous,
        current,
        run: context.run,
      },);
      if (links.answered !== undefined) {
        /**
         The install's output, cut to its trailing characters when it failed.
         */
        const tail = (links.answered
          .status
          === 0)
          ? ''
          : ` ${withoutTerminalColors(`${links.answered
            .stdout}${links.answered
              .stderr}`,)
            .slice(-LINKS_FAILURE_CHARACTERS,)}`;
        context.report(`${timedLineOf({ line: `package links exit ${String(links.answered
          .status,)}${tail}`, },)}\n`,);
      }
      return {
        failed: false as const,
        mergedNow: true as const,
        mergedCommit: current,
      };
    },
  },);
  if (locked.failed) {
    return {
      status: 1,
      landed: false,
      red: false,
    };
  }
  /**
   The commit main stands at after the merge, which the checks read and no uncommitted file in the checkout touches.
   */
  const { mergedCommit, } = locked;
  if (locked.mergedNow) {
    await appendHandledKey({
      stateFolder: context.stateFolder,
      key,
      runsFolder: context.runsFolder,
    },);
    await removeWorktreesOfBranch({
      git: context.git,
      checkoutFolder: context.checkoutFolder,
      branch,
      report: context.report,
    },);
  }
  /**
   What the checks after the merge ended with: the failing checks, or why they did not run.
   */
  const ranChecks = await checksAfterMergeOf({
    checks: settings.checks,
    checkoutFolder: context.checkoutFolder,
    commit: mergedCommit,
    stateFolder: context.stateFolder,
    timeoutMilliseconds: context.checkTimeoutMilliseconds,
    git: context.git,
    run: context.run,
    report: context.report,
  },);
  if ('checksNotRun' in ranChecks) {
    context.report(`${timedLineOf({ line: `CHECKS NOT RUN, no issue touched: ${branch} landed on main and its checks were not run: ${ranChecks.checksNotRun}`, },)}\n`,);
    return {
      status: 1,
      landed: true,
      red: false,
      checksNotRun: ranChecks.checksNotRun,
    };
  }
  /**
   The checks that failed after the merge.
   */
  const { red, } = ranChecks;
  if (red.length > 0) {
    context.report(`${timedLineOf({ line: `RED, no issue touched: ${bracketedListTextOf(red,)} (${branch} landed on main and a check after the merge is red)`, },)}\n`,);
    return {
      status: 1,
      landed: true,
      red: true,
    };
  }
  /**
   The `gh` calls that failed while settling the landed branch's issues.
   */
  const settlementFailures = await settleIssuesOfALanding({
    close: settings.close,
    note: settings.note,
    repository: context.repository,
    checkoutFolder: context.checkoutFolder,
    run: context.run,
    report: context.report,
  },);
  if (settlementFailures.length > 0) {
    /**
     The failed settlement calls as one line.
     */
    const failureText = settlementFailures.join('; ',);
    context.report(`${timedLineOf({ line: `ISSUE SETTLEMENT FAILED: ${branch} landed on main and its issues were not all settled: ${failureText}`, },)}\n`,);
    return {
      status: 1,
      landed: true,
      red: false,
      settlementFailure: failureText,
    };
  }
  context.report(`${timedLineOf({ line: `LANDED ${branch}`, },)}\n`,);
  return {
    status: 0,
    landed: true,
    red: false,
  };
}
