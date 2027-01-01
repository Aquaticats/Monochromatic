/**
 Creating the candidate Ubuntu boot disk of one Google Cloud `run-commit`
 create, from the stored dev-tools image when one is chosen and the plain
 Ubuntu family when none is or the image is refused.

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
  type GcloudAnswer,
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
 it knows what to remove. A refused stored image falls back to the plain Ubuntu
 family once, with one line saying why, at the plain disk size.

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
  fallbackSizeGb,
  image,
  labels,
  onStoredImageRefused,
  project,
  rl,
  sizeGb,
  templateDiskName,
}: {
  readonly attempt: GcloudCreateOption['attempt'];
  readonly fallbackSizeGb?: number;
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

   @param diskImage - stored image the disk boots, absent for the plain family

   @param diskSizeGb - boot disk size in gibibytes, defaulting to the plain run-commit disk

   @returns what the create command answered
   */
  async function ask({
    diskImage,
    diskSizeGb = GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  }: {
    readonly diskImage?: {
      readonly name: string;
      readonly project: string;
    };
    readonly diskSizeGb?: number;
  },): Promise<GcloudAnswer> {
    return await runGcloudOutOfSignalReach(async function createDisk() {
      return await runGcloud({
        args: runCommitDiskCreateArgs({
          attempt,
          diskName: templateDiskName,
          ...((diskImage === undefined) ? {} : {
            image: diskImage.name,
            imageProject: diskImage.project,
          }),
          labels,
          projectArgs: project.projectArgs,
          sizeGb: diskSizeGb,
        },),
        deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
      },);
    },);
  }
  /**
   Answer of the first candidate disk create.
   */
  const first = await ask({
    ...((image === undefined) ? {} : { diskImage: image, }),
    diskSizeGb: sizeGb ?? GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  },);
  if ((!first.timedOut) && (first.status === 0))
    return 'made';
  /**
   Answer the failure checks read: the first answer, or the plain-family retry.
   */
  const answer = await (async function plainFallbackAfterRefusedImage(): Promise<GcloudAnswer> {
    if (first.timedOut || (image === undefined)
      || (!isStoredImageRefusal({
        answer: first,
        imageName: image.name,
      })))
      return first;
    /**
     Masked reason the stored image was refused.
     */
    const reason = gcloudFailureText({
      answer: first,
      project: project.id,
    },);
    rl?.info(`the stored dev-tools image ${image.name} was refused (${reason}); creating the boot disk from the plain Ubuntu family instead`,);
    onStoredImageRefused?.();
    /**
     Plain disk size to fall back to, or the default when neither named one.
     */
    const plainSize = fallbackSizeGb ?? sizeGb;
    return await ask({
      diskSizeGb: plainSize ?? GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
    },);
  })();
  if ((!answer.timedOut) && (answer.status === 0))
    return 'made';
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
