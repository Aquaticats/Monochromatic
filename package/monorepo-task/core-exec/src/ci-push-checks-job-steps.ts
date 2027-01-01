/**
 The steps of one workflow job and which of their programs count for the packages it checks.

 A step is read from the workflow text, so a new step is a step from the day it is added: it counts at once, and the
 table of judgements has to name it before the test beside this module passes again.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { JOB_STEP_JUDGEMENTS, } from './ci-push-checks-job-step-judgements.data.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading one job's steps

/**
 One step of a job.
 */
export type JobStep = {
  /**
   The step's name, or its first line when it has none.
   */
  readonly name: string;
  /**
   Every line of the step, from its `- ` line to the line before the next step.
   */
  readonly text: string;
};

/**
 The indentation of a step's `- ` line in a job of `push-checks.yml`.
 */
const STEP_LINE_START = '      - ';

/**
 The prefix of a named step's line.
 */
const STEP_NAME_PREFIX = '      - name:';

/**
 The name of one step, from its text.

 @param stepText - the step's lines

 @returns the name after `- name:`, or the trimmed first line when the step has none

 @example
 ```ts
 stepNameOf('      - name: Check out this commit\n        uses: actions/checkout@x');
 // 'Check out this commit'
 ```
 */
function stepNameOf(stepText: string,): string {
  /**
   The step's first line.
   */
  const firstLine = stepText.split(
    '\n',
    1,
  )[0] ?? '';
  if (firstLine.startsWith(STEP_NAME_PREFIX,)) {
    /**
     The name after the prefix, with its trailing spaces gone.
     */
    const named = firstLine.slice(STEP_NAME_PREFIX.length,);
    return named.trim();
  }
  return firstLine.trim();
}

/**
 The indentation of a job's `steps:` key.
 */
const STEPS_KEY = '    steps:';

/**
 The steps of one job, in workflow order.

 Only lines after the job's `steps:` key count: a `needs:` list writes its items at the same indentation as a step's
 own line, and each of those was read as a step with no name.

 @param jobText - the job's lines from `jobTextOf`

 @returns each step's name and text

 @example
 ```ts
 stepsOfJob('  a:\n    steps:\n      - name: One\n        run: x\n      - name: Two\n        run: y');
 ```
 */
export function stepsOfJob(jobText: string,): readonly JobStep[] {
  /**
   The job's lines.
   */
  const lines = jobText.split('\n',);
  /**
   Where the job's steps begin, or the end of the job when it declares none.
   */
  const stepsAt = lines.indexOf(STEPS_KEY,);
  if (stepsAt === (-1)) return [];
  /**
   Where each step begins.
   */
  const starts: number[] = [];
  for (let at = stepsAt + 1; at < lines.length; at += 1) {
    if ((lines[at] ?? '').startsWith(STEP_LINE_START,)) starts.push(at,);
  }
  /**
   Each step read so far.
   */
  const steps: JobStep[] = [];
  for (let index = 0; index < starts.length; index += 1) {
    /**
     Where this step begins.
     */
    const start = starts[index] ?? 0;
    /**
     Where the next step begins, or the end of the job.
     */
    const end = starts[index + 1] ?? lines.length;
    /**
     This step's lines.
     */
    const text = lines.slice(
      start,
      end,
    )
      .join('\n',);
    steps.push({
      name: stepNameOf(text,),
      text,
    },);
  }
  return steps;
}

//endregion Reading one job's steps

//region Judging one step

/**
 How the table judges one step.

 @param job - the job's id in the workflow

 @param step - the step's name

 @returns whether the step counts, or nothing when nobody has judged it

 @example
 ```ts
 stepJudgementOf({ job: 'closure-rust', step: 'End this job red when a check failed' }); // false
 ```
 */
export function stepJudgementOf({
  job,
  step,
}: {
  readonly job: string;
  readonly step: string;
},): Absence<boolean> {
  for (const entry of JOB_STEP_JUDGEMENTS) {
    if ((entry.job === job) && (entry.step === step)) return present(entry.counts,);
  }
  return NOTHING_FOUND;
}

/**
 Whether one step's programs can change what a package's check says: a judged step's answer, and true for a step
 nobody has judged yet.

 @param job - the job's id in the workflow

 @param step - the step's name

 @returns whether the step counts

 @example
 ```ts
 stepCountsForPackages({ job: 'closure-rust', step: 'A new step' }); // true
 ```
 */
export function stepCountsForPackages({
  job,
  step,
}: {
  readonly job: string;
  readonly step: string;
},): boolean {
  /**
   The table's judgement of this step, when it has one.
   */
  const judgement = stepJudgementOf({
    job,
    step,
  },);
  return judgement.present ? judgement.value : true;
}

/**
 The steps of one job whose programs can change what a package's check says.

 @param job - the job's id in the workflow

 @param jobText - the job's lines from `jobTextOf`

 @returns each judging step, in workflow order

 @example
 ```ts
 judgingStepsOf({ job: 'closure-rust', jobText });
 ```
 */
export function judgingStepsOf({
  job,
  jobText,
}: {
  readonly job: string;
  readonly jobText: string;
},): readonly JobStep[] {
  return stepsOfJob(jobText,)
    .filter(function counts(step: JobStep,): boolean {
      return stepCountsForPackages({
        job,
        step: step.name,
      },);
    },);
}

/**
 The text of one job's judging steps alone.

 @param job - the job's id in the workflow

 @param jobText - the job's lines from `jobTextOf`

 @returns the judging steps' text joined

 @example
 ```ts
 judgingStepTextsOf({ job: 'closure-rust', jobText });
 ```
 */
export function judgingStepTextsOf({
  job,
  jobText,
}: {
  readonly job: string;
  readonly jobText: string;
},): string {
  return judgingStepsOf({
    job,
    jobText,
  },)
    .map(function textOf(step: JobStep,): string {
      return step.text;
    },)
    .join('\n',);
}

//endregion Judging one step
