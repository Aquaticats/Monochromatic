/**
 Creating the candidate Ubuntu boot disk of one Google Cloud `run-commit`
 create.

 @module
 */

import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import { GCLOUD_RUN_COMMIT_DISK_SIZE_GB, } from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { isStoredImageRefusal, } from './stored-image-refusal.ts';
import {
  gcloudFailureText,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
} from './failure.ts';
import { runCommitDiskCreateArgs, } from './run-commit-machine-args.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
import {
  runGcloud,
  runGcloudOutOfSignalReach,
} from './runner.ts';

//region Candidate disk

/**
 What asking one zone for the boot disk came to, when nothing failed.
 */
export type GcloudCandidateDiskAnswer = 'made'
  | 'no-room-in-region'
  | 'no-room-in-zone';

/**
 Creates the candidate Ubuntu boot disk in one zone when no disk exists there.
 Nothing stops this command early: an interrupted run waits for its answer, so
 it knows what to remove.

 @param attempt - zone and machine type the disk will boot

 @param image - stored image the disk boots, or absent for the plain Ubuntu family

 @param labels - labels the disk carries from its creation

 @param onStoredImageRefused - called once when a refused stored image falls back to the plain family

 @param project - project the commands run in

 @param rl - logger

 @param sizeGb - boot disk size in gibibytes

 @param templateDiskName - disk name the template keeps

 @returns `no-room-in-zone` when the zone has none free and `no-room-in-region`
 when the region's disk quota is full, so another place can be asked

 @throws {@link GcloudRunCommitFailureError} when the disk create fails for another reason

 @example
 ```ts
 const disk = await createCandidateDisk({ attempt, labels, project, rl, templateDiskName });
 ```
 */
export async function createCandidateDisk({
  attempt,
  image,
  labels,
  onStoredImageRefused,
  project,
  rl,
  sizeGb,
  templateDiskName,
}: {
  readonly attempt: GcloudCreateOption['attempt'];
  readonly image?: {
    readonly name: string;
    readonly project: string;
  };
  readonly labels: string;
  readonly onStoredImageRefused?: () => void;
  readonly project: GcloudRunCommitSetup['project'];
  readonly rl?: GcloudLog;
  readonly sizeGb?: number;
  readonly templateDiskName: string;
},): Promise<GcloudCandidateDiskAnswer> {
  /**
   Creates the disk once with the given image and size, out of signal reach so
   an interrupted run learns what it left.
   */
  async function ask(diskImage: typeof image, diskSizeGb: number | undefined,): Promise<Awaited<ReturnType<typeof runGcloud>>> {
    return await runGcloudOutOfSignalReach(async function createDisk() {
      return await runGcloud({
        args: runCommitDiskCreateArgs({
          attempt,
          diskName: templateDiskName,
          ...((diskImage === undefined) ? {} : { image: diskImage.name, imageProject: diskImage.project, }),
          labels,
          projectArgs: project.projectArgs,
          ...((diskSizeGb === undefined) ? {} : { sizeGb: diskSizeGb, }),
        },),
        deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
      },);
    },);
  }
  /**
   What `gcloud compute disks create` answered.
   */
  let answer = await ask(image, sizeGb,);
  if ((!answer.timedOut) && (answer.status === 0))
    return 'made';
  if ((!answer.timedOut) && (image !== undefined)
    && isStoredImageRefusal({ answer, imageName: image.name, })) {
    /**
     Masked reason the stored image was refused.
     */
    const reason = gcloudFailureText({
      answer,
      project: project.id,
    },);
    rl?.info(`the stored dev-tools image ${image.name} was refused (${reason}); creating the boot disk from the plain Ubuntu family instead`,);
    onStoredImageRefused?.();
    answer = await ask(undefined, GCLOUD_RUN_COMMIT_DISK_SIZE_GB,);
    if ((!answer.timedOut) && (answer.status === 0))
      return 'made';
  }
  if ((!answer.timedOut) && isZoneCapacityRefusal(answer,))
    return 'no-room-in-zone';
  if ((!answer.timedOut)
    && isQuotaExceededRefusal(answer,)
    && (optionQuotaRefusalOf(answer,) !== NO_OPTION_QUOTA_REFUSAL))
    return 'no-room-in-region';
  throw new GcloudRunCommitFailureError({
    kind: 'outage',
    message: `creating the candidate boot disk ${templateDiskName} in ${attempt.zone} failed: ${
      gcloudFailureText({
        answer,
        project: project.id,
      },)
    }`,
  },);
}

//endregion Candidate disk
