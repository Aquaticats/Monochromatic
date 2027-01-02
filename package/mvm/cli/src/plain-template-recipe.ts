/**
 The digest of how a plain image is baked into its template: the guest setup a
 Linux template receives from cloud-init, or the unattended answer file and
 installer digests a Windows template is installed with.

 A plain template is renewed when this digest or its base image changed, so an
 edit to the guest setup reaches the cached template on the next update that
 renews only what changed.

 @module
 */

import { createHash, } from 'node:crypto';

import { generateAutounattend, } from './autounattend.ts';
import {
  DEFAULT_DISK_SIZE,
  WINDOWS_DISK_SIZE,
} from './config.ts';
import { templateUserData, } from './cloud-init.ts';
import {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalScript,
} from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import {
  type FixedImageSpec,
  type LinuxImageSpec,
  VIRTIO_WIN_DIGEST,
} from './registry.ts';
import { TEMPLATE_GUEST_HOSTNAME, } from './template-bake-machine.ts';

/**
 Plain Linux template recipe: the cloud-init user-data and the machine-traces
 script every bake writes into its guest, with the disk size and hostname.

 @param spec - plain Linux image

 @returns digest of the way the template is baked

 @example
 ```ts
 const digest = plainTemplateBakeRecipeDigest(IMAGES.fedora);
 ```
 */
function linuxPlainRecipeDigest(spec: LinuxImageSpec,): string {
  /**
   Script every Linux bake runs before shutdown to remove machine traces.
   */
  const machineTraces = machineTracesRemovalScript(spec,);
  /**
   Cloud-init user-data describing the guest and its packages.
   */
  const userData = templateUserData({
    guest: spec,
    machineTraces: {
      script: machineTraces,
      scriptPath: DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
    },
    name: TEMPLATE_GUEST_HOSTNAME,
  },);
  return createHash('sha256',)
    .update(JSON.stringify({
      diskSize: DEFAULT_DISK_SIZE,
      machineTraces,
      osFamily: spec.osFamily,
      userData,
    },),)
    .digest('hex',);
}

/**
 Plain Windows template recipe: the unattended answer file, the disk size, the
 image's edition settings and the VirtIO driver ISO digest.

 @param spec - plain Windows image

 @returns digest of the way the template is baked

 @example
 ```ts
 const digest = plainTemplateBakeRecipeDigest(WINDOWS_PLAIN_IMAGES['windows-plain']);
 ```
 */
function windowsPlainRecipeDigest(spec: FixedImageSpec,): string {
  /**
   Answer file Windows Setup reads during the unattended installation.
   */
  const answerFile = generateAutounattend({
    desktopExperience: (spec.osFamily === 'windows') && (spec.desktopExperience === true),
    hostname: TEMPLATE_GUEST_HOSTNAME,
    imageIndex: (spec.osFamily === 'windows') ? spec.imageIndex : 0,
  },);
  return createHash('sha256',)
    .update(JSON.stringify({
      answerFile,
      defaultUser: (spec.osFamily === 'windows') ? spec.defaultUser : '',
      diskSize: ((spec.osFamily === 'windows') && (spec.diskSize !== undefined))
        ? spec.diskSize
        : WINDOWS_DISK_SIZE,
      osFamily: spec.osFamily,
      shell: (spec.osFamily === 'windows') ? spec.shell : '',
      virtioWinDigest: VIRTIO_WIN_DIGEST,
    },),)
    .digest('hex',);
}

/**
 Digest of the way a plain image is baked into its template.

 @param spec - plain image specification, Linux or Windows

 @returns lower-case hexadecimal SHA-256 digest of the bake recipe

 @example
 ```ts
 const digest = plainTemplateBakeRecipeDigest(IMAGES.alpine);
 ```
 */
export function plainTemplateBakeRecipeDigest(spec: FixedImageSpec,): string {
  if (spec.osFamily === 'windows')
    return windowsPlainRecipeDigest(spec,);
  return linuxPlainRecipeDigest(spec,);
}
