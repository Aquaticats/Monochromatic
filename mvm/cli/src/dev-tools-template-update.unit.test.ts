/**
 Unit tests for dev-tools template removal: a create never removes an older
 template, and `mvm update` removes one only after the new template is whole
 and when no machine's disk names the old one.

 The bakes use the package's stand-ins: a scripted `virsh` and `qemu-img`,
 fixture base image bytes and a disposable home.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type TestContext,
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

import { qcow2Header, } from './fixture.qcow2-header.ts';
import type { LinuxImageSpec, } from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-ins

/**
 Workspace root holding the lock copied into the lock root.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);
/**
 Fixture base image bytes.
 */
const BASE_IMAGE = 'base image bytes for the dev-tools removal test\n';
/**
 Whole template bytes the stand-in qemu-img writes.
 */
const WHOLE_TEMPLATE = 'whole template written by the stand-in\n';
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-dev-tools-removal-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);
await installCompiledProgramBuilder({ home, },);

const { templateSession, } = await import('./fixture.cli-harness.ts');
await using _session = await templateSession(home,);
process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(import.meta.dirname, 'fixture.fake-virsh.ts',),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  devToolsReleasesSidecarPath,
  ensureLinuxTemplate,
  ensureTemplate,
  IMAGES,
  refreshTemplate,
} = mvm;

/**
 Folder mvm caches images and templates in.
 */
const IMAGES_DIR = join(home, 'cache', 'mvm', 'images',);
/**
 Folder mvm keeps each machine's folder and disk in.
 */
const MACHINES_DIR = join(home, '.local', 'share', 'mvm', 'vms',);

/**
 Registry entry for the dev-tools Ubuntu image pointed at the fixture base
 image and its digest.
 */
function devToolsUbuntuSpec(): LinuxImageSpec {
  /**
   Registry entry for the dev-tools Ubuntu image.
   */
  const spec = IMAGES.ubuntu;
  if ((spec === undefined) || (spec.osFamily !== 'linux') || (spec.devTools !== true))
    throw new Error('the registry holds no dev-tools ubuntu entry any more',);
  return {
    ...spec,
    integrity: {
      algorithm: 'sha256',
      hex: createHash('sha256',)
        .update(BASE_IMAGE,)
        .digest('hex',),
    },
    url: 'https://images.invalid/test-ubuntu.img',
  };
}

/**
 Writes the stand-in virsh scenario and a stand-in qemu-img.

 @param name - folder name for the stand-in virsh state

 @returns nothing; sets stand-in environment variables

 @example
 ```ts
 await writeStandIns('removal-a');
 ```
 */
async function writeStandIns(name: string,): Promise<void> {
  /**
   Stand-in virsh state folder for this bake.
   */
  const state = join(home, name,);
  await mkdir(state, { recursive: true, },);
  await writeFile(
    join(state, 'scenario.json',),
    JSON.stringify({
      domains: [],
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  /**
   Folder for the stand-in qemu-img.
   */
  const bin = join(home, 'bin',);
  await mkdir(bin, { recursive: true, },);
  /**
   Path of the stand-in qemu-img.
   */
  const qemuImg = join(bin, 'qemu-img',);
  await writeFile(
    qemuImg,
    `#!${process.execPath}
const { writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
`,
  );
  await chmod(qemuImg, 0o700,);
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
}

/**
 Writes the fixture base image and a copy of the repository lock, then returns
 the lock folder.

 @param ctx - keeps the bake offline

 @returns folder holding the copied lock

 @example
 ```ts
 const root = await seedLockAndBaseImage(ctx);
 ```
 */
async function seedLockAndBaseImage(ctx: TestContext,): Promise<string> {
  ctx.sinon.stub(globalThis, 'fetch',)
    .rejects(new Error('a template fixture must not request a real image',),);
  await mkdir(IMAGES_DIR, { recursive: true, },);
  await writeFile(join(IMAGES_DIR, devToolsUbuntuSpec().fileName,), BASE_IMAGE,);
  /**
   Folder holding the copied lock.
   */
  const root = join(home, 'lock-root',);
  await mkdir(root, { recursive: true, },);
  await copyFile(join(REPO_ROOT, 'chromapm.lock.json',), join(root, 'chromapm.lock.json',),);
  process.env.MVM_DEV_TOOLS_LOCK_ROOT = root;
  return root;
}

//endregion Disposable home and stand-ins

/**
 Reads one file's text, or a fallback when the read fails.

 @param fallback - text to answer when the file cannot be read

 @param path - file path to read

 @returns the file's text, or the fallback

 @example
 ```ts
 await textOr({ fallback: 'removed', path: '/x/template.qcow2' });
 ```
 */
async function textOr({
  fallback,
  path,
}: {
  readonly fallback: string;
  readonly path: string;
},): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    // A template an update removed holds no text to read back.
    if (Error.isError(error,))
      return fallback;
    throw error;
  }
}

await describe({
  name: 'dev-tools template removal',
  concurrency: 1,
  children: [
    it({
      name: 'keeps an older template a create does not remove, and lets only update remove it once no machine disk names it',
      fn: async ctx => {
        /**
         Lock root the bakes read.
         */
        const lockRoot = await seedLockAndBaseImage(ctx,);
        await writeStandIns('removal-a',);
        /**
         Older dev-tools template baked first.
         */
        const oldTemplate = await ensureLinuxTemplate(devToolsUbuntuSpec(),);
        /**
         Guest disk whose backing file names the old template.
         */
        const guestFolder = join(MACHINES_DIR, 'guest-a',);
        await mkdir(guestFolder, { recursive: true, },);
        await writeFile(join(guestFolder, 'disk.qcow2',), qcow2Header(oldTemplate,),);
        /**
         Lock file changed so the update bakes a new digest.
         */
        const lockPath = join(lockRoot, 'chromapm.lock.json',);
        const lock = JSON.parse(await readFile(lockPath, 'utf8',),) as {
          tools: { node: { version: string; artifacts: Record<string, { url: string; sha256: string }> } };
        };
        lock.tools.node.version = '99.0.0';
        lock.tools.node.artifacts['linux-x64'] = {
          sha256: createHash('sha256',).update('99.0.0',).digest('hex',),
          url: 'https://nodejs.org/dist/v99.0.0/node-v99.0.0-linux-x64.tar.gz',
        };
        await writeFile(lockPath, JSON.stringify(lock,),);
        await writeStandIns('removal-b',);
        /**
         New dev-tools template the update baked.
         */
        const newTemplate = await refreshTemplate({ spec: devToolsUbuntuSpec(), },);
        expect(newTemplate,).not.toBe(oldTemplate,);
        expect(await readFile(oldTemplate, 'utf8',)).toBe(WHOLE_TEMPLATE,);
        /**
         A create uses the new template and leaves the old one alone.
         */
        expect(
          await ensureTemplate(devToolsUbuntuSpec(),),
        ).toBe(newTemplate,);
        expect(await readFile(oldTemplate, 'utf8',)).toBe(WHOLE_TEMPLATE,);
        await rm(guestFolder, { force: true, recursive: true, },);
        /**
         Update with the same digest removes the old template once no disk names it.
         */
        expect(
          await refreshTemplate({ spec: devToolsUbuntuSpec(), },),
        ).toBe(newTemplate,);
        expect(
          await textOr({ fallback: 'removed', path: oldTemplate, },),
        ).toBe('removed',);
        expect(
          await textOr({ fallback: 'removed', path: devToolsReleasesSidecarPath(oldTemplate,), },),
        ).toBe('removed',);
      },
    },),
  ],
},);
