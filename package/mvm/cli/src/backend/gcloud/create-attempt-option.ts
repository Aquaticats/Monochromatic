/**
 Trying one Google Cloud create option until it makes the machine, moves to the
 next priced option on capacity or one family-and-region quota refusal carrying
 the refusal for the pass, or is interrupted; recording family quota refusals
 and removing what failures left.

 @module
 */

import type { GcloudNetworkRoute, } from './config.ts';
import { readCreateAnswer, } from './create-answer.ts';
import { gcloudCreateArgs, } from './create-arguments.ts';
import { handleGcloudCapacityRefusal, } from './create-attempt-capacity.ts';
import { recordGcloudFamilyQuotaRefusal, } from './create-attempt-quota.ts';
import {
  nextGcloudOptionAfterFamilyQuotaRefusal,
  type GcloudFamilyQuotaPass,
} from './family-quota-pass.ts';
import {
  createMayStandSentence,
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
  outcomeAfterRefusal,
} from './create-cleanup.ts';
import {
  gcloudCreateFailedMessage,
  gcloudUnreadableCreateMessage,
} from './create-failure-messages.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { handleGcloudUnknownRefusal, } from './create-attempt-unknown.ts';
import type { GcloudCreateOptionAnswer, } from './create-attempt-result-types.ts';
import { describeGcloudCreate, } from './create-size-line.ts';
import type {
  GcloudCreateOption,
  GcloudCreatePlan,
  GcloudProvisioningModel,
} from './create-size.ts';
import {
  GcloudCreateFailureError,
  gcloudFailureText,
  isNameTakenRefusal,
  isUnknownPlaceOrTypeRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  gcloudQuotaAcceptedLine,
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import { newWriteRequestId, } from './gcloud-https-write-requests.ts';
import {
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import {
  fallBackFromRefusedStoredImage,
  type GcloudBootImageState,
} from './stored-image-fallback.ts';

//region Types

//endregion Types

//region One option

/**
 Tries one priced option until it makes the machine, moves on from a capacity or
 family-and-region quota refusal, or returns interrupted.

 @param abortSignal - abort signal that stops a running command

 @param bootImage - mutable boot-image state of this create

 @param detachSignals - removes this create's signal listeners before a throw

 @param familyQuota - pass state whose refusals decide the next option asked

 @param fullName - full machine name with mvm's prefix

 @param labels - labels the machine and its disk carry

 @param model - provisioning model this option asks for

 @param name - requested machine name without mvm's prefix

 @param option - priced option this call tries

 @param plan - ordered plan whose floors the create line names

 @param project - project the commands run in

 @param publicKey - trimmed host public key line

 @param quotaWait - what this create's quota wait has done so far

 @param quotaWaitSeconds - longest this create waits in seconds, or omitted

 @param refusals - refusal sentences this create collects

 @param rl - logger the attempt reports through

 @param route - network route the create uses

 @param zones - ordered selected zones

 @returns what trying this option came to

 @throws {@link GcloudCreateFailureError} on an unreadable or other refusal

 @example
 ```ts
 const answer = await tryGcloudCreateOption({ abortSignal, bootImage, detachSignals, familyQuota, fullName: 'mvm-dev', labels: 'mvm=true', model: 'SPOT', name: 'dev', option, plan, project, publicKey, quotaWait, refusals: [], rl, route, zones });
 ```
 */
export async function tryGcloudCreateOption({
  abortSignal,
  bootImage,
  deleteAfter,
  detachSignals,
  familyQuota,
  fullName,
  labels,
  model,
  name,
  option,
  plan,
  project,
  publicKey,
  quotaWait,
  quotaWaitSeconds,
  refusals,
  rl,
  route,
  zones,
}: {
  readonly abortSignal: AbortSignal;
  readonly bootImage: GcloudBootImageState;
  readonly deleteAfter?: string;
  readonly detachSignals: () => void;
  readonly familyQuota: GcloudFamilyQuotaPass;
  readonly fullName: string;
  readonly labels: string;
  readonly model: GcloudProvisioningModel;
  readonly name: string;
  readonly option: GcloudCreateOption;
  readonly plan: GcloudCreatePlan;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly quotaWait: GcloudQuotaWaitState;
  readonly quotaWaitSeconds?: number;
  readonly refusals: string[];
  readonly rl: GcloudLog;
  readonly route: GcloudNetworkRoute;
  readonly zones: readonly string[];
},): Promise<GcloudCreateOptionAnswer> {
  /**
   Zone and machine type attempt of this option.
   */
  const { attempt, } = option;
  /**
   Request id of this create wish, kept for every retry of it.
   */
  const requestId = newWriteRequestId();
  for (;;) {
    if (abortSignal.aborted)
      return { kind: 'interrupted', };
    /**
     The size line this attempt logs before asking Google Cloud.
     */
    const line = describeGcloudCreate({
      attempt,
      floors: plan.floors,
      fullName,
      model,
    },);
    if (quotaWait.startedAt === undefined)
      rl.info(line,);
    /**
     What this attempt's create command answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one create option at a time, so a quota refusal waits and retries the same request
    const answer = await runGcloud({
      args: gcloudCreateArgs({
        attempt,
        ...((deleteAfter === undefined) ? {} : { deleteAfter, }),
        fullName,
        ...((bootImage.image === '') ? {} : { image: bootImage.image, }),
        ...((bootImage.imageProject === '') ? {} : { imageProject: bootImage.imageProject, }),
        labels,
        model,
        projectArgs: project.projectArgs,
        publicKey,
        route,
      },),
      deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
      quiet: quotaWait.startedAt !== undefined,
      requestId,
      signal: abortSignal,
    },);
    if (abortSignal.aborted)
      return { kind: 'interrupted', };
    if ((!answer.timedOut) && (answer.status === 0)) {
      /**
       What reading the create answer found.
       */
      const read = readCreateAnswer({
        answer,
        project,
      },);
      if (read.machine === undefined) {
        /**
         What discarding a machine this unreadable answer may have left came to.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded removal before reporting the failure
        const outcome = await discardFailedGcloudCreate({
          fullName,
          project,
          rl,
          zones,
        },);
        detachSignals();
        throw new GcloudCreateFailureError({
          kind: 'outage',
          message: gcloudUnreadableCreateMessage({
            machineType: attempt.machineType,
            model,
            name,
            outcomeSentence: discardFailedCreateSentence({
              fullName,
              name,
              outcome,
            },),
            problem: read.problem,
            zone: attempt.zone,
          },),
        },);
      }
      if (quotaWait.told) {
        rl.info(gcloudQuotaAcceptedLine({
          fullName,
          model,
          ...((quotaWait.tries === undefined) ? {} : { tries: quotaWait.tries, }),
          zone: attempt.zone,
        },),);
      }
      return {
        kind: 'made',
        line,
        machine: read.machine,
      };
    }
    if ((!answer.timedOut) && isQuotaExceededRefusal(answer,)) {
      /**
       Family-and-region quota this refusal named, or the sentinel for a
       project-wide quota that waits at once.
       */
      const regionQuota = optionQuotaRefusalOf(answer,);
      if (regionQuota === NO_OPTION_QUOTA_REFUSAL) {
        /**
         Whether the project quota wait retries the same request or ends on a
         signal.
         */
        // oxlint-disable-next-line no-await-in-loop -- one refusal waits for room before the same request is tried again
        const next = await handleGcloudQuotaRefusal({
          answer,
          fullName,
          model,
          name,
          project,
          quotaWait,
          ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
          requestVcpus: attempt.vcpus,
          rl,
          signal: abortSignal,
          zone: attempt.zone,
          zones,
        },);
        if (next === 'interrupted')
          return { kind: 'interrupted', };
        continue;
      }
      /**
       Next priced option this pass asks after the refusal, or absent when
       none is left in this pass.
       */
      const { nextOption, } = nextGcloudOptionAfterFamilyQuotaRefusal({
        option,
        options: plan.options,
        pass: familyQuota,
        quota: regionQuota,
      },);
      // oxlint-disable-next-line no-await-in-loop -- one bounded removal and refusal line before the next priced option
      await recordGcloudFamilyQuotaRefusal({
        attempt,
        fullName,
        model,
        name,
        ...((nextOption === undefined) ? {} : { nextOption, }),
        project,
        quota: regionQuota,
        quiet: quotaWait.startedAt !== undefined,
        refusals,
        rl,
        zones,
      },);
      return {
        kind: 'next-option',
        quota: {
          answer,
          model,
          refusal: regionQuota,
        },
      };
    }
    if ((!answer.timedOut) && isUnknownPlaceOrTypeRefusal(answer,)) {
      // oxlint-disable-next-line no-await-in-loop -- one removal before trying the next priced option
      await handleGcloudUnknownRefusal({
        answer,
        attempt,
        model,
        project,
        refusals,
        rl,
      },);
      return {
        kind: 'next-option',
        unknown: true,
      };
    }
    if ((!answer.timedOut) && isZoneCapacityRefusal(answer,)) {
      // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying the next priced option
      await handleGcloudCapacityRefusal({
        answer,
        attempt,
        fullName,
        model,
        name,
        project,
        refusals,
        rl,
        zones,
      },);
      return { kind: 'next-option', };
    }
    /**
     Why this create failed, masked.
     */
    const reason = gcloudFailureText({
      answer,
      project: project.id,
    },);
    /**
     Whether the refusal says another machine already holds this name.
     */
    const nameTaken = (!answer.timedOut) && isNameTakenRefusal(answer,);
    if ((!nameTaken)
      // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup before retrying the same option on the plain image
      && await fallBackFromRefusedStoredImage({
        answer,
        fullName,
        project,
        rl,
        state: bootImage,
        zones,
      },)) {
      continue;
    }
    detachSignals();
    /**
     What became of any machine this refusal left; a name conflict leaves
     another caller's machine alone.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded removal of the machine this refusal may have left
    const outcome = await outcomeAfterRefusal({
      fullName,
      nameTaken,
      project,
      rl,
      zones,
    },);
    throw new GcloudCreateFailureError({
      kind: nameTaken
        ? 'name-taken'
        : isQuotaExceededRefusal(answer,)
          ? 'quota'
          : isZoneCapacityRefusal(answer,)
            ? 'capacity'
            : 'outage',
      message: gcloudCreateFailedMessage({
        after: nameTaken
          ? ` ${createMayStandSentence({ name, },)}`
          : discardFailedCreateSentence({
            fullName,
            name,
            outcome,
          },),
        machineType: attempt.machineType,
        model,
        name,
        reason,
        zone: attempt.zone,
      },),
    },);
  }
}

//endregion One option
