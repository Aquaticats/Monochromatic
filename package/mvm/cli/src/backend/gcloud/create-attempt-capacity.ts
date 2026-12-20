/**
 Handling a Google Cloud capacity refusal: removing what the attempt may have
 left, recording the refusal, and saying whether the next zone follows.

 @module
 */

import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import type { GcloudCreateAttempt, } from './create-size.ts';
import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
} from './create-cleanup.ts';
import { gcloudFailureText, } from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';

/**
 Cleans up a capacity refusal and records its sentence, answering whether a
 standard refusal moves to the next zone.

 @param answer - what the refused create answered

 @param attempt - zone and type attempt that was refused

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model that was refused

 @param name - requested machine name without mvm's prefix

 @param project - project the commands run in

 @param refusals - list of refusal sentences this create collected

 @param rl - logger

 @param zones - ordered selected zones

 @returns whether the next zone is tried

 @example
 ```ts
 const nextZone = await handleGcloudCapacityRefusal({ answer, attempt, fullName: 'mvm-dev', model: 'STANDARD', name: 'dev', project, refusals, rl, zones });
 ```
 */
export async function handleGcloudCapacityRefusal({
  answer,
  attempt,
  fullName,
  model,
  name,
  project,
  refusals,
  rl,
  zones,
}: {
  readonly answer: GcloudAnswer;
  readonly attempt: GcloudCreateAttempt;
  readonly fullName: string;
  readonly model: string;
  readonly name: string;
  readonly project: GcloudProject;
  readonly refusals: string[];
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<boolean> {
  /**
   What discarding any machine this refusal left came to.
   */
  const outcome = await discardFailedGcloudCreate({
    fullName,
    project,
    rl,
    zones,
  },);
  refusals.push(
    `${attempt.machineType} in ${attempt.zone} (${model}): ${gcloudFailureText({
      answer,
      project: project.id,
    },)}${discardFailedCreateSentence({
      fullName,
      name,
      outcome,
    },)}`,
  );
  rl.info(
    `${attempt.machineType} in ${attempt.zone} on ${model} was refused for capacity; ${
      (model === 'SPOT')
        ? 'trying standard in the same zone'
        : 'trying the next zone'
    }`,
  );
  return model === 'STANDARD';
}
