/**
 The libvirt definition each template bake writes for the machine that bakes it.

 A bake's machine is not the guest a person asked for: no `--network` word reaches it,
 because the option is `create`'s and `run`'s and a bake is entered from the image's own
 spec. So each definition below is built with the arguments the bake has and no network
 mode at all, and each therefore takes the user-mode device.

 Kept beside the bakes and built here rather than inside each of them, so a test of what
 a bake defines can read the definition without starting a machine:
 `src/a-bake-takes-the-user-mode-device.unit.test.ts`.

 @module
 */

import { domainXml, } from './domain-xml.ts';
import { TEMPLATE_VM_NAME, } from './template-shared.ts';

//region The Linux bake

/**
 The definition the Linux bake starts its install machine with: the disk it boots from and
 the cloud-init seed whose user-data installs the guest agent.

 The guest agent is installed by cloud-init from inside the guest, so this machine needs
 the user-mode device to reach a package mirror, which is one reason a bake names no mode.

 @param diskPath - overlay disk the bake installs onto

 @param seedIsoPath - cloud-init seed to attach, absent when the image needs none

 @returns complete libvirt domain XML for the install machine

 @example
 ```ts
 const xml = linuxTemplateDefinition({ diskPath: '/vms/template-setup/disk.qcow2' });
 ```
 */
export function linuxTemplateDefinition({
  diskPath,
  seedIsoPath,
}: {
  readonly diskPath: string;
  readonly seedIsoPath?: string;
},): string {
  return domainXml({
    diskPath,
    name: TEMPLATE_VM_NAME,
    ...((seedIsoPath === undefined) ? {} : { seedIsoPath, }),
  },);
}

//endregion The Linux bake

//region The two Windows bakes

/**
 The definition the Windows bake installs from: an empty disk on the SATA bus, booting from
 the three CDROMs the unattended install reads.

 The answer file and the virtio-win drivers arrive on the second and third CDROMs, so the
 install itself reads nothing over the network; the bake still names no mode, because no
 word reaches a bake at all.

 @param autounattendIsoPath - ISO carrying `Autounattend.xml`, consumed by Windows Setup

 @param diskPath - empty disk the install writes Windows onto

 @param virtioWinIsoPath - virtio-win drivers ISO, loaded by Windows Setup

 @param windowsIsoPath - Windows evaluation ISO the machine boots from

 @returns complete libvirt domain XML for the install machine

 @example
 ```ts
 const xml = windowsInstallTemplateDefinition({
   autounattendIsoPath: '/vms/template-setup/autounattend.iso',
   diskPath: '/vms/template-setup/disk.qcow2',
   virtioWinIsoPath: '/images/virtio-win.iso',
   windowsIsoPath: '/images/windows.iso',
 });
 ```
 */
export function windowsInstallTemplateDefinition({
  autounattendIsoPath,
  diskPath,
  virtioWinIsoPath,
  windowsIsoPath,
}: {
  readonly autounattendIsoPath: string;
  readonly diskPath: string;
  readonly virtioWinIsoPath: string;
  readonly windowsIsoPath: string;
},): string {
  return domainXml({
    bootDev: 'cdrom',
    cdroms: [
      { path: windowsIsoPath, },
      { path: autounattendIsoPath, },
      { path: virtioWinIsoPath, },
    ],
    diskBus: 'sata',
    diskPath,
    name: TEMPLATE_VM_NAME,
    osFamily: 'windows',
  },);
}

/**
 The definition the Windows bake's second pass boots: the installed disk on the VirtIO bus,
 with no CDROM attached, so the bake proves the guest starts on the drivers it installed.

 @param diskPath - disk the install wrote Windows onto

 @returns complete libvirt domain XML for the verification machine

 @example
 ```ts
 const xml = windowsVirtioVerifyTemplateDefinition({ diskPath: '/vms/template-setup/disk.qcow2' });
 ```
 */
export function windowsVirtioVerifyTemplateDefinition({
  diskPath,
}: {
  readonly diskPath: string;
},): string {
  return domainXml({
    diskPath,
    name: TEMPLATE_VM_NAME,
    osFamily: 'windows',
  },);
}

//endregion The two Windows bakes
