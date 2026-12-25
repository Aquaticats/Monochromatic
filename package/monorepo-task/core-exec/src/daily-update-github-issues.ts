/**
 Writing the issue of each package that turned red on GitHub on the daily update's commits.

 @module
 */

import { movesFor, } from './daily-update-check-moves.ts';
import type { AwaitingCommits, } from './daily-update-check-state.ts';
import type { Broken, } from './daily-update-github-judgment.ts';
import { renderIssue, } from './daily-update-issue-text.ts';
import { historyForReport, } from './daily-update-landed-commits.ts';
import {
  PNPM_LOCK_FILE,
  pnpmImporterMoves,
  toolchainMoves,
} from './daily-update-lock-moves.ts';
import type {
  CheckEffects,
  MoveSource,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 Writes the issue of each package one check found broken.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the report

 @param broken - the packages, all of one check

 @param awaiting - the update's commits that check had no result of

 @param problems - where problems for the owner are collected

 @returns the issues

 @example
 ```ts
 const issues = await issuesFor({ effects, checkEffects, broken: [], awaiting, problems: [], },);
 ```
 */
export async function issuesFor({
  effects,
  checkEffects,
  broken,
  awaiting,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly broken: readonly Broken[];
  readonly awaiting: AwaitingCommits;
  readonly problems: string[];
},): Promise<readonly RenderedIssue[]> {
  /**
   The commits the moves are read between.
   */
  const commits = {
    before: awaiting.before,
    after: awaiting.commits
      .at(-1,)
      ?? awaiting.before,
  };
  /**
   How the repository's toolchain lock moved; the machine-global toolchain is not on GitHub.
   */
  const toolchain = await toolchainMoves({
    checkEffects,
    commits,
    externalBefore: new Map(),
    externalAfter: new Map(),
  },);
  /**
   The workspace lock before and after.
   */
  const [lockBefore, lockAfter,] = await Promise.all([
    checkEffects.fileAt({
      commit: commits.before,
      path: PNPM_LOCK_FILE,
    },),
    checkEffects.fileAt({
      commit: commits.after,
      path: PNPM_LOCK_FILE,
    },),
  ],);
  /**
   How the repository root's own dependencies moved, the compiler and the linter among them.
   */
  const root: MoveSource = {
    source: `${PNPM_LOCK_FILE} root importer`,
    moves: pnpmImporterMoves({
      before: lockBefore,
      after: lockAfter,
      importer: '.',
    },),
  };
  /**
   Commits that landed beside the update's, which can be the cause as well.
   */
  const {
    landedCommits,
    historyUnavailable,
  } = await historyForReport({
    effects,
    problems,
    startHead: commits.before,
    updateCommits: awaiting.commits,
  },);
  return await Promise.all(broken.map(async function issueFor(one: Broken,): Promise<RenderedIssue> {
    /**
     The moves that bear on every package of the check.
     */
    const shared = [
      ...toolchain,
      ...(one.check === 'rust-lint' ? [] : [root,]),
    ].filter(function hasMoves(source: MoveSource,): boolean {
      return source.moves
        .length
        > 0;
    },);
    return renderIssue({
      check: one.check,
      package: one.package,
      resultCommit: one.commit,
      logLines: one.lines,
      updateCommits: awaiting.commits,
      baselineCommit: commits.before,
      landedCommits,
      historyUnavailable,
      moves: await movesFor({
        checkEffects,
        check: one.check,
        package: one.package,
        commits,
        shared,
      },),
    },);
  },),);
}
