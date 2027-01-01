/**
 The messages a Google Cloud create throws when a zone attempt fails or no zone
 could take the machine.

 @module
 */

import {
  GcloudCreateFailureError,
  type GcloudRegionQuotaRefusal,
} from './failure.ts';
import type {
  GcloudCreateAttempt,
  GcloudCreateOption,
  GcloudProvisioningModel,
} from './create-size.ts';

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

/**
 Builds the one line a create logs when one family-and-region quota is full,
 naming the quota and the next priced option it moves on to.

 @param attempt - zone and type attempt the quota refused

 @param model - provisioning model the attempt asked for

 @param nextOption - next priced option the pass asks, or absent when none is left in this pass

 @param quota - quota metric and region the refusal named

 @returns the refusal line

 @example
 ```ts
 gcloudFamilyQuotaRefusalLine({ attempt, model: 'SPOT', nextOption, quota: { metric: 'C3_CPUS', region: 'asia-south2' } });
 ```
 */
export function gcloudFamilyQuotaRefusalLine({
  attempt,
  model,
  nextOption,
  quota,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly model: GcloudProvisioningModel;
  readonly nextOption?: GcloudCreateOption;
  readonly quota: GcloudRegionQuotaRefusal;
},): string {
  /**
   Region named by the refusal, or the attempt's own region when the answer
   named none.
   */
  const region = (quota.region === '') ? attempt.region : quota.region;
  /**
   Where the create goes on, or that no priced option is left in this pass.
   */
  const nextClause = (nextOption === undefined)
    ? 'no priced option is left in this pass'
    : (function nextOptionClause(): string {
      /**
       Attempt and model of the next priced option.
       */
      const {
        attempt: nextAttempt,
        model: nextModel,
      } = nextOption;
      /**
       Machine type and zone of the next priced option.
       */
      const {
        machineType,
        zone,
      } = nextAttempt;
      return `trying the next priced option ${machineType} in ${zone} on ${nextModel}`;
    })();
  return `Quota '${quota.metric}' is full in region ${region} for ${attempt.machineType} in ${attempt.zone} on ${model}; ${nextClause}`;
}

/**
 Builds the one line a create logs when a pass left later options out because
 their family-and-region quota was refused.

 @param count - how many options the pass left out

 @returns the left-out line

 @example
 ```ts
 gcloudFamilyQuotaLeftOutLine({ count: 3 });
 ```
 */
export function gcloudFamilyQuotaLeftOutLine({ count, }: { readonly count: number; },): string {
  return `left out ${String(count,)} other option${(count === 1) ? '' : 's'} of a full family-and-region quota for the rest of this pass`;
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

 @param kind - `outage` when an attempt was refused for something other than room

 @returns the tagged failure

 @example
 ```ts
 const error = gcloudNoZoneFailure({ name: 'dev-01', refusals: [] });
 ```
 */
export function gcloudNoZoneFailure({
  kind = 'capacity',
  name,
  refusals,
}: {
  readonly kind?: 'capacity' | 'outage';
  readonly name: string;
  readonly refusals: readonly string[];
},): GcloudCreateFailureError {
  return new GcloudCreateFailureError({
    kind,
    message: gcloudNoZoneMessage({
      name,
      refusals,
    },),
  },);
}

//endregion Final message
