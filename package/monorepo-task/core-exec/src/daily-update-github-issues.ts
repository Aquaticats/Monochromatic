/**
 Writing the issue of each package that turned red on GitHub on the daily update's commits.

 @module
 */

import { movesFor, } from './daily-update-check-moves.ts';
import type { Waiting, } from './daily-update-check-state.ts';
import type { Broken, } from './daily-update-github-judgment.ts';
import { renderIssue, } from './daily-update-issue-text.ts';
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
import type { LandedCommit, } from './daily-update-run-types.ts';

/**
 The commits between two pushes that the update did not make.

 @param checkEffects - the outside world of the report

 @param from - commit of the push that passed

 @param to - commit of the push that found red

 @param updateCommits - the update's commits

 @returns the other commits and whether they could be read

 @example
 ```ts
 await otherCommitsOf({ checkEffects, from: 'a', to: 'b', updateCommits: [], },);
 ```
 */
async function otherCommitsOf({
  checkEffects,
  from,
  to,
  updateCommits,
}: {
  readonly checkEffects: CheckEffects;
  readonly from: string;
  readonly to: string;
  readonly updateCommits: readonly string[];
},): Promise<{
  readonly otherCommits: readonly LandedCommit[];
  readonly historyUnavailable: boolean;
}> {
  try {
    /**
     Every commit of the range.
     */
    const between = await checkEffects.commitsBetween({
      from,
      to,
    },);
    return {
      otherCommits: between.filter(function isOther({ commit, },): boolean {
        return !updateCommits.includes(commit,);
      },),
      historyUnavailable: false,
    };
  }
  catch (error) {
    process.stderr
      .write(`daily-update: the commits between ${from} and ${to} could not be read: ${String(error,)}\n`,);
    return {
      otherCommits: [],
      historyUnavailable: true,
    };
  }
}

/**
 Writes the issue of each package one waiting entry found broken.

 @param checkEffects - the outside world of the report

 @param broken - the packages, all of the entry's check

 @param waiting - the entry

 @returns the issues

 @example
 ```ts
 const issues = await issuesFor({ checkEffects, broken: [], waiting, },);
 ```
 */
export async function issuesFor({
  checkEffects,
  broken,
  waiting,
}: {
  readonly checkEffects: CheckEffects;
  readonly broken: readonly Broken[];
  readonly waiting: Waiting;
},): Promise<readonly RenderedIssue[]> {
  if (broken.length === 0) return [];
  /**
   The commits the moves are read between.
   */
  const commits = {
    before: waiting.before,
    after: waiting.commits
      .at(-1,)
      ?? waiting.before,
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
   The issues, one package at a time, so that a night that broke a hundred packages does not start hundreds of `git`
   processes at once, whose failures would read as locks that did not move.
   */
  const issues: RenderedIssue[] = [];
  for (const one of broken) {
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
    /* oxlint-disable eslint/no-await-in-loop -- one package's reads at a time. */
    issues.push(renderIssue({
      check: one.check,
      package: one.package,
      passedCommit: one.passedCommit,
      resultCommit: one.commit,
      noLaterRunTested: one.noLaterRunTested,
      logLines: one.lines,
      updateCommits: waiting.commits,
      ...await otherCommitsOf({
        checkEffects,
        from: one.passedCommit,
        to: one.commit,
        updateCommits: waiting.commits,
      },),
      moves: await movesFor({
        checkEffects,
        check: one.check,
        package: one.package,
        commits,
        shared,
      },),
    },),);
    /* oxlint-enable eslint/no-await-in-loop */
  }
  return issues;
}
