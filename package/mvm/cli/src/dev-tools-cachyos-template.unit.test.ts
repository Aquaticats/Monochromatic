/**
 Unit tests for the CachyOS dev-tools template: asking for `cachyos` finds the
 dev-tools specification of this host's x86-64 level, a create with no template
 stands uses the plain CachyOS template at once and starts a CachyOS bake unit,
 and a create with a standing dev-tools template takes it without baking.

 The Ubuntu dev-tools recipe and unit start stay what they were, and removing
 an older template of one system leaves the other system's templates alone.

 Every bake uses the package's stand-ins only: a scripted `virsh` answers the
 guest agent and shutdown calls, a scripted `qemu-img` writes the template, a
 stand-in `systemd-run` records the unit start, and the base image bytes are a
 fixture.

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
  describe,
  expect,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { waitForStandInCalls, } from './fixture.wait-for-systemd-run-calls.ts';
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
 Fixture base image bytes matching each test spec's digest.
 */
const BASE_IMAGE = 'base image bytes for the CachyOS dev-tools template test\n';
/**
 Whole template bytes the stand-in qemu-img writes.
 */
const WHOLE_TEMPLATE = 'whole template written by the stand-in\n';
/**
 Digest suffix a template name carries, written with a fixed letter.
 */
const OLD_DIGEST = 'a'.repeat(32,);
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-dev-tools-cachyos-template-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);
await installCompiledProgramBuilder({ home, },);

const {
  templateSession,
  writeExecutable,
} = await import('./fixture.cli-harness.ts');
await using session = await templateSession(home,);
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
  datedTemplateFileName,
  devToolsImageChoiceOf,
  devToolsPlainFallbackLine,
  devToolsRecipeOf,
  ensureTemplate,
  ensureTemplateAt,
  IMAGES,
  removeOldFixedImageTemplates,
  resolveRegistryImage,
  startDevToolsTemplateBake,
  withVirtualizationTools,
} = mvm;

/**
 Folder mvm caches images and templates in.
 */
const IMAGES_DIR = join(home, 'cache', 'mvm', 'images',);
/**
 Log of the stand-in systemd-run calls.
 */
const SYSTEMD_RUN_LOG = join(home, 'systemd-run-calls.jsonl',);
/**
 Log of the stand-in qemu-img conversions.
 */
const QEMU_LOG = join(home, 'qemu-calls.log',);

//endregion Disposable home and stand-ins

//region Fixtures

/**
 Reads the CachyOS dev-tools specification of this host's level and points it at
 the fixture base image and its digest.

 @returns the fixture specification for this host's CachyOS dev-tools image
 */
async function devToolsCachyosSpec(): Promise<LinuxImageSpec> {
  /**
   Registry resolution for the name cachyos.
   */
  const resolved = await resolveRegistryImage('cachyos',);
  if ((resolved.kind !== 'registry') || (resolved.spec.osFamily !== 'linux'))
    throw new Error('the registry resolved cachyos to no Linux image',);
  return fixtureSpecOf(resolved.spec,);
}

/**
 Points one CachyOS image specification at the fixture base image and its digest.

 @param spec - CachyOS specification to point at the fixture

 @returns the fixture specification
 */
