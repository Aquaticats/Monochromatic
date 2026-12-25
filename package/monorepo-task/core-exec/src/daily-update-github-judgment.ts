/**
 Judging what one of GitHub's push checks says: which of its red packages turned red on a tree that holds the daily
 update's commits, and whether a later run must look at those commits again.

 @module
 */

import type { AwaitingCommits, } from './daily-update-check-state.ts';
import {
  type GithubVerdict,
  type LogAnswer,
  packageLinesOf,
  readCheckLog,
} from './daily-update-github-checks.ts';
import type {
  CheckEffects,
  GithubCheckId,
  RedPackage,
} from './daily-update-package-check-types.ts';

/**
 One red package that gets an issue, with the lines that say why.
 */
export type Broken = RedPackage & {
  /**
   The commit the result covers.
   */
  readonly commit: string;
  /**
   The failing lines of the log.
   */
  readonly lines: readonly string[];
};

/**
 What one check's verdict comes to beside the record of the run before.
 */
export type Judged = {
  /**
   The check.
   */
  readonly check: GithubCheckId;
  /**
   The packages to remember as red, absent when the check has no result and none was remembered.
   */
  readonly red?: readonly string[];
  /**
   The packages that get an issue.
   */
  readonly broken: readonly Broken[];
  /**
   Whether a later run must look at the waiting commits again for this check.
   */
  readonly waits: boolean;
};

/**
 One new red package with what its job's log says of it.
 */
type ReadPackage = LogAnswer & {
  /**
   The package folder.
   */
  readonly folder: string;
};

/**
 Reads the log of the job that wrote one check's record and sorts the check's new red packages by it.

 A package the job had no time left to start is red on GitHub without having been looked at; it is neither remembered
 nor reported, so a later run judges it. A package whose build cannot run on GitHub's runner is remembered and not
 reported, because no result of it says anything about the update.

 @param checkEffects - the outside world of the report

 @param check - the check

 @param commit - the commit the result covers

 @param red - every package the result names red

 @param candidates - the red packages that were not red before

 @param covers - whether the result holds every commit that waits

 @returns the judgment

 @throws Error when the log cannot be read

 @example
 ```ts
 const judged = await judgeByLog({ checkEffects, check: 'rust-lint', commit, red, candidates: red, covers: true, },);
 ```
 */
async function judgeByLog({
  checkEffects,
  check,
  commit,
  red,
  candidates,
  covers,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: GithubCheckId;
  readonly commit: string;
  readonly red: readonly string[];
  readonly candidates: readonly string[];
  readonly covers: boolean;
},): Promise<Judged> {
  /**
   The log of the job that wrote the record.
   */
  const log = await readCheckLog({
    checkEffects,
    check,
    commit,
  },);
  /**
   Each new red package with what the log says of it.
   */
  const read = candidates.map(function linesOf(folder: string,): ReadPackage {
    return {
      folder,
      ...packageLinesOf({
        log,
        folder,
      },),
    };
  },);
  /**
   The packages the job had no time left to start.
   */
  const outOfTime = new Set(read.filter(function unstarted(one: ReadPackage,): boolean {
    return one.outOfTime;
  },)
    .map(function folderOf(one: ReadPackage,): string {
      return one.folder;
    },),);
  return {
    check,
    red: red.filter(function wasStarted(folder: string,): boolean {
      return !outOfTime.has(folder,);
    },),
    broken: read.filter(function wasChecked(one: ReadPackage,): boolean {
      return (!one.outOfTime) && (!one.cannotBuild);
    },)
      .map(function brokenOne(one: ReadPackage,): Broken {
        return {
          check,
          package: one.folder,
          commit,
          lines: one.lines,
        };
      },),
    waits: (!covers) || (outOfTime.size > 0),
  };
}

/**
 Judges one check: which red packages are new since the record and turned red on a tree that holds the update's commits.

 @param checkEffects - the outside world of the report

 @param verdict - what the check says

 @param remembered - the red packages of the record, absent when it holds none of this check

 @param awaiting - the update's commits this check has no result of, absent when none waits

 @param problems - where problems for the owner are collected

 @returns the red packages to remember, the ones to report, and whether to look again

 @example
 ```ts
 const judged = await judgeCheck({ checkEffects, verdict, remembered: [], problems: [], },);
 ```
 */
export async function judgeCheck({
  checkEffects,
  verdict,
  remembered,
  awaiting,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly verdict: GithubVerdict;
  readonly remembered?: readonly string[];
  readonly awaiting?: AwaitingCommits;
  readonly problems: string[];
},): Promise<Judged> {
  /**
   The check judged.
   */
  const { check, } = verdict;
  /**
   The answer when nothing new was learned: keep what was remembered.
   */
  const unchanged: Judged = {
    check,
    ...(remembered === undefined ? {} : { red: remembered, }),
    broken: [],
    waits: awaiting !== undefined,
  };
  if (!verdict.found) return unchanged;
  /**
   The commits that wait, none when the check covered every earlier one.
   */
  const waiting = awaiting?.commits ?? [];
  /**
   The oldest and the newest of them.
   */
  const [oldest, newest,] = [
    waiting.at(0,),
    waiting.at(-1,),
  ];
  /**
   Whether the result covers every commit that waits.
   */
  const covers = (newest === undefined) || await checkEffects.isAncestor({
    ancestor: newest,
    descendant: verdict.commit,
  },);
  /**
   Whether the result is of a tree that holds any of the waiting commits, so a new red one can be the update's.
   */
  const afterTheUpdate = (oldest !== undefined) && await checkEffects.isAncestor({
    ancestor: oldest,
    descendant: verdict.commit,
  },);
  /**
   The red packages that were not red before.
   */
  const candidates = afterTheUpdate && (remembered !== undefined)
    ? verdict.red
      .filter(function isNew(folder: string,): boolean {
        return !remembered.includes(folder,);
      },)
    : [];
  if (candidates.length === 0) {
    return {
      check,
      red: verdict.red,
      broken: [],
      waits: !covers,
    };
  }
  try {
    return await judgeByLog({
      checkEffects,
      check,
      commit: verdict.commit,
      red: verdict.red,
      candidates,
      covers,
    },);
  }
  catch (error) {
    problems.push(`The log of GitHub's ${check} check could not be read, so its new red packages wait for the next run: ${String(error,)}`,);
    return {
      ...unchanged,
      waits: true,
    };
  }
}
