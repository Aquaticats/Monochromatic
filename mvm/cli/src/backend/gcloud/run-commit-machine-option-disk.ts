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
import { freeKeptDiskPlaceInRegion, } from './run-commit-disk-quota.ts';
import type { GcloudDisk, } from './types.ts';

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

 @param listedDisks - every disk the zones held when this run started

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
  listedDisks,
  option,
  request,
  rl,
  setup,
  state,
}: {
  readonly candidate: GcloudRunCommitCandidate;
  readonly dropCandidate: () => Promise<void>;
  readonly listedDisks: readonly GcloudDisk[];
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
   Stored image the candidate disk boots, when one was chosen and none was
   refused before.
   */
  const storedImage = (state.fellBackFromStoredImage === true) ? undefined : setup.storedImage;
  /**
   Boot disk size this candidate disk asks for.
   */
  const sizeGb = (storedImage === undefined) ? setup.plainDiskSizeGb : setup.candidateDiskSizeGb;
  /**
   Remembers that a refused stored image fell back to the plain family, so a
   later option makes its disk from the plain family too.
   */
  function onStoredImageRefused(): void {
    state.fellBackFromStoredImage = true;
  }
  /**
   What asking for the disk came to, retrying once after evicting the oldest kept disk when the region refused.
   */
  const disk = await (async function createOrEvictAndRetry(): Promise<Awaited<ReturnType<typeof createCandidateDisk>>> {
    /**
     First candidate disk create answer.
     */
    const first = await createCandidateDisk({
      attempt: option.attempt,
      fallbackSizeGb: setup.plainDiskSizeGb,
      ...((storedImage === undefined) ? {} : { image: storedImage, }),
      labels: runCommitDiskLabels({
        hostMark: setup.hostMark,
        runName: request.templateName,
      },),
      onStoredImageRefused,
      project: setup.project,
      rl,
      sizeGb,
      templateDiskName: setup.templateDiskName,
    },);
    if (first !== 'no-room-in-region')
      return first;
    /**
     Whether the oldest unused kept disk was removed to make room.
     */
    const freed = await freeKeptDiskPlaceInRegion({
      disks: listedDisks,
      exceptTemplateName: request.templateName,
      project: setup.project,
      region: option.attempt
        .region,
      rl,
    },);
    if (!freed)
      return first;
    return await createCandidateDisk({
      attempt: option.attempt,
      fallbackSizeGb: setup.plainDiskSizeGb,
      ...(((state.fellBackFromStoredImage === true) || (storedImage === undefined)) ? {} : { image: storedImage, }),
      labels: runCommitDiskLabels({
        hostMark: setup.hostMark,
        runName: request.templateName,
      },),
      onStoredImageRefused,
      project: setup.project,
      rl,
      sizeGb: (state.fellBackFromStoredImage === true) ? setup.plainDiskSizeGb : sizeGb,
      templateDiskName: setup.templateDiskName,
    },);
  })();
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
