/**
 Removing the resources one Google Cloud dev-tools image bake made: the image on
 a failed or interrupted bake, and the temporary machine and its boot disk on
 every bake.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { storedImageBakeRemovals, } from '../stored-cloud-images/index.ts';
import {
  GCLOUD_CREATE_TIMEOUT_MS,
} from './create-limits.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { maskGcloudText, } from './masking.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import type { GcloudProject, } from './runner.ts';
import { deleteGcloudStoredImage, } from './stored-image-store.ts';

//region Boot disk

/**
 Deletes the bake machine's boot disk, ignoring a disk Google Cloud no longer
 holds.

 @param diskName - boot disk name, which is the bake machine's full name

 @param project - project the commands run in

 @param rl - logger the removal reports through

 @param zone - zone the disk stands in

 @throws Error when the delete fails for another reason

 @example
 ```ts
 await deleteBakeDisk({ diskName: fullName, project, rl, zone });
 ```
 */
export async function deleteBakeDisk({
  diskName,
  project,
  rl,
  zone,
}: {
  readonly diskName: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zone: string;
},): Promise<void> {
  /**
   What `gcloud compute disks delete` answered.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'disks',
      'delete',
      diskName,
      `--zone=${zone}`,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'disks',
      name: diskName,
      zone,
    },
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    project,
    what: `deleting Google Cloud disk ${diskName} in ${zone}`,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  /**
   Masked command words.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  if (`${answer.stderr}${answer.stdout}`.toLowerCase()
    .includes('not found',)) {
    rl.debug(`the bake disk ${diskName} was already gone`,);
    return;
  }
  throw new Error(`deleting the bake disk ${diskName} in ${zone} failed: ${said}`,);
}

//endregion Boot disk

//region Removal

/**
 Removes what a failed, interrupted or completed bake leaves according to the
 provider-neutral removal rule: the image on a failed or interrupted bake as
 well as the temporary machine and its disk, or the temporary machine and disk
 alone on a completed bake. An image or machine Google Cloud no longer holds
 counts as already removed.

 @param completed - whether the bake finished

 @param fullName - bake machine full name, which is also its boot disk name

 @param imageCreated - whether this bake may have made an image

 @param imageName - image this bake made, or empty text when it made none

 @param machineCreated - whether this bake made, or may have left, a machine

 @param project - project the commands run in

 @param rl - logger the removal reports through

 @param tolerateFailures - whether a failed removal is logged and the next one still tried

 @param zone - zone the machine stands in

 @throws Error when a removal fails and failures are not tolerated

 @example
 ```ts
 await removeBakeResources({ completed: false, fullName, imageCreated: true, imageName, machineCreated: true, project, rl, tolerateFailures: true, zone });
 ```
 */
export async function removeBakeResources({
  completed,
  fullName,
  imageCreated,
  imageName,
  machineCreated,
  project,
  rl,
  tolerateFailures,
  zone,
}: {
  readonly completed: boolean;
  readonly fullName: string;
  readonly imageCreated: boolean;
  readonly imageName: string;
  readonly machineCreated: boolean;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly tolerateFailures: boolean;
  readonly zone: string;
},): Promise<void> {
  for (const resource of storedImageBakeRemovals({
    completed,
    imageCreated,
    machineCreated,
  },)) {
    try {
      if (resource === 'image') {
        if (imageName !== '') {
          try {
            // oxlint-disable-next-line no-await-in-loop -- one resource removed at a time, image first so a failed bake leaves no image
            await deleteGcloudStoredImage({
              imageName,
              project,
            },);
            rl.info(`removed the failed bake's image ${imageName}`,);
          }
          catch (error: unknown) {
            // An image the failed image-create never made is already gone.
            if (caughtValueText(error,)
              .toLowerCase()
              .includes('not found',)) {
              rl.debug(`the failed bake left no image ${imageName} behind`,);
            }
            else {
              throw error;
            }
          }
        }
      }
      else if (resource === 'machine') {
        /**
         What `gcloud compute instances delete` answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- one resource removed at a time, after the image
        const answer = await deleteGcloudInstance({
          fullName,
          project,
          zone,
        },);
        if (answer.timedOut || (answer.status !== 0)) {
          /**
           Masked command output.
           */
          const said = maskGcloudText({
            project: project.id,
            text: `${answer.stderr}${answer.stdout}`.trim(),
          },);
          if (`${answer.stderr}${answer.stdout}`.toLowerCase()
            .includes('not found',)) {
            rl.debug(`the bake machine ${fullName} was already gone`,);
          }
          else {
            throw new Error(`deleting the bake machine ${fullName} in ${zone} failed: ${said}`,);
          }
        }
      }
      else {
        // oxlint-disable-next-line no-await-in-loop -- the boot disk is removed last
        await deleteBakeDisk({
          diskName: fullName,
          project,
          rl,
          zone,
        },);
      }
    }
    catch (error: unknown) {
      if (!tolerateFailures)
        throw error;
      rl.info(`could not remove one bake resource (${resource}): ${caughtValueText(error,)}`,);
    }
  }
}

//endregion Removal
