/**
 The last step of each job that runs a check: which of the job's checks did not pass, and how a person runs each again.

 Every check step carries `continue-on-error`, so that the checks and record steps behind a failed one still run, and the
 runner then reports the step and its job as `success`. This step runs after all of them and turns the job red.

 It reads the `steps` context the runner hands over, as JSON. A check that runs as a step of its own has the check's id as
 its step id; a task of the heavy Linux job's loop has its outcome among the outputs of the `tasks` step. A check of this
 job counts when the check chooser selected it or when its step ran, so a plan answer that does not reach this step
 cannot hide a failed one.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { repeatCommandsOf, } from './ci-push-checks-repeat-commands.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import { annotationDataOf, } from './github-actions-step-support.ts';

//region The words the runner writes

/**
 The outcome a step reports when its own work carried through.
 */
const SUCCEEDED = 'success';

/**
 The outcome a step reports when its `if` did not select it, or an earlier failure kept it from starting.
 */
const SKIPPED = 'skipped';

/**
 The step of the heavy Linux job whose outputs hold one outcome for each task of its loop.
 */
const LOOP_STEP = 'tasks';

/**
 The step of the quick job whose outputs hold the plan's answers.
 */
const PLAN_STEP = 'plan';

//endregion The words the runner writes

//region Reading the steps context

/**
 One step of the job, as the `steps` context holds it.
 */
export type StepResult = {
  /**
   What the step's own work ended as, before `continue-on-error` was applied.
   */
  readonly outcome: string;
  /**
   What the step published.
   */
  readonly outputs: Readonly<Record<string, string>>;
};

/**
 Whether a parsed value is an object with named entries.

 @param value - the parsed value

 @returns whether it is neither a list, a scalar nor nothing

 @example
 ```ts
 isEntries({ outcome: 'success' }); // true
 ```
 */
function isEntries(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 A value of the context as text, or nothing when the runner wrote no text there.

 @param value - the parsed value

 @returns the text, or an empty string

 @example
 ```ts
 textOf('failure'); // 'failure'
 ```
 */
function textOf(value: unknown,): string {
  return (typeof value) === 'string' ? value : '';
}

/**
 Every step the `steps` context names, by its id.

 @param text - the context as the workflow writes it with `toJSON(steps)`

 @returns each step's outcome and outputs

 @throws {@link Error} When the text is not the context's own shape, so a step the runner wrote cannot be taken for one
 that passed

 @example
 ```ts
 stepResultsOf({ text: '{"lint":{"outcome":"failure","conclusion":"success","outputs":{}}}' });
 ```
 */
export function stepResultsOf({ text, }: { readonly text: string; },): ReadonlyMap<string, StepResult> {
  /**
   The context, parsed.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isEntries(parsed,)) throw new Error('STEPS holds no object of steps; the workflow writes it with toJSON(steps)',);
  return new Map(Object.entries(parsed,)
    .map(function resultOf([
      id,
      step,
    ],): readonly [
      string,
      StepResult
    ] {
      if (!isEntries(step,)) throw new Error(`STEPS holds no step object under ${id}`,);
      /**
       What the step ended as and what it published.
       */
      const {
        outcome,
        outputs,
      } = step;
      return [
        id,
        {
          outcome: textOf(outcome,),
          outputs: isEntries(outputs,)
            ? Object.fromEntries(Object.entries(outputs,)
              .map(function outputOf([
                name,
                value,
              ],): readonly [
                string,
                string
              ] {
                return [
                  name,
                  textOf(value,),
                ] as const;
              },),)
            : {},
        },
      ] as const;
    },),);
}

//endregion Reading the steps context

//region The checks that did not pass

/**
 One check of this job that did not pass.
 */
export type FailedCheck = {
  /**
   The check's own id.
   */
  readonly id: string;
  /**
   Plain words for what the check does.
   */
  readonly title: string;
  /**
   What its step or loop task ended as, or an empty string when nothing reported it.
   */
  readonly outcome: string;
  /**
   The commands that run it again.
   */
  readonly commands: readonly string[];
};

