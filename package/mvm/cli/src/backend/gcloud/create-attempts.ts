/**
 Running the ordered zone attempts of one Google Cloud create: spot first,
 standard in the same zone on a capacity refusal, the next zone on a standard
 capacity refusal, the next priced option on one family and region's quota
 refusal while leaving out that family's other options in that region asking at
 least as many processors for the rest of the pass, every option of a family
 whose quota limit is zero left out for the rest of the command, the quota wait
 when a pass refused at least one waitable option for a quota and repeats its
 options, immediate refusal when no option refused for a quota or every refusal
 named a limit of zero, and cleanup of what a failed, interrupted or unreadable
 create left.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  gcloudNetworkRoute,
  type GcloudNetworkRoute,
} from './config.ts';
import { labelListNamesCachyos, } from './cachyos-guest.ts';
import { tryGcloudCreateOption, } from './create-attempt-option.ts';
import { reportInterruptedGcloudCreate, } from './create-attempt-interrupted.ts';
import type {
  GcloudCreateOutcome,
  GcloudMadeMachine,
} from './create-attempt-result-types.ts';
import {
  gcloudFamilyQuotaLeftOutLine,
  gcloudNoZoneFailure,
  gcloudZeroLimitQuotaMessage,
} from './create-failure-messages.ts';
import {
  GcloudCreateFailureError,
  type GcloudRegionQuotaRefusal,
} from './failure.ts';
import {
  clearGcloudFamilyQuotaPassAfterWait,
  emptyGcloudFamilyQuotaPass,
  gcloudFamilyQuotaLeavesOptionOut,
  recordGcloudFamilyQuotaRefused,
} from './family-quota-pass.ts';
import type { GcloudIapNatGate, } from './iap-nat-gate.ts';
import { passesIapNatGate, } from './iap-nat-gate-pass.ts';
import type {
  GcloudCreateOption,
  GcloudCreatePlan,
  GcloudProvisioningModel,
} from './create-size.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import { bootImageStateOf, } from './stored-image-fallback.ts';
import { watchGcloudCreateSignals, } from './create-attempt-signals.ts';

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
  deleteAfter,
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
  readonly deleteAfter?: string;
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
    unknownRefused?: boolean;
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
    keepImage: labelListNamesCachyos(labels,),
  },);
  /**
   Family-and-region quotas refused in this command, carrying across passes
   whatever a wait cannot clear.
   */
  const familyQuota = emptyGcloudFamilyQuotaPass();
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
  const { signal: abortSignal, } = signals.abort;
  while ((state.made === undefined) && (state.interrupted === undefined)) {
    /**
     Information from this pass over the plan, including the last family quota
     refusal to wait on when at least one option refused for a quota.
     */
    const pass: {
      lastOptionQuota?: {
        readonly answer: GcloudAnswer;
        readonly model: GcloudProvisioningModel;
        readonly option: GcloudCreateOption;
      };
      zeroLimitQuota?: GcloudRegionQuotaRefusal;
    } = {};
    /**
     Options this pass lost to gate refusals or capacity instead of a quota,
     named in the waiting line.
     */
    let nonQuotaOutcomes = 0;
    for (const option of plan.options) {
      if ((state.interrupted !== undefined) || (state.made !== undefined))
        break;
      if (gcloudFamilyQuotaLeavesOptionOut({
        option,
        refused: familyQuota.refused,
      },)) {
        familyQuota.leftOut += 1;
        continue;
      }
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
      /**
       What trying this option came to.
       */
      // oxlint-disable-next-line no-await-in-loop -- one priced option at a time, the order is the plan
      const answer = await tryGcloudCreateOption({
        abortSignal,
        bootImage,
        ...((deleteAfter === undefined) ? {} : { deleteAfter, }),
        detachSignals: signals.detach,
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
        ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
        refusals: state.refusals,
        rl,
        route,
        zones,
      },);
      if (answer.kind === 'interrupted')
        break;
      if (answer.kind === 'made') {
        state.made = {
          attempt,
          line: answer.line,
          machine: answer.machine,
          model,
        };
        break;
      }
      if (answer.unknown === true)
        state.unknownRefused = true;
      /**
       Quota refusal this answer carries, when it was for one family and region.
       */
      const { quota, } = answer;
      if (quota === undefined) {
        nonQuotaOutcomes += 1;
        continue;
      }
      /**
       Family-and-region quota this refusal named.
       */
      const { refusal, } = quota;
      recordGcloudFamilyQuotaRefused({
        attempt,
        pass: familyQuota,
        quota: refusal,
      },);
      if (refusal.zeroLimit === true) {
        pass.zeroLimitQuota ??= refusal;
      }
      else {
        pass.lastOptionQuota = {
          answer: quota.answer,
          model: quota.model,
          option,
        };
      }
    }
    /**
     Options this pass left out for refused family-and-region quotas.
     */
    const { leftOut, } = familyQuota;
    if ((leftOut > 0) && (quotaWait.startedAt === undefined)) {
      rl.info(gcloudFamilyQuotaLeftOutLine({ count: leftOut, },),);
    }
    if ((state.interrupted !== undefined) || (state.made !== undefined))
      break;
    /**
     The last waitable family quota refusal, and a quota whose limit is zero
     when this pass refused one: a zero limit ends the command at once when no
     waitable refusal is left.
     */
    const {
      lastOptionQuota,
      zeroLimitQuota,
    } = pass;
    if ((zeroLimitQuota !== undefined) && (lastOptionQuota === undefined)) {
      throw new GcloudCreateFailureError({
        kind: 'quota',
        message: gcloudZeroLimitQuotaMessage({
          name,
          quota: zeroLimitQuota,
          refusals: state.refusals,
        },),
      },);
    }
    if (lastOptionQuota === undefined)
      break;
    /**
     Zone, machine type attempt and provisioning model of the last refusal.
     */
    const { option: lastOption, } = lastOptionQuota;
    /**
     Zone and type attempt of the last refusal.
     */
    const { attempt: lastAttempt, } = lastOption;
    /**
     vCPU count the last refusal asked for.
     */
    const { vcpus: lastVcpus, } = lastAttempt;
    /**
     Zone the last refusal stood in.
     */
    const { zone: lastZone, } = lastAttempt;
    /**
     Whether the wait retries the plan or ends on a signal.
     */
    // oxlint-disable-next-line no-await-in-loop -- one wait after a pass with at least one family quota refusal, then the options are tried again
    const next = await handleGcloudQuotaRefusal({
      answer: lastOptionQuota.answer,
      fullName,
      model: lastOptionQuota.model,
      name,
      otherOptionsHadNoPlace: nonQuotaOutcomes > 0,
      project,
      quotaWait,
      ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
      requestVcpus: lastVcpus,
      rl,
      signal: abortSignal,
      zone: lastZone,
      zones,
    },);
    if (next === 'interrupted')
      break;
    clearGcloudFamilyQuotaPassAfterWait(familyQuota,);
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
      // A type or zone Google Cloud does not know says nothing about room, so it never counts toward every place full.
      kind: (state.unknownRefused === true) ? 'outage' : 'capacity',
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
