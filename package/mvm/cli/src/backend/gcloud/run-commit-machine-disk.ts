/**
 Creating the candidate Ubuntu boot disk of one Google Cloud `run-commit`
 create.

 @module
 */

import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import type { GcloudCreateOption, } from './create-size.ts';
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
export type GcloudCandidateDiskAnswer =
  | 'made'
  | 'no-room-in-region'
  | 'no-room-in-zone';

/**
 Creates the candidate Ubuntu boot disk in one zone when no disk exists there.
 Nothing stops this command early: an interrupted run waits for its answer, so
 it knows what to remove.

 @param attempt - zone and machine type the disk will boot

 @param project - project the commands run in

 @param labels - labels the disk carries from its creation

 @param templateDiskName - disk name the template keeps

 @returns `no-room-in-zone` when the zone has none free and `no-room-in-region`
 when the region's disk quota is full, so another place can be asked

 @throws {@link GcloudRunCommitFailureError} when the disk create fails for another reason

 @example
 ```ts
 const disk = await createCandidateDisk({ attempt, labels, project, templateDiskName });
 ```
 */
export async function createCandidateDisk({
  attempt,
  labels,
  project,
  templateDiskName,
}: {
  readonly attempt: GcloudCreateOption['attempt'];
  readonly labels: string;
  readonly project: GcloudRunCommitSetup['project'];
  readonly templateDiskName: string;
},): Promise<GcloudCandidateDiskAnswer> {
  /**
   What `gcloud compute disks create` answered.
   */
  const answer = await runGcloudOutOfSignalReach(async function createDisk() {
    return await runGcloud({
      args: runCommitDiskCreateArgs({
        attempt,
        diskName: templateDiskName,
        labels,
        projectArgs: project.projectArgs,
      },),
      deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    },);
  },);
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
