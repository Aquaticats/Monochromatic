/**
 Compares a red quick-checks run line by line with `origin/main`, so a landing can leave to `origin/main` what stands there
 too.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  canonicalLinesOf,
  checkBlocksOf,
  textOfCheck,
  type CheckBlock,
} from './land-a-branch-check-output-lines.ts';
import {
  gitLine,
  mainCheckoutOf,
} from './land-a-branch-questions-to-git.ts';
import { run, } from './land-a-branch-running-a-program.ts';

//region The shapes

/**
 What one quick-checks run answered.
 */
export type QuickChecksOutcome = {
  readonly exitStatus: number;
  readonly output: string;
};

/**
 Runs the quick checks in a worktree; a unit test injects its stand-in here.
 */
export type QuickChecksRunner = (request: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base?: string;
  readonly onlyChecks?: readonly string[];
  readonly scriptWorktree?: string;
  /**
   Called with one red check's report while the quick-checks program still runs; true asks it to stop.
   */
  readonly onRed?: (redOutput: string) => Promise<boolean>;
}) => Promise<QuickChecksOutcome>;

/**
 The comparison's answer: the branch output lines that stand on `origin/main`, or why the landing cannot leave them
 to `origin/main`.
 */
export type MainComparison = {
  readonly accepted: boolean;
  readonly findings?: readonly string[];
  readonly reason?: string;
};

//endregion The shapes

//region Comparing with origin/main

/**
 Runs the red checks on `origin/main` with the branch's changed files as input and compares the output line by line.

 @param worktree - the branch worktree

 @param quickChecks - the quick-checks runner

 @param environment - the environment the programs get

 @param output - what the branch's quick-checks run printed

 @param onlyChecks - the only red check names to compare, when the caller names them

 @returns whether every branch output line stands on `origin/main`, with those lines, or why it cannot tell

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
  onlyChecks,
}: {
  readonly worktree: string;
  readonly quickChecks: QuickChecksRunner;
  readonly environment: NodeJS.ProcessEnv;
  readonly output: string;
  readonly onlyChecks?: readonly string[];
},): Promise<MainComparison> {
  /**
   The names to compare, when the caller named them.
   */
  const wanted = onlyChecks === undefined ? undefined : new Set(onlyChecks,);
  /**
   The checks the branch's run failed.
   */
  const redChecks = checkBlocksOf(output,)
    .filter(function isRed(block: CheckBlock,): boolean {
      return block.red && ((wanted === undefined) || wanted.has(block.name,));
    },);
  if (redChecks.length === 0) return { accepted: false, };
  /**
   The commit of `origin/main` the comparison worktree stands on: the newest one the branch holds. `origin/main` itself may
   have moved on since, and a finding mended there would then count as one of the branch.
   */
  const mainCommit = await gitLine({
    cwd: worktree,
    args: [
      'merge-base',
      'HEAD',
      'origin/main',
    ],
    environment,
  },);
  /**
   The branch head, whose diff against `origin/main` names the branch's changed files.
   */
  const branchHead = await gitLine({
    cwd: worktree,
    args: [
      'rev-parse',
      'HEAD',
    ],
    environment,
  },);
  /**
   The main checkout of this repository.
   */
  const mainCheckout = await mainCheckoutOf({
    worktree,
    environment,
  },);
  /**
   The folder in the main checkout that holds its linked worktrees.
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
   The disposable worktree's path; it must not exist before `git worktree add`.
   */
  const comparisonWorktree = join(
    worktreesFolder,
    `origin-main-quick-checks-${randomUUID()}`,
  );
  /**
   Removes the comparison worktree when the comparison ends.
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
        cwd: mainCheckout,
        environment,
      },);
      if (removed.exitStatus !== 0) {
        await run({
          program: 'git',
          args: [
            'worktree',
            'prune',
          ],
          cwd: mainCheckout,
          environment,
        },);
      }
    },
  };
  /**
   Holds the cleanup that removes the comparison worktree when this comparison ends.
   */
  await using _cleanup = cleanup;
  // Started in the main checkout, because an add started in a linked worktree copies its files one by one: under the
  // landing lock that took more than eight minutes on 2026-12-31, while three other landings waited.
  await gitLine({
    cwd: mainCheckout,
    args: [
      'worktree',
      'add',
      '--detach',
      '--quiet',
      comparisonWorktree,
      mainCommit,
    ],
    environment,
  },);
  /**
   What the red checks answered on `origin/main`.
   */
  const mainOutcome = await quickChecks({
    worktree: comparisonWorktree,
    environment,
    base: branchHead,
    onlyChecks: redChecks.map(function nameOf(block: CheckBlock,): string {
      return block.name;
    },),
    scriptWorktree: worktree,
  },);
  /**
   The comparison run's check blocks by name.
   */
  const mainBlocks = new Map<string, CheckBlock>();
  for (const block of checkBlocksOf(mainOutcome.output,)) mainBlocks.set(
    block.name,
    block,
  );
  /**
   Each main check's comparable output lines by check name.
   */
  const mainLinesByName = new Map<string, ReadonlySet<string>>();
  await Promise.all([...mainBlocks.values(),].map(async function linesOfBlock(block: CheckBlock,): Promise<void> {
    /**
     The check's output text.
     */
    const text = await textOfCheck({
      worktree: comparisonWorktree,
      reasons: block.reasons,
    },);
    mainLinesByName.set(
      block.name,
      new Set(canonicalLinesOf({
        text,
        root: comparisonWorktree,
      },),),
    );
  },),);
  /**
   Each branch red check's comparable output lines.
   */
  const branchLines = await Promise.all(redChecks.map(async function linesOfRed(block: CheckBlock,): Promise<readonly string[]> {
    /**
     The check's output text.
     */
    const text = await textOfCheck({
      worktree,
      reasons: block.reasons,
    },);
    return canonicalLinesOf({
      text,
      root: worktree,
    },);
  },),);
  /**
   The branch lines shown as findings left to `origin/main`, without repeats.
   */
  const findings: string[] = [];
  /**
   The lines already added to {@link findings}.
   */
  const seen = new Set<string>();
  for (const [index, block,] of redChecks.entries()) {
    /**
     The same check's lines on `origin/main`.
     */
    const mainLines = mainLinesByName.get(block.name,);
    if (mainLines === undefined) {
      return {
        accepted: false,
        reason: `the check "${block.name}" did not run on origin/main`,
      };
    }
    /**
     This branch check's comparable output lines.
     */
    const lines = branchLines[index] ?? [];
    if (lines.length === 0) return { accepted: false, };
    for (const line of lines) {
      if (!mainLines.has(line,)) {
        return {
          accepted: false,
          reason: `only this branch prints: ${line.trim()}`,
        };
      }
      /**
       The line without leading spaces, for recognising structural lines.
       */
      const head = line.trimStart();
      if (head.startsWith('$ ',)) continue;
      if (seen.has(line,)) continue;
      seen.add(line,);
      findings.push(line,);
    }
  }
  return {
    accepted: true,
    findings,
  };
}

//endregion Comparing with origin/main
