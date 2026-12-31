/**
 Unit tests for the Ubuntu dev-tools template choice and bake: with a lock the
 bake writes and runs both the recipe and the machine-traces script under a
 dated name carrying the digest; without a lock it bakes the plain template,
 says so in one line, and leaves the recipe out.

 Every bake runs against the package's stand-ins only: a scripted `virsh`
 answers the guest agent and shutdown calls, a scripted `qemu-img` writes the
 template and copies the seed ISO out, and the base image bytes are a fixture.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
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

import type { LinuxImageSpec, } from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-ins

/**
 Workspace root holding the lock copied for the locked bake.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);
/**
 Bytes of the fixture base image the bake uses instead of a cloud download.
 */
const BASE_IMAGE = 'base image bytes for the dev-tools template test\n';
/**
 Whole template bytes the stand-in qemu-img writes.
 */
const WHOLE_TEMPLATE = 'whole template written by the stand-in\n';
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-dev-tools-ubuntu-template-',),);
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
  CACHYOS_DEV_TOOLS_IMAGES,
  CACHYOS_PLAIN_IMAGES,
  devToolsImageChoiceOf,
  devToolsRecipeOf,
  ensureLinuxTemplate,
  IMAGES,
  NO_LOCK_PLAIN_TEMPLATE_NOTE,
  plainTemplateBakeRecipeDigest,
  refreshTemplate,
} = mvm;

/**
 Folder mvm caches images and templates in.
 */
const IMAGES_DIR = join(home, 'cache', 'mvm', 'images',);

/**
 Registry entry for the Ubuntu image with dev tools, pointed at the fixture
 base image and its digest.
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
 Writes the stand-in virsh scenario under a fresh state folder.

 @param name - folder name under the test home

 @returns nothing; sets `MVM_FAKE_VIRSH_DIR`

 @example
 ```ts
 await writeScenario('plain-bake');
 ```
 */
