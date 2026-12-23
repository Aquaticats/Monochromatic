/**
 Running the ordered zone attempts of one Google Cloud create: spot first,
 standard in the same zone on a capacity refusal, the next zone on a standard
 capacity refusal, the next priced option on one family and region's quota
 refusal, the quota wait or immediate refusal once every option refused for a
 quota, and cleanup of what a failed, interrupted or unreadable create left.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  gcloudNetworkRoute,
  type GcloudNetworkRoute,
} from './config.ts';
import { readCreateAnswer, } from './create-answer.ts';
import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
  createMayStandSentence,
  outcomeAfterRefusal,
} from './create-cleanup.ts';
import {
  gcloudCreateArgs,
  gcloudLabelsOf,
} from './create-arguments.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { handleGcloudCapacityRefusal, } from './create-attempt-capacity.ts';
import { reportInterruptedGcloudCreate, } from './create-attempt-interrupted.ts';
import type {
  GcloudCreateOutcome,
  GcloudMadeMachine,
} from './create-attempt-result-types.ts';
import {
  gcloudCreateFailedMessage,
  gcloudFamilyQuotaRefusalLine,
  gcloudNoZoneFailure,
  gcloudUnreadableCreateMessage,
} from './create-failure-messages.ts';
import { describeGcloudCreate, } from './create-size-line.ts';
import type { GcloudIapNatGate, } from './iap-nat-gate.ts';
import { passesIapNatGate, } from './iap-nat-gate-pass.ts';
import type {
  GcloudCreateAttempt,
  GcloudCreateOption,
  GcloudCreatePlan,
  GcloudProvisioningModel,
} from './create-size.ts';
import {
  GcloudCreateFailureError,
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  optionQuotaRefusalOf,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  gcloudQuotaAcceptedLine,
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import {
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import {
  bootImageStateOf,
  fallBackFromRefusedStoredImage,
} from './stored-image-fallback.ts';
import { watchGcloudCreateSignals, } from './create-attempt-signals.ts';
import type { GcloudMachine, } from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

//endregion Constants

//region Create attempts

/**
 Runs every ordered zone attempt of one Google Cloud create, handling signals,
 family-and-region quota fallbacks, quota waits, capacity fallbacks and
 failed-create cleanup.

 @param fullName - full machine name with mvm's prefix

 @param image - image the caller named, if any

 @param labels - labels the machine and its disk carry

 @param name - requested machine name without mvm's prefix

 @param plan - ordered zone attempts and floors

 @param project - the project the commands run in

 @param publicKey - trimmed host public key line

 @param route - network route the backend uses

 @param rl - logger the create reports through

 @param zones - ordered selected zone names

 @returns the machine made, with its size line

 @throws Error when every zone refused or failed, a create failed, an answer was
 unreadable, or a quota wait ended on its deadline

 @example
 ```ts
 const made = await runGcloudCreateAttempts({ fullName: 'mvm-dev', labels: 'mvm=true', name: 'dev', plan, project, publicKey, route, rl, zones });
 ```
 */
