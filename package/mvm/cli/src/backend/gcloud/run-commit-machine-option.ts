/**
 Trying one Google Cloud `run-commit` option: preparing its candidate disk,
 creating the instance, and handling project quota waits, family-and-region
 quota refusals, capacity refusals, busy templates and other failures.

 @module
 */

import { readCreateAnswer, } from './create-answer.ts';
import { handleGcloudUnknownRefusal, } from './create-attempt-unknown.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { gcloudOneCommandDeleteAfter, } from './one-command-end.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import { describeGcloudCreate, } from './create-size-line.ts';
import {
  nextGcloudOptionAfterFamilyQuotaRefusal,
  type GcloudFamilyQuotaPass,
} from './family-quota-pass.ts';
import {
  isQuotaExceededRefusal,
  isUnknownPlaceOrTypeRefusal,
  isZoneCapacityRefusal,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from './failure.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
  GcloudRunCommitOptionAnswer,
} from './run-commit-machine-option-types.ts';
import type {
  GcloudLog, } from './machine-presence.ts';
import {
  gcloudQuotaAcceptedLine,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
import {
  recordGcloudRunCommitFamilyQuotaRefusal,
  waitForGcloudRunCommitQuota,
} from './run-commit-machine-quota.ts';
import {
  isBusyTemplateRefusal,
  runCommitInstanceArgs,
} from './run-commit-machine-args.ts';
import {
  runCommitDiskLabels,
  runCommitMachineLabels,
} from './run-commit-disk-owner.ts';
import { createCandidateDisk, } from './run-commit-machine-disk.ts';
import { freeKeptDiskPlaceInRegion, } from './run-commit-disk-quota.ts';
import type { GcloudDisk, } from './types.ts';
import {
  classifyCreateFailure,
  removeFailedAttempt,
} from './run-commit-machine-failure.ts';
import {
  removeRunCommitInstance,
} from './run-commit-machine-state.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import {
  GcloudRunCommitFailureError,
} from './run-commit-failure.ts';
import {
  NO_RUN_COMMIT_TEMPLATE_DISK,
} from './run-commit-templates.ts';
import {
  runGcloud,
} from './runner.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region One option

/**
 Tries one priced `run-commit` option until it makes the machine, moves on from
 a zone without room for the disk or the machine or from a family-and-region
 quota refusal, or returns interrupted.

 @param abort - abort signal handed to each running command

 @param candidate - candidate disk state this run mutates

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param familyQuota - pass state whose refusals decide the next option asked

 @param listedDisks - every disk the zones held when this run started

 @param option - priced option this call tries

 @param quotaWait - quota wait state

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan, kept disk and ordered options

 @param state - state accumulated across the attempts

 @returns what trying this option came to

 @throws {@link GcloudRunCommitFailureError} on a refusal that ends the create

 @example
 ```ts
 const answer = await tryGcloudRunCommitOption({ abort, candidate, dropCandidate, familyQuota, listedDisks, option, quotaWait, request, rl, setup, state });
 ```
 */
