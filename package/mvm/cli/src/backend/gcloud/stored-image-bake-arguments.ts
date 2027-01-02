/**
 The `gcloud` argument vectors one dev-tools image bake uses: the small spot
 machine started from the plain Ubuntu family, and the image made from its boot
 disk once the guest has halted.

 The bake machine is the cheapest type at the measured optimum: an
 `n4-highcpu-2` (2 vCPUs, 4 GiB) on spot with the delete termination action,
 a boot disk of the size a create asks for, and the same network route and
 credential-less metadata as every other mvm machine.

 What size costs least over a whole bake, measured on 2027-01-02, is recorded
 in `doc/what-a-baked-dev-tools-image-in-google-cloud-is.md`, section "The bake
 machine's measured size".

 @module
 */

import {
  CACHYOS_DISK_SIZE_GB,
  CACHYOS_GUEST_OS_FEATURES,
} from './cachyos-image-disk.ts';
import {
  GCLOUD_CACHYOS_ACCOUNT_LABEL,
  GCLOUD_CACHYOS_GUEST_ACCOUNT,
} from './cachyos-guest.ts';
import {
  bootDiskTypeForMachineType,
  GCLOUD_BOOT_DISK_SIZE_GB,
  type GcloudNetworkRoute,
} from './config.ts';
import {
  gcloudImageArgs,
  gcloudLabelsOf,
  gcloudMetadataArg,
  gcloudNetworkArgs,
  gcloudProvisioningArgs,
} from './create-arguments.ts';
import type { GcloudProject, } from './runner.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';

//region Constants

/**
 Machine type the small bake machine runs: an `n4-highcpu-2` with 2 vCPUs and 4
 GiB, the cheapest suitable type at the size whose whole bake cost least:
 measured on 2027-01-02 at 0.013372 USD per hour spot, 0.1828 and 0.1976 cents
 for the recipe against 0.2593 and 0.2756 cents at 4 vCPUs, 0.4442 and 0.4606 at
 8, and 0.7934 and 0.8410 at 16; the numbers are in
 `doc/what-a-baked-dev-tools-image-in-google-cloud-is.md`, section "The bake
 machine's measured size".
 */
export const BAKE_MACHINE_TYPE: string = 'n4-highcpu-2';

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

 @param cachyosImage - stored plain CachyOS image the machine starts from, for
 the CachyOS dev-tools bake; absent for the Ubuntu one, which starts the plain
 family. The CachyOS machine's boot disk is the size of that image, which is the
 smallest the baked image can then ask of a create

 @returns the words after `gcloud`

 @example
 ```ts
 const args = bakeInstanceCreateArgs({ fullName: 'mvm-bake-01234567-1767000000000', project, publicKey, route: 'iap-nat', zone: 'us-central1-a' });
 ```
 */
export function bakeInstanceCreateArgs({
  cachyosImage,
  fullName,
  project,
  publicKey,
  route,
  zone,
}: {
  readonly cachyosImage?: string;
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly route: GcloudNetworkRoute;
  readonly zone: string;
},): readonly string[] {
  return [
    'compute',
    'instances',
    'create',
    fullName,
    `--machine-type=${BAKE_MACHINE_TYPE}`,
    ...gcloudImageArgs((cachyosImage === undefined)
      ? {}
      : {
        image: cachyosImage,
        imageProject: project.id,
      },),
    `--boot-disk-size=${
      String((cachyosImage === undefined) ? GCLOUD_BOOT_DISK_SIZE_GB : CACHYOS_DISK_SIZE_GB,)
    }GB`,
    `--boot-disk-type=${bootDiskTypeForMachineType(BAKE_MACHINE_TYPE,)}`,
    '--no-service-account',
    '--no-scopes',
    ...gcloudNetworkArgs(route,),
    // The account label is what every later command logs in by.
    `--labels=${BAKE_MACHINE_LABELS}${(cachyosImage === undefined) ? '' : `,${GCLOUD_CACHYOS_ACCOUNT_LABEL}`}`,
    gcloudMetadataArg({
      ...((cachyosImage === undefined) ? {} : { account: GCLOUD_CACHYOS_GUEST_ACCOUNT, }),
      publicKey,
    },),
    ...gcloudProvisioningArgs('SPOT',),
    `--zone=${zone}`,
    ...project.projectArgs,
  ];
}

/**
 Arguments of `gcloud compute images create` for one dev-tools image from the
 boot disk of the bake machine, whose guest has halted and which Compute Engine
 still counts as running.

 @param imageName - image name to create

 @param labels - comma-separated image labels carrying mvm's label, time and digest

 @param project - project the command runs in

 @param sourceDiskName - boot disk name, which is the bake machine's full name

 @param zone - zone the source disk stands in

 @param system - system on the disk, Ubuntu when omitted. A CachyOS image
 names the features the plain one names, so a machine series that needs gVNIC
 takes it too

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
  system = 'ubuntu',
  zone,
}: {
  readonly imageName: string;
  readonly labels: string;
  readonly project: GcloudProject;
  readonly sourceDiskName: string;
  readonly system?: DevToolsSystem;
  readonly zone: string;
},): readonly string[] {
  return [
    'compute',
    'images',
    'create',
    imageName,
    `--source-disk=${sourceDiskName}`,
    `--source-disk-zone=${zone}`,
    // Compute Engine refuses a disk of a running machine without this, and a halted guest leaves its machine running.
    '--force',
    `--labels=${labels}`,
    ...((system === 'cachyos')
      ? [
        `--guest-os-features=${CACHYOS_GUEST_OS_FEATURES}`,
        '--architecture=X86_64',
        '--description=mvm dev-tools image baked from plain CachyOS Server Edition',
      ]
      : ['--description=mvm dev-tools image baked from the plain Ubuntu family',]),
    ...project.projectArgs,
  ];
}

//endregion Arguments
