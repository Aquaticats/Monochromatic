/**
 The messages a Google Cloud create throws when a zone attempt fails or no zone
 could take the machine.

 @module
 */

import { GcloudCreateFailureError, } from './failure.ts';

//region Attempt messages

/**
 Builds the sentence for an answer the code could not read.

 @param machineType - machine type the attempt asked for

 @param model - provisioning model the attempt asked for

 @param name - requested machine name without mvm's prefix

 @param outcomeSentence - what discarding the failed create came to

 @param problem - why the answer could not be read

 @param zone - zone the attempt stood in

 @returns the message

 @example
 ```ts
 gcloudUnreadableCreateMessage({ machineType: 'n4-highcpu-4', model: 'SPOT', name: 'dev-01', outcomeSentence: '', problem: 'no JSON', zone: 'us-central1-a' });
 ```
 */
export function gcloudUnreadableCreateMessage({
  machineType,
  model,
  name,
  outcomeSentence,
  problem,
  zone,
}: {
  readonly machineType: string;
  readonly model: string;
  readonly name: string;
  readonly outcomeSentence: string;
  readonly problem: string;
  readonly zone: string;
},): string {
  return `creating ${name} failed on Google Cloud as ${machineType} in ${zone} (${model}) after an answer this code could not read: ${problem}.${outcomeSentence}`;
}

/**
 Builds the sentence for a refusal that is neither capacity nor quota.

 @param after - sentence naming what became of a machine the refusal left

 @param machineType - machine type the attempt asked for

 @param model - provisioning model the attempt asked for

 @param name - requested machine name without mvm's prefix

 @param reason - Google Cloud's masked words

 @param zone - zone the attempt stood in

 @returns the message

 @example
 ```ts
 gcloudCreateFailedMessage({ after: '', machineType: 'n4-highcpu-4', model: 'SPOT', name: 'dev-01', reason: 'permission denied', zone: 'us-central1-a' });
 ```
 */
export function gcloudCreateFailedMessage({
  after,
  machineType,
  model,
  name,
  reason,
  zone,
}: {
  readonly after: string;
  readonly machineType: string;
  readonly model: string;
  readonly name: string;
  readonly reason: string;
  readonly zone: string;
},): string {
  return `creating ${name} on Google Cloud as ${machineType} in ${zone} (${model}) failed: ${reason}.${after}`;
}

//endregion Attempt messages

//region Final message

/**
 Builds the sentence when every zone attempt refused the create.

 @param name - requested machine name without mvm's prefix

 @param refusals - one refusal sentence per attempt

 @returns the message

 @example
 ```ts
 gcloudNoZoneMessage({ name: 'dev-01', refusals: [] });
 ```
 */
export function gcloudNoZoneMessage({
  name,
  refusals,
}: {
  readonly name: string;
  readonly refusals: readonly string[];
},): string {
  return `creating ${name} failed: no Google Cloud zone could take a machine: ${
    refusals.length === 0 ? 'no zone answered' : refusals.join('; ',)
  }`;
}

/**
 Builds the failure error when every zone attempt refused the create.

 @param name - requested machine name without mvm's prefix

 @param refusals - one refusal sentence per attempt

 @returns the tagged capacity failure

 @example
 ```ts
 const error = gcloudNoZoneFailure({ name: 'dev-01', refusals: [] });
 ```
 */
export function gcloudNoZoneFailure({
  name,
  refusals,
}: {
  readonly name: string;
  readonly refusals: readonly string[];
},): GcloudCreateFailureError {
  return new GcloudCreateFailureError({
    kind: 'capacity',
    message: gcloudNoZoneMessage({
      name,
      refusals,
    },),
  },);
}

//endregion Final message
