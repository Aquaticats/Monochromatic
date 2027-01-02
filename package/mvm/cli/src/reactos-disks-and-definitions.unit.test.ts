/**
 Unit tests for what a ReactOS guest is defined and kept with: the libvirt
 definition of a guest, of the install machine and of a guest with or without a
 screen, the qcow2 header reader the template removal trusts, the publish that
 never replaces, and the guest record's family and screen. No machine is started.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  defaultScreenOf,
  diskBusOf,
  domainXml,
  GUEST_PROGRESS_BYTES,
  GUEST_STALL_MS,
  NO_BACKING_FILE,
  pciAddress,
  REACTOS_INSTALL_DEADLINE_MS,
  REACTOS_INSTALL_SHUTDOWN_LIMITS,
  REACTOS_MEMORY_MIB,
  REACTOS_PCI_SLOTS,
  qcow2BackingFileName,
  reactosInstallTemplateDefinition,
  reactosVerifyTemplateDefinition,
  readVmMeta,
  writeCacheFileIntoPlace,
} from '../dist/final/node/index.mjs';
import { qcow2Header, } from './fixture.qcow2-header.ts';

/**
 Runs a case in a fresh folder of its own and removes it after.
 */
async function inFolder<T,>(run: (folder: string,) => Promise<T>,): Promise<T> {
  const folder = await mkdtemp(join(await scratchRoot(), 'reactos-disks-',),);
  await using _folder = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { force: true, recursive: true, },);
    },
  };
  return await run(folder,);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a ReactOS guest\'s definition',
      children: [
        it({
          name: 'puts the disk on SATA, gives a screen without the tablet, and keeps the agent channel',
          fn: async () => {
            const xml = domainXml({ diskBus: diskBusOf('reactos',), diskPath: '/d.qcow2', name: 'ros', osFamily: 'reactos', },);
            expect(xml,).toContain('<target dev="sda" bus="sata" />',);
            expect(xml,).toContain('<model type="vga"',);
            expect(xml,).not.toContain('tablet',);
            expect(xml,).toContain('org.qemu.guest_agent.0',);
            expect(xml,).not.toContain('hyperv',);
            expect(xml,).toContain('<clock offset="utc" />',);
          },
        },),
        it({
          name: 'installs from an IDE disk with both CDs on the second channel, disk first, no serial port and no balloon',
          fn: async () => {
            const xml = reactosInstallTemplateDefinition({ bootIsoPath: '/b.iso', diskPath: '/d.qcow2', firstLogonIsoPath: '/f.iso', name: 'reactos-bake-1', },);
            expect(xml,).toContain('<target dev="hda" bus="ide" />',);
            expect(xml,).toContain('<target dev="hdc" bus="ide" />',);
            expect(xml,).toContain('<target dev="hdd" bus="ide" />',);
            expect(xml.indexOf('<boot dev="hd" />',),).toBeLessThan(xml.indexOf('<boot dev="cdrom" />',),);
            expect(xml,).not.toContain('<serial',);
            expect(xml,).toContain('<memballoon model="none" />',);
            expect(xml,).toContain('<name>mvm-reactos-bake-1</name>',);
          },
        },),
        it({
          name: 'proves the installed disk with a guest\'s own devices',
          fn: async () => {
            const xml = reactosVerifyTemplateDefinition({ diskPath: '/p.qcow2', name: 'reactos-bake-1', },);
            expect(xml,).toContain('<target dev="sda" bus="sata" />',);
            expect(xml,).toContain('<serial type="pty">',);
            expect(xml,).toContain('freePageReporting="on"',);
          },
        },),
      ],
    },),
    describe({
      name: 'the PCI slots of a ReactOS guest',
      children: [
        it({
          name: 'puts each device in the slot its template was proven in',
          fn: async () => {
            const xml = domainXml({ diskBus: diskBusOf('reactos',), diskPath: '/d.qcow2', name: 'ros', osFamily: 'reactos', },);
            for (const slot of Object.values(REACTOS_PCI_SLOTS,)) {
              expect(xml,).toContain(pciAddress(slot,),);
            }
          },
        },),
        ...([
          { network: 'none', screen: 'on', },
          { network: 'user', screen: 'off', },
          { network: 'none', screen: 'off', },
        ] as const).map(function keepsTheAgentsSlot({ network, screen, },) {
          return it({
            name: `keeps the agent's controller in its slot with network ${network} and screen ${screen}`,
            fn: async () => {
              const xml = domainXml({ diskBus: 'sata', diskPath: '/d.qcow2', name: 'ros', network, osFamily: 'reactos', screen, },);
              expect(xml,).toContain(`<controller type="virtio-serial" index="0">${pciAddress(REACTOS_PCI_SLOTS.virtioSerial,)}</controller>`,);
              expect(xml,).toContain(`<controller type="sata" index="0">${pciAddress(REACTOS_PCI_SLOTS.sata,)}</controller>`,);
            },
          },);
        },),
        it({
          name: 'gives a ReactOS guest of 3 GiB the tablet, and one of more none',
          fn: async () => {
            expect(domainXml({ diskBus: 'sata', diskPath: '/d.qcow2', memoryMiB: REACTOS_MEMORY_MIB, name: 'r3', osFamily: 'reactos', },),).toContain('tablet',);
            expect(domainXml({ diskBus: 'sata', diskPath: '/d.qcow2', memoryMiB: REACTOS_MEMORY_MIB + 1, name: 'r8', osFamily: 'reactos', },),).not.toContain('tablet',);
            expect(reactosVerifyTemplateDefinition({ diskPath: '/p.qcow2', name: 'bake', },),).toContain('tablet',);
          },
        },),
        it({
          name: 'leaves the install machine and every other family where libvirt places them',
          fn: async () => {
            expect(reactosInstallTemplateDefinition({ bootIsoPath: '/b.iso', diskPath: '/d.qcow2', firstLogonIsoPath: '/f.iso', name: 'bake', },),).not.toContain('<address type="pci"',);
            expect(domainXml({ diskPath: '/d.qcow2', name: 'l', screen: 'on', },),).not.toContain('<address type="pci"',);
            expect(domainXml({ diskBus: 'sata', diskPath: '/d.qcow2', name: 'w', osFamily: 'windows', },),).not.toContain('<address type="pci"',);
          },
        },),
      ],
    },),
    describe({
      name: 'the wait for an install to shut down',
      children: [
        it({
          name: 'gives up a quiet install after a sign of its own, at the bake rate, long before its hour',
          fn: async () => {
            const limits = REACTOS_INSTALL_SHUTDOWN_LIMITS;
            expect(limits.leastMs,).toBe(0,);
            expect(limits.stallMs,).toBeLessThan(REACTOS_INSTALL_DEADLINE_MS / 4,);
            expect(Math.abs((limits.progressBytes * GUEST_STALL_MS) - (GUEST_PROGRESS_BYTES * limits.stallMs)),).toBeLessThanOrEqual(GUEST_STALL_MS / 2,);
          },
        },),
      ],
    },),
    describe({
      name: 'the screen',
      children: [
        it({
          name: 'is on for Windows and ReactOS and off for Linux when nothing is asked',
          fn: async () => {
            expect([defaultScreenOf('windows',), defaultScreenOf('reactos',), defaultScreenOf('linux',),],).toEqual(['on', 'on', 'off',],);
            expect(domainXml({ diskPath: '/d.qcow2', name: 'l', },),).not.toContain('<video>',);
            expect(domainXml({ diskPath: '/d.qcow2', name: 'w', osFamily: 'windows', },),).toContain('tablet',);
          },
        },),
        it({
          name: 'gives a Linux guest a video card and tablet when asked, and takes Windows\' away when asked',
          fn: async () => {
            const linux = domainXml({ diskPath: '/d.qcow2', name: 'l', screen: 'on', },);
            expect(linux,).toContain('<model type="vga"',);
            expect(linux,).toContain('tablet',);
            expect(domainXml({ diskPath: '/d.qcow2', name: 'w', osFamily: 'windows', screen: 'off', },),).not.toContain('<video>',);
          },
        },),
      ],
    },),
    describe({
      name: qcow2BackingFileName.name,
      children: [
        it({
          name: 'reads the name a header points at, and says when it points at none',
          fn: async () => {
            await inFolder(async (folder,) => {
              await writeFile(join(folder, 'a.qcow2',), qcow2Header('/cache/template-reactos-x.qcow2',),);
              await writeFile(join(folder, 'b.qcow2',), qcow2Header('',),);
              expect(
                await qcow2BackingFileName(join(folder, 'a.qcow2',),),
              ).toBe('/cache/template-reactos-x.qcow2',);
              expect(
                await qcow2BackingFileName(join(folder, 'b.qcow2',),),
              ).toBe(NO_BACKING_FILE,);
            },);
          },
        },),
        it({
          name: 'refuses a file that is not a qcow2 disk, so a removal keeps every template',
          fn: async () => {
            await inFolder(async (folder,) => {
              await writeFile(join(folder, 'c.qcow2',), 'not a disk',);
              let caught: unknown;
              try {
                await qcow2BackingFileName(join(folder, 'c.qcow2',),);
              }
              catch (error) {
                caught = error;
              }
              expect(String(caught,),).toContain('is not a qcow2 disk',);
            },);
          },
        },),
      ],
    },),
    describe({
      name: writeCacheFileIntoPlace.name,
      children: [
        it({
          name: 'publishes once without replacing, and keeps the first file when a second arrives',
          fn: async () => {
            await inFolder(async (folder,) => {
              const destPath = join(folder, 'template.qcow2',);
              const first = await writeCacheFileIntoPlace({ destPath, replace: false, write: async (path: string,) => await writeFile(path, 'first',), },);
              const second = await writeCacheFileIntoPlace({ destPath, replace: false, write: async (path: string,) => await writeFile(path, 'second',), },);
              expect([first, second,],).toEqual(['published', 'kept-existing',],);
              expect(await readFile(destPath, 'utf8',),).toBe('first',);
            },);
          },
        },),
        it({
          name: 'still replaces when asked to, as update does for the fixed images',
          fn: async () => {
            await inFolder(async (folder,) => {
              const destPath = join(folder, 'template.qcow2',);
              await writeCacheFileIntoPlace({ destPath, write: async (path: string,) => await writeFile(path, 'first',), },);
              await writeCacheFileIntoPlace({ destPath, write: async (path: string,) => await writeFile(path, 'second',), },);
              expect(await readFile(destPath, 'utf8',),).toBe('second',);
            },);
          },
        },),
      ],
    },),
    describe({
      name: readVmMeta.name,
      children: [
        it({
          name: 'reads a ReactOS guest and its screen setting',
          fn: async () => {
            await inFolder(async (folder,) => {
              await writeFile(join(folder, 'meta.json',), JSON.stringify({ createdAt: '2026-12-18T00:00:00.000Z', defaultUser: 'Administrator', fileTransfer: 'guest-agent', image: 'reactos', osFamily: 'reactos', screen: 'on', shell: 'cmd.exe', },),);
              const meta = await readVmMeta(folder,);
              expect([meta.osFamily, meta.screen,],).toEqual(['reactos', 'on',],);
            },);
          },
        },),
        it({
          name: 'refuses a screen setting that is neither on nor off',
          fn: async () => {
            await inFolder(async (folder,) => {
              await writeFile(join(folder, 'meta.json',), JSON.stringify({ createdAt: '2026-12-18T00:00:00.000Z', defaultUser: 'root', image: 'ubuntu', osFamily: 'linux', screen: 'yes', shell: '/bin/sh', },),);
              let caught: unknown;
              try {
                await readVmMeta(folder,);
              }
              catch (error) {
                caught = error;
              }
              expect(String(caught,),).toContain('rather than on or off',);
            },);
          },
        },),
      ],
    },),
  ],
},);