export async function tryGcloudRunCommitOption({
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
}: {
  readonly abort: AbortController;
  readonly candidate: GcloudRunCommitCandidate;
  readonly dropCandidate: () => Promise<void>;
  readonly familyQuota: GcloudFamilyQuotaPass;
  readonly listedDisks: readonly GcloudDisk[];
  readonly option: GcloudCreateOption;
  readonly quotaWait: GcloudQuotaWaitState;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
  readonly state: GcloudRunCommitAttemptState;
},): Promise<GcloudRunCommitOptionAnswer> {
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
      await dropCandidate();
    }
    if (!candidate.created) {
      candidate.asked = true;
      /**
       What asking for the disk came to.
       */
      let disk = await createCandidateDisk({
        attempt: option.attempt,
        labels: runCommitDiskLabels({
          hostMark: setup.hostMark,
          runName: request.templateName,
        },),
        project: setup.project,
        templateDiskName: setup.templateDiskName,
      },);
      if (disk === 'no-room-in-region') {
        /**
         Whether the oldest unused kept disk there was removed to keep the new one.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded eviction before retrying the disk create once
        const freed = await freeKeptDiskPlaceInRegion({
          disks: listedDisks,
          exceptTemplateName: request.templateName,
          project: setup.project,
          region: option.attempt
            .region,
          rl,
        },);
        if (freed) {
          // oxlint-disable-next-line no-await-in-loop -- one retry after the oldest kept disk made room
          disk = await createCandidateDisk({
            attempt: option.attempt,
            labels: runCommitDiskLabels({
              hostMark: setup.hostMark,
              runName: request.templateName,
            },),
            project: setup.project,
            templateDiskName: setup.templateDiskName,
          },);
        }
      }
      if (disk !== 'made') {
        /**
         Zone or region the disk found no room in.
         */
        const place = (disk === 'no-room-in-region')
          ? option.attempt
            .region
          : option.attempt
            .zone;
        state.refusals
          .push(`${place}: no room for the boot disk`,);
        rl.info(`${place} has no room for the boot disk; trying the next ${(disk === 'no-room-in-region')
          ? 'region'
          : 'zone'}`,);
        return (state.interrupted === undefined)
          ? {
            kind: 'next-option',
            noDiskRoomIn: place,
          }
          : { kind: 'interrupted', };
      }
      candidate.created = true;
      candidate.zone = option.attempt
        .zone;
      if (state.interrupted !== undefined)
        return { kind: 'interrupted', };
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
      return { kind: 'interrupted', };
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
          deleteAfter: gcloudOneCommandDeleteAfter(),
          diskName,
          labels: runCommitMachineLabels({
            hostMark: setup.hostMark,
            name: request.name,
            runName: request.templateName,
          },),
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
      return { kind: 'interrupted', };
    if ((!answer.timedOut) && (answer.status === 0)) {
      /**
       What reading the create answer found.
       */
      const read = readCreateAnswer({
        answer,
        project: setup.project,
      },);
      if (read.machine === undefined) {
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
      return {
        kind: 'made',
        line,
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
        const next = await waitForGcloudRunCommitQuota({
          abort,
          answer,
          dropCandidate,
          option,
          quotaWait,
          request,
          rl,
          setup,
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
        options: setup.ordered,
        pass: familyQuota,
        quota: regionQuota,
      },);
      // oxlint-disable-next-line no-await-in-loop -- bounded cleanup before the next priced option
      await recordGcloudRunCommitFamilyQuotaRefusal({
        attempt: option.attempt,
        fullName: setup.fullName,
        model: option.model,
        name: request.name,
        ...((nextOption === undefined) ? {} : { nextOption, }),
        project: setup.project,
        quota: regionQuota,
        refusals: state.refusals,
        rl,
        zones: setup.zones,
      },);
      return {
        kind: 'next-option',
        quota: {
          answer,
          refusal: regionQuota,
        },
      };
    }
    if ((!answer.timedOut) && isBusyTemplateRefusal(answer,)) {
      throw new GcloudRunCommitFailureError({
        kind: 'busy-template',
        message: `the worktree template disk ${diskName} in ${option.attempt
          .zone} is attached to another machine, so this template is busy: wait for that run to finish or run this command with another --name`,
      },);
    }
    if ((!answer.timedOut) && isUnknownPlaceOrTypeRefusal(answer,)) {
      // The type may stand in the kept machine types no longer offered: they go, as a create throws them away.
      // oxlint-disable-next-line no-await-in-loop -- one removal before trying the next priced option
      await handleGcloudUnknownRefusal({
        answer,
        attempt: option.attempt,
        model: option.model,
        project: setup.project,
        refusals: state.refusals,
        rl,
      },);
      state.unknownRefused = true;
      return { kind: 'next-option', };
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
      return { kind: 'next-option', };
    }
    /**
     Classified refusal of this create.
     */
    const classified = classifyCreateFailure({
      answer,
      projectId: setup.project
        .id,
    },);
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
}

//endregion One option
