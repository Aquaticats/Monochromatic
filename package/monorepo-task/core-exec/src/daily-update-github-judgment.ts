/**
 Judging one update run's commits against one of GitHub's push checks: what was red in the last push before them, against
 what is red in the first push that holds them.

 The first push that holds them is asked and not the newest one, because every later push adds other people's commits,
 which the update would be blamed for.

 @module
 */

import type { Waiting, } from './daily-update-check-state.ts';
import {
  type CheckRecord,
  packageLinesOf,
  type PushCheckRun,
  readCheckLog,
} from './daily-update-github-checks.ts';
import type {
  CheckEffects,
  GithubCheckId,
  RedPackage,
} from './daily-update-package-check-types.ts';

/**
 One package that turned red, with what says so.
 */
export type Broken = RedPackage & {
  /**
   The commit of the push before the update that the check passed it at.
   */
  readonly passedCommit: string;
  /**
   The commit of the push that found it red.
   */
  readonly commit: string;
  /**
   The failing lines of that push's log.
   */
  readonly lines: readonly string[];
};

/**
 What judging one waiting entry came to.
 */
export type Judged = {
  /**
   The entry judged.
   */
  readonly waiting: Waiting;
  /**
   The packages that turned red.
   */
  readonly broken: readonly Broken[];
  /**
   What still waits, absent when the entry is settled.
   */
  readonly remaining?: Waiting;
};

/**
 Reads the records of one run, at most once for the whole report.
 */
export type RecordsOfRun = (run: PushCheckRun,) => Promise<ReadonlyMap<GithubCheckId, CheckRecord>>;

/**
 The newest push before the update that holds a record of the check.

 @param checkEffects - the outside world of the report

 @param check - the check

 @param before - commit the repository was at before the update

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @returns the run and what it names red, or an empty list when no listed run is of the history before the update

 @example
 ```ts
 const [baseline,] = await baselineOf({ checkEffects, check: 'rust-lint', before: 'a', runs: [], recordsOf, },);
 ```
 */
