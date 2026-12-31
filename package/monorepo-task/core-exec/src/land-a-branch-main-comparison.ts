/**
 Runs the red quick checks again on `origin/main` with the branch's changed files as their input, and decides whether
 every finding the branch's run found stands on `origin/main` too.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  comparisonCommitsOf,
  gitOutput,
} from './land-a-branch-main-tree.ts';
import { mainCheckoutOf, } from './land-a-branch-questions-to-git.ts';
import { run, } from './land-a-branch-running-a-program.ts';
import {
  quickCheckFindingsOf,
  type QuickCheckFindings,
} from './land-a-branch-quick-check-findings.ts';

//region The shapes the landing reads

/**
 What one quick-checks run answered.
 */
type QuickChecksOutcome = {
  readonly exitStatus: number;
  readonly output: string;
};

/**
 Runs the quick checks in a worktree, optionally only named rows against a base commit.
 */
type QuickChecksRunner = (request: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
}) => Promise<QuickChecksOutcome>;

/**
 The comparison's answer: the branch findings that stand on `origin/main`, or why the landing cannot leave them to
 `origin/main`.
 */
export type MainComparison = {
  readonly accepted: boolean;
  readonly findings?: readonly string[];
  readonly reason?: string;
};

//endregion The shapes the landing reads

//region The comparison

/**
 Runs the red checks on `origin/main` with the branch's changed files as input and compares the findings.

 @param worktree - the branch worktree

 @param quickChecks - the quick-checks runner

 @param environment - the environment the programs get

 @param output - what the branch's quick-checks run printed

 @returns whether every branch finding stands on `origin/main`, with those findings, or why it cannot tell

 @example
 ```ts
 await acceptRedFindingsOnMain({ worktree, quickChecks, environment, output });
 ```
 */
export async function acceptRedFindingsOnMain({
  worktree,
  quickChecks,
  environment,
  output,
}: {
  readonly worktree: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly output: string;
},): Promise<MainComparison> {
  /**
   Every check result of the branch's run.
   */
  const branchResults = await quickCheckFindingsOf({
    output,
    worktree,
  },);
  /**
   The checks the branch's run failed.
   */
  const redChecks = branchResults.filter(function isRed(result,): boolean {
    return result.red;
  },);
  if (redChecks.length === 0) return { accepted: false, };
  for (const check of redChecks) {
    if (check.findings === undefined) {
      return {
        accepted: false,
        reason: `the finding of "${check.name}" cannot be told apart safely`,
      };
    }
  }
  /**
   The commit of `origin/main` the branch's checks saw.
   */
  const mainCommit = (await gitOutput({
    args: [
      'rev-parse',
      'origin/main',
    ],
    cwd: worktree,
    environment,
  },)).trim();
  /**
   The commit of the branch head.
   */
  const branchHead = (await gitOutput({
    args: [
      'rev-parse',
      'HEAD',
    ],
    cwd: worktree,
    environment,
  },)).trim();
  /**
   The main checkout of this repository.
   */
  const mainCheckout = await mainCheckoutOf({
    worktree,
    environment,
  },);
  /**
   The folder in the main checkout's cache that holds the disposable comparison worktree.
   */
  const scratchFolder = join(
    mainCheckout,
    '.cache',
    'land-a-branch-on-main',
  );
  await mkdir(
    scratchFolder,
    { recursive: true, },
  );
  /**
   The folder in the main checkout that holds the repository's linked worktrees.
   */
  const worktreesFolder = join(
    mainCheckout,
    '.claude',
    'worktrees',
  );
  await mkdir(
    worktreesFolder,
    { recursive: true, },
  );
  /**
   The disposable folder holding the synthetic index.
   */
  const temporaryParent = await mkdtemp(join(
    scratchFolder,
    'origin-main-',
  ),);
  /**
   The comparison worktree's path; it must not exist before `git worktree add`.
   */
  const comparisonWorktree = join(
    worktreesFolder,
    `origin-main-quick-checks-${randomUUID()}`,
  );
  /**
   Removes the comparison worktree and its disposable folder when the comparison ends.
   */
  const cleanup: AsyncDisposable = {
    async [Symbol.asyncDispose]() {
      /**
       What removing the comparison worktree answered.
       */
      const removed = await run({
        program: 'git',
        args: [
          'worktree',
          'remove',
          '--force',
          comparisonWorktree,
        ],
        cwd: worktree,
        environment,
      },);
      if (removed.exitStatus !== 0) {
        await run({
          program: 'git',
          args: [
            'worktree',
            'prune',
          ],
          cwd: worktree,
          environment,
        },);
      }
      await rm(
        temporaryParent,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
  /**
   Holds the cleanup that removes the comparison worktree when this comparison ends.
   */
  await using _cleanup = cleanup;
  await gitOutput({
    args: [
      'worktree',
      'add',
      '--detach',
      '--quiet',
      comparisonWorktree,
      mainCommit,
    ],
    cwd: worktree,
    environment,
  },);
  /**
   The synthetic base and head commits the comparison worktree runs from.
   */
  const { baseCommit, } = await comparisonCommitsOf({
    mainCommit,
    branchHead,
    branchWorktree: worktree,
    comparisonWorktree,
    temporaryParent,
    environment,
  },);
  /**
   What the red checks answered on `origin/main`.
   */
  const mainOutcome = await quickChecks({
    worktree: comparisonWorktree,
    environment,
    base: baseCommit,
    onlyChecks: redChecks.map(function nameOf(check,): string {
      return check.name;
    },),
    scriptWorktree: worktree,
  },);
  /**
   Every check result of the run on `origin/main`.
   */
  const mainResults = await quickCheckFindingsOf({
    output: mainOutcome.output,
    worktree: comparisonWorktree,
  },);
  /**
   The main results by check name.
   */
  const mainByName = new Map<string, QuickCheckFindings>();
  for (const result of mainResults) mainByName.set(
    result.name,
    result,
  );
  /**
   The branch findings that stand on `origin/main`, without repeats.
   */
  const accepted = new Set<string>();
  for (const check of redChecks) {
    /**
     The same check's result on `origin/main`.
     */
    const mainResult = mainByName.get(check.name,);
    if (mainResult === undefined) {
      return {
        accepted: false,
        reason: `the check "${check.name}" did not run on origin/main`,
      };
    }
    if (mainResult.findings === undefined) {
      return {
        accepted: false,
        reason: `the finding of "${check.name}" on origin/main cannot be told apart safely`,
      };
    }
    /**
     Every finding `origin/main`'s run of this check reported.
     */
    const mainFindings = new Set(mainResult.findings,);
    for (const finding of check.findings ?? []) {
      if (!mainFindings.has(finding,)) {
        return {
          accepted: false,
        };
      }
      accepted.add(finding,);
    }
  }
  return {
    accepted: true,
    findings: [...accepted,],
  };
}

//endregion The comparison
