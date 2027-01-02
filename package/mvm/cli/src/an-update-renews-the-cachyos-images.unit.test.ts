/**
 What `mvm --backend libvirt update`, with or without `--only-what-changed`,
 does with CachyOS: it renews the base image and the templates that stand, makes
 nothing on a computer that holds nothing of CachyOS, keeps a template a
 guest's disk is built on, and lets no failure of CachyOS keep another image
 from its turn.

 Every bake uses the package's stand-ins: a scripted `qemu-img`, the fake
 `virsh` this package ships and a scripted `fetch`. No network request, real
 image, libvirt domain or guest exists in any case, and every folder lies in a
 disposable home.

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
import spawn, { SubprocessError, } from 'nano-spawn';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { qcow2Header, } from './fixture.qcow2-header.ts';
import type { LinuxImageSpec, } from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { it, } from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-ins

/**
 Workspace root holding the lock copied into the lock root.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-update-cachyos-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);
await installCompiledProgramBuilder({ home, },);

const { templateSession, CLI_PATH, } = await import('./fixture.cli-harness.ts');
await using _session = await templateSession(home,);
process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(import.meta.dirname, 'fixture.fake-virsh.ts',),
],);

/**
 Folder holding a copy of the repository lock.
 */
const LOCK_ROOT = join(home, 'lock-root',);
await mkdir(LOCK_ROOT, { recursive: true, },);
await copyFile(join(REPO_ROOT, 'chromapm.lock.json',), join(LOCK_ROOT, 'chromapm.lock.json',),);
/**
 Stand-in Podman state, for the Podman step of an update that names every image.
 */
const PODMAN_STATE = join(home, 'fake-podman-state',);
await mkdir(PODMAN_STATE, { recursive: true, },);
process.env.MVM_FAKE_PODMAN_DIR = PODMAN_STATE;
process.env.MVM_PODMAN_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(import.meta.dirname, 'fixture.fake-podman.ts',),
],);

/**
 Folder mvm caches images and templates in.
 */
const IMAGES_DIR = join(home, 'cache', 'mvm', 'images',);
/**
 Folder mvm keeps each machine's folder and disk in.
 */
const MACHINES_DIR = join(home, '.local', 'share', 'mvm', 'vms',);
/**
 Log of the stand-in qemu-img conversions.
 */
const QEMU_LOG = join(home, 'qemu-conversions.log',);
/**
 Bytes the stand-in qemu-img writes as a template.
 */
const WHOLE_TEMPLATE = 'whole template written by the stand-in\n';

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  CACHYOS_DEV_TOOLS_IMAGES,
  cachyosPlainImageForHost,
  datedTemplateFileName,
  devToolsRecipeOf,
  IMAGES,
  installedFixedImageTemplates,
  plainTemplateBakeRecipeDigest,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
  renewTheCachyosImagesOfAnUpdate,
  TEMPLATE_BAKE_RECORD_VERSION,
  update,
  writeTemplateBakeRecord,
  withVirtualizationTools,
} = mvm;

/**
 Skips a case, with its reason, on a computer CachyOS publishes no image for.
 */
const X64_ONLY: { readonly skip?: string; } = (process.arch === 'x64')
  ? {}
  : { skip: 'CachyOS publishes Server Edition images for x86-64 only', };

/**
 This computer's level, or the baseline where the cases are skipped.
 */
const LEVEL = (process.arch === 'x64') ? (await cachyosPlainImageForHost()).level : 'plain';
/**
 Plain image of this computer's level.
 */
const PLAIN: LinuxImageSpec = (await cachyosPlainImageForHost({ arch: 'x64', },)).spec;
/**
 Dev-tools image of this computer's level.
 */
const BAKED: LinuxImageSpec = CACHYOS_DEV_TOOLS_IMAGES[LEVEL];
/**
 Digest of the CachyOS recipe the lock names.
 */
const RECIPE_DIGEST = withVirtualizationTools({
  recipe: await devToolsRecipeOf({
    root: LOCK_ROOT,
    system: 'cachyos',
  },),
  system: 'cachyos',
},).digest;
/**
 Digest of a recipe an earlier lock named, written with a fixed letter.
 */
const OLD_DIGEST = 'a'.repeat(32,);
/**
 Base image bytes a case seeds.
 */