/**
 What one check's own work ended as in this job: its step's outcome, or the loop's answer for its task.

 @param steps - every step the job reported

 @param id - the check's id

 @returns the outcome, or an empty string when nothing reported one

 @example
 ```ts
 outcomeOf({ steps, id: 'unit-p-map' }); // 'failure'
 ```
 */
function outcomeOf({
  steps,
  id,
}: {
  readonly steps: ReadonlyMap<string, StepResult>;
  readonly id: string;
},): string {
  return steps.get(id,)
    ?.outcome
    ?? steps.get(LOOP_STEP,)
      ?.outputs[`${id}-outcome`]
    ?? '';
}

/**
 The checks of one job that did not pass, in the catalogue's order.

 @param job - the job's id, as `jobs.<id>` spells it

 @param checksRun - the plan's `checks-run` value, the ids it selected with a space between them

 @param steps - every step the job reported

 @param checksElsewhere - ids with a space between them of checks that another machine of the same job runs. A step of one
 of them that was skipped is no failure here; one that ran is judged like any other

 @returns each check that was selected or ran and did not succeed

 @throws {@link Error} When the catalogue names no check for the job, which means the step that runs this is in the wrong
 job or the job was renamed

 @example
 ```ts
 failedChecksOf({ job: 'quick', checksRun: 'lint', steps });
 ```
 */
export function failedChecksOf({
  job,
  checksRun,
  steps,
  checksElsewhere = '',
}: {
  readonly job: string;
  readonly checksRun: string;
  readonly steps: ReadonlyMap<string, StepResult>;
  readonly checksElsewhere?: string;
},): readonly FailedCheck[] {
  /**
   The checks the catalogue gives this job.
   */
  const ofJob = CHECK_CATALOGUE.filter(function isOfJob(check: PushCheck,): boolean {
    return check.job === job;
  },);
  if (ofJob.length === 0) throw new Error(`the catalogue names no check for the job ${job}`,);
  /**
   The ids the check chooser selected.
   */
  const selected = new Set(checksRun.split(' ',),);
  /**
   The ids another machine of this job runs.
   */
  const elsewhere = new Set(checksElsewhere.split(' ',),);
  return ofJob.filter(function didNotPass(check: PushCheck,): boolean {
    /**
     What the check's work ended as.
     */
    const outcome = outcomeOf({
      steps,
      id: check.id,
    },);
    if (outcome === SUCCEEDED) return false;
    if ((outcome === SKIPPED) && elsewhere.has(check.id,)) return false;
    return selected.has(check.id,) || ((outcome !== '') && (outcome !== SKIPPED));
  },)
    .map(function reportOf(check: PushCheck,): FailedCheck {
      return {
        id: check.id,
        title: check.title,
        outcome: outcomeOf({
          steps,
          id: check.id,
        },),
        commands: repeatCommandsOf({
          check,
          published: steps.get(check.id,)
            ?.outputs
            .repeat
            ?? '',
          since: steps.get(PLAN_STEP,)
            ?.outputs[`check-${check.id}-since`]
            ?? '',
        },),
      };
    },);
}

/**
 The error annotation that names one check, which the run's summary page shows under the job's name.

 @param check - the check that did not pass

 @returns one workflow command, whose line breaks are encoded

 @example
 ```ts
 annotationLineOf({ check });
 ```
 */
export function annotationLineOf({ check, }: { readonly check: FailedCheck; },): string {
  /**
   How the check ended, as the sentence says it.
   */
  const ended = check.outcome === '' ? 'it reported no outcome' : `its step ended "${check.outcome}"`;
  /**
   How to run it again.
   */
  const again = check.commands
    .length
    === 0
    ? [`No command is written down for it; the step "${check.id}" in .github/workflows/push-checks.yml shows what it runs.`,]
    : [
      'Run it again at the repository root with:',
      ...check.commands,
    ];
  /**
   The annotation's own text, one line for the check and one for each command.
   */
  const text = [
    `${check.id} (${check.title}) did not pass: ${ended}.`,
    ...again,
  ].join('\n',);
  return `::error title=Check ${check.id} did not pass::${annotationDataOf({ text, },)}`;
}

//endregion The checks that did not pass