function fixtureSpecOf(spec: LinuxImageSpec,): LinuxImageSpec {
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

/**
 The Ubuntu registry entry pointed at the fixture base image and its digest.

 @returns the fixture specification for the Ubuntu dev-tools image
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
 Writes a stand-in `qemu-img` that logs conversions and writes a whole template.

 @returns nothing; sets `MVM_QEMU_IMG_COMMAND`
 */
async function writeQemuImg(): Promise<void> {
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
const { appendFileSync, writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') {
  writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
  appendFileSync(${JSON.stringify(QEMU_LOG,)}, 'convert\\n');
}
`,
  );
  await chmod(path, 0o700,);
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([path,],);
}

/**
 Writes the fixture base image at its cached path.

 @param spec - fixture specification whose cached file is written

 @param ctx - keeps the bake offline

 @returns nothing; the images folder holds the fixture base image
 */
async function seedBaseImage(spec: LinuxImageSpec, ctx: TestContext,): Promise<void> {
  ctx.sinon.stub(globalThis, 'fetch',)
    .rejects(new Error('a template fixture must not request a real image',),);
  await mkdir(IMAGES_DIR, { recursive: true, },);
  await writeFile(join(IMAGES_DIR, spec.fileName,), BASE_IMAGE,);
}

/**
 Writes a lock root holding a copy of the repository lock.

 @returns folder holding `chromapm.lock.json`
 */
async function writeLockRoot(): Promise<string> {
  /**
   Folder holding the copied lock.
   */
  const root = join(home, 'lock-root',);
  await mkdir(root, { recursive: true, },);
  await copyFile(join(REPO_ROOT, 'chromapm.lock.json',), join(root, 'chromapm.lock.json',),);
  return root;
}

/**
 Reads one file's text, or empty text before it exists.

 @param path - file path to read

 @returns the file's text, or empty text
 */
async function textOr(path: string,): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    if (Error.isError(error,))
      return '';
    throw error;
  }
}

/**
 Reads the stand-in systemd-run's recorded arguments.

 @returns recorded calls, oldest first
 */
async function systemdRunCalls(): Promise<readonly (readonly string[])[]> {
  return (await textOr(SYSTEMD_RUN_LOG,)).split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },)
    .map(function parsed(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Reads the stand-in qemu-img's recorded conversions.

 @returns recorded calls, oldest first
 */
async function qemuConversions(): Promise<readonly string[]> {
  return (await textOr(QEMU_LOG,)).split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },);
}

//endregion Fixtures

await writeExecutable({
  body: `const { appendFileSync } = require('node:fs');
appendFileSync(${JSON.stringify(SYSTEMD_RUN_LOG,)}, JSON.stringify(process.argv.slice(2)) + '\\n');`,
  name: 'systemd-run',
  sandbox: session,
},);

await describe({
  name: 'the CachyOS dev-tools template',
  concurrency: 1,
  children: [
    it({
      name: 'starts a CachyOS bake and uses the plain CachyOS template when no template stands',
      skip: (process.arch !== 'x64')
        ? 'CachyOS publishes Server Edition images for x86-64 only'
        : false,
      fn: async ctx => {
        /**
         CachyOS dev-tools fixture specification of this host's level.
         */
        const spec = await devToolsCachyosSpec();
        await seedBaseImage(spec, ctx,);
        await writeScenario('cachyos-empty',);
        await writeQemuImg();
        await rm(SYSTEMD_RUN_LOG, { force: true, },);
        await rm(QEMU_LOG, { force: true, },);
        /**
         Lock root the create reads.
         */
        const lockRoot = await writeLockRoot();
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Template path the empty-folder create chose.
         */
        const chosen = await ensureTemplate(spec,);
        /**
         Stem of this level's plain template names.
         */
        const stem = spec.templateFileName.slice(0, -'.qcow2'.length,);
        /**
         Start of the plain template names of this level.
         */
        const plainPrefix = join(IMAGES_DIR, `${stem}-`,);
        expect(chosen.startsWith(plainPrefix,),).toBe(true,);
        expect(await textOr(chosen,),).toBe(WHOLE_TEMPLATE,);
        /**
         CachyOS recipe choice for this lock.
         */
        const choice = await devToolsImageChoiceOf({ spec, },);
        expect(choice.kind,).toBe('dev-tools',);
        if (choice.kind !== 'dev-tools')
          return;
        expect(choice.recipe.script,).toContain('pacman',);
        expect(choice.recipe.script,).not.toContain('apt-get',);
        expect(chosen,).not.toContain(`-${choice.digest}.qcow2`,);
        /**
         Recorded unit starts, one for this create's background bake.
         */
        const calls = await waitForStandInCalls({
          check(recorded,) {
            return recorded.length > 0;
          },
          missing: 'systemd-run start',
          readCalls: systemdRunCalls,
        },);
        /**
         The CachyOS dev-tools bake unit start.
         */
        const bakeCall = calls.find(function isCachyos(args,) {
          return args.includes('--unit=mvm-libvirt-dev-tools-template-bake-cachyos',);
        },);
        expect(bakeCall,).toBeDefined();
        expect(bakeCall,).toContain('--collect',);
        expect(bakeCall,).toContain('bake-dev-tools-template',);
        expect(bakeCall,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${lockRoot}`,);
        expect(bakeCall,).toContain('--setenv=MVM_DEV_TOOLS_SYSTEM=cachyos',);
        /**
         One-line fallback sentence the create logs.
         */
        const line = devToolsPlainFallbackLine({
          plainTemplatePath: chosen,
          root: lockRoot,
          started: true,
          system: 'cachyos',
        },);
        expect(line,).not.toContain('\n',);
        expect(line,).toContain(chosen,);
        expect(line,).toContain('mvm-libvirt-dev-tools-template-bake-cachyos',);
      },
    },),
    it({
      name: 'takes the standing CachyOS dev-tools template without baking or starting a unit',
      skip: (process.arch !== 'x64')
        ? 'CachyOS publishes Server Edition images for x86-64 only'
        : false,
      fn: async ctx => {
        /**
         CachyOS dev-tools fixture specification of this host's level.
         */
        const spec = await devToolsCachyosSpec();
        await seedBaseImage(spec, ctx,);
        await writeScenario('cachyos-standing',);
        await writeQemuImg();
        /**
         Lock root the create reads.
         */
        const lockRoot = await writeLockRoot();
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         CachyOS recipe the lock names.
         */
        const recipe = withVirtualizationTools({
          recipe: await devToolsRecipeOf({
            root: lockRoot,
            system: 'cachyos',
          },),
          system: 'cachyos',
        },);
        /**
         Clock reading the standing template is judged at.
         */
        const nowMs = Date.parse('2026-12-23T12:00:00.000Z',);
        /**
         Standing dev-tools template named by its recipe digest.
         */
        const standing = join(
          IMAGES_DIR,
          datedTemplateFileName({
            digest: recipe.digest,
            spec,
            when: new Date(nowMs,),
          },),
        );
        await writeFile(standing, WHOLE_TEMPLATE,);
        await rm(SYSTEMD_RUN_LOG, { force: true, },);
        await rm(QEMU_LOG, { force: true, },);
        expect(await ensureTemplateAt({ nowMs, spec, },),).toBe(standing,);
        expect(await qemuConversions(),).toEqual([],);
        expect(await systemdRunCalls(),).toEqual([],);
      },
    },),
    it({
      name: 'leaves the Ubuntu dev-tools recipe and unit start what they were',
      fn: async () => {
        /**
         Ubuntu dev-tools fixture specification.
         */
        const ubuntuSpec = devToolsUbuntuSpec();
        /**
         Lock root the create reads.
         */
        const lockRoot = await writeLockRoot();
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Ubuntu recipe choice for this lock.
         */
        const ubuntuChoice = await devToolsImageChoiceOf({ spec: ubuntuSpec, },);
        /**
         Dev-tools resolution for the name ubuntu.
         */
        const resolved = await resolveRegistryImage('ubuntu',);
        expect(resolved.kind,).toBe('registry',);
        if ((resolved.kind === 'registry') && (resolved.spec.osFamily === 'linux')) {
          expect(resolved.spec.devTools,).toBe(true,);
          expect(resolved.spec.devToolsSystem,).toBeUndefined();
        }
        expect(ubuntuChoice.kind,).toBe('dev-tools',);
        if (ubuntuChoice.kind !== 'dev-tools')
          return;
        expect(ubuntuChoice.recipe.script,).toContain('apt-get',);
        expect(ubuntuChoice.recipe.script,).not.toContain('pacman',);
        /**
         CachyOS recipe for the same lock, which must differ from Ubuntu's.
         */
        const cachyosRecipe = await devToolsRecipeOf({
          root: lockRoot,
          system: 'cachyos',
        },);
        expect(cachyosRecipe.digest,).not.toBe(ubuntuChoice.recipe.digest,);
        await rm(SYSTEMD_RUN_LOG, { force: true, },);
        expect(await startDevToolsTemplateBake({
          rl: {
            debug() {},
          },
          root: lockRoot,
        },),).toBe(true,);
        /**
         Recorded unit starts, one for the Ubuntu bake.
         */
        const calls = await waitForStandInCalls({
          check(recorded,) {
            return recorded.length > 0;
          },
          missing: 'systemd-run start',
          readCalls: systemdRunCalls,
        },);
        expect(calls.length,).toBeGreaterThan(0,);
        /**
         The Ubuntu dev-tools bake unit start.
         */
        const bakeCall = calls.find(function isUbuntu(args,) {
          return args.includes('--unit=mvm-libvirt-dev-tools-template-bake',);
        },);
        expect(bakeCall,).toBeDefined();
        expect(bakeCall,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${lockRoot}`,);
        expect(bakeCall,).not.toContain('--setenv=MVM_DEV_TOOLS_SYSTEM=ubuntu',);
      },
    },),
    it({
      name: 'removing an older template of one system leaves the other system\'s alone',
      fn: async () => {
        /**
         CachyOS dev-tools fixture specification, using the v4 level's fields
         so this removal case depends on no host processor report.
         */
        const cachyosSpec = fixtureSpecOf(CACHYOS_DEV_TOOLS_IMAGES.v4,);
        /**
         Ubuntu dev-tools specification.
         */
        const ubuntuSpec = devToolsUbuntuSpec();
        await mkdir(IMAGES_DIR, { recursive: true, },);
        /**
         Older Ubuntu template.
         */
        const oldUbuntu = join(
          IMAGES_DIR,
          datedTemplateFileName({
            digest: OLD_DIGEST,
            spec: ubuntuSpec,
            when: new Date('2026-12-20T00:00:00.000Z',),
          },),
        );
        /**
         Kept Ubuntu template.
         */
        const keptUbuntu = join(
          IMAGES_DIR,
          datedTemplateFileName({
            digest: 'b'.repeat(32,),
            spec: ubuntuSpec,
            when: new Date('2026-12-22T00:00:00.000Z',),
          },),
        );
        /**
         Older CachyOS template.
         */
        const oldCachyos = join(
          IMAGES_DIR,
          datedTemplateFileName({
            digest: OLD_DIGEST,
            spec: cachyosSpec,
            when: new Date('2026-12-20T00:00:00.000Z',),
          },),
        );
        /**
         Kept CachyOS template.
         */
        const keptCachyos = join(
          IMAGES_DIR,
          datedTemplateFileName({
            digest: 'b'.repeat(32,),
            spec: cachyosSpec,
            when: new Date('2026-12-22T00:00:00.000Z',),
          },),
        );
        await Promise.all([
          writeFile(oldUbuntu, 'old ubuntu',),
          writeFile(keptUbuntu, 'kept ubuntu',),
          writeFile(oldCachyos, 'old cachyos',),
          writeFile(keptCachyos, 'kept cachyos',),
        ],);
        await removeOldFixedImageTemplates({
          keepPath: keptCachyos,
          spec: cachyosSpec,
        },);
        expect(await textOr(oldCachyos,),).toBe('',);
        expect(await textOr(keptCachyos,),).toBe('kept cachyos',);
        expect(await textOr(oldUbuntu,),).toBe('old ubuntu',);
        expect(await textOr(keptUbuntu,),).toBe('kept ubuntu',);
        await removeOldFixedImageTemplates({
          keepPath: keptUbuntu,
          spec: ubuntuSpec,
        },);
        expect(await textOr(oldUbuntu,),).toBe('',);
        expect(await textOr(keptUbuntu,),).toBe('kept ubuntu',);
        expect(await textOr(keptCachyos,),).toBe('kept cachyos',);
      },
    },),
  ],
},);

//endregion

await rm(home, { force: true, recursive: true, },);