export async function runGcloudCreateAttempts({
  fullName,
  image,
  imageProject,
  labels,
  name,
  plan,
  project,
  iapNatGate,
  publicKey,
  quotaWaitSeconds,
  route,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly iapNatGate?: GcloudIapNatGate;
  readonly image?: string;
  readonly imageProject?: string;
  readonly labels: string;
  readonly name: string;
  readonly plan: GcloudCreatePlan;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly quotaWaitSeconds?: number;
  readonly route: GcloudNetworkRoute;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<GcloudCreateOutcome> {
  /**
   What this create has done so far.
   */
  const state: {
    readonly refusals: string[];
    made?: GcloudMadeMachine;
    interrupted?: NodeJS.Signals;
  } = { refusals: [], };
  /**
   Image this create boots now, cleared to empty text when a stored image is
   refused and the plain Ubuntu family takes over.
   */
  const bootImage = bootImageStateOf({
    ...((image === undefined) ? {} : { image, }),
    ...((imageProject === undefined) ? {} : { imageProject, }),
  },);
  /**
   What the quota wait has done so far.
   */
  const quotaWait: GcloudQuotaWaitState = { told: false, };
  /**
   Signals that interrupt this create and the abort controller that stops its
   running command.
   */
  const signals = watchGcloudCreateSignals({
    onSignal(signal: NodeJS.Signals,): void {
      state.interrupted ??= signal;
    },
  },);
  /**
   Signal that stops this create's running command when one arrives.
   */
  const { signal: abortSignal } = signals.abort;
  /**
   Last family-and-region quota refusal of the current pass over the plan.
   */
  let lastOptionQuota: {
    readonly answer: GcloudAnswer;
    readonly model: GcloudProvisioningModel;
    readonly option: GcloudCreateOption;
  } | undefined;
  while ((state.made === undefined) && (state.interrupted === undefined)) {
    /**
     Options this pass refused for one family-and-region quota.
     */
    let optionQuotaRefusals = 0;
    /**
     Options this pass lost to gate refusals or capacity instead of a quota.
     */
    let nonQuotaOutcomes = 0;
    lastOptionQuota = undefined;
    for (const [index, option,] of plan.options.entries()) {
      if ((state.interrupted !== undefined) || (state.made !== undefined))
        break;
      /**
       Zone, machine type attempt and provisioning model of this option.
       */
      const {
        attempt,
        model,
      } = option;
      if (iapNatGate !== undefined) {
        /**
         Whether this region may hold a machine.
         */
        // oxlint-disable-next-line no-await-in-loop -- one region checked before its first machine attempt
        const allowed = await passesIapNatGate({
          gate: iapNatGate,
          refusals: state.refusals,
          region: attempt.region,
        },);
        if (!allowed) {
          nonQuotaOutcomes += 1;
          continue;
        }
      }
      for (;;) {
        if (state.interrupted !== undefined)
          break;
        /**
         The size line this attempt logs before asking Google Cloud.
         */
        const line = describeGcloudCreate({
          attempt,
          floors: plan.floors,
          fullName,
          model,
        },);
        rl.info(line,);
        /**
         What this attempt's create command answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- one create option at a time, so a quota refusal waits and retries the same request
        const answer = await runGcloud({
          args: gcloudCreateArgs({
            attempt,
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
          signal: abortSignal,
        },);
        if (state.interrupted !== undefined)
          break;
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
             What discarding a machine this unreadable answer may have left
             came to.
             */
            // oxlint-disable-next-line no-await-in-loop -- one bounded removal before reporting the failure
            const outcome = await discardFailedGcloudCreate({
              fullName,
              project,
              rl,
              zones,
            },);
            signals.detach();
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
              zone: attempt.zone,
            },),);
          }
          state.made = {
            attempt,
            line,
            machine: read.machine,
            model,
          };
          break;
        }
        if ((!answer.timedOut) && isQuotaExceededRefusal(answer,)) {
          /**
           Family-and-region quota this refusal named, or undefined for a
           project-wide quota that waits at once.
           */
          const regionQuota = optionQuotaRefusalOf(answer,);
          if (regionQuota === undefined) {
            /**
             Whether the project quota wait retries the same request or ends on
             a signal.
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
              break;
            continue;
          }
          // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying the next priced option
          const outcome = await discardFailedGcloudCreate({
            fullName,
            project,
            rl,
            zones,
          },);
          /**
           Region the refusal named, or this attempt's own region when absent.
           */
          const region = (regionQuota.region === '') ? attempt.region : regionQuota.region;
          state.refusals.push(
            `${attempt.machineType} in ${attempt.zone} (${model}): Quota '${regionQuota.metric}' is full in region ${region}${discardFailedCreateSentence({
              fullName,
              name,
              outcome,
            },)}`,
          );
          rl.info(gcloudFamilyQuotaRefusalLine({
            attempt,
            model,
            ...((plan.options[index + 1] === undefined) ? {} : { nextOption: plan.options[index + 1], }),
            quota: {
              ...regionQuota,
              region,
            },
          },),);
          optionQuotaRefusals += 1;
          lastOptionQuota = {
            answer,
            model,
            option,
          };
          break;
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
            refusals: state.refusals,
            rl,
            zones,
          },);
          nonQuotaOutcomes += 1;
          break;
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
        signals.detach();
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
      if ((state.interrupted !== undefined) || (state.made !== undefined))
        break;
    }
    if ((state.interrupted !== undefined) || (state.made !== undefined))
      break;
    if ((optionQuotaRefusals === 0) || (nonQuotaOutcomes > 0) || (lastOptionQuota === undefined))
      break;
    // oxlint-disable-next-line no-await-in-loop -- one wait after every priced option refused for a quota, then the options are tried again
    const next = await handleGcloudQuotaRefusal({
      answer: lastOptionQuota.answer,
      fullName,
      model: lastOptionQuota.model,
      name,
      project,
      quotaWait,
      ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
      requestVcpus: lastOptionQuota.option.attempt.vcpus,
      rl,
      signal: abortSignal,
      zone: lastOptionQuota.option.attempt.zone,
      zones,
    },);
    if (next === 'interrupted')
      break;
  }
  if (state.interrupted !== undefined) {
    /**
     The signal that interrupted this create.
     */
    const signal = state.interrupted;
    signals.detach();
    await reportInterruptedGcloudCreate({
      fullName,
      name,
      project,
      rl,
      signal,
      zones,
    },);
    return { interrupted: true, };
  }
  signals.detach();
  if (state.made === undefined) {
    throw gcloudNoZoneFailure({
      name,
      refusals: state.refusals,
    },);
  }
  return {
    ...((bootImage.fellBackFromStoredImage) ? { fellBackFromStoredImage: true, } : {}),
    interrupted: false,
    made: state.made,
  };
}

//endregion Create attempts
