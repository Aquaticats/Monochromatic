/**
 The argument vectors of one Google Cloud `run-commit` create: a candidate boot
 disk created from the Ubuntu image and an instance that attaches a disk as its
 boot disk without auto-deleting it.

 @module
 */

import {
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  type GcloudNetworkRoute,
} from './config.ts';
import {
  gcloudBoundedProvisioningArgs,
  gcloudImageArgs,
  gcloudMachineTypeArgs,
  gcloudMaintenanceArgs,
  gcloudMetadataArg,
  gcloudNetworkArgs,
} from './create-arguments.ts';
import type {
  GcloudCreateAttempt,
  GcloudProvisioningModel,
} from './create-size.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Arguments

/**
 Arguments of `gcloud compute disks create` for a new candidate boot disk.

 @param attempt - zone and machine type the disk will boot

 @param diskName - full disk name

 @param labels - comma-separated labels the disk carries

 @param image - stored image the disk boots, or absent for the plain Ubuntu family

 @param imageProject - project holding {@link image}, when one is named

 @param projectArgs - `--project=` argument when the caller named the project

 @param sizeGb - boot disk size in gibibytes

 @returns the words after `gcloud compute disks create`

 @example
 ```ts
 const args = runCommitDiskCreateArgs({ attempt, diskName: 'mvm-wt-0123456789ab', labels: 'mvm=true', projectArgs: [] });
 ```
 */
export function runCommitDiskCreateArgs({
  attempt,
  diskName,
  image,
  imageProject,
  labels,
  projectArgs,
  sizeGb = GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly diskName: string;
  readonly image?: string;
  readonly imageProject?: string;
  readonly labels: string;
  readonly projectArgs: readonly string[];
  readonly sizeGb?: number;
},): readonly string[] {
  return [
    'compute',
    'disks',
    'create',
    diskName,
    `--zone=${attempt.zone}`,
    ...gcloudImageArgs({
      ...((image === undefined) ? {} : { image, }),
      ...((imageProject === undefined) ? {} : { imageProject, }),
    },),
    `--size=${String(sizeGb,)}GB`,
    `--type=${attempt.bootDiskType}`,
    `--labels=${labels}`,
    ...projectArgs,
  ];
}

/**
 Arguments of `gcloud compute instances create` that attach an existing disk as
 the boot disk, kept when the instance is deleted, also when Google Cloud
 deletes it at its end.

 @param deleteAfter - how long Google Cloud lets the machine run before deleting it

 @param attempt - zone and machine type of this attempt

 @param diskName - name of the disk attached as boot

 @param labels - comma-separated labels the instance carries

 @param model - provisioning model being asked for

 @param projectArgs - `--project=` argument when the caller named the project

 @param publicKey - trimmed host public key line

 @param route - network route the backend uses

 @returns the words after `gcloud compute instances create <fullName>`

 @example
 ```ts
 const args = runCommitInstanceArgs({ attempt, deleteAfter: '24h', diskName, labels: 'mvm=true', model: 'SPOT', projectArgs: [], publicKey, route: 'iap-nat' });
 ```
 */
export function runCommitInstanceArgs({
  attempt,
  deleteAfter,
  diskName,
  labels,
  model,
  projectArgs,
  publicKey,
  route,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly deleteAfter: string;
  readonly diskName: string;
  readonly labels: string;
  readonly model: GcloudProvisioningModel;
  readonly projectArgs: readonly string[];
  readonly publicKey: string;
  readonly route: GcloudNetworkRoute;
},): readonly string[] {
  return [
    ...gcloudMachineTypeArgs(attempt,),
    `--disk=name=${diskName},boot=yes,auto-delete=no`,
    '--no-service-account',
    '--no-scopes',
    ...gcloudNetworkArgs(route,),
    `--labels=${labels}`,
    gcloudMetadataArg({ publicKey, },),
    ...gcloudBoundedProvisioningArgs({
      deleteAfter,
      model,
    },),
    ...gcloudMaintenanceArgs({
      attempt,
      model,
    },),
    `--zone=${attempt.zone}`,
    ...projectArgs,
  ];
}

//endregion Arguments

//region Refusals

/**
 Whether one failed attach refused because another machine already holds the
 template disk, which Compute Engine answers by its single-writer disk
 attachment.

 @param answer - what the create command answered

 @returns whether the refusal names a disk already attached to another instance

 @example
 ```ts
 isBusyTemplateRefusal({ status: 1, stderr: 'The disk resource is already attached to another instance', stdout: '', timedOut: false }); // true
 ```
 */
export function isBusyTemplateRefusal(answer: GcloudAnswer,): boolean {
  /**
   Lower-cased words of both streams.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('already attached',)
    || text.includes('attached to another instance',)
    || text.includes('resource_in_use_by_another_resource',)
    || text.includes('resource in use by another resource',);
}

//endregion Refusals
