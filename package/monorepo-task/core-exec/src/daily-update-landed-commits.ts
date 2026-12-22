/**
 The commits that landed on the branch during the daily update's run, not made by the update, so a check that turned red
 is not blamed on the update alone.

 @module
 */

import { landedCommitsText, } from './daily-update-issue-text.ts';
import type {
  DailyUpdateEffects,
  LandedCommit,
} from './daily-update-run-types.ts';

/**
 Lists the commits that landed on the branch during the run, without the update's own commits.

 @param effects - the outside world

 @param startHead - commit the run started at

 @param updateCommits - commits the update made

 @returns commits that landed during the run, newest first, empty when the effects cannot list them

 @example
 ```ts
 await landedCommitsOf({ effects, startHead: 'abc', updateCommits: ['def',], },);
 ```
 */
export async function landedCommitsOf({
  effects,
  startHead,
  updateCommits,
}: {
  readonly effects: DailyUpdateEffects;
  readonly startHead: string;
  readonly updateCommits: readonly string[];
},): Promise<readonly LandedCommit[]> {
  if (effects.commitsLandedSince === undefined)
    return [];
  /**
   Commit object names the update itself made.
   */
  const updateSet = new Set(updateCommits.filter(function exists(commit,) {
    return commit !== '';
  },),);
  return (await effects.commitsLandedSince(startHead,)).filter(function notUpdate(commit,) {
    return !updateSet.has(commit.commit,);
  },);
}

/**
 The report line naming those commits.

 @param commits - commits that landed during the run

 @returns one line, empty when none landed

 @example
 ```ts
 landedCommitsLogLines([{ commit: 'abc', subject: 'a change', },],);
 ```
 */
export function landedCommitsLogLines(commits: readonly LandedCommit[],): readonly string[] {
  if (commits.length === 0)
    return [];
  return [
    `Commits that landed on the branch during the run, not made by the update: ${landedCommitsText(commits,)}.`,
  ];
}

/**
 Read the history used for attribution separately from the update and its check results.

 @param effects - access to the local Git history and journal

 @param startHead - known start of the interval, empty if that read failed

 @param updateCommits - commits attributed to the update itself

 @param problems - private notification details, including any local Git diagnostic

 @returns commits that can be named and whether a missing history must be disclosed

 @example
 ```ts
 await historyForReport({ effects, startHead, updateCommits, problems, },);
 ```
 */
export async function historyForReport({
  effects,
  startHead,
  updateCommits,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly startHead: string;
  readonly updateCommits: readonly string[];
  readonly problems: string[];
},): Promise<{
  readonly landedCommits: readonly LandedCommit[];
  readonly historyUnavailable: boolean;
}> {
  if (startHead === '')
    return {
      landedCommits: [],
      historyUnavailable: true,
    };
  try {
    return {
      landedCommits: await landedCommitsOf({
        effects,
        startHead,
        updateCommits,
      },),
      historyUnavailable: false,
    };
  }
  catch (error) {
    /**
     The issue pass and final notification can see the same failure.
     */
    const problem = `The daily update could not check for other commits during the run. Git reported ${String(error,)}`;
    effects.log(problem,);
    if (!problems.includes(problem,))
      problems.push(problem,);
    return {
      landedCommits: [],
      historyUnavailable: true,
    };
  }
}
