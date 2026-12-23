/**
 The ordered create attempts of one Google Cloud `run-commit` create: candidate
 disk creation, instance create, next priced option fallback on one family's
 regional quota refusal, quota wait once every option refused for a quota,
 spot-to-standard and zone fallback, and refusal classification.

 @module
 */

import { readCreateAnswer, } from './create-answer.ts';
import { gcloudLabelsOf, } from './create-arguments.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import { createCandidateDisk, } from './run-commit-machine-disk.ts';
import { describeGcloudCreate, } from './create-size-line.ts';
import {
  GcloudCreateFailureError,
  gcloudFailureText,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  optionQuotaRefusalOf,
} from './failure.ts';
import { gcloudFamilyQuotaRefusalLine, } from './create-failure-messages.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  gcloudQuotaAcceptedLine,
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import {
  isBusyTemplateRefusal,
  runCommitInstanceArgs,
} from './run-commit-machine-args.ts';
import {
  classifyCreateFailure,
  removeFailedAttempt,
} from './run-commit-machine-failure.ts';
import {
  removeRunCommitInstance,
} from './run-commit-machine-state.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import type { GcloudIapNatGate, } from './iap-nat-gate.ts';
import { passesIapNatGate, } from './iap-nat-gate-pass.ts';
import {
  GcloudRunCommitFailureError,
} from './run-commit-failure.ts';
import {
  NO_RUN_COMMIT_TEMPLATE_DISK,
} from './run-commit-templates.ts';
import {
  runGcloud,
  type GcloudAnswer,
} from './runner.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region Shapes

/**
   State accumulated across the create attempts.
 */
export type GcloudRunCommitAttemptState = {
  readonly refusals: string[];
  interrupted?: NodeJS.Signals;
  made?: {
    readonly line: string;
    readonly option: GcloudCreateOption;
  };
};

/**
 Candidate disk this run created, when any.
 */
export type GcloudRunCommitCandidate = {
  created: boolean;
  diskName: string;
  zone: string;
};

//endregion Shapes

//region Attempts

/**
 Tries every ordered option until one creates the machine, handling capacity,
 quota and other refusals.

 @param abort - abort signal handed to each running command

 @param candidate - candidate disk state this run mutates

 @param detachSignals - removes this create's signal listeners

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param quotaWait - quota wait state

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan, kept disk and ordered options

 @param state - state this function fills

 @throws {@link GcloudRunCommitFailureError} when every option refuses or one request refusal ends the create

 @example
 ```ts
 await runGcloudRunCommitAttempts({ abort, candidate, detachSignals, dropCandidate, quotaWait, request, rl, setup, state });
 ```
 */
