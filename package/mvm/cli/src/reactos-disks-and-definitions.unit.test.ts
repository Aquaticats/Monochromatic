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
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  defaultScreenOf,
  diskBusOf,
  domainXml,
  NO_BACKING_FILE,
  qcow2BackingFileName,
  reactosInstallTemplateDefinition,
  reactosVerifyTemplateDefinition,
  readVmMeta,
  writeCacheFileIntoPlace,
} from '../dist/final/node/index.mjs';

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

/**
 A qcow2 header naming a backing file at byte 512, the way QEMU writes one.
 */
function qcow2Header(backing: string,): Buffer {
  const bytes = Buffer.alloc(1_024,);
  Buffer.from([0x51, 0x46, 0x49, 0xFB,],).copy(bytes,);
  bytes.writeUInt32BE(3, 4,);
  if (backing !== '') {
    bytes.writeBigUInt64BE(512n, 8,);
    bytes.writeUInt32BE(Buffer.byteLength(backing,), 16,);
    bytes.write(backing, 512,);
  }
  return bytes;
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
              expect(await qcow2BackingFileName(join(folder, 'a.qcow2',),),).toBe('/cache/template-reactos-x.qcow2',);
              expect(await qcow2BackingFileName(join(folder, 'b.qcow2',),),).toBe(NO_BACKING_FILE,);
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
