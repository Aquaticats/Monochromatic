/**
 Judging one update run's commits against one of GitHub's push checks: what was red in the last push before them, against
 what is red in the first push that holds them.

 The first push that holds them is asked for what the update broke and not the newest one, because every later push adds
 other people's commits, which the update would be blamed for. The newest finished run with a record of the same check is
 asked separately whether a package is still red, because only the newest record says what is left to do.

 @module
 */

import { RUNS_READ_LIMIT, } from './ci-push-checks-records.ts';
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
 One package a run found red that a newer record passed.
 */
export type PassedLater = {
  /**
   The check.
   */
  readonly check: GithubCheckId;
  /**
   The package folder.
   */
  readonly package: string;
  /**
   The run that found it red.
   */
  readonly foundRun: PushCheckRun;
  /**
   The newer run whose record passed it.
   */
  readonly passedRun: PushCheckRun;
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
   The packages that turned red and are still red in the newest record.
   */
  readonly broken: readonly Broken[];
  /**
   The packages found red earlier that a newer record passed.
   */
  readonly passedLater: readonly PassedLater[];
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
 What asking the newest finished run that holds a record of one check came to.
 */
export type NewestRecord =
  | {
    readonly kind: 'record';
    readonly run: PushCheckRun;
    readonly record: CheckRecord
  }
  | { readonly kind: 'none'; }
  | { readonly kind: 'unreadable'; };

/**
 Asks the newest finished run that holds a record of one check, optionally only among runs newer than one run.

 A run whose records cannot be read answers unreadable, and a run list without a record answers none; both count as still
 red for a package. Only the newest runs the store reads are asked, so an old record past that window is not looked for.

 @param check - the check

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @param after - skip this run and every older one

 @param problems - where a read failure is told to the owner

 @returns the record, none, or unreadable

 @example
 ```ts
 const newest = await newestRecordOf({ check: 'rust-lint', runs: [], recordsOf, problems: [], },);
 ```
 */
export async function newestRecordOf({
  check,
  runs,
  recordsOf,
  after,
  problems,
}: {
  readonly check: GithubCheckId;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly after?: PushCheckRun;
  readonly problems: string[];
},): Promise<NewestRecord> {
  /**
   Where the run to start after stands in the list, absent when no run is skipped or it is not listed.
   */
  const at = after === undefined ? 0 : runs.findIndex(function isAfter(run: PushCheckRun,): boolean {
    return run.id === after.id;
  },);
  /**
   The runs whose records can answer, newest first.
   */
  const candidates = after === undefined
    ? runs
    : at < 0 ? [] : runs.slice(
      0,
      at,
    );
  for (const run of candidates.slice(
    0,
    RUNS_READ_LIMIT,
  )) {
    /**
     What the run recorded.
     */
    let records: ReadonlyMap<GithubCheckId, CheckRecord> = new Map();
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the runs are asked newest first and the first record answers.
      records = await recordsOf(run,);
    }
    catch (error) {
      problems.push(`GitHub's ${check} result of run ${String(run.id,)} could not be read, so the package counts as still red: ${String(error,)}`,);
      return { kind: 'unreadable', };
    }
    /**
     What the run says of the check.
     */
    const record = records.get(check,);
    // A carried record names no result of its own run, so it says nothing of the packages at that head.
    if ((record !== undefined) && record.own)
      return {
        kind: 'record',
        run,
        record,
      };
  }
  return { kind: 'none', };
}

/**
 The newest push before the update that holds a record of the check, looked for in as many runs as the push checks' own
 plan reads records of.

 @param checkEffects - the outside world of the report

 @param check - the check

 @param before - commit the repository was at before the update

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @returns the run and what it names red, or an empty list when none of those runs holds a record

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
  /**
   The runs of the history before the update that held no record.
   */
  const without: PushCheckRun[] = [];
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
    without.push(run,);
    if (without.length === RUNS_READ_LIMIT) break;
  }
  return [];
}

/**
 The listed push runs whose commit holds a commit, newest first.

 The push runs of `main` are of its successive heads, so newest first every run that holds the commit comes before the
 first one that does not, and the walk stops there. Git is asked about one run at a time: hundreds of `git` processes at
 once fail to start on a loaded computer, and a commit they could not ask about is not a commit a run lacks. A newest run
 whose commit this checkout has not fetched is passed over.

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
   The runs that hold the commit.
   */
  const holding: PushCheckRun[] = [];
  for (const run of runs) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one `git` process at a time, and the answer says whether to go on.
    if (await checkEffects.isAncestor({
      ancestor: commit,
      descendant: run.headSha,
    },))
      holding.push(run,);
    else if (holding.length > 0)
      break;
  }
  return holding;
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
   The packages that are still red.
   */
  const broken: Broken[] = [];
  /**
   The packages a newer record passed.
   */
  const passedLater: PassedLater[] = [];
  /**
   The pushes that hold the update's commits, newest first.
   */
  const holding = await runsHolding({
    checkEffects,
    commit: commits.at(-1,) ?? before,
    runs,
  },);
  /**
   The oldest of them, after which the list holds the pushes from before the update.
   */
  const oldest = holding.at(-1,);
  /* oxlint-disable eslint/no-await-in-loop -- each push decides what is asked of the next one. */
  for (const run of holding.toReversed()) {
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
        runs: runs.slice(runs.indexOf(oldest ?? run,) + 1,),
        recordsOf,
      },);
      if (baseline === undefined) {
        problems.push(`No listed push from before ${commits.at(-1,) ?? before} holds a result of ${check}, so nothing tells what the update broke there.`,);
        return {
          waiting,
          broken: [],
          passedLater: [],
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
    /**
     The packages this push's job found red, before asking whether a newer record passed them.
     */
    const foundRed: {
      readonly package: string;
      readonly lines: readonly string[]
    }[] = [];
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
        foundRed.push({
          package: folder,
          lines: said.lines,
        },);
      }
    }
    if (foundRed.length > 0) {
      /**
       What the newest finished run newer than this one recorded for the check.
       */
      const newest = await newestRecordOf({
        check,
        runs,
        recordsOf,
        after: run,
        problems,
      },);
      for (const one of foundRed) {
        if ((newest.kind === 'record') && (!newest.record.red.includes(one.package,))) {
          passedLater.push({
            check,
            package: one.package,
            foundRun: run,
            passedRun: newest.run,
          },);
          continue;
        }
        broken.push({
          check,
          package: one.package,
          passedCommit: walk.passedCommit,
          commit: run.headSha,
          lines: one.lines,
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
      passedLater,
      remaining: waiting,
    };
  }
  return walk.pending
    .length
    === 0
    ? {
      waiting,
      broken,
      passedLater,
    }
    : {
      waiting,
      broken,
      passedLater,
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
    problems.push(`GitHub's ${waiting.check} results could not be judged, so the next run reads them again: ${String(error,)}`,);
    return {
      waiting,
      broken: [],
      passedLater: [],
      remaining: waiting,
    };
  }
}
