/**
 How the jobs of a publish run ended, as the `needs` context of the merge job gives it.

 @module
 */

import { requiredJobName } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';

/**
 How one job ended.
 */
export type JobResult = {
  readonly result: string;
};

/**
 How each job the merge waits for ended, by job name.
 */
export type JobResults = Readonly<Record<string, JobResult>>;

/**
 Read the result one entry of the context names.

 @param job - job name, for the message

 @param ended - the entry of the context

 @returns the job's result

 @throws CrateReleaseError when the entry names none
 */
function resultOfJob({
  job,
  ended,
}: {
  readonly job: string;
  readonly ended: unknown;
}): JobResult {
  if ((!isRecord(ended)) || ((typeof ended.result) !== 'string'))
    throw new CrateReleaseError(`The job results name no result of the job ${job}.`);
  return { result: ended.result as string };
}

/**
 Read the `needs` context a workflow step passes as JSON.

 @param text - the context as `toJSON(needs)` wrote it

 @returns the result of each job

 @throws CrateReleaseError when the text is not that context, because a job nobody read would count as passed

 @example
 ```ts
 parseJobResults('{"detect":{"result":"success"}}');
 ```
 */
export function parseJobResults(text: string): JobResults {
  /**
   Parsed context.
   */
  const answer = parseJson(text);
  if ((!answer.found) || (!isRecord(answer.value)))
    throw new CrateReleaseError(`The job results are not the needs context as JSON: ${JSON.stringify(text)}.`);
  /**
   The context's entries by job name.
   */
  const context: Readonly<Record<string, unknown>> = answer.value;
  return Object.fromEntries(Object.keys(context)
    .map(function entryOf(job) {
      return [
        job,
        resultOfJob({
          job,
          ended: context[job],
        }),
      ];
    }));
}

/**
 Whether jobs of the run were cancelled and none failed. GitHub cancels a job at its time limit and then calls the whole
 run cancelled, not failed (run 52137633786), so nothing would show it red.

 @param needs - how the jobs ended

 @returns true when at least one job was cancelled and no job failed

 @example
 ```ts
 wasCancelledWithoutAFailure({ detect: { result: 'success' }, 'create-release': { result: 'cancelled' } });
 ```
 */
export function wasCancelledWithoutAFailure(needs: JobResults): boolean {
  /**
   How the jobs ended, each result once.
   */
  const results = new Set(Object.values(needs)
    .map(function resultOf({ result }) {
      return result;
    }));
  return results.has('cancelled') && (!results.has('failure'));
}

/**
 Why the run has not published, empty when every job it planned passed.

 @param needs - how the jobs ended

 @returns one line per job that failed or was cancelled, and one when the detect job did not pass

 @example
 ```ts
 unpassedJobs({ detect: { result: 'success' } });
 ```
 */
export function unpassedJobs(needs: JobResults): readonly string[] {
  /**
   Jobs that ended without passing.
   */
  const failed = Object.keys(needs)
    .filter(function didNotPass(job) {
      /**
       How the job ended.
       */
      const result = needs[job]
        ?.result;
      return (result === 'failure') || (result === 'cancelled');
    })
    .map(function lineOf(job) {
      return `${job} ended ${String(needs[job]
        ?.result)}`;
    });
  /**
   How the job that decides the run ended.
   */
  const deciding = needs[requiredJobName]
    ?.result;
  return (failed.length === 0) && (deciding !== 'success')
    ? [`${requiredJobName} did not pass`]
    : failed;
}
