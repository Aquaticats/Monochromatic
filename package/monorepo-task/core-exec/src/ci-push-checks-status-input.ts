/**
 What the last job reads off the workflow and the runner: one job's variable name, one variable's JSON, and every job's
 answer as `needs` hands them over.

 The comparison itself is `ci-push-checks-status-logic.ts` beside this module, which decides what the answers mean; this
 module is the whole of what the step reads, so a case drives the comparison with literals and the environment is read in
 one place.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  CHECK_CHOOSER_JOB,
  QUICK_JOB,
  type JobAnswer,
  type StatusInput,
} from './ci-push-checks-status-logic.ts';
import { sayOnStandardError, } from './github-actions-step-support.ts';

//region The words these reads are written in

/**
 The ends of the two variables the workflow gives each job.
 */
const JOB_RESULT_SUFFIX = '_RESULT';
/**
 The end of the variable a job's outputs reach this program in.
 */
const JOB_OUTPUTS_SUFFIX = '_OUTPUTS';

/**
 The job whose matrix legs publish the Kotlin linter's outcome through an artifact, because matrix job outputs keep
 only the last leg's value.
 */
const ANDROID_APP_JOB = 'music-player-android-app';

/**
 The variable naming the file the status job downloaded the Kotlin linter's outcome to.
 */
const LINTER_KOTLIN_OUTCOME_FILE_VARIABLE = 'LINTER_KOTLIN_OUTCOME_FILE';

/**
 The variable naming the file the status job downloaded the compose-from-slint Kotlin tests' outcome to.
 */
const COMPOSE_FROM_SLINT_OUTCOME_FILE_VARIABLE = 'COMPOSE_FROM_SLINT_OUTCOME_FILE';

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
 The jobs that only start the publish to the private registry. They carry no check, but when one fails nothing publishes
 from this push, so the status reads their results.
 */
const PUBLISH_START_JOBS: readonly string[] = [
  'start-publish-after-package-tests',
  'start-publish-after-the-other-package-checks',
];

/**
 The Kotlin linter outcome the job's one linter leg wrote, as the status job downloaded it. There is no file when the plan
 did not select the linter, and none when that leg ended before it wrote one.

 @param path - the file's path, or an empty string when the workflow names none

 @returns the step outcome as text, or an empty string when there is no file

 @example
 ```ts
 await linterKotlinOutcomeIn({ path: 'linter-kotlin-outcome/linter-kotlin-outcome.txt', }); // 'success'
 ```
 */
export async function linterKotlinOutcomeIn({ path, }: { readonly path: string; },): Promise<string> {
  return await checkOutcomeIn({
    path,
    name: 'Kotlin linter',
  },);
}

/**
 The compose-from-slint Kotlin tests' outcome the job's one leg wrote, as the status job downloaded it.

 @param path - the file's path, or an empty string when the workflow names none

 @returns the step outcome as text, or an empty string when there is no file

 @example
 ```ts
 await composeFromSlintOutcomeIn({ path: 'compose-from-slint-kotlin-tests-outcome/compose-from-slint-kotlin-tests-outcome.txt', });
 ```
 */
export async function composeFromSlintOutcomeIn({ path, }: { readonly path: string; },): Promise<string> {
  return await checkOutcomeIn({
    path,
    name: 'compose-from-slint Kotlin tests',
  },);
}

/**
 One check step's outcome as its artifact file holds it.

 @param path - the file's path, or an empty string when the workflow names none

 @param name - the check in plain words, for the warning when the file is absent

 @returns the outcome without its line break, or an empty string when there is no file

 @throws Error when the file exists but cannot be read

 @example
 ```ts
 await checkOutcomeIn({ path: '', name: 'Kotlin linter' }); // ''
 ```
 */
async function checkOutcomeIn({
  path,
  name,
}: {
  readonly path: string;
  readonly name: string;
},): Promise<string> {
  if (path === '') return '';
  try {
    /**
     What the leg's step wrote, with the line break after it.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return text.trim();
  }
  catch (error) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    ) {
      sayOnStandardError(`The ${name} handed over no outcome: there is no file ${path}.`,);
      return '';
    }
    throw error;
  }
}

/**
 Reads the plan and the jobs from the variables the workflow gives this step.

 @returns the plan's answers and every job's own answer

 @example
 ```ts
 const input = await inputOf();
 ```
 */
export async function inputOf(): Promise<StatusInput> {
  /**
   The Kotlin linter's outcome, which the Android job hands over as a file.
   */
  const linterKotlinOutcome = await linterKotlinOutcomeIn({
    path: process.env[LINTER_KOTLIN_OUTCOME_FILE_VARIABLE] ?? '',
  },);
  /**
   The compose-from-slint Kotlin tests' outcome, which the Android job hands over as a file.
   */
  const composeFromSlintOutcome = await composeFromSlintOutcomeIn({
    path: process.env[COMPOSE_FROM_SLINT_OUTCOME_FILE_VARIABLE] ?? '',
  },);
  return {
    plan: recordOf({ text: process.env
      .PLAN
      ?? '', },),
    jobs: [
      // The check chooser job's own conclusion: the plan's answers report through `PLAN`, so only its result tells
      // the comparison that a step of that job itself failed.
      {
        job: CHECK_CHOOSER_JOB,
        result: process.env[jobVariableOf({
          job: CHECK_CHOOSER_JOB,
          suffix: JOB_RESULT_SUFFIX,
        },)] ?? '',
        outputs: {},
      },
      // The quick job's own conclusion and the step outcomes its checks publish.
      {
        job: QUICK_JOB,
        result: process.env[jobVariableOf({
          job: QUICK_JOB,
          suffix: JOB_RESULT_SUFFIX,
        },)] ?? '',
        outputs: recordOf({
          text: process.env[jobVariableOf({
            job: QUICK_JOB,
            suffix: JOB_OUTPUTS_SUFFIX,
          },)] ?? '',
        },),
      },
      ...allJobs()
        .map(function read(job: string,): JobAnswer {
          /**
           The outputs the job's matrix leg published.
           */
          const outputs: Record<string, string> = {
            ...recordOf({
              text: process.env[jobVariableOf({
                job,
                suffix: JOB_OUTPUTS_SUFFIX,
              },)] ?? '',
            },),
          };
          if ((job === ANDROID_APP_JOB) && (linterKotlinOutcome !== '')) outputs['linter-kotlin-outcome'] = linterKotlinOutcome;
          if ((job === ANDROID_APP_JOB) && (composeFromSlintOutcome !== '')) outputs['compose-from-slint-kotlin-tests-outcome'] = composeFromSlintOutcome;
          return {
            job,
            result: process.env[jobVariableOf({
              job,
              suffix: JOB_RESULT_SUFFIX,
            },)] ?? '',
            outputs,
          };
        },),
      // A run whose workflow hands over no result of such a job holds none to start the publish with.
      ...PUBLISH_START_JOBS.flatMap(function readStart(job: string,): readonly JobAnswer[] {
        /**
         How the job ended.
         */
        const result = process.env[jobVariableOf({
          job,
          suffix: JOB_RESULT_SUFFIX,
        },)] ?? '';
        return result === ''
          ? []
          : [{
            job,
            result,
            outputs: {},
          },];
      },),
    ],
  };
}

/**
 Every job the workflow hands this step an answer for: every job the catalogue's checks run in, except the quick job
 itself, which is read outside this list together with the check chooser's job, and this one.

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
