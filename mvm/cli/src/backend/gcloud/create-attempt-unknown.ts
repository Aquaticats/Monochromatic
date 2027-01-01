/**
 What a create does when Google Cloud does not know the machine type or the zone
 it asked for: the kept machine types are thrown away and the refusal is
 recorded, so the next priced option is tried.

 @module
 */

import { gcloudFailureText, } from './failure.ts';
import { forgetGcloudMachineTypes, } from './kept-machine-types-file.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';

/**
 Records one refusal of an unknown type or zone and throws away the kept machine
 types that named it, so that the next create reads them anew.

 @param answer - what the failed command answered

 @param attempt - zone and machine type asked for

 @param model - provisioning model asked for

 @param project - project the commands run in

 @param refusals - refusal sentences this create collects

 @param rl - logger the refusal is said through

 @example
 ```ts
 await handleGcloudUnknownRefusal({ answer, attempt, model: 'SPOT', project, refusals: [], rl });
 ```
 */
export async function handleGcloudUnknownRefusal({
  answer,
  attempt,
  model,
  project,
  refusals,
  rl,
}: {
  readonly answer: GcloudAnswer;
  readonly attempt: {
    readonly machineType: string;
    readonly zone: string;
  };
  readonly model: string;
  readonly project: GcloudProject;
  readonly refusals: string[];
  readonly rl: GcloudLog;
},): Promise<void> {
  await forgetGcloudMachineTypes({ project, },);
  refusals.push(`${attempt.machineType} in ${attempt.zone} (${model}): ${gcloudFailureText({
    answer,
    project: project.id,
  },)}`,);
  rl.info(`Google Cloud does not know ${attempt.machineType} in ${attempt.zone}; trying the next option`,);
}
