/**
 The disks an ended Google Cloud `run-commit` can leave: removing those this
 run made, taking over an abandoned one of the same name when a run starts, and
 naming every other disk labelled `mvm=true` that no machine uses and that is no
 kept template.

 A disk a machine uses and a kept template are never removed here.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  listGcloudDisks,
  type GcloudLog,
} from './machine-presence.ts';
import { removeGoneRunMachines, } from './run-commit-gone-run-machines.ts';
import {
  endExpiredKeptDisksInBackground,
  isExpiredUnusedKeptRunCommitDisk,
} from './run-commit-kept-disk-expiry.ts';
import {
  printGcloudKeptDiskMessages,
} from './run-commit-kept-disk-sweep-worker.ts';
import {
  isRunCommitDiskOfThisHost,
  RUN_COMMIT_RUN_LABEL,
  RUN_COMMIT_TEMPLATE_LABEL,
} from './run-commit-disk-owner.ts';
import { isDiskOfALivingRun, } from './run-commit-disk-of-a-living-run.ts';
import { waitUntilGcloudDiskGone, } from './run-commit-machine-state.ts';
import { deleteGcloudRunCommitDisk, } from './run-commit-templates.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudDisk, } from './types.ts';

//region Removing

/**
 Whether a disk is a kept run-commit template.

 @param disk - disk read from the listing

 @returns whether it carries the template label
 */
function isKeptTemplate(disk: GcloudDisk,): boolean {
  return (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '') !== '';
}

/**
 Deletes one disk and waits until the listings no longer hold it.

 @param disk - disk to delete

 @param project - project the commands run in

 @param zones - zones searched
 */
