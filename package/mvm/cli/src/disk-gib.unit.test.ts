/**
 What `--disk-gib` asks each provider for, what it refuses, and what the local
 `run-commit` port does with a kept template smaller than the ask.

 @module
 */

import {
  access,
  mkdtempDisposable,
  readFile,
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
  createLibvirtRunCommitPort,
  createMachineScript,
  describeSizeRequest,
  diskGiBArgument,
  gcloudCreateArgs,
  guestAllocation,
  guestOfImage,
  localRunCommitBackingLinkPath,
  NO_NUMBER,
  providersWithoutDiskSize,
  refuseDiskSizeOnProvider,
  runCommitDiskCreateArgs,
  utmCopyMakerScript,
  windowsMachineCreateScript,
} from '../dist/final/node/index.mjs';

/**
 Builds a minimal qcow2 header whose virtual disk is the given size in GiB.

 @param gib - virtual disk size in GiB

 @returns 32 header bytes
 */
function qcow2HeaderOfGib(gib: number,): Buffer {
  const header = Buffer.alloc(32,);
  header.write('QFI\u00FB', 0, 'latin1',);
  header.writeUInt32BE(3, 4,);
  header.writeBigUInt64BE(BigInt(gib,) * BigInt(1_073_741_824,), 24,);
  return header;
}

/**
 The stand-in local operations, recording nothing.
 */
const STAND_IN_OPERATIONS = {
  create: async () => ({ sizeLine: 'x', }),
  destroy: async () => {},
  exec: async () => ({ exitCode: 0, stderr: '', stdout: '', }),
  pullFile: async () => Buffer.from('',),
};

/**
 The Linux guest configuration.
 */
const LINUX_GUEST = guestOfImage({
  resolved: {
    customTemplatePath: '/nonexistent/stand-in.qcow2',
    kind: 'custom',
  },
},);

