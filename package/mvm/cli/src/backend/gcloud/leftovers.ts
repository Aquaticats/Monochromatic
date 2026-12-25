/**
 Leftover folders and kept `run-commit` template disks reported by the Google
 Cloud backend without removing anything.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  iapNatPairLeftover,
  machineFolderLeftover,
  runCommitTemplateLeftover,
  storedImageLeftover,
} from '../../leftover-removal.ts';
import { cloudLeftoverNames, } from '../cloud-machine-folder.ts';
import type { Leftover, } from '../types.ts';
import { listGcloudMachines, } from './machine-presence.ts';
import {
  isMvmNetworkDeviceName,
  listGcloudRouters,
} from './router-and-nat-records.ts';
import { listRunCommitTemplateDisks, } from './run-commit-templates.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import {
  keptDiskAgeWords,
  reportBackgroundRemovalFailures,
} from './run-commit-kept-disk-expiry.ts';
import { resolveGcloudProject, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';
import {
  isStoredCloudImageExpired,
  storedImageAgeWords,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import { listGcloudStoredImages, } from './stored-image-store.ts';
import { storedImageKindWords, } from './cachyos-image-labels.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

/**
 The unprefixed name of one Google Cloud machine whose full name carries mvm's
 prefix.

 @param machine - machine read from Google Cloud's listing

 @returns the name without the mvm- prefix

 @example
 ```ts
 unprefixedLeftoverName(machine); // 'dev-01'
 ```
 */
function unprefixedLeftoverName(machine: GcloudMachine,): string {
  return machine.fullName
    .startsWith(VM_PREFIX,)
    ? machine.fullName
      .slice(VM_PREFIX.length,)
    : machine.fullName;
}

//endregion Helpers

//region Listing

/**
 Names the folders under this host's `vms` directory that no Google Cloud machine
 is behind, and the kept `run-commit` template disks, removing nothing.

 @returns the folder names and template disk lines, in listing order

 @example
 ```ts
 const leftovers = await gcloudLeftovers();
 ```
 */
export async function gcloudLeftovers(): Promise<readonly Leftover[]> {
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for machines.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   One line for background kept-disk removals that failed since the last report.
   */
  reportBackgroundRemovalFailures({ rl: l, },);
  /**
   Folders this host kept under names no machine still carries.
   */
  const folders = await cloudLeftoverNames({
    machines: (await listGcloudMachines({
      project,
      zones,
    },)).map(unprefixedLeftoverName,),
  },);
  /**
   Time this listing ages kept disks and stored images at.
   */
  const nowMs = Date.now();
  /**
   Kept `run-commit` template disks, named with their zone, label and age.
   */
  const templates = (await listRunCommitTemplateDisks({
    project,
    zones,
  },)).map(function templateEntry(disk,) {
    /**
     Template label name the removing command takes.
     */
    const templateName = disk.labels[RUN_COMMIT_TEMPLATE_LABEL] ?? '';
    return runCommitTemplateLeftover({
      backend: 'gcloud',
      display: `run-commit template disk ${disk.name} in ${disk.zone} (${RUN_COMMIT_TEMPLATE_LABEL}=${templateName}, ${keptDiskAgeWords({
        disk,
        nowMs,
      },)})`,
      name: templateName,
    },);
  },);
  /**
   Kept Cloud Router and Cloud NAT pairs mvm made, set apart from leftovers
   because they stand on purpose.
   */
  const networks = (await listGcloudRouters({ project, },))
    .filter(function isMvmRouter(router,) {
      return isMvmNetworkDeviceName(router.name,);
    },)
    .map(function networkEntry(router,) {
      /**
       NAT names on this router.
       */
      const natNames = router.nats
        .map(function natNameOf(nat,) {
          return nat.name;
        },);
      return iapNatPairLeftover({
        backend: 'gcloud',
        display: `kept on purpose: Cloud Router ${router.name} in ${router.region} with ${
          (natNames.length === 0) ? 'no Cloud NAT' : `Cloud NAT ${natNames.join(', ',)}`
        } for the IAP route`,
        name: router.name,
      },);
    },);
  /**
   Stored dev-tools images, split by age and all left in place: `leftovers`
   removes nothing, and the next create or `update` takes the expired ones.
   */
  const storedImages = storedImagesAt({
    images: await listGcloudStoredImages({ project, },),
    nowMs,
  },);
  return [
    ...folders.map(function folderEntry(name,) {
      return machineFolderLeftover({
        backend: 'gcloud',
        name,
      },);
    },),
    ...templates,
    ...[
      ...storedImages.fresh,
      ...storedImages.expired,
    ].map(function storedImageEntry(image,) {
      return storedImageLeftover({
        backend: 'gcloud',
        display: `stored ${storedImageKindWords(image,)} image ${image.name} (digest ${image.digest}, ${storedImageAgeWords({
          image,
          nowMs,
        },)}${
          isStoredCloudImageExpired({
              image,
              nowMs,
            },)
            ? ', expired: the next create or `mvm update` removes it'
            : ''
        })`,
        name: image.name,
      },);
    },),
    ...networks,
  ];
}

//endregion Listing
