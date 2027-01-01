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

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import { REACTOS_MEMORY_MIB, } from './config.ts';
import { domainXml, } from './domain-xml.ts';

//region The Linux bake

/**
 The definition the Linux bake starts its install machine with: the disk it boots from and
 the cloud-init seed whose user-data installs the guest agent.

 The guest agent is installed by cloud-init from inside the guest, so this machine needs
 the user-mode device to reach a package mirror, which is one reason a bake names no mode.

 @param diskPath - overlay disk the bake installs onto

 @param seedIsoPath - cloud-init seed to attach, absent when the image needs none

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the install machine

 @example
 ```ts
 const xml = linuxTemplateDefinition({ diskPath, name: 'template-bake-ubuntu-pid4321-1f2e3d4c' });
 ```
 */
export function linuxTemplateDefinition({
  diskPath,
  seedIsoPath,
  name,
}: {
  readonly diskPath: string;
  readonly seedIsoPath?: string;
  readonly name: string;
},): string {
  return domainXml({
    diskPath,
    name,
    ...((seedIsoPath === undefined) ? {} : { seedIsoPath, }),
  },);
}

//endregion The Linux bake

//region The three Windows bakes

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

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the install machine

 @example
 ```ts
 const xml = windowsInstallTemplateDefinition({
   autounattendIsoPath: '/vms/template-bake-windows-pid4321-1f2e3d4c/autounattend.iso',
   diskPath: '/vms/template-bake-windows-pid4321-1f2e3d4c/disk.qcow2',
   name: 'template-bake-windows-pid4321-1f2e3d4c',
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
  name,
}: {
  readonly autounattendIsoPath: string;
  readonly diskPath: string;
  readonly virtioWinIsoPath: string;
  readonly windowsIsoPath: string;
  readonly name: string;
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
    name,
    osFamily: 'windows',
  },);
}

/**
 The definition the Windows bake binds its storage driver with: the installed disk
 still on the SATA bus beside a throwaway disk on the VirtIO bus, so Windows Plug and
 Play attaches the viostor driver to a real device before the boot disk moves.

 @param bindDiskPath - throwaway disk on the VirtIO bus the guest never uses

 @param diskPath - disk the install wrote Windows onto

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the binding machine

 @example
 ```ts
 const xml = windowsVirtioBindTemplateDefinition({
   bindDiskPath: '/vms/template-bake-windows-pid4321-1f2e3d4c/virtio-bind.qcow2',
   diskPath: '/vms/template-bake-windows-pid4321-1f2e3d4c/disk.qcow2',
   name: 'template-bake-windows-pid4321-1f2e3d4c',
 });
 ```
 */
export function windowsVirtioBindTemplateDefinition({
  bindDiskPath,
  diskPath,
  name,
}: {
  readonly bindDiskPath: string;
  readonly diskPath: string;
  readonly name: string;
},): string {
  return domainXml({
    diskBus: 'sata',
    diskPath,
    extraDisks: [
      {
        diskBus: 'virtio',
        path: bindDiskPath,
      },
    ],
    name,
    osFamily: 'windows',
  },);
}

/**
 The definition the Windows bake's second pass boots: the installed disk on the VirtIO bus,
 with no CDROM attached, so the bake proves the guest starts on the drivers it installed.

 @param diskPath - disk the install wrote Windows onto

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the verification machine

 @example
 ```ts
 const xml = windowsVirtioVerifyTemplateDefinition({ diskPath, name: 'template-bake-windows-pid4321-1f2e3d4c' });
 ```
 */
export function windowsVirtioVerifyTemplateDefinition({
  diskPath,
  name,
}: {
  readonly diskPath: string;
  readonly name: string;
},): string {
  return domainXml({
    diskPath,
    name,
    osFamily: 'windows',
  },);
}

//endregion The three Windows bakes

//region The ReactOS bake

/**
 Memory the ReactOS install machine gets: 2 GiB, the size every install tried on
 2026-12-18 ran with. A guest made from the template gets mvm's own size on a SATA
 disk instead; on an IDE disk, guests of 4 GiB and 8 GiB crashed while starting,
 because ReactOS hands the IDE controller buffers above 4 GiB
 (`doc/troubleshooting/reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md`).
 */
const REACTOS_INSTALL_MEMORY_MIB = 2_048;

/**
 Processors the ReactOS install machine gets: one, as every install tried had;
 ReactOS uses one processor whatever it is given.
 */
const REACTOS_INSTALL_VCPUS = 1;

/**
 Minutes in {@link REACTOS_INSTALL_DEADLINE_MS}.
 */
const REACTOS_INSTALL_DEADLINE_MINUTES = 60;

/**
 Minutes in {@link REACTOS_VERIFY_AGENT_TIMEOUT_MS}.
 */
const REACTOS_VERIFY_AGENT_TIMEOUT_MINUTES = 5;

/**
 Longest a ReactOS install and its shutdown may take while the guest goes on
 writing. A guest that stops writing is given up much sooner
 (`guest-disk-writes.ts`), so this only ends an install that writes without end,
 such as one that restarts over and over. An install of build
 0.4.17-dev-1443-ga9f9b6b took 176.2 seconds on 2026-12-18 while other work ran,
 and an hour is twenty times that.
 */
export const REACTOS_INSTALL_DEADLINE_MS: number = REACTOS_INSTALL_DEADLINE_MINUTES * MS_PER_MINUTE;

/**
 Longest the guest agent of a freshly installed ReactOS may take to answer on its
 first start with a guest's devices: it answered within about a minute and a half
 in every start measured on 2026-12-18, and five minutes is more than three times
 that.
 */
export const REACTOS_VERIFY_AGENT_TIMEOUT_MS: number = REACTOS_VERIFY_AGENT_TIMEOUT_MINUTES * MS_PER_MINUTE;

/**
 The definition the ReactOS bake installs from: an empty IDE disk, the patched
 boot CD and the first-logon CD on the second IDE channel, booting from the disk
 once setup has written it and from the CD before.

 It has no serial port, because a debug build of ReactOS stalls a long time
 sending to a kernel debugger on the first serial port while setup's own boot
 entry is still the default
 (`doc/troubleshooting/reactos-x64-debug-build-waits-for-a-kernel-debugger-on-com1.md`), and no memory balloon, so the first logon meets no device it has no
 answer for yet.

 @param bootIsoPath - the patched boot CD

 @param diskPath - the empty disk ReactOS installs onto

 @param firstLogonIsoPath - the CD the first logon reads

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the install machine

 @example
 ```ts
 const xml = reactosInstallTemplateDefinition({ bootIsoPath, diskPath, firstLogonIsoPath, name: 'template-bake-reactos-pid4321-1f2e3d4c' });
 ```
 */
export function reactosInstallTemplateDefinition({
  bootIsoPath,
  diskPath,
  firstLogonIsoPath,
  name,
}: {
  readonly bootIsoPath: string;
  readonly diskPath: string;
  readonly firstLogonIsoPath: string;
  readonly name: string;
},): string {
  return domainXml({
    bootDev: [
      'hd',
      'cdrom',
    ],
    cdroms: [
      { path: bootIsoPath, },
      { path: firstLogonIsoPath, },
    ],
    diskBus: 'ide',
    diskPath,
    memoryBalloon: false,
    memoryMiB: REACTOS_INSTALL_MEMORY_MIB,
    name,
    osFamily: 'reactos',
    screen: 'on',
    serialConsole: false,
    vcpus: REACTOS_INSTALL_VCPUS,
  },);
}

/**
 The definition the ReactOS bake proves the installed system with: a guest's own
 devices and size, on a throwaway layer over the installed disk, so the template
 is published only once its agent answered on them.

 @param diskPath - the throwaway layer

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the proving machine

 @example
 ```ts
 const xml = reactosVerifyTemplateDefinition({ diskPath, name: 'template-bake-reactos-pid4321-1f2e3d4c' });
 ```
 */
export function reactosVerifyTemplateDefinition({
  diskPath,
  name,
}: {
  readonly diskPath: string;
  readonly name: string;
},): string {
  return domainXml({
    diskBus: 'sata',
    diskPath,
    // The memory a guest gets, so the proof boot meets the network card and the
    // tablet a guest has, and a guest meets no hardware its template never saw
    memoryMiB: REACTOS_MEMORY_MIB,
    name,
    osFamily: 'reactos',
    screen: 'on',
  },);
}

//endregion The ReactOS bake