async function baselineOf({
  checkEffects,
  check,
  before,
  runs,
  recordsOf,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: GithubCheckId;
  readonly before: string;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
},): Promise<readonly {
  readonly commit: string;
  readonly red: readonly string[];
}[]> {
  for (const run of runs) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the runs are asked newest first and the first one answers, so asking them at once would read jobs the answer never needs.
    if (!(await checkEffects.isAncestor({
      ancestor: run.headSha,
      descendant: before,
    },)))
      continue;
    /**
     What the push's job says of the check.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the same walk.
    const record = (await recordsOf(run,)).get(check,);
    if (record !== undefined) {
      return [{
        commit: run.headSha,
        red: record.red,
      },];
    }
  }
  return [];
}

/**
 The listed push runs whose commit holds a commit, oldest first.

 @param checkEffects - the outside world of the report

 @param commit - the commit

 @param runs - the push runs, newest first

 @returns the runs

 @example
 ```ts
 await runsHolding({ checkEffects, commit: 'a', runs: [], },);
 ```
 */
async function runsHolding({
  checkEffects,
  commit,
  runs,
}: {
  readonly checkEffects: CheckEffects;
  readonly commit: string;
  readonly runs: readonly PushCheckRun[];
},): Promise<readonly PushCheckRun[]> {
  /**
   Whether each run's commit holds the commit.
   */
  const holds = await Promise.all(runs.map(async function holdsIt(run: PushCheckRun,): Promise<boolean> {
    return await checkEffects.isAncestor({
      ancestor: commit,
      descendant: run.headSha,
    },);
  },),);
  return runs.filter(function held(
    _run: PushCheckRun,
    at: number,
  ): boolean {
    return holds[at] === true;
  },)
    .toReversed();
}

/**
 Judges one waiting entry over the pushes that hold the update's commits, oldest first, until every package in question
 has been looked at.

 The first push whose job checked the commits says which packages are in question: the red ones that were not red before.
 A package its job had no time left to start is asked of the next push, because the push checks start it there. A package
 whose build cannot run on GitHub's runner is let go, because no result of it says anything about the update.

 @param checkEffects - the outside world of the report

 @param waiting - the entry

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @param problems - where problems for the owner are collected

 @returns the packages that turned red and what still waits

 @throws Error when a record or a log cannot be read

 @example
 ```ts
 const judged = await judgeOverRuns({ checkEffects, waiting, runs: [], recordsOf, problems: [], },);
 ```
 */
async function judgeOverRuns({
  checkEffects,
  waiting,
  runs,
  recordsOf,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly waiting: Waiting;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly problems: string[];
},): Promise<Judged> {
  /**
   The entry's check, the commit before and the update's commits.
   */
  const {
    check,
    before,
    commits,
  } = waiting;
  /**
   What is known as the walk goes: the packages still in question, absent until a push that holds the commits has
   checked them, and the commit they were passing at.
   */
  const walk: {
    pending?: readonly string[];
    passedCommit: string;
  } = {
    ...(waiting.packages === undefined ? {} : { pending: waiting.packages, }),
    passedCommit: waiting.passedCommit ?? before,
  };
  /**
   The packages that turned red.
   */
  const broken: Broken[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each push decides what is asked of the next one. */
  for (const run of await runsHolding({
    checkEffects,
    commit: commits.at(-1,) ?? before,
    runs,
  },)) {
    /**
     What this push's job says of the check, absent when it holds no result of its own.
     */
    const record = (await recordsOf(run,)).get(check,);
    if ((record === undefined) || (!record.own)) continue;
    if (walk.pending === undefined) {
      /**
       What was red before the update.
       */
      const [baseline,] = await baselineOf({
        checkEffects,
        check,
        before,
        runs,
        recordsOf,
      },);
      if (baseline === undefined) {
        problems.push(`No listed push from before ${commits.at(-1,) ?? before} holds a result of ${check}, so nothing tells what the update broke there.`,);
        return {
          waiting,
          broken: [],
        };
      }
      walk.passedCommit = baseline.commit;
      walk.pending = record.red
        .filter(function isNew(folder: string,): boolean {
          return !baseline.red
            .includes(folder,);
        },);
    }
    /**
     The packages in question that this push names red.
     */
    const redHere = walk.pending
      .filter(function isRed(folder: string,): boolean {
        return record.red
          .includes(folder,);
      },);
    /**
     The log that says why, read only when some package is red.
     */
    const log = redHere.length === 0 ? '' : await readCheckLog({
      checkEffects,
      check,
      run,
    },);
    /**
     The packages this push's job had no time left to start.
     */
    const unstarted: string[] = [];
    for (const folder of redHere) {
      /**
       What the log says of the package.
       */
      const said = packageLinesOf({
        log,
        folder,
      },);
      if (said.outOfTime)
        unstarted.push(folder,);
      else if (!said.cannotBuild) {
        broken.push({
          check,
          package: folder,
          passedCommit: walk.passedCommit,
          commit: run.headSha,
          lines: said.lines,
        },);
      }
    }
    walk.pending = unstarted;
    if (unstarted.length === 0) break;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (walk.pending === undefined) {
    return {
      waiting,
      broken,
      remaining: waiting,
    };
  }
  return walk.pending
    .length
    === 0
    ? {
      waiting,
      broken,
    }
    : {
      waiting,
      broken,
      remaining: {
        check,
        before,
        commits,
        packages: walk.pending,
        passedCommit: walk.passedCommit,
      },
    };
}

/**
 Judges one waiting entry; a read that fails leaves the whole entry for the next run and reports nothing of it now.

 @param checkEffects - the outside world of the report

 @param waiting - the entry

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @param problems - where problems for the owner are collected

 @returns the packages that turned red and what still waits

 @example
 ```ts
 const judged = await judgeWaiting({ checkEffects, waiting, runs: [], recordsOf, problems: [], },);
 ```
 */
export async function judgeWaiting({
  checkEffects,
  waiting,
  runs,
  recordsOf,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly waiting: Waiting;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly problems: string[];
},): Promise<Judged> {
  try {
    return await judgeOverRuns({
      checkEffects,
      waiting,
      runs,
      recordsOf,
      problems,
    },);
  }
  catch (error) {
    problems.push(`GitHub's ${waiting.check} results could not be read, so they are read by the next run: ${String(error,)}`,);
    return {
      waiting,
      broken: [],
      remaining: waiting,
    };
  }
}