await describe({
  name: '--disk-gib',
  concurrency: 1,
  children: [
    it({
      name: 'reads a positive whole number and names it in a refusal',
      fn: async () => {
        expect(diskGiBArgument(undefined,),).toBe(NO_NUMBER,);
        expect(diskGiBArgument(100,),).toBe(100,);
        expect(describeSizeRequest({ request: { diskGiB: 100, }, },),).toContain('at least 100 GiB of disk',);
        let caught: unknown;
        try {
          diskGiBArgument(0,);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('disk',);
        expect((caught as Error).message,).toContain('0',);
      },
    },),
    it({
      name: 'gives the libvirt guest the size asked and refuses a size below what its image needs',
      fn: async () => {
        expect(
          guestAllocation({ diskGiB: 100, guest: LINUX_GUEST, },).diskSize,
        ).toBe('100G',);
        let caught: unknown;
        try {
          guestAllocation({ diskGiB: 20, guest: LINUX_GUEST, },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('50',);
        expect((caught as Error).message,).toContain('20',);
      },
    },),
    it({
      name: 'asks Google Cloud for the boot disk size in both create commands',
      fn: async () => {
        const create = gcloudCreateArgs({
          attempt: {
            bootDiskType: 'pd-balanced',
            machineType: 'n4-highcpu-4',
            memoryGiB: 8,
            region: 'us-central1',
            vcpus: 4,
            zone: 'us-central1-a',
          } as never,
          bootDiskGb: 100,
          fullName: 'mvm-dev',
          labels: 'mvm=true',
          model: 'SPOT',
          projectArgs: [],
          publicKey: 'ssh-ed25519 AAAA',
          route: 'iap-nat',
        },);
        expect(create,).toContain('--boot-disk-size=100GB',);
        expect(runCommitDiskCreateArgs({
          attempt: {
            bootDiskType: 'pd-balanced',
            machineType: 'n4-highcpu-4',
            memoryGiB: 8,
            region: 'us-central1',
            vcpus: 4,
            zone: 'us-central1-a',
          } as never,
          diskName: 'mvm-template',
          labels: 'mvm=true',
          projectArgs: [],
          sizeGb: 100,
        },),).toContain('--size=100GB',);
      },
    },),
    it({
      name: 'passes the disk size into the local host scripts',
      fn: async () => {
        expect(createMachineScript({
          baseDiskPath: 'C:\\base.vhdx',
          diskPath: 'C:\\disk.vhdx',
          diskSizeGb: 100,
          folder: 'C:\\m',
          machineName: 'mvm-m',
          memoryGiB: 8,
          seedPath: 'C:\\seed.iso',
          vcpus: 4,
        },),).toContain('-SizeBytes 100GB',);
        expect(windowsMachineCreateScript({
          baseDiskPath: 'C:\\base.vhdx',
          computerName: 'mvm-m',
          diskPath: 'C:\\disk.vhdx',
          diskSizeGb: 100,
          folder: 'C:\\m',
          machineName: 'mvm-m',
          memoryGiB: 8,
          vcpus: 4,
        },),).toContain('-SizeBytes 100GB',);
        expect(utmCopyMakerScript({
          baseBundle: '/base.utm',
          bundle: '/copy.utm',
          diskGiB: 100,
          encodedPlist: 'AA==',
          encodedUserData: 'AA==',
          folder: '/m',
          name: 'm1',
        },),).toContain(`wanted_bytes=${String(100 * 1_073_741_824,)}`,);
      },
    },),
    it({
      name: 'refuses a provider that cannot choose a disk and passes it over under auto',
      fn: async () => {
        for (const provider of [
          'beam',
          'beam-container',
          'gcloud-run',
          'hetzner',
          'ovh',
          'podman',
        ] as const) {
          let caught: unknown;
          try {
            refuseDiskSizeOnProvider({
              diskGiB: 100,
              provider,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain('disk',);
        }
        const passed = providersWithoutDiskSize({
          diskGiB: 100,
          providers: [
            'libvirt',
            'beam',
            'gcloud',
            'aws',
            'podman',
            'beam-container',
            'gcloud-run',
          ],
        },);
        expect(passed.has('beam',),).toBe(true,);
        expect(passed.has('podman',),).toBe(true,);
        expect(passed.has('beam-container',),).toBe(true,);
        expect(passed.has('gcloud-run',),).toBe(true,);
        expect(passed.has('gcloud',),).toBe(false,);
        expect(passed.has('aws',),).toBe(false,);
        expect(passed.has('libvirt',),).toBe(false,);
      },
    },),
    it({
      name: 'makes a larger disk when a kept libvirt template is smaller than asked and uses one at least as large',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'mvm-disk-gib-',),);
        const template = join(directory.path, 'wt-a.qcow2',);
        await writeFile(template, qcow2HeaderOfGib(50,),);
        const little = createLibvirtRunCommitPort({
          operations: STAND_IN_OPERATIONS,
          templatesDirectory: directory.path,
        },);
        await little.createMachine({
          diskGiB: 100,
          name: 'wt-e1',
          templateName: 'wt-a',
          templatePresent: true,
        },);
        const notUsed = localRunCommitBackingLinkPath({
          dir: directory.path,
          machineName: 'wt-e1',
          templateName: 'wt-a',
        },);
        let exists = true;
        try {
          await access(notUsed,);
        }
        catch {
          exists = false;
        }
        expect(exists,).toBe(false,);
        await writeFile(template, qcow2HeaderOfGib(120,),);
        const enough = createLibvirtRunCommitPort({
          operations: STAND_IN_OPERATIONS,
          templatesDirectory: directory.path,
        },);
        await enough.createMachine({
          diskGiB: 100,
          name: 'wt-e2',
          templateName: 'wt-a',
          templatePresent: true,
        },);
        const used = localRunCommitBackingLinkPath({
          dir: directory.path,
          machineName: 'wt-e2',
          templateName: 'wt-a',
        },);
        await access(used,);
      },
    },),
  ],
},);