async function writeScenario(name: string,): Promise<void> {
  /**
   Stand-in state folder for this bake.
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
}

/**
 Writes a stand-in `qemu-img` that copies the seed ISO out and writes a whole
 template.

 @param seedCopyPath - host path the seed ISO is copied to before VM cleanup

 @returns nothing; sets `MVM_QEMU_IMG_COMMAND` and `MVM_DEV_TOOLS_SEED_COPY`

 @example
 ```ts
 await writeQemuImg(join(home, 'seed.iso'));
 ```
 */
async function writeQemuImg(seedCopyPath: string,): Promise<void> {
  /**
   Folder for the stand-in executable.
   */
  const bin = join(home, 'bin',);
  await mkdir(bin, { recursive: true, },);
  /**
   Path of the stand-in executable.
   */
  const path = join(bin, 'qemu-img',);
  await writeFile(
    path,
    `#!${process.execPath}
const { appendFileSync, copyFileSync, writeFileSync } = require('node:fs');
const { dirname, join } = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') {
  writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
  copyFileSync(join(dirname(args.at(-2)), 'seed.iso'), process.env.MVM_DEV_TOOLS_SEED_COPY);
  if (process.env.MVM_DEV_TOOLS_QEMU_LOG) appendFileSync(process.env.MVM_DEV_TOOLS_QEMU_LOG, 'convert\\n');
}
`,
  );
  await chmod(path, 0o700,);
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([path,],);
  process.env.MVM_DEV_TOOLS_SEED_COPY = seedCopyPath;
}

/**
 Writes the fixture base image at its cached path.

 @param ctx - keeps the bake offline

 @returns nothing; the images folder holds the fixture base image

 @example
 ```ts
 await seedBaseImage(ctx);
 ```
 */
async function seedBaseImage(ctx: TestContext,): Promise<void> {
  ctx.sinon.stub(globalThis, 'fetch',)
    .rejects(new Error('a template fixture must not request a real image',),);
  await mkdir(IMAGES_DIR, { recursive: true, },);
  await writeFile(join(IMAGES_DIR, devToolsUbuntuSpec().fileName,), BASE_IMAGE,);
}

/**
 A CachyOS registry entry pointed at the fixture base image and its digest.

 @param spec - CachyOS image of the registry

 @returns the entry a bake runs against the stand-ins

 @example
 ```ts
 fixtureCachyosSpec(CACHYOS_PLAIN_IMAGES.v4);
 ```
 */
function fixtureCachyosSpec(spec: LinuxImageSpec,): LinuxImageSpec {
  return {
    ...spec,
    integrity: {
      algorithm: 'sha256',
      hex: createHash('sha256',)
        .update(BASE_IMAGE,)
        .digest('hex',),
    },
    url: 'https://images.invalid/test-cachyos.qcow2',
  };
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
  name: 'dev-tools Ubuntu template',
  concurrency: 1,
  children: [
    it({
      name: 'chooses the plain image with its one-line note when no lock is found',
      fn: async () => {
        /**
         Folder with no lock above it.
         */
        const noLock = join(home, 'no-lock',);
        await mkdir(noLock, { recursive: true, },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = noLock;
        /**
         Choice made without a lock.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        expect(choice.kind,).toBe('plain',);
        if (choice.kind === 'plain') {
          expect(choice.note,).toBe(NO_LOCK_PLAIN_TEMPLATE_NOTE,);
          expect(choice.note,).not.toContain('\n',);
          expect(choice.spec.devTools,).toBe(false,);
        }
      },
    },),
    it({
      name: 'bakes the plain template without the recipe, says the note, and bakes the recipe and cleanup script with a lock',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        /**
         Lock root holding a copy of the repository lock.
         */
        const lockRoot = join(home, 'lock-root',);
        await mkdir(lockRoot, { recursive: true, },);
        await copyFile(
          join(REPO_ROOT, 'chromapm.lock.json',),
          join(lockRoot, 'chromapm.lock.json',),
        );
        /**
         Folder with no lock above it.
         */
        const noLock = join(home, 'no-lock',);
        await mkdir(noLock, { recursive: true, },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = noLock;
        /**
         Seed ISO copied out of the plain bake.
         */
        const plainSeed = join(home, 'plain-seed.iso',);
        await writeScenario('plain-bake',);
        await writeQemuImg(plainSeed,);
        /**
         Template path the plain fallback baked.
         */
        const plainTemplate = await ensureLinuxTemplate({ ...devToolsUbuntuSpec(), devTools: true, },);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one template file name tail with fixed dashes, digits and suffix; anchored with no nested quantifier over one short path.
        expect(plainTemplate,).toMatch(/template-ubuntu-\d{4}-\d{2}-\d{2}T[^/]+\.qcow2$/u,);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one digest suffix of a file name, anchored over one short path with no nested quantifier.
        expect(plainTemplate,).not.toMatch(/-[0-9a-f]{32}\.qcow2$/u,);
        expect(
          await readFile(plainSeed, 'latin1',),
        ).not.toContain('dev_tools_digest=');
        expect(await readFile(plainSeed, 'latin1',)).toContain('/root/mvm-machine-traces-removal.sh',);

        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Choice made with the lock.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        expect(choice.kind,).toBe('dev-tools',);
        if (choice.kind !== 'dev-tools')
          return;
        /**
         Seed ISO copied out of the locked bake.
         */
        const lockedSeed = join(home, 'locked-seed.iso',);
        /**
         Log of qemu-img convert calls, one per bake.
         */
        const qemuLog = join(home, 'qemu-calls.log',);
        process.env.MVM_DEV_TOOLS_QEMU_LOG = qemuLog;
        await writeScenario('locked-bake',);
        await writeQemuImg(lockedSeed,);
        /**
         Template path the locked bake wrote.
         */
        const lockedTemplate = await ensureLinuxTemplate(devToolsUbuntuSpec(),);
        expect(lockedTemplate,).toContain(`-${choice.digest}.qcow2`,);
        /**
         Seed ISO text of the locked bake.
         */
        const seedText = await readFile(lockedSeed, 'latin1',);
        expect(seedText,).toContain('/root/mvm-dev-tools-recipe.sh',);
        expect(seedText,).toContain('/root/mvm-machine-traces-removal.sh',);
        /**
         Shared recipe, whose digest the marker in the guest names.
         */
        const shared = await devToolsRecipeOf({ root: lockRoot, },);
        expect(seedText,).toContain(`dev_tools_digest='${shared.digest}'`,);
        expect(seedText,).toContain('qemu-system-x86',);
        expect(seedText.indexOf('/bin/sh /root/mvm-dev-tools-recipe.sh',),).toBeLessThan(
          seedText.indexOf('/bin/sh /root/mvm-machine-traces-removal.sh',),
        );
        /**
         Converts recorded after the locked bake.
         */
        const convertsAfterBake = (await readFile(qemuLog, 'utf8',)).trim()
          .split('\n',)
          .length;
        expect(
          await refreshTemplate({ spec: devToolsUbuntuSpec(), },),
        ).toBe(lockedTemplate,);
        expect(
          (await readFile(qemuLog, 'utf8',)).trim()
            .split('\n',)
            .length,
        ).toBe(convertsAfterBake,);
        /**
         Lock file changed so the next digest differs.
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
        await writeScenario('changed-bake',);
        await writeQemuImg(lockedSeed,);
        /**
         Template path the changed-digest refresh wrote.
         */
        const changedTemplate = await refreshTemplate({ spec: devToolsUbuntuSpec(), },);
        expect(changedTemplate,).not.toBe(lockedTemplate,);
        expect(changedTemplate,).not.toContain(`-${choice.digest}.qcow2`,);
        expect(
          await textOr({ fallback: 'removed', path: lockedTemplate, },),
        ).not.toBe(WHOLE_TEMPLATE,);
      },
    },),
    it({
      name: 'clears the pacman keyring in a plain and in a dev-tools CachyOS bake, and in no Ubuntu one',
      fn: async ctx => {
        ctx.sinon.stub(globalThis, 'fetch',)
          .rejects(new Error('a template fixture must not request a real image',),);
        await mkdir(IMAGES_DIR, { recursive: true, },);
        /**
         Lock root holding a copy of the repository lock.
         */
        const lockRoot = join(home, 'cachyos-lock-root',);
        await mkdir(lockRoot, { recursive: true, },);
        await copyFile(
          join(REPO_ROOT, 'chromapm.lock.json',),
          join(lockRoot, 'chromapm.lock.json',),
        );
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Bakes one image and reads what its guest was told to do.

         @param label - folder name of this bake's stand-in state

         @param spec - image to bake

         @returns the seed ISO's text
         */
        const seedOfBake = async (label: string, spec: LinuxImageSpec,): Promise<string> => {
          await writeFile(join(IMAGES_DIR, spec.fileName,), BASE_IMAGE,);
          /**
           Seed ISO copied out of this bake.
           */
          const seed = join(home, `${label}.iso`,);
          await writeScenario(label,);
          await writeQemuImg(seed,);
          await ensureLinuxTemplate(spec,);
          return await readFile(seed, 'latin1',);
        };
        // One after another: the bakes share the stand-ins' environment.
        const plain = await seedOfBake('cachyos-plain-bake', fixtureCachyosSpec(CACHYOS_PLAIN_IMAGES.v4,),);
        const devTools = await seedOfBake('cachyos-dev-tools-bake', fixtureCachyosSpec(CACHYOS_DEV_TOOLS_IMAGES.v4,),);
        const ubuntu = await seedOfBake('ubuntu-keyring-bake', { ...devToolsUbuntuSpec(), devTools: false, },);
        for (const seedText of [plain, devTools,]) {
          expect(seedText,).toContain('rm --recursive --force /etc/pacman.d/gnupg',);
          expect(seedText,).toContain('After=cachyos-pacman-init.service',);
        }
        expect(ubuntu,).not.toContain('/etc/pacman.d/gnupg',);
        expect(ubuntu,).not.toContain('cachyos-pacman-init.service',);
      },
    },),
    it({
      name: 'renews a plain CachyOS template baked while its image kept the keyring',
      fn: async () => {
        /**
         The same image as a system without pacman would be baked.
         */
        const { pacmanKeyringMadeBy, ...without } = CACHYOS_PLAIN_IMAGES.v4;
        expect(pacmanKeyringMadeBy,).toBe('boot-service',);
        expect(plainTemplateBakeRecipeDigest(CACHYOS_PLAIN_IMAGES.v4,),)
          .not.toBe(plainTemplateBakeRecipeDigest(without,),);
      },
    },),
  ],
},);
