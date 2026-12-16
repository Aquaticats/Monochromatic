/**
 Boot and import never overwrite work that was not synced.

 `boot` on a VM whose overlay still exists must refuse before qemu-img creates
 a new overlay over the guest writes, and `import` under a name whose VM
 directory already exists must refuse before qemu-img converts over its images.
 The fixtures use the real `qemu-img` and `sha256sum`; `modprobe`, `qemu-nbd`,
 and `fdisk` are stand-ins on the fixture's own PATH, because loading the nbd
 module and attaching a device need privileges the test does not have.

 @module
 */

import {
  appendFile,
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import spawn, { type SubprocessError, } from 'nano-spawn';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/** Built bin path, beside the library barrel the unit suites import. */
const BIN_PATH = fileURLToPath(
  new URL('../dist/final/node/cli.mjs', import.meta.url,),
);

/** Bytes appended to an overlay so an overwrite is visible in its content. */
const OVERLAY_MARKER = 'guest-writes-from-the-last-boot';

/** Stand-in `modprobe` that reports the module loaded without touching the host. */
const FAKE_MODPROBE = [
  '#!/usr/bin/env node',
  'process.exit(0);',
  '',
].join('\n',);

/** Stand-in `qemu-nbd` that accepts every attach and detach without touching the host. */
const FAKE_QEMU_NBD = [
  '#!/usr/bin/env node',
  'process.exit(0);',
  '',
].join('\n',);

/** Stand-in `fdisk` whose partition table carries the EFI System marker import looks for. */
const FAKE_FDISK = [
  '#!/usr/bin/env node',
  'console.log(\'Disklabel type: gpt\');',
  'console.log(\'/dev/nbd0p1 EFI System\');',
  '',
].join('\n',);

/**
 Runs the built vmsync bin with a fixture HOME and search path.
 
 @param options - arguments, fixture home, and PATH string

 @returns exit code and both captured streams
 */
async function runVmsync({
  args,
  home,
  path,
}: {
  readonly args: readonly string[];
  readonly home: string;
  readonly path: string;
}): Promise<{
  readonly exitCode: number;
  readonly stderr: string;
  readonly stdout: string;
}> {
  try {
    const result = await spawn(process.execPath, [BIN_PATH, ...args,], {
      cwd: home,
      env: {
        HOME: home,
        PATH: path,
      },
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    const spawnError = error as SubprocessError;
    return {
      exitCode: spawnError.exitCode ?? 1,
      stderr: spawnError.stderr,
      stdout: spawnError.stdout,
    };
  }
}

/**
 Writes a complete vmsync config so a read succeeds before any validation or fault handling runs.
 
 @param options - VM directory, VM name, and checksums stored in state
 */
async function writeVmConfig({
  dir,
  name,
  qcow2Hash,
  vhdxHash,
}: {
  readonly dir: string;
  readonly name: string;
  readonly qcow2Hash: string;
  readonly vhdxHash: string;
}) {
  await writeFile(
    join(dir, 'vmsync.jsonc',),
    JSON.stringify({
      name,
      importedFrom: '/fixture/source.qcow2',
      importedAt: '2026-01-01T00:00:00.000Z',
      diskSizeBytes: 1_048_576,
      boot: {
        memory: '4G',
        cpus: 4,
      },
      state: {
        lastBootHypervisor: 'kvm',
        lastBootAt: '2026-01-01T00:00:00.000Z',
        synced: false,
        checksums: {
          qcow2: qcow2Hash,
          vhdx: vhdxHash,
        },
      },
    },),
  );
}

await describe({
  name: '',
  children: [
    //region boot: a retried boot refuses an overlay holding unsynced work

    it({
      name: 'boot refuses while overlay.qcow2 exists and leaves it byte for byte',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-boot-existing-overlay-',),);
        const home = join(fixture.path, 'home',);
        const dir = join(home, '.local', 'share', 'vmsync', 'alpine',);
        await mkdir(dir, { recursive: true, },);
        const basePath = join(dir, 'base.qcow2',);
        const overlayPath = join(dir, 'overlay.qcow2',);
        await spawn('qemu-img', ['create', '-f', 'qcow2', basePath, '1M',],);
        await spawn('qemu-img', [
          'create',
          '-f',
          'qcow2',
          '-b',
          basePath,
          '-F',
          'qcow2',
          overlayPath,
        ],);
        await appendFile(overlayPath, OVERLAY_MARKER,);
        await writeVmConfig({
          dir,
          name: 'alpine',
          qcow2Hash: 'sha256:base',
          vhdxHash: 'sha256:vhdx',
        },);
        const before = await readFile(overlayPath,);

        const result = await runVmsync({
          args: ['boot', 'alpine',],
          home,
          path: process.env.PATH ?? '',
        },);

        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('vmsync sync alpine',);
        const after = await readFile(overlayPath,);
        expect(after.equals(before,),).toBe(true,);
      },
    },),

    //endregion boot

    //region import: a colliding name refuses and preserves the managed VM

    it({
      name: 'import refuses a taken VM name and leaves its images, overlay, and config untouched',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-import-taken-',),);
        const home = join(fixture.path, 'home',);
        const fakeBin = join(fixture.path, 'fake-bin',);
        await mkdir(fakeBin, { recursive: true, },);
        await Promise.all([
          writeFile(join(fakeBin, 'modprobe',), FAKE_MODPROBE, { mode: 0o700, },),
          writeFile(join(fakeBin, 'qemu-nbd',), FAKE_QEMU_NBD, { mode: 0o700, },),
          writeFile(join(fakeBin, 'fdisk',), FAKE_FDISK, { mode: 0o700, },),
        ],);
        const path = [
          fakeBin,
          dirname(process.execPath,),
          '/usr/bin',
          '/bin',
        ].join(':',);

        const sourcePath = join(fixture.path, 'source.qcow2',);
        await spawn('qemu-img', ['create', '-f', 'qcow2', sourcePath, '1M',],);

        const dir = join(home, '.local', 'share', 'vmsync', 'taken',);
        await mkdir(dir, { recursive: true, },);
        const basePath = join(dir, 'base.qcow2',);
        const vhdxPath = join(dir, 'base.vhdx',);
        const overlayPath = join(dir, 'overlay.qcow2',);
        const configPath = join(dir, 'vmsync.jsonc',);
        await Promise.all([
          writeFile(basePath, 'existing base image',),
          writeFile(vhdxPath, 'existing vhdx image',),
          writeFile(overlayPath, OVERLAY_MARKER,),
        ],);
        await writeVmConfig({
          dir,
          name: 'taken',
          qcow2Hash: 'sha256:base',
          vhdxHash: 'sha256:vhdx',
        },);
        const before = await Promise.all([
          readFile(basePath,),
          readFile(vhdxPath,),
          readFile(overlayPath,),
          readFile(configPath,),
        ],);

        const result = await runVmsync({
          args: ['import', sourcePath, '--name', 'taken',],
          home,
          path,
        },);

        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('already exists',);
        const after = await Promise.all([
          readFile(basePath,),
          readFile(vhdxPath,),
          readFile(overlayPath,),
          readFile(configPath,),
        ],);
        expect(
          nonNullishOrThrow(after[0],).equals(nonNullishOrThrow(before[0],),),
        ).toBe(true,);
        expect(
          nonNullishOrThrow(after[1],).equals(nonNullishOrThrow(before[1],),),
        ).toBe(true,);
        expect(
          nonNullishOrThrow(after[2],).equals(nonNullishOrThrow(before[2],),),
        ).toBe(true,);
        expect(
          nonNullishOrThrow(after[3],).equals(nonNullishOrThrow(before[3],),),
        ).toBe(true,);
      },
    },),

    it({
      name: 'import of a missing source leaves no VM directory behind',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-import-missing-source-',),);
        const home = join(fixture.path, 'home',);
        await mkdir(home, { recursive: true, },);
        const sourcePath = join(fixture.path, 'missing.qcow2',);

        const result = await runVmsync({
          args: ['import', sourcePath, '--name', 'absent',],
          home,
          path: process.env.PATH ?? '',
        },);

        expect(result.exitCode,).not.toBe(0,);
        const dir = join(home, '.local', 'share', 'vmsync', 'absent',);
        expect(await stat(dir, { throwIfNoEntry: false, },),).toBeUndefined();
      },
    },),

    it({
      name: 'import still creates a new VM under an unused name',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-import-fresh-',),);
        const home = join(fixture.path, 'home',);
        const fakeBin = join(fixture.path, 'fake-bin',);
        await Promise.all([
          mkdir(home, { recursive: true, },),
          mkdir(fakeBin, { recursive: true, },),
        ],);
        await Promise.all([
          writeFile(join(fakeBin, 'modprobe',), FAKE_MODPROBE, { mode: 0o700, },),
          writeFile(join(fakeBin, 'qemu-nbd',), FAKE_QEMU_NBD, { mode: 0o700, },),
          writeFile(join(fakeBin, 'fdisk',), FAKE_FDISK, { mode: 0o700, },),
        ],);
        const path = [
          fakeBin,
          dirname(process.execPath,),
          '/usr/bin',
          '/bin',
        ].join(':',);
        const sourcePath = join(fixture.path, 'source.qcow2',);
        await spawn('qemu-img', ['create', '-f', 'qcow2', sourcePath, '1M',],);

        const result = await runVmsync({
          args: ['import', sourcePath, '--name', 'fresh',],
          home,
          path,
        },);

        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('imported "fresh"',);
        const dir = join(home, '.local', 'share', 'vmsync', 'fresh',);
        const config = JSON.parse(await readFile(join(dir, 'vmsync.jsonc',), 'utf8',),) as {
          readonly name: string;
        };
        expect(config.name,).toBe('fresh',);
        expect((await readFile(join(dir, 'base.qcow2',),)).length,).toBeGreaterThan(0,);
        expect((await readFile(join(dir, 'base.vhdx',),)).length,).toBeGreaterThan(0,);
      },
    },),

    //endregion import
  ],
},);
