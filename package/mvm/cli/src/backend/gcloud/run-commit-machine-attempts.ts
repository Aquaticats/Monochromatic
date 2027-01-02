/**
 The ordered create attempts of one Google Cloud `run-commit` create: candidate
 disk creation and leaving out a zone or region that has no room for that disk
 for the rest of the pass, instance create, next priced option fallback on one family's
 regional quota refusal while leaving out that family's other options in that
 region asking at least as many processors for the rest of the pass, every
 option of a family whose quota limit is zero left out for the rest of the
 command, quota wait when a pass refused at least one waitable option for a
 quota and repeats its options, immediate refusal when every refusal named a
 limit of zero, spot-to-standard and zone fallback, and refusal classification.

 @module
 */

import type { GcloudCreateOption, } from './create-size.ts';
import {
  gcloudFamilyQuotaLeftOutLine,
  gcloudZeroLimitQuotaMessage,
} from './create-failure-messages.ts';
import type { GcloudRegionQuotaRefusal, } from './failure.ts';
import {
  clearGcloudFamilyQuotaPassAfterWait,
  emptyGcloudFamilyQuotaPass,
  gcloudFamilyQuotaLeavesOptionOut,
  recordGcloudFamilyQuotaRefused,
} from './family-quota-pass.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
import { tryGcloudRunCommitOption, } from './run-commit-machine-option.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
} from './run-commit-machine-option-types.ts';
import { waitForGcloudRunCommitQuota, } from './run-commit-machine-quota.ts';
import type {
  GcloudQuotaWaitState,
} from './quota-wait.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import { NO_RUN_COMMIT_TEMPLATE_DISK, } from './run-commit-templates.ts';
import type { GcloudIapNatGate, } from './iap-nat-gate.ts';
import { passesIapNatGate, } from './iap-nat-gate-pass.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';
import type { GcloudDisk, } from './types.ts';

//region Attempts

/**
 Tries every ordered option until one creates the machine, handling capacity,
 quota and other refusals.

 @param abort - abort signal handed to each running command

 @param candidate - candidate disk state this run mutates

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param listedDisks - every disk the zones held when this run started

 @param quotaWait - quota wait state

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan, kept disk and ordered options

 @param state - state this function fills

 @throws {@link GcloudRunCommitFailureError} when every option refuses or one request refusal ends the create

 @example
 ```ts
 await runGcloudRunCommitAttempts({ abort, candidate, dropCandidate, listedDisks, quotaWait, request, rl, setup, state });
 ```
 */
