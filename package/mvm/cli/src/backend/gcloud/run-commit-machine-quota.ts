/**
 Waiting for room and recording family-and-region quota refusals of a Google
 Cloud `run-commit` create, keeping this run's error kind and candidate disk
 cleanup.

 @module
 */

import {
  gcloudFamilyQuotaRefusalLine,
  gcloudQuotaRefusalWords,
} from './create-failure-messages.ts';
import {
  GcloudCreateFailureError,
  type GcloudRegionQuotaRefusal,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import {
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import {
  removeRunCommitInstance,
} from './run-commit-machine-state.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import {
  GcloudRunCommitFailureError,
} from './run-commit-failure.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region Waiting

/**
 Runs a quota wait for one refused `run-commit` create, wrapping its failure
 with this run's error and dropping the candidate disk when it ends the create.

 @param abort - abort signal handed to each running command

 @param answer - what the refused create answered

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param option - option the refusal was for

 @param otherOptionsHadNoPlace - whether other options of the pass were refused for capacity or left out

 @param quotaWait - quota wait state

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan, kept disk and ordered options

 @returns whether the option retries or a signal ended the wait

 @throws {@link GcloudRunCommitFailureError} when the wait ends the create

 @example
 ```ts
 await waitForGcloudRunCommitQuota({ abort, answer, dropCandidate, option, quotaWait, request, rl, setup });
 ```
 */
export async function waitForGcloudRunCommitQuota({
  abort,
  answer,
  dropCandidate,
  option,
  otherOptionsHadNoPlace,
  quotaWait,
  request,
  rl,
  setup,
}: {
  readonly abort: AbortController;
  readonly answer: GcloudAnswer;
  readonly dropCandidate: () => Promise<void>;
  readonly option: GcloudCreateOption;
  readonly otherOptionsHadNoPlace?: boolean;
  readonly quotaWait: GcloudQuotaWaitState;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
},): Promise<'interrupted' | 'retry'> {
  try {
    return await handleGcloudQuotaRefusal({
      answer,
      fullName: setup.fullName,
      model: option.model,
      name: request.name,
      ...((otherOptionsHadNoPlace === undefined) ? {} : { otherOptionsHadNoPlace, }),
      project: setup.project,
      quotaWait,
      ...((request.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: request.quotaWaitSeconds, }),
      removeLabelledDisk: false,
      requestVcpus: option.attempt
        .vcpus,
      rl,
      signal: abort.signal,
      zone: option.attempt
        .zone,
      zones: setup.zones,
    },);
  }
  catch (error: unknown) {
    await dropCandidate();
    if (error instanceof GcloudCreateFailureError) {
      throw new GcloudRunCommitFailureError({
        ...((error.cause === undefined) ? {} : { cause: error.cause, }),
        kind: (error.kind === 'quota') ? 'quota' : 'outage',
        message: error.message,
      },);
    }
    throw error;
  }
}

//endregion Waiting

//region Refusal

/**
 Records one family-and-region quota refusal of a `run-commit` create, naming
 the quota and next priced option and removing any instance the attempt left.

 @param attempt - zone and type attempt that was refused

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model that was refused

 @param name - requested machine name without mvm's prefix

 @param nextOption - next priced option the pass asks, or absent when none is left in this pass

 @param project - project the commands run in

 @param quota - quota metric and region the refusal named

 @param refusals - refusal sentences this run collects

 @param rl - logger the refusal reports through

 @param zones - ordered selected zones

 @example
 ```ts
 await recordGcloudRunCommitFamilyQuotaRefusal({ attempt, fullName: 'mvm-dev', model: 'SPOT', name: 'dev', project, quota, refusals, rl, zones });
 ```
 */
export async function recordGcloudRunCommitFamilyQuotaRefusal({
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
  readonly attempt: GcloudRunCommitSetup['plan']['options'][number]['attempt'];
  readonly fullName: string;
  readonly model: GcloudRunCommitSetup['plan']['options'][number]['model'];
  readonly name: string;
  readonly nextOption?: GcloudCreateOption;
  readonly project: GcloudRunCommitSetup['project'];
  readonly quota: GcloudRegionQuotaRefusal;
  readonly quiet?: boolean;
  readonly refusals: string[];
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   Region the refusal named, or this option's own region when absent.
   */
  const region = (quota.region === '') ? attempt.region : quota.region;
  refusals
    .push(`${model} in ${attempt.zone}: ${
      gcloudQuotaRefusalWords({
        quota,
        region,
      },)
    }`,);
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
  try {
    await removeRunCommitInstance({
      fullName,
      name,
      project,
      rl,
      zones,
    },);
  }
  catch (error: unknown) {
    rl.info(`cleanup of a quota-refused create did not finish: ${String(error)}`,);
  }
}

//endregion Refusal
