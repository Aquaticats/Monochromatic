/**
 Choosing the kept Google Cloud `run-commit` template disk of one worktree:
 the disk when it still stands and is large enough, or the no-disk sentinel
 after removing one that is too small.

 @module
 */

import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import { waitUntilGcloudDiskGone, } from './run-commit-machine-state.ts';
import {
  deleteGcloudRunCommitDisk,
  findRunCommitTemplateDiskAmong,
  NO_RUN_COMMIT_TEMPLATE_DISK,
} from './run-commit-templates.ts';
import type { GcloudDisk, } from './types.ts';

//region Choosing

/**
 Chooses the kept template disk of one worktree from the disks that stood
 after the leftover takeover, removing it when it is smaller than the request
 asks for.

 @param diskGiB - disk size the request asks for, absent when it named none

 @param disks - disks the zones held after the leftover takeover

 @param project - project holding the disk

 @param rl - logger the removal reports through

 @param templateName - worktree template name the kept disk belongs to

 @param templatePresent - whether a worktree template was listed before this run

 @param zones - zones this create searches

 @returns the kept disk or the no-disk sentinel, and whether one was too small

 @example
 ```ts
 const chosen = await chooseGcloudRunCommitKeptDisk({ disks, project, rl, templateName, templatePresent, zones });
 ```
 */
export async function chooseGcloudRunCommitKeptDisk({
  diskGiB,
  disks,
  project,
  rl,
  templateName,
  templatePresent,
  zones,
}: {
  readonly diskGiB?: number;
  readonly disks: readonly GcloudDisk[];
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly templateName: string;
  readonly templatePresent: boolean;
  readonly zones: readonly string[];
},): Promise<{
  readonly keptDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
  readonly keptDiskTooSmall: boolean;
}> {
  /**
   The kept template disk when the worktree already has one that still stands.
   */
  let foundDisk = (templatePresent)
    ? findRunCommitTemplateDiskAmong({
      disks,
      templateName,
      zones,
    },)
    : NO_RUN_COMMIT_TEMPLATE_DISK;
  /**
   Whether a kept template disk was removed because it was smaller than asked.
   */
  let foundTooSmall = false;
  if ((foundDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
    && (diskGiB !== undefined)
    && (foundDisk.sizeGb !== undefined)
    && (foundDisk.sizeGb < diskGiB)) {
    rl.info(
      `the kept template disk ${foundDisk.name} in ${foundDisk.zone} is ${String(foundDisk.sizeGb,)} GiB, smaller than the ${String(diskGiB,)} GiB asked for, so it is not used and a larger template disk is made`,
    );
    await deleteGcloudRunCommitDisk({
      diskName: foundDisk.name,
      project,
      zone: foundDisk.zone,
    },);
    await waitUntilGcloudDiskGone({
      diskName: foundDisk.name,
      project,
      zone: foundDisk.zone,
      zones,
    },);
    foundTooSmall = true;
    foundDisk = NO_RUN_COMMIT_TEMPLATE_DISK;
  }
  return {
    keptDisk: foundDisk,
    keptDiskTooSmall: foundTooSmall,
  };
}

//endregion Choosing
