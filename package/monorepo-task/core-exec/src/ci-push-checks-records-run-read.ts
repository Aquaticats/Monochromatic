/**
 The record store's read of one run: which checks its jobs hold a record for, and which its record steps name at all.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import type { ReadNote, } from './ci-push-checks-records-run-list.ts';
import {
  recordEntriesInJobsOf,
  recordedOf,
  RECORD_STEP_PREFIX,
  type RecordMark,
} from './ci-push-checks-records-marks.ts';
import {
  JOB_QUERY,
  stepsOf,
  type JobStep,
  type WorkflowRun,
} from './ci-push-checks-records-runs.ts';
import type {
  ProgramRunner,
  PushCheck,
} from './ci-push-checks-types.ts';

/**
 Which checks one run holds a record for, and which its record steps name at all.

 A job's record steps are listed whether they ran or were skipped, under the check ids and markers the workflow had at
 the run's commit, so the ids a run lists are the checks it could have recorded.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param run - one run of the workflow

 @param checks - every check whose record the run list may hold

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @returns the run's records, the ids its record steps name under each check's current marker, and whether the run can
 hold a record at all: it lists a record step, or its jobs could not be read. The first two are empty when its read failed

 @example
 ```ts
 await recordsInRun({ runner, repository, run, checks, attempts: READ_ATTEMPTS, note });
 ```
 */
export async function recordsInRun({
  runner,
  repository,
  run,
  checks,
  attempts,
  note,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly run: WorkflowRun;
  readonly checks: readonly PushCheck[];
  readonly attempts: number;
  readonly note: ReadNote;
},): Promise<{
  readonly recorded: ReadonlyMap<string, RecordMark>;
  readonly listed: ReadonlySet<string>;
  readonly mayHoldRecord: boolean;
}> {
  try {
    /**
     Every step of every job of this run.
     */
    const jobs = stepsOf(await readApi({
      runner,
      path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
      attempts,
    },),);
    /**
     The marker each check carries today, by its id.
     */
    const markerOf = new Map(checks.map(function pairOf(check: PushCheck,): readonly [
      string,
      string
    ] {
      return [
        check.id,
        check.marker,
      ] as const;
    },),);
    /**
     The ids this run's record steps name, run or skipped.
     */
    const listed = new Set(jobs.flat()
      .flatMap(function declaredBy(step: JobStep,) {
        return recordedOf(step.name,);
      },)
      .filter(function isCurrent(declared,): boolean {
        return markerOf.get(declared.id,) === declared.marker;
      },)
      .map(function idOf(declared,): string {
        return declared.id;
      },),);
    return {
      recorded: recordEntriesInJobsOf({
        jobs,
        checks,
      },),
      listed,
      mayHoldRecord: jobs.flat()
        .some(function isRecordStep(step: JobStep,): boolean {
          return step.name
            .startsWith(RECORD_STEP_PREFIX,);
        },),
    };
  }
  catch (error) {
    note.failure = `run ${String(run.id,)} could not be read: ${String(error,)}`;
    return {
      recorded: new Map<string, RecordMark>(),
      listed: new Set<string>(),
      mayHoldRecord: true,
    };
  }
}
