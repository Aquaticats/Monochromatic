/**
 The `gcloud` argument vectors one dev-tools image bake uses: the small spot
 machine started from the plain Ubuntu family, the image made from its stopped
 boot disk, and the machine's stop.

 The bake machine is as small as the plain family allows for the recipe's
 packages: an `e2-medium` (2 vCPUs, 4 GiB) on spot with the delete termination
 action, a balanced Persistent Disk boot disk of the size a create asks for,
 and the same network route and credential-less metadata as every other mvm
 machine.

 @module
 */

import {
  bootDiskTypeForMachineType,
  GCLOUD_BOOT_DISK_SIZE_GB,
} from './config.ts';
import {
  gcloudImageArgs,
  gcloudLabelsOf,
  gcloudMetadataArg,
  gcloudNetworkArgs,
  gcloudProvisioningArgs,
} from './create-arguments.ts';
import type { GcloudProject, } from './runner.ts';

//region Constants

/**
 Machine type the small bake machine runs: an `e2-medium` with 2 vCPUs and 4
 GiB, the smallest predefined E2 type with room for the recipe's package
 installations.
 */
export const BAKE_MACHINE_TYPE: string = 'e2-medium';

/**
 Label list the bake machine and its boot disk carry.
 */
const BAKE_MACHINE_LABELS: string = gcloudLabelsOf('bake',);

//endregion Constants

//region Arguments

/**
 Arguments of `gcloud compute instances create` for one bake machine.

 @param fullName - full bake machine name under mvm's prefix

 @param project - project the command runs in

 @param publicKey - trimmed host public key line the guest accepts

 @param route - network route the backend uses

 @param zone - zone the bake machine stands in

 @returns the words after `gcloud`

 @example
 ```ts
 const args = bakeInstanceCreateArgs({ fullName: 'mvm-bake-01234567-1767000000000', project, publicKey, route: 'iap-nat', zone: 'us-central1-a' });
 ```
 */
export function bakeInstanceCreateArgs({
  fullName,
  project,
  publicKey,
  route,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly route: 'external-ip' | 'iap-nat';
  readonly zone: string;
},): readonly string[] {
  return [
    'compute',
    'instances',
    'create',
    fullName,
    `--machine-type=${BAKE_MACHINE_TYPE}`,
    ...gcloudImageArgs(),
    `--boot-disk-size=${String(GCLOUD_BOOT_DISK_SIZE_GB,)}GB`,
    `--boot-disk-type=${bootDiskTypeForMachineType(BAKE_MACHINE_TYPE,)}`,
    '--no-service-account',
    '--no-scopes',
    ...gcloudNetworkArgs(route,),
    `--labels=${BAKE_MACHINE_LABELS}`,
    gcloudMetadataArg({ publicKey, }),
    ...gcloudProvisioningArgs('SPOT',),
    `--zone=${zone}`,
    ...project.projectArgs,
  ];
}

/**
 Arguments of `gcloud compute instances stop` for one bake machine.

 @param fullName - full bake machine name

 @param project - project the command runs in

 @param zone - zone the machine stands in

 @returns the words after `gcloud`

 @example
 ```ts
 const args = bakeInstanceStopArgs({ fullName: 'mvm-bake-01234567-1767000000000', project, zone: 'us-central1-a' });
 ```
 */
export function bakeInstanceStopArgs({
  fullName,
  project,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zone: string;
},): readonly string[] {
  return [
    'compute',
    'instances',
    'stop',
    fullName,
    `--zone=${zone}`,
    '--quiet',
    ...project.projectArgs,
  ];
}

/**
 Arguments of `gcloud compute images create` for one dev-tools image from the
 bake machine's stopped boot disk.

 @param imageName - image name to create

 @param labels - comma-separated image labels carrying mvm's label, time and digest

 @param project - project the command runs in

 @param sourceDiskName - boot disk name, which is the bake machine's full name

 @param zone - zone the source disk stands in

 @returns the words after `gcloud`

 @example
 ```ts
 const args = bakeImageCreateArgs({ imageName, labels, project, sourceDiskName: fullName, zone });
 ```
 */
export function bakeImageCreateArgs({
  imageName,
  labels,
  project,
  sourceDiskName,
  zone,
}: {
  readonly imageName: string;
  readonly labels: string;
  readonly project: GcloudProject;
  readonly sourceDiskName: string;
  readonly zone: string;
},): readonly string[] {
  return [
    'compute',
    'images',
    'create',
    imageName,
    `--source-disk=${sourceDiskName}`,
    `--source-disk-zone=${zone}`,
    `--labels=${labels}`,
    '--description=mvm dev-tools image baked from the plain Ubuntu family',
    ...project.projectArgs,
  ];
}

//endregion Arguments
