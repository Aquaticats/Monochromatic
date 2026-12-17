/**
 What the last job reads off the workflow and the runner: one job's variable name, one variable's JSON, the run's own
 names, and every job's answer as `needs` hands them over.

 The comparison itself is `ci-push-checks-status-logic.ts` beside this module, which decides what the answers mean; this
 module is the whole of what the step reads, so a case drives the comparison with literals and the environment is read in
 one place.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  QUICK_JOB,
  type JobAnswer,
  type RunIdentity,
  type StatusInput,
} from './ci-push-checks-status-logic.ts';

//region The words these reads are written in

/**
 The ends of the two variables the workflow gives each job.
 */
const JOB_RESULT_SUFFIX = '_RESULT';
/**
 The end of the variable a job's outputs reach this program in.
 */
const JOB_OUTPUTS_SUFFIX = '_OUTPUTS';

//endregion The words these reads are written in

//region One variable, and the name the workflow writes it under

/**
 The name of the variable one job's result or outputs reaches this program in.

 @param job - the job's id, as `jobs.<id>` spells it

 @param suffix - what the variable carries, one of the two suffixes above

 @returns the variable's name

 @example
 ```ts
 jobVariableOf({ job: 'env-local-json-host', suffix: '_RESULT' }); // 'ENV_LOCAL_JSON_HOST_RESULT'
 ```
 */
export function jobVariableOf({
  job,
  suffix,
}: {
  readonly job: string;
  readonly suffix: string;
},): string {
  return `${job.toUpperCase()
    .replaceAll(
      '-',
      '_',
    )}${suffix}`;
}

/**
 Parses a variable's text as JSON.

 @param text - the variable's text

 @returns the parsed value, or nothing when the text is not JSON

 @example
 ```ts
 parsedJsonOf('{"a":"b"}'); // { present: true, value: { a: 'b' } }
 ```
 */
function parsedJsonOf(text: string,): Absence<unknown> {
  try {
    return present(JSON.parse(text,),);
  }
  catch (error) {
    // A variable that is not JSON answers no keys; nothing about the text reaches the log, which is the run's own.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 The JSON of one variable's value, or an empty object when the variable is unset or holds something else.

 An unread answer is never made up: a variable a run did not set answers no keys, and the comparison below then reports
 the check that needed it.

 @param text - the variable's value

 @returns the object it holds, or nothing

 @example
 ```ts
 recordOf({ text: '{"checks-run":"lint"}' }); // { 'checks-run': 'lint' }
 ```
 */
export function recordOf({ text, }: { readonly text: string; },): Readonly<Record<string, string>> {
  if (text.trim() === '') return {};
  /**
   The parsed value, or nothing when the variable does not hold JSON.
   */
  const parsed = parsedJsonOf(text,);
  if (!parsed.present) return {};
  if (((typeof parsed.value) !== 'object') || (parsed.value === null)) return {};
  /**
   The answer's own entries, with every value as the text the workflow wrote.
   */
  const entries: Record<string, string> = {};
  for (const [key, value,] of Object.entries(parsed.value,)) {
    entries[key] = (typeof value) === 'string' ? value : JSON.stringify(value,);
  }
  return entries;
}
//endregion One variable, and the name the workflow writes it under

//region The step's own reads

/**
 The run's own names, read from the variables the workflow leaves to every step.

 A variable that is not set answers an empty string, and no replacement message then names the group built from it, so a
 cancelled job stays red instead of passing on a guess.

 @returns the five names

 @example
 ```ts
 runOf(); // { workflow: 'push-checks', event: 'push', ref: 'refs/heads/main', ... }
 ```
 */
export function runOf(): RunIdentity {
  /**
   The five names the workflow leaves to every step, each of which GitHub sets to nothing when it names nothing.
   */
  const {
    GITHUB_WORKFLOW,
    GITHUB_EVENT_NAME,
    GITHUB_REF,
    GITHUB_REPOSITORY,
    GITHUB_RUN_ID,
  } = process.env;
  return {
    workflow: GITHUB_WORKFLOW ?? '',
    event: GITHUB_EVENT_NAME ?? '',
    ref: GITHUB_REF ?? '',
    repository: GITHUB_REPOSITORY ?? '',
    runId: GITHUB_RUN_ID ?? '',
  };
}

/**
 Reads the plan and the jobs from the variables the workflow gives this step.

 `annotations` starts empty: the job's own reads of a cancelled job's annotations fill it before the comparison, and a case
 that never fills it sees every cancelled job as unexplained instead of as replaced.

 @returns the plan's answers, every job's own answer and the run's own names

 @example
 ```ts
 const input = inputOf();
 ```
 */
export function inputOf(): StatusInput {
  return {
    plan: recordOf({ text: process.env
      .PLAN
      ?? '', },),
    run: runOf(),
    annotations: {},
    jobs: [
      // The quick job's own conclusion: every one of its checks reports through `PLAN`, so only its result tells the
      // comparison that a step of that job itself failed.
      {
        job: QUICK_JOB,
        result: process.env[jobVariableOf({
          job: QUICK_JOB,
          suffix: JOB_RESULT_SUFFIX,
        },)] ?? '',
        outputs: {},
      },
      ...allJobs()
        .map(function read(job: string,): JobAnswer {
          return {
            job,
            result: process.env[jobVariableOf({
              job,
              suffix: JOB_RESULT_SUFFIX,
            },)] ?? '',
            outputs: recordOf({
              text: process.env[jobVariableOf({
                job,
                suffix: JOB_OUTPUTS_SUFFIX,
              },)] ?? '',
            },),
          };
        },),
    ],
  };
}

/**
 Every job the workflow hands this step an answer for: every job the catalogue's checks run in, except the quick job
 itself, which is the one that holds the plan, and this one.

 @returns each job's id, sorted so the summary reads in one order

 @example
 ```ts
 allJobs(); // ['env-local-json-container', 'env-local-json-host', ...]
 ```
 */
export function allJobs(): readonly string[] {
  /**
   Every job the catalogue names, without the quick job.
   */
  const jobs = new Set<string>();
  for (const check of CHECK_CATALOGUE) {
    if (check.job !== QUICK_JOB) jobs.add(check.job,);
  }
  return [...jobs,].toSorted(function byId(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}