async function deleteAndConfirm({
  disk,
  project,
  zones,
}: {
  readonly disk: GcloudDisk;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<void> {
  await deleteGcloudRunCommitDisk({
    diskName: disk.name,
    project,
    zone: disk.zone,
  },);
  await waitUntilGcloudDiskGone({
    diskName: disk.name,
    project,
    zone: disk.zone,
    zones,
  },);
}

/**
 Removes the candidate disks this run created, read from the listing by their
 labels, so a disk whose create was never answered goes too. A disk already
 saved as the worktree's template stays.

 @param hostMark - mark of this data folder

 @param project - project the commands run in

 @param rl - logger

 @param runName - name of this run, whose lock this process holds

 @param zones - zones searched

 @throws Error when a listing or a delete fails, or a machine still uses such a disk

 @example
 ```ts
 await removeThisRunsCandidateDisks({ hostMark, project, rl, runName: 'wt-0123456789ab', zones });
 ```
 */
export async function removeThisRunsCandidateDisks({
  hostMark,
  project,
  rl,
  runName,
  zones,
}: {
  readonly hostMark: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly runName: string;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   This run's disks the listing holds now.
   */
  const disks = (await listGcloudDisks({
    project,
    zones,
  },)).filter(function isOwn(disk,) {
    return isRunCommitDiskOfThisHost({
      disk,
      hostMark,
      runName,
    },);
  },);
  await endExpiredKeptDisksInBackground({
    disks,
    exceptTemplateNames: [runName,],
    project,
    rl,
  },);
  for (const disk of disks) {
    if (isKeptTemplate(disk,)) {
      rl.info(
        `keeping the disk ${disk.name} in ${disk.zone}: it was already saved as the worktree's template; \`mvm --backend gcloud remove-template ${runName}\` removes it`,
      );
      continue;
    }
    if (disk.usedBy
      .length
      > 0) {
      throw new Error(
        `the disk ${disk.name} in ${disk.zone} is still used by the machine ${disk.usedBy
          .join(', ',)}, so it was not removed`,
      );
    }
    rl.info(`removing the unclaimed run-commit disk ${disk.name} in ${disk.zone}`,);
    // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each confirmed gone
    await deleteAndConfirm({
      disk,
      project,
      zones,
    },);
  }
}

//endregion Removing

//region Starting

/**
 The command that removes one disk no machine uses.

 @param disk - disk read from the listing

 @returns the sentence naming the command, and what it rests on
 */
function removalSentenceOf(disk: GcloudDisk,): string {
  /**
   Name of the run the disk was made for, or empty text.
   */
  const runName = disk.labels[RUN_COMMIT_RUN_LABEL] ?? '';
  return (runName === '')
    ? `it carries no run's name; if nothing is creating it now, remove it with \`gcloud compute disks delete ${disk.name} --zone=${disk.zone}\``
    : `it was made for the run-commit ${runName}; if no such run still works, remove it with \`mvm --backend gcloud remove-template ${runName}\``;
}

/**
 Looks at every disk before a run makes its own: removes first the machine a
 gone run of this name and data folder left on such a disk, then a disk of the run's
 name that a gone run of this data folder left, names every other disk that no
 machine uses and that is no kept template, and answers the zones where the
 run's disk name stays taken.

 @param diskName - disk name this run creates

 @param hostMark - mark of this data folder

 @param project - project the commands run in

 @param rl - logger

 @param runName - name of this run, whose lock this process holds

 @param zones - zones searched

 @returns zones in which another disk of the name stands, and every disk the listing held

 @throws Error when the disk listing fails

 @example
 ```ts
 const { disks, takenZones } = await takeOverLeftoverDisks({ diskName, hostMark, project, rl, runName, zones });
 ```
 */
export async function takeOverLeftoverDisks({
  diskName,
  hostMark,
  project,
  rl,
  runName,
  zones,
}: {
  readonly diskName: string;
  readonly hostMark: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly runName: string;
  readonly zones: readonly string[];
},): Promise<{
  readonly disks: readonly GcloudDisk[];
  readonly takenZones: ReadonlySet<string>;
}> {
  /**
   Zones in which the run cannot create a disk of its name.
   */
  const taken = new Set<string>();
  /**
   Disks the zones hold as the run starts.
   */
  await printGcloudKeptDiskMessages();
  /**
   Disks the zones hold now.
   */
  const listed = await listGcloudDisks({
    project,
    zones,
  },);
  /**
   Whether a machine uses a disk of this run name, which after an earlier run
   was killed outright is that run's machine.
   */
  const inUse = listed.some(function usedDiskOfThisName(disk,) {
    return (disk.usedBy
      .length
      > 0)
      && ((disk.labels[RUN_COMMIT_RUN_LABEL] === runName) || (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] === runName));
  },);
  /**
   The disks after any such machine is removed.
   */
  const disks = (inUse && await removeGoneRunMachines({
    hostMark,
    project,
    rl,
    runName,
    zones,
  },))
    ? await listGcloudDisks({
      project,
      zones,
    },)
    : listed;
  await endExpiredKeptDisksInBackground({
    disks,
    exceptTemplateNames: [runName,],
    project,
    rl,
  },);
  for (const disk of disks) {
    if (disk.labels
      .mvm
      !== 'true')
      continue;
    if (isKeptTemplate(disk,)) {
      /**
       Template name the disk carries.
       */
      const templateName = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
      if ((templateName === runName)
        // oxlint-disable-next-line no-await-in-loop -- one own template disk checked before its delete
        && (await isExpiredUnusedKeptRunCommitDisk({
          disk,
          nowMs: Date.now(),
          ownTemplateName: runName,
        },))) {
        rl.info(`removing the expired kept run-commit template disk ${disk.name} in ${disk.zone} so this run prepares a fresh one`,);
        try {
          // oxlint-disable-next-line no-await-in-loop -- one expired own template disk at a time, each confirmed gone
          await deleteAndConfirm({
            disk,
            project,
            zones,
          },);
        }
        catch (error: unknown) {
          taken.add(disk.zone,);
          rl.info(`could not remove it, so this run makes no disk in ${disk.zone}: ${caughtValueText(error,)}`,);
        }
      }
      continue;
    }
    /**
     Whether this run would create a disk of the same name in this zone.
     */
    const sameName = disk.name === diskName;
    if (disk.usedBy
      .length
      > 0) {
      if (sameName) {
        taken.add(disk.zone,);
        rl.info(
          `the disk ${disk.name} in ${disk.zone} is used by the machine ${disk.usedBy
            .join(', ',)}, so it is left alone and this run makes no disk in that zone`,
        );
      }
      continue;
    }
    if (sameName && isRunCommitDiskOfThisHost({
      disk,
      hostMark,
      runName,
    },)) {
      rl.info(
        `removing the disk ${disk.name} in ${disk.zone}, which an earlier run-commit ${runName} of this computer left: that run is gone, because this one holds its lock`,
      );
      try {
        // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each confirmed gone
        await deleteAndConfirm({
          disk,
          project,
          zones,
        },);
      }
      catch (error: unknown) {
        taken.add(disk.zone,);
        rl.info(`could not remove it, so this run makes no disk in ${disk.zone}: ${caughtValueText(error,)}`,);
      }
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one lock looked at for one disk nothing uses yet
    if ((!sameName) && (await isDiskOfALivingRun({
      disk,
      hostMark,
    },)))
      continue;
    if (sameName)
      taken.add(disk.zone,);
    rl.info(
      `the disk ${disk.name} in ${disk.zone} is used by no machine and is no kept template, so it may cost money for nothing: ${
        removalSentenceOf(disk,)
      }${sameName ? '. This run leaves it and makes no disk in that zone' : ''}`,
    );
  }
  return {
    disks,
    takenZones: taken,
  };
}

//endregion Starting
