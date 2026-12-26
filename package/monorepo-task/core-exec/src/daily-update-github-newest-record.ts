/**
 Asking the newest finished run that holds a record of one check whether a package is still red.

 A later push adds other people's commits, so it says nothing of what the update broke; it answers only whether anything
 is left to do. A run whose records cannot be read, or no record at all, counts as still red.

 @module
 */

import { RUNS_READ_LIMIT, } from './ci-push-checks-records.ts';
import type {
  CheckRecord,
  PushCheckRun,
} from './daily-update-github-checks.ts';
import type { GithubCheckId, } from './daily-update-package-check-types.ts';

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
 Whether the newest answer's record passes a package.

 @param newest - what the newest record came to

 @param package - the package folder

 @returns true only when a readable record leaves the package out of its red list

 @example
 ```ts
 passesPackage({ newest: { kind: 'none', }, package: 'package/a/b', },); // false
 ```
 */
export function passesPackage({
  newest,
  package: packageDirectory,
}: {
  readonly newest: NewestRecord;
  readonly package: string;
},): boolean {
  if (newest.kind !== 'record')
    return false;
  /**
   The record the newest answer carries.
   */
  const { record } = newest;
  /**
   The red packages the newest record names.
   */
  const { red } = record;
  return !red.includes(packageDirectory,);
}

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
    : at === (-1) ? [] : runs.slice(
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
