/**
 Recording one Google Cloud create's family-and-region quota refusal: removing
 what the attempt left, adding its refusal sentence, and logging the one line
 naming the quota and next priced option.

 @module
 */

import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
} from './create-cleanup.ts';
import {
  gcloudFamilyQuotaRefusalLine,
  gcloudQuotaRefusalWords,
} from './create-failure-messages.ts';
import type {
  GcloudCreateAttempt,
  GcloudCreateOption,
  GcloudProvisioningModel,
} from './create-size.ts';
import type { GcloudRegionQuotaRefusal, } from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';

/**
 Removes what a create refused for one family-and-region quota left, records
 its refusal sentence, and logs the one line naming the quota and next option.

 @param attempt - zone and type attempt that was refused

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model that was refused

 @param name - requested machine name without mvm's prefix

 @param nextOption - next priced option the pass asks, or absent when none is left in this pass

 @param project - project the commands run in

 @param quota - quota metric and region the refusal named

 @param refusals - refusal sentences this create collects

 @param rl - logger the refusal reports through

 @param zones - ordered selected zones

 @example
 ```ts
 await recordGcloudFamilyQuotaRefusal({ attempt, fullName: 'mvm-dev', model: 'SPOT', name: 'dev', project, quota, refusals, rl, zones });
 ```
 */
export async function recordGcloudFamilyQuotaRefusal({
  attempt,
  fullName,
  model,
  name,
  nextOption,
  project,
  quota,
  quiet = false,
  refusals,
  rl,
  zones,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly fullName: string;
  readonly model: GcloudProvisioningModel;
  readonly name: string;
  readonly nextOption?: GcloudCreateOption;
  readonly project: GcloudProject;
  readonly quota: GcloudRegionQuotaRefusal;
  readonly quiet?: boolean;
  readonly refusals: string[];
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   What discarding any machine this refusal left came to.
   */
  const outcome = await discardFailedGcloudCreate({
    fullName,
    project,
    rl,
    zones,
  },);
  /**
   Region the refusal named, or this attempt's own region when absent.
   */
  const region = (quota.region === '') ? attempt.region : quota.region;
  /**
   Why the create could not continue on this option.
   */
  const outcomeSentence = discardFailedCreateSentence({
    fullName,
    name,
    outcome,
  },);
  /**
   Refusal sentence this refusal adds to the create's collected refusals.
   */
  const sentence = `${attempt.machineType} in ${attempt.zone} (${model}): ${
    gcloudQuotaRefusalWords({
      quota,
      region,
    },)
  }${outcomeSentence}`;
  refusals.push(sentence,);
  if (!quiet) {
    rl.info(gcloudFamilyQuotaRefusalLine({
      attempt,
      model,
      ...((nextOption === undefined) ? {} : { nextOption, }),
      quota: {
        ...quota,
        region,
      },
    },),);
  }
}
