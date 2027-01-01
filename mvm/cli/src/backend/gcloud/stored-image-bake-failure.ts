/**
 Failure words and interruption checks shared by the steps of one Google Cloud
 dev-tools image bake.

 @module
 */

import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import { maskGcloudText, } from './masking.ts';

//region Failures

/**
 Throws when one abort signal has fired, naming the step the bake stopped at.

 @param signal - signal to inspect, or absent

 @param step - step the bake was at

 @throws Error when the signal has fired

 @example
 ```ts
 throwIfAborted({ signal, step: 'running the recipe' });
 ```
 */
export function throwIfAborted({
  signal,
  step,
}: {
  readonly signal?: AbortSignal;
  readonly step: string;
},): void {
  if (signal?.aborted === true) {
    throw new Error(`the Google Cloud dev-tools image bake was interrupted while ${step}`,);
  }
}

/**
 The masked words one failed gcloud command printed, as a sentence naming the
 step.

 @param answer - what the command answered

 @param project - project id to mask

 @param what - step named in the failure

 @returns a sentence naming the step and the masked command words

 @example
 ```ts
 const message = bakeCommandFailure({ answer, project, what: 'starting the bake machine' });
 ```
 */
export function bakeCommandFailure({
  answer,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
  readonly what: string;
},): string {
  /**
   Masked command output.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  return `${what} failed: ${
    answer.timedOut
      ? 'the gcloud command did not finish before its deadline'
      : `exited ${String(answer.status ?? 'by a signal',)}`
  }${(said === '') ? '' : `: ${said}`}`;
}

//endregion Failures
