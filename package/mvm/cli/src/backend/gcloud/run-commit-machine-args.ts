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
  GcloudCreateOption,
  GcloudProvisioningModel,
} from './create-size.ts';
import { gcloudOneCommandDeleteAfter, } from './one-command-end.ts';
import { runCommitMachineLabels, } from './run-commit-disk-owner.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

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

 @param autoDeleteBootDisk - whether Google Cloud deletes the boot disk with the machine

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
  autoDeleteBootDisk = false,
  deleteAfter,
  diskName,
  labels,
  model,
  projectArgs,
  publicKey,
  route,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly autoDeleteBootDisk?: boolean;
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
    `--disk=name=${diskName},boot=yes,auto-delete=${autoDeleteBootDisk ? 'yes' : 'no'}`,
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

//region One option's instance

/**
 Full words of one Google Cloud `run-commit` option's `gcloud compute
 instances create` command, with the run's labels and the one command end.

 @param diskName - boot disk name the machine attaches

 @param option - priced option the command tries

 @param request - machine request

 @param setup - resolved project, plan and route

 @returns the words after `gcloud`

 @example
 ```ts
 const args = runCommitOptionInstanceCreateArgs({ diskName: 'mvm-wt-a', option, request, setup });
 ```
 */
export function runCommitOptionInstanceCreateArgs({
  diskName,
  option,
  request,
  setup,
}: {
  readonly diskName: string;
  readonly option: GcloudCreateOption;
  readonly request: RunCommitCreateRequest;
  readonly setup: Pick<GcloudRunCommitSetup, 'fullName' | 'hostMark' | 'project' | 'publicKey' | 'route'>;
},): readonly string[] {
  return [
    'compute',
    'instances',
    'create',
    setup.fullName,
    ...runCommitInstanceArgs({
      attempt: option.attempt,
      autoDeleteBootDisk: request.keepNoDisk === true,
      deleteAfter: gcloudOneCommandDeleteAfter(),
      diskName,
      labels: runCommitMachineLabels({
        ...(request.commandUser === undefined ? {} : { commandUser: request.commandUser, }),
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
  ];
}

//endregion One option's instance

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

/**
 Whether one failed create refused its boot disk as a resource that cannot be
 found, naming that same disk.

 Compute Engine answers the HTTP 400 `Invalid value for field
 'resource.disks[0].source' ... The referenced disk resource cannot be found`
 for a boot disk deleted after the listing and before the instance create, as
 recorded in the 2026-12-26 incident.

 @param answer - what the create command answered

 @param diskName - name of the kept template disk the create attached

 @returns whether the refusal names this disk as the missing boot disk

 @example
 ```ts
 isMissingTemplateDiskRefusal({ answer, diskName: 'mvm-wt-0123456789ab' }); // true for that disk's not-found answer
 ```
 */
export function isMissingTemplateDiskRefusal({
  answer,
  diskName,
}: {
  readonly answer: GcloudAnswer;
  readonly diskName: string;
},): boolean {
  if (answer.timedOut || (answer.status === undefined)
    || (answer.status === 0))
    return false;
  /**
   Lower-cased words of both streams, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('resource.disks[0].source',)
    && text.includes('referenced disk resource cannot be found',)
    && text.includes(diskName.toLowerCase(),);
}

//endregion Refusals