export async function runGcloudRunCommitAttempts({
  abort,
  candidate,
  detachSignals,
  dropCandidate,
  iapNatGate,
  quotaWait,
  request,
  rl,
  setup,
  state,
}: {
  readonly abort: AbortController;
  readonly candidate: GcloudRunCommitCandidate;
  readonly detachSignals: () => void;
  readonly dropCandidate: () => Promise<void>;
  readonly iapNatGate?: GcloudIapNatGate;
  readonly quotaWait: GcloudQuotaWaitState;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
  readonly state: GcloudRunCommitAttemptState;
},): Promise<void> {
  /**
   Runs the quota wait for one refused create, wrapping its failure with this
   run's error and dropping the candidate disk when it ends the create.

   @param answer - what the refused create answered

   @param option - option the refusal was for

   @returns whether the same option retries, or a signal ended the wait
   */
  async function waitForQuota({
    answer,
    option,
  }: {
    readonly answer: GcloudAnswer;
    readonly option: GcloudCreateOption;
  },): Promise<'interrupted' | 'retry'> {
    try {
      return await handleGcloudQuotaRefusal({
        answer,
        fullName: setup.fullName,
        model: option.model,
        name: request.name,
        project: setup.project,
        quotaWait,
        ...((request.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: request.quotaWaitSeconds, }),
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
  /**
   Last family-and-region quota refusal of the current pass over the options.
   */
  let lastOptionQuota: {
    readonly answer: GcloudAnswer;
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
    for (const [index, option,] of setup.ordered.entries()) {
      if ((state.interrupted !== undefined) || (state.made !== undefined))
        break;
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
          continue;
        }
      }
      /**
       Whether this option attaches the kept template disk.
       */
      const usesKept = (setup.keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
        && (option.attempt
          .zone
          === setup.keptDisk
            .zone);
      /**
       Disk name this option boots from.
       */
      const diskName = usesKept ? setup.keptDisk
        .name : setup.templateDiskName;
      if (!usesKept) {
        if (candidate.created && (candidate.zone
          !== option.attempt
            .zone)) {
          // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying another zone
          await dropCandidate();
        }
        if (!candidate.created) {
          try {
            // oxlint-disable-next-line no-await-in-loop -- one candidate disk per zone tried
            await createCandidateDisk({
              attempt: option.attempt,
              project: setup.project,
              signal: abort.signal,
              templateDiskName: setup.templateDiskName,
            },);
          }
          catch (error: unknown) {
            if (state.interrupted === undefined) {
              detachSignals();
              try {
                // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup of the failed candidate disk
                await dropCandidate();
              }
              catch (cleanupError: unknown) {
                rl.info(`could not remove the candidate disk after a failure: ${String(cleanupError)}`,);
              }
            }
            throw error;
          }
          if (state.interrupted !== undefined)
            break;
          candidate.created = true;
          candidate.zone = option.attempt
            .zone;
          candidate.diskName = setup.templateDiskName;
        }
      }
      /**
       Create line naming this option.
       */
      const line = describeGcloudCreate({
        attempt: option.attempt,
        floors: setup.plan
          .floors,
        fullName: setup.fullName,
        model: option.model,
      },);
      rl.info(line,);
      for (;;) {
        if (state.interrupted !== undefined)
          break;
        /**
         What this attempt's create command answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- one create option at a time, so a quota refusal retries the same request
        const answer = await runGcloud({
          args: [
            'compute',
            'instances',
            'create',
            setup.fullName,
            ...runCommitInstanceArgs({
              attempt: option.attempt,
              diskName,
              labels: gcloudLabelsOf(request.name,),
              model: option.model,
              projectArgs: setup.project
                .projectArgs,
              publicKey: setup.publicKey,
              route: setup.route,
            },),
          ],
          deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
          signal: abort.signal,
        },);
        if (state.interrupted !== undefined)
          break;
        if ((!answer.timedOut) && (answer.status === 0)) {
          /**
           What reading the create answer found.
           */
          const read = readCreateAnswer({
            answer,
            project: setup.project,
          },);
          if (read.machine === undefined) {
            detachSignals();
            // oxlint-disable-next-line no-await-in-loop -- one bounded removal after an unreadable answer
            await removeFailedAttempt({
              fullName: setup.fullName,
              name: request.name,
              project: setup.project,
              removeDisk: dropCandidate,
              rl,
              zones: setup.zones,
            },);
            throw new GcloudRunCommitFailureError({
              kind: 'outage',
              message: `Google Cloud answered the create of ${setup.fullName} unreadably: ${read.problem}`,
            },);
          }
          if (quotaWait.told) {
            rl.info(gcloudQuotaAcceptedLine({
              fullName: setup.fullName,
              model: option.model,
              zone: option.attempt
                .zone,
            },),);
          }
          state.made = {
            line,
            option,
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
            // oxlint-disable-next-line no-await-in-loop -- one refusal waits for room before the same request is tried again
            const next = await waitForQuota({
              answer,
              option,
            },);
            if (next === 'interrupted')
              break;
            continue;
          }
          /**
           Region the refusal named, or this attempt's own region when absent.
           */
          const region = (regionQuota.region === '') ? option.attempt.region : regionQuota.region;
          state.refusals
            .push(`${option.model} in ${option.attempt
              .zone}: Quota '${regionQuota.metric}' is full in region ${region}`,);
          rl.info(gcloudFamilyQuotaRefusalLine({
            attempt: option.attempt,
            model: option.model,
            ...((setup.ordered[index + 1] === undefined) ? {} : { nextOption: setup.ordered[index + 1], }),
            quota: {
              ...regionQuota,
              region,
            },
          },),);
          try {
            // oxlint-disable-next-line no-await-in-loop -- bounded cleanup before the next priced option
            await removeRunCommitInstance({
              fullName: setup.fullName,
              name: request.name,
              project: setup.project,
              rl,
              zones: setup.zones,
            },);
          }
          catch (error: unknown) {
            rl.info(`cleanup of a quota-refused create did not finish: ${String(error)}`,);
          }
          optionQuotaRefusals += 1;
          lastOptionQuota = {
            answer,
            option,
          };
          break;
        }
        if ((!answer.timedOut) && isBusyTemplateRefusal(answer,)) {
          detachSignals();
          throw new GcloudRunCommitFailureError({
            kind: 'busy-template',
            message: `the worktree template disk ${diskName} in ${option.attempt
              .zone} is attached to another machine, so this template is busy: wait for that run to finish or run this command with another --name`,
          },);
        }
        if ((!answer.timedOut) && isZoneCapacityRefusal(answer,)) {
          state.refusals
            .push(`${option.model} in ${option.attempt
              .zone}: zone capacity refused`,);
          rl.info(`${option.model} in ${option.attempt
            .zone} has no capacity; trying the next priced option`,);
          try {
            // oxlint-disable-next-line no-await-in-loop -- bounded cleanup before the next priced option
            await removeRunCommitInstance({
              fullName: setup.fullName,
              name: request.name,
              project: setup.project,
              rl,
              zones: setup.zones,
            },);
          }
          catch (error: unknown) {
            rl.info(`cleanup of a capacity-refused create did not finish: ${String(error)}`,);
          }
          nonQuotaOutcomes += 1;
          break;
        }
        /**
         Classified refusal of this create.
         */
        const classified = classifyCreateFailure({
          answer,
          projectId: setup.project
            .id,
        },);
        detachSignals();
        if (classified.kind !== 'name-taken') {
          // oxlint-disable-next-line no-await-in-loop -- one bounded removal after a refused create
          await removeFailedAttempt({
            fullName: setup.fullName,
            name: request.name,
            project: setup.project,
            removeDisk: dropCandidate,
            rl,
            zones: setup.zones,
          },);
        }
        throw new GcloudRunCommitFailureError({
          kind: classified.kind,
          message: `creating ${setup.fullName} failed in ${option.attempt
            .zone} on ${option.model}: ${classified.reason}`,
        },);
      }
      if ((state.made !== undefined) || (state.interrupted !== undefined))
        break;
    }
    if ((state.made !== undefined) || (state.interrupted !== undefined))
      break;
    if ((optionQuotaRefusals === 0) || (nonQuotaOutcomes > 0) || (lastOptionQuota === undefined))
      break;
    // oxlint-disable-next-line no-await-in-loop -- one wait after every priced option refused for a quota, then the options are tried again
    const next = await waitForQuota({
      answer: lastOptionQuota.answer,
      option: lastOptionQuota.option,
    },);
    if (next === 'interrupted')
      break;
  }
}

//endregion Attempts
