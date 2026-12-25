/**
 Preparing the disk one Google Cloud `run-commit` option boots from, when it does
 not boot from the kept template disk.

 @module
 */

import type { GcloudCreateOption, } from './create-size.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  runCommitDiskLabels,
} from './run-commit-disk-owner.ts';
import { createCandidateDisk, } from './run-commit-machine-disk.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
  GcloudRunCommitOptionAnswer,
} from './run-commit-machine-option-types.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region The disk of one option

/**
 Makes sure the candidate disk stands in the zone of this option: a candidate in
 another zone goes first, and a zone or region without room for a disk sends the
 run to the next option.

 @param candidate - candidate disk state this run mutates

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param option - priced option the disk is for

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan, kept disk and ordered options

 @param state - state accumulated across the attempts

 @returns `ready` once the disk stands, otherwise what trying the option came to

 @example
 ```ts
 const disk = await prepareGcloudRunCommitDisk({ candidate, dropCandidate, option, request, rl, setup, state });
 if (disk !== 'ready')
   return disk;
 ```
 */
export async function prepareGcloudRunCommitDisk({
  candidate,
  dropCandidate,
  option,
  request,
  rl,
  setup,
  state,
}: {
  readonly candidate: GcloudRunCommitCandidate;
  readonly dropCandidate: () => Promise<void>;
  readonly option: GcloudCreateOption;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
  readonly state: GcloudRunCommitAttemptState;
},): Promise<GcloudRunCommitOptionAnswer | 'ready'> {
  if (candidate.created && (candidate.zone
    !== option.attempt
      .zone)) {
    await dropCandidate();
  }
  if (candidate.created)
    return 'ready';
  candidate.asked = true;
  /**
   What had no room for the disk, or that it was made.
   */
  const disk = await createCandidateDisk({
    attempt: option.attempt,
    labels: runCommitDiskLabels({
      hostMark: setup.hostMark,
      runName: request.templateName,
    },),
    project: setup.project,
    templateDiskName: setup.templateDiskName,
  },);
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
  return (state.interrupted === undefined) ? 'ready' : { kind: 'interrupted', };
}

//endregion The disk of one option