export async function runGcloudRunCommitAttempts({
  abort,
  candidate,
  dropCandidate,
  iapNatGate,
  listedDisks,
  quotaWait,
  request,
  rl,
  setup,
  state,
}: {
  readonly abort: AbortController;
  readonly candidate: GcloudRunCommitCandidate;
  readonly dropCandidate: () => Promise<void>;
  readonly iapNatGate?: GcloudIapNatGate;
  readonly listedDisks: readonly GcloudDisk[];
  readonly quotaWait: GcloudQuotaWaitState;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
  readonly state: GcloudRunCommitAttemptState;
},): Promise<void> {
  /**
   Reasons the kept template disk's zone could not take the machine.
   */
  const keptZoneReasons = new Set<string>();
  /**
   Family-and-region quotas refused in this command, carrying across passes
   whatever a wait cannot clear.
   */
  const familyQuota = emptyGcloudFamilyQuotaPass();
  while ((state.made === undefined) && (state.interrupted === undefined)) {
    /**
     Information from this pass over the options, including the last family
     quota refusal to wait on when at least one option refused for a quota.
     */
    const pass: {
      lastOptionQuota?: {
        readonly answer: GcloudAnswer;
        readonly option: GcloudCreateOption;
      };
      zeroLimitQuota?: GcloudRegionQuotaRefusal;
    } = {};
    /**
     Options this pass lost to gate refusals or capacity instead of a quota,
     named in the waiting line.
     */
    let nonQuotaOutcomes = 0;
    /**
     Zones and regions that had no room for the boot disk in this pass.
     */
    const placesWithoutDiskRoom = new Set<string>();
    for (const option of setup.ordered) {
      if ((state.interrupted !== undefined) || (state.made !== undefined))
        break;
      /**
       Whether this option boots from the kept disk and so needs no new one.
       */
      const usesKept = (setup.keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
        && (option.attempt
          .zone
          === setup.keptDisk
            .zone);
      /**
       Zone and region this option asks in.
       */
      const {
        region,
        zone,
      } = option.attempt;
      if ((!usesKept)
        && (placesWithoutDiskRoom.has(zone,) || placesWithoutDiskRoom.has(region,))) {
        nonQuotaOutcomes += 1;
        continue;
      }
      if (gcloudFamilyQuotaLeavesOptionOut({
        option,
        refused: familyQuota.refused,
      },)) {
        familyQuota.leftOut += 1;
        if (usesKept)
          keptZoneReasons.add(`${option.model} in ${zone}: left out because its family's quota is full`,);
        continue;
      }
      /**
       Number of refusal sentences recorded before this option's gates and try.
       */
      const refusalsBefore = state.refusals
        .length;
      if (iapNatGate !== undefined) {
        /**
         Whether this region has the router and public NAT the IAP route needs.
         */
        // oxlint-disable-next-line no-await-in-loop -- one region checked before its first machine attempt
        const allowed = await passesIapNatGate({
          gate: iapNatGate,
          refusals: state.refusals,
          region: option.attempt
            .region,
        },);
        if (!allowed) {
          nonQuotaOutcomes += 1;
          if (usesKept) {
            for (const line of state.refusals
              .slice(refusalsBefore,))
              keptZoneReasons.add(line,);
          }
          continue;
        }
      }
      /**
       What trying this option came to.
       */
      // oxlint-disable-next-line no-await-in-loop -- one priced option at a time, the order is the plan
      const answer = await tryGcloudRunCommitOption({
        abort,
        candidate,
        dropCandidate,
        familyQuota,
        listedDisks,
        option,
        quotaWait,
        request,
        rl,
        setup,
        state,
      },);
      if (answer.kind === 'interrupted')
        break;
      if (answer.kind === 'made') {
        state.made = {
          line: answer.line,
          option,
        };
        break;
      }
      if (usesKept) {
        for (const line of state.refusals
          .slice(refusalsBefore,))
          keptZoneReasons.add(line,);
      }
      if (answer.noDiskRoomIn !== undefined)
        placesWithoutDiskRoom.add(answer.noDiskRoomIn,);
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
        attempt: option.attempt,
        pass: familyQuota,
        quota: refusal,
      },);
      if (refusal.zeroLimit === true) {
        pass.zeroLimitQuota ??= refusal;
      }
      else {
        pass.lastOptionQuota = {
          answer: quota.answer,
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
    if ((state.made !== undefined) || (state.interrupted !== undefined))
      break;
    /**
     The last waitable family quota refusal, and a quota whose limit is zero
     when this pass refused one.
     */
    const {
      lastOptionQuota,
      zeroLimitQuota,
    } = pass;
    if ((zeroLimitQuota !== undefined) && (lastOptionQuota === undefined)) {
      throw new GcloudRunCommitFailureError({
        kind: 'quota',
        message: gcloudZeroLimitQuotaMessage({
          name: request.name,
          quota: zeroLimitQuota,
          refusals: state.refusals,
        },),
      },);
    }
    if (lastOptionQuota === undefined)
      break;
    /**
     Whether the wait retries the options or ends on a signal.
     */
    // oxlint-disable-next-line no-await-in-loop -- one wait after a pass with at least one family quota refusal, then the options are tried again
    const next = await waitForGcloudRunCommitQuota({
      abort,
      answer: lastOptionQuota.answer,
      dropCandidate,
      option: lastOptionQuota.option,
      otherOptionsHadNoPlace: nonQuotaOutcomes > 0,
      quotaWait,
      request,
      rl,
      setup,
    },);
    if (next === 'interrupted')
      break;
    clearGcloudFamilyQuotaPassAfterWait(familyQuota,);
  }
  /**
   Kept template disk of this create, when one stands.
   */
  const { keptDisk, } = setup;
  /**
   Option that made this run's machine, when one was made.
   */
  const madeOption = state.made
    ?.option;
  if ((keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
    && (madeOption !== undefined)
    && (madeOption.attempt
      .zone
      !== keptDisk.zone)) {
    rl.info(`leaving the kept template disk ${keptDisk.name} in ${keptDisk.zone} behind: ${
      (keptZoneReasons.size === 0)
        ? 'no machine type in that zone meets the ask and can boot the disk'
        : [...keptZoneReasons,].join('; ')
    }`,);
  }
}

//endregion Attempts