const OLD_BYTES = 'CachyOS base image bytes already here\n';
/**
 Base image bytes CachyOS publishes later.
 */
const NEW_BYTES = 'CachyOS base image bytes published later\n';
/**
 Address of the release's checksum list.
 */
const SUMS_URL = new URL('SHA256SUMS', PLAIN.url,).href;
/**
 Moment each seeded template was baked.
 */
const SEEDED_AT = new Date('2026-12-20T00:00:00.000Z',);

//endregion Disposable home and stand-ins

//region Fixtures

/**
 SHA-256 of one text.

 @param text - bytes to hash

 @returns lower-case hexadecimal digest
 */
function sha256Of(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Empties the world and sets the stand-ins one case uses.

 @param failingConversion - which bake the stand-in qemu-img refuses to convert

 @param only - image names the update is limited to, absent for every image

 @param lockRoot - folder the dev-tools lock is looked for in
 */
async function resetWorld({
  failingConversion = 'none',
  failingOther = false,
  lockRoot = LOCK_ROOT,
  only = 'cachyos,cachyos-plain',
}: {
  readonly failingConversion?: 'both' | 'dev-tools' | 'none' | 'plain';
  readonly failingOther?: boolean;
  readonly lockRoot?: string;
  readonly only?: string;
} = {},): Promise<void> {
  await rm(IMAGES_DIR, { force: true, recursive: true, },);
  await rm(MACHINES_DIR, { force: true, recursive: true, },);
  await mkdir(IMAGES_DIR, { recursive: true, },);
  await mkdir(MACHINES_DIR, { recursive: true, },);
  await writeFile(QEMU_LOG, '',);
  /**
   Fake virsh state of this case.
   */
  const state = join(home, 'virsh-state',);
  await rm(state, { force: true, recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await writeFile(
    join(state, 'scenario.json',),
    JSON.stringify({ domains: [], },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  /**
   Path of the stand-in qemu-img.
   */
  const qemuImg = join(home, 'qemu-img',);
  await writeFile(
    qemuImg,
    `#!${process.execPath}
const { appendFileSync, writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
const target = args.at(-1);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') {
  const kind = target.includes('template-cachyos') ? (/-[0-9a-f]{32}/.test(target) ? 'dev-tools' : 'plain') : 'other';
  const failing = ${JSON.stringify(failingConversion,)};
  const failingOther = ${JSON.stringify(failingOther,)};
  if ((kind === 'other' && failingOther) || (kind !== 'other' && (failing === 'both' || failing === kind))) {
    process.stderr.write('stand-in qemu-img refuses the ' + kind + ' conversion');
    process.exit(1);
  }
  writeFileSync(target, ${JSON.stringify(WHOLE_TEMPLATE,)});
  appendFileSync(${JSON.stringify(QEMU_LOG,)}, kind + '\\n');
}
`,
  );
  await chmod(qemuImg, 0o700,);
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
  process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
  if (only === '')
    Reflect.deleteProperty(process.env, 'MVM_TEST_UPDATE_ONLY_IMAGES',);
  else
    process.env.MVM_TEST_UPDATE_ONLY_IMAGES = only;
}

/**
 The bakes the stand-in qemu-img converted, by kind.

 @returns kinds, oldest first
 */
async function conversions(): Promise<readonly string[]> {
  return (await readFile(QEMU_LOG, 'utf8',)).split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },);
}

/**
 Writes the base image CachyOS published when the templates were baked.
 */
async function seedBaseImage(): Promise<void> {
  await writeFile(join(IMAGES_DIR, PLAIN.fileName,), OLD_BYTES,);
}

/**
 Seeds one standing template with its bake record.

 @param digest - recipe digest of a dev-tools template, absent for a plain one

 @returns path of the template
 */
async function seedTemplate({ digest, }: { readonly digest?: string; } = {},): Promise<string> {
  /**
   Image the template is of.
   */
  const spec = (digest === undefined) ? PLAIN : BAKED;
  /**
   Path of the seeded template.
   */
  const templatePath = join(
    IMAGES_DIR,
    datedTemplateFileName({
      ...((digest === undefined) ? {} : { digest, }),
      spec,
      when: SEEDED_AT,
    },),
  );
  await writeFile(templatePath, 'seeded template\n',);
  await writeTemplateBakeRecord({
    record: {
      bakeRecipeDigest: digest ?? plainTemplateBakeRecipeDigest(spec,),
      bakedAt: SEEDED_AT.toISOString(),
      baseImageDigest: sha256Of(OLD_BYTES,),
      version: TEMPLATE_BAKE_RECORD_VERSION,
    },
    templatePath,
  },);
  return templatePath;
}

/**
 The address a `fetch` argument names.

 @param input - first argument of `fetch`

 @returns the address as text
 */
function urlOf(input: Parameters<typeof fetch>[0],): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 Answers CachyOS's two addresses with one release, and refuses every other
 address it was not given.

 The checksum list line is a hand-written stand-in in the form
 `published-image-digests.ts` reads, not a capture of CachyOS's release.

 @param ctx - restores `fetch` when the case ends

 @param bytes - image CachyOS publishes, absent when it cannot be reached

 @param others - other addresses answered, with their bodies

 @returns every address asked for
 */
function publish(
  ctx: TestContext,
  bytes?: string,
  others: ReadonlyMap<string, string> = new Map(),
): readonly string[] {
  /**
   Addresses asked for, in order.
   */
  const urls: string[] = [];
  ctx.sinon.stub(globalThis, 'fetch',)
    .callsFake(async function answer(input,): Promise<Response> {
      /**
       Address of this request.
       */
      const url = urlOf(input,);
      urls.push(url,);
      /**
       Body of an address outside CachyOS's release.
       */
      const other = others.get(url,);
      if (other !== undefined)
        return new Response(other, { headers: { 'content-length': String(other.length,), }, },);
      if ((bytes !== undefined) && (url === SUMS_URL))
        return new Response(`${sha256Of(bytes,)}  ${PLAIN.fileName}\n`,);
      if ((bytes !== undefined) && (url === PLAIN.url))
        return new Response(bytes, { headers: { 'content-length': String(bytes.length,), }, },);
      throw new Error(`the stand-in has no answer for ${url}`,);
    },);
  return urls;
}

/**
 Paths of the templates of one image.

 @param spec - image whose templates are listed

 @returns paths, newest first
 */
async function templatesOf(spec: LinuxImageSpec,): Promise<readonly string[]> {
  return (await installedFixedImageTemplates(spec,)).map(function pathOf({ path, },) {
    return path;
  },);
}

/**
 What a failing update says.

 @param onlyWhatChanged - which form of the update runs

 @returns the message the update rejected with, or a sentence saying it did not
 */
async function failureOfUpdate({ onlyWhatChanged, }: { readonly onlyWhatChanged: boolean; },): Promise<string> {
  try {
    await update({ onlyWhatChanged, },);
  }
  catch (error) {
    if (Error.isError(error,))
      return error.message;
    throw error;
  }
  return 'the update reported no failure';
}

//endregion Fixtures

await describe({
  name: 'what an update does with CachyOS',
  concurrency: 1,
  children: [
    it({
      name: 'asks CachyOS nothing and makes nothing when nothing of CachyOS is here',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        /**
         Addresses asked for.
         */
        const urls = publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        await update();
        expect(urls,).toEqual([],);
        expect(await conversions(),).toEqual([],);
      },
    },),
    it({
      name: 'renews a base image standing alone only when CachyOS publishes other bytes, and bakes nothing',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        /**
         Addresses asked for while CachyOS still publishes the same bytes.
         */
        const unchanged = publish(ctx, OLD_BYTES,);
        await update({ onlyWhatChanged: true, },);
        expect(unchanged,).toEqual([SUMS_URL,],);
        ctx.sinon.restore();
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        expect(await readFile(join(IMAGES_DIR, PLAIN.fileName,), 'utf8',),).toBe(NEW_BYTES,);
        expect(await conversions(),).toEqual([],);
      },
    },),
    it({
      name: 'keeps an unchanged plain template in the daily command, then replaces it and bakes no dev tools',
      ...X64_ONLY,
      fn: async ctx => {
        // Every image, as the daily update runs it: the others' publishers are not
        // answered, so each of them stays as it is.
        await resetWorld({ only: '', },);
        await writeFile(
          join(PODMAN_STATE, 'state.json',),
          JSON.stringify({
            builds: [],
            containers: [],
            images: [{
              Created: 1,
              RepoTags: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:${(await devToolsRecipeOf({ root: LOCK_ROOT, },)).digest}`,],
            },],
          },),
        );
        await seedBaseImage();
        /**
         Plain template standing before the update.
         */
        const old = await seedTemplate();
        /**
         Addresses asked for while CachyOS still publishes the same bytes.
         */
        const unchanged = publish(ctx, OLD_BYTES,);
        await update({ onlyWhatChanged: true, },);
        expect(unchanged,).toContain(SUMS_URL,);
        expect(unchanged,).not.toContain(PLAIN.url,);
        expect(await templatesOf(PLAIN,),).toEqual([old,],);
        ctx.sinon.restore();
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        /**
         Plain templates after the replacement.
         */
        const after = await templatesOf(PLAIN,);
        expect(after,).toHaveLength(1,);
        expect(after,).not.toContain(old,);
        expect(await templatesOf(BAKED,),).toEqual([],);
        expect(await conversions(),).toEqual(['plain',],);
      },
    },),
    it({
      name: 'replaces a dev-tools template standing alone when its base changed, and makes no plain template',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        /**
         Dev-tools template standing before the update.
         */
        const old = await seedTemplate({ digest: RECIPE_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        /**
         Dev-tools templates after the update.
         */
        const after = await templatesOf(BAKED,);
        expect(after,).toHaveLength(1,);
        expect(after,).not.toContain(old,);
        expect(await templatesOf(PLAIN,),).toEqual([],);
        expect(await conversions(),).toEqual(['dev-tools',],);
      },
    },),
    it({
      name: 'bakes a dev-tools template again when only the recipe changed, and then keeps it',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        await seedTemplate({ digest: OLD_DIGEST, },);
        /**
         Addresses asked for across both updates.
         */
        const urls = publish(ctx, OLD_BYTES,);
        await update({ onlyWhatChanged: true, },);
        /**
         Dev-tools template the changed recipe led to.
         */
        const after = await templatesOf(BAKED,);
        expect(after,).toHaveLength(1,);
        expect(after[0],).toContain(RECIPE_DIGEST,);
        await update({ onlyWhatChanged: true, },);
        expect(await templatesOf(BAKED,),).toEqual(after,);
        expect(await conversions(),).toEqual(['dev-tools',],);
        expect(urls,).not.toContain(PLAIN.url,);
      },
    },),
    it({
      name: 'keeps the old template a guest\'s disk is built on',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        /**
         Template a guest's disk names as its backing file.
         */
        const old = await seedTemplate();
        await mkdir(join(MACHINES_DIR, 'guest-a',), { recursive: true, },);
        await writeFile(join(MACHINES_DIR, 'guest-a', 'disk.qcow2',), qcow2Header(old,),);
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        /**
         Plain templates after the update.
         */
        const after = await templatesOf(PLAIN,);
        expect(after,).toHaveLength(2,);
        expect(after,).toContain(old,);
      },
    },),
    it({
      name: 'leaves a dev-tools template as it is where no lock is found, and bakes no plain one in its place',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({ lockRoot: home, },);
        await seedBaseImage();
        /**
         Dev-tools template standing before the updates.
         */
        const old = await seedTemplate({ digest: RECIPE_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        await update();
        expect(await templatesOf(BAKED,),).toEqual([old,],);
        expect(await templatesOf(PLAIN,),).toEqual([],);
        expect(await conversions(),).toEqual([],);
      },
    },),
    it({
      name: 'without the flag downloads the image again and bakes both standing templates',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        /**
         Plain template standing before the update.
         */
        const oldPlain = await seedTemplate();
        /**
         Dev-tools template of an earlier recipe.
         */
        const oldBaked = await seedTemplate({ digest: OLD_DIGEST, },);
        /**
         Addresses asked for.
         */
        const urls = publish(ctx, OLD_BYTES,);
        await update();
        expect(urls,).toContain(PLAIN.url,);
        expect(await templatesOf(PLAIN,),).not.toContain(oldPlain,);
        expect(await templatesOf(BAKED,),).not.toContain(oldBaked,);
        expect(await conversions(),).toEqual(['plain', 'dev-tools',],);
      },
    },),
    it({
      name: 'without the flag bakes no dev tools for whoever has only the plain template',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        await seedTemplate();
        publish(ctx, OLD_BYTES,);
        await update();
        expect(await templatesOf(BAKED,),).toEqual([],);
        expect(await conversions(),).toEqual(['plain',],);
      },
    },),
    it({
      name: 'renews only the CachyOS image the test hook names',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({ only: 'cachyos-plain', },);
        await seedBaseImage();
        await seedTemplate();
        /**
         Dev-tools template the hook leaves out.
         */
        const oldBaked = await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        expect(await templatesOf(BAKED,),).toEqual([oldBaked,],);
        expect(await conversions(),).toEqual(['plain',],);
        ctx.sinon.restore();
        // The other way round: the hook names the dev-tools image alone.
        await resetWorld({ only: 'cachyos', },);
        await seedBaseImage();
        /**
         Plain template the hook leaves out.
         */
        const oldPlain = await seedTemplate();
        await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        await update({ onlyWhatChanged: true, },);
        expect(await templatesOf(PLAIN,),).toEqual([oldPlain,],);
        expect(await conversions(),).toEqual(['dev-tools',],);
      },
    },),
    it({
      name: 'bakes the dev tools and renews another image when the plain bake failed, and fails',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({
          failingConversion: 'plain',
          only: 'alpine,cachyos,cachyos-plain',
        },);
        /**
         Alpine, whose base image is here and whose template is not.
         */
        const { alpine, } = IMAGES;
        if ((alpine === undefined) || (alpine.osFamily !== 'linux'))
          throw new Error('the registry holds no Linux alpine entry any more',);
        ctx.sinon.stub(alpine, 'integrity',)
          .value({ algorithm: 'sha256', hex: sha256Of(OLD_BYTES,), },);
        await writeFile(join(IMAGES_DIR, alpine.fileName,), OLD_BYTES,);
        await seedBaseImage();
        await seedTemplate();
        await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        /**
         What the update reported.
         */
        const message = await failureOfUpdate({ onlyWhatChanged: true, },);
        expect(message,).toContain('renewing the cachyos-plain template failed',);
        expect(message,).not.toContain('renewing the cachyos template failed',);
        expect((await templatesOf(BAKED,))[0],).toContain(RECIPE_DIGEST,);
        expect(await installedFixedImageTemplates(alpine,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'renews the plain template when the dev-tools bake failed, and fails',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({ failingConversion: 'dev-tools', },);
        await seedBaseImage();
        /**
         Plain template standing before the update.
         */
        const oldPlain = await seedTemplate();
        await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        /**
         What the update reported.
         */
        const message = await failureOfUpdate({ onlyWhatChanged: true, },);
        expect(message,).toContain('renewing the cachyos template failed',);
        expect(message,).not.toContain('renewing the cachyos-plain template failed',);
        expect(await templatesOf(PLAIN,),).not.toContain(oldPlain,);
      },
    },),
    it({
      name: 'names both templates when both bakes failed',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({ failingConversion: 'both', },);
        await seedBaseImage();
        await seedTemplate();
        await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES,);
        /**
         What the update reported.
         */
        const message = await failureOfUpdate({ onlyWhatChanged: true, },);
        expect(message,).toContain('renewing the cachyos-plain template failed',);
        expect(message,).toContain('renewing the cachyos template failed',);
      },
    },),
    it({
      name: 'names each failed image on its own line, renews the other CachyOS template, and fails when CachyOS and another image failed',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({
          failingConversion: 'dev-tools',
          failingOther: true,
          only: 'alpine,cachyos,cachyos-plain',
        },);
        /**
         Alpine, whose base image changes and whose template bake fails.
         */
        const { alpine, } = IMAGES;
        if ((alpine === undefined) || (alpine.osFamily !== 'linux'))
          throw new Error('the registry holds no Linux alpine entry any more',);
        ctx.sinon.stub(alpine, 'integrity',)
          .value({ algorithm: 'sha256', hex: sha256Of(NEW_BYTES,), },);
        await seedBaseImage();
        /**
         Plain template standing before the update, which succeeds.
         */
        const oldPlain = await seedTemplate();
        /**
         Dev-tools template standing before the update, whose bake fails.
         */
        const oldBaked = await seedTemplate({ digest: OLD_DIGEST, },);
        publish(ctx, NEW_BYTES, new Map([[alpine.url, NEW_BYTES,],],),);
        /**
         What the failed update reported.
         */
        const message = await failureOfUpdate({ onlyWhatChanged: true, },);
        /**
         One line for each failed image, with neither failure sharing a line.
         */
        const lines = message.split('\n',);
        /**
         Line naming the failed CachyOS template.
         */
        const cachyosLine = lines.find(function namesCachyos(line,) {
          return line.includes('renewing the cachyos template failed',);
        },);
        /**
         Line naming the failed Alpine image.
         */
        const alpineLine = lines.find(function namesAlpine(line,) {
          return line.includes('alpine',);
        },);
        expect(cachyosLine,).toBeDefined();
        expect(alpineLine,).toBeDefined();
        expect(cachyosLine,).not.toBe(alpineLine,);
        expect((await templatesOf(PLAIN,))[0],).not.toBe(oldPlain,);
        expect(await templatesOf(BAKED,),).toEqual([oldBaked,],);
      },
    },),
    it({
      name: 'without the flag renews another image when CachyOS cannot be reached, fails, and bakes over no old base',
      ...X64_ONLY,
      fn: async ctx => {
        await resetWorld({ only: 'alpine,cachyos,cachyos-plain', },);
        /**
         Alpine, which the update downloads and bakes after CachyOS had failed.
         */
        const { alpine, } = IMAGES;
        if ((alpine === undefined) || (alpine.osFamily !== 'linux'))
          throw new Error('the registry holds no Linux alpine entry any more',);
        ctx.sinon.stub(alpine, 'integrity',)
          .value({ algorithm: 'sha256', hex: sha256Of(NEW_BYTES,), },);
        await seedBaseImage();
        /**
         Plain template standing before the update.
         */
        const old = await seedTemplate();
        publish(ctx, undefined, new Map([[alpine.url, NEW_BYTES,],],),);
        /**
         What the update reported.
         */
        const message = await failureOfUpdate({ onlyWhatChanged: false, },);
        expect(message,).toContain('renewing the CachyOS base image failed',);
        expect(await templatesOf(PLAIN,),).toEqual([old,],);
        // The one conversion is alpine's: CachyOS baked nothing over the old base.
        expect(await conversions(),).toEqual(['other',],);
        expect(await installedFixedImageTemplates(alpine,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'ends the mvm command with a failing status when a CachyOS bake failed',
      ...X64_ONLY,
      fn: async () => {
        await resetWorld({ failingConversion: 'plain', },);
        await seedBaseImage();
        await seedTemplate();
        /**
         Module giving the command its own stand-in `fetch`.
         */
        const stub = join(home, 'publish-new-bytes.mjs',);
        await writeFile(
          stub,
          `globalThis.fetch = async (input) => new Response(String(input) === ${JSON.stringify(SUMS_URL,)}
  ? ${JSON.stringify(`${sha256Of(NEW_BYTES,)}  ${PLAIN.fileName}\n`,)}
  : ${JSON.stringify(NEW_BYTES,)});
`,
        );
        /**
         Exit status and output of the command.
         */
        const run = await (async function command(): Promise<{ output: string; status: number; }> {
          try {
            /**
             Finished command.
             */
            const done = await finishedInTime({
              running: spawn(
                process.execPath,
                ['--import', stub, CLI_PATH, '--backend', 'libvirt', 'update', '--only-what-changed',],
              ),
            },);
            return { output: done.output, status: 0, };
          }
          catch (error) {
            if (!(error instanceof SubprocessError))
              throw error;
            return { output: error.output, status: error.exitCode ?? (-1), };
          }
        })();
        expect(run.status,).toBe(1,);
        expect(run.output,).toContain('renewing the cachyos-plain template failed',);
      },
    },),
    it({
      name: 'leaves CachyOS alone on a computer it publishes no image for',
      fn: async ctx => {
        await resetWorld();
        await seedBaseImage();
        /**
         Addresses asked for.
         */
        const urls = publish(ctx, NEW_BYTES,);
        await renewTheCachyosImagesOfAnUpdate({
          arch: 'arm64',
          names: ['cachyos', 'cachyos-plain',],
          onlyWhatChanged: true,
        },);
        expect(urls,).toEqual([],);
      },
    },),
  ],
},);

await rm(home, { force: true, recursive: true, },);
