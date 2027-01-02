/**
 `mvm --backend libvirt update --only-what-changed` downloads a base image only
 when its publisher offers other bytes, rebuilds a template only when its base
 image or bake recipe changed, renews an aged Windows evaluation template, and
 leaves one unreachable publisher with one line while the others go on.

 Every case uses the package's stand-ins: a scripted `qemu-img`, the fake
 `virsh` this package ships, and a scripted `fetch`. No network request, real
 image, libvirt domain or guest exists in any case. HOME and XDG_CACHE_HOME
 point at a disposable directory, because the images folder is derived from them
 when the package loads.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type TestContext,
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import type {
  FixedImageSpec,
  LinuxImageSpec,
  WindowsImageSpec,
} from '../dist/final/node/index.mjs';
import {
  it,
  LAST_RESORT_MS,
} from './fixture.test-limits.ts';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its cache and data folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-update-only-what-changed-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
await installCompiledProgramBuilder({ home, },);
/**
 Stand-in Podman state directory for the update's dev-tools image step.
 */
const FAKE_PODMAN_STATE = join(
  home,
  'fake-podman-state',
);
await mkdir(
  FAKE_PODMAN_STATE,
  { recursive: true, },
);
process.env.MVM_FAKE_PODMAN_DIR = FAKE_PODMAN_STATE;
process.env.MVM_PODMAN_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(
    import.meta.dirname,
    'fixture.fake-podman.ts',
  ),
],);

/**
 Folder holding a copy of the repository's lock so a dev-tools recipe can be
 read without the checkout's own path.
 */
const LOCK_ROOT = join(
  home,
  'lock-root',
);
await mkdir(
  LOCK_ROOT,
  { recursive: true, },
);
await copyFile(
  join(
    await findRootCached({ marker: PNPM_WORKSPACE, },),
    'chromapm.lock.json',
  ),
  join(
    LOCK_ROOT,
    'chromapm.lock.json',
  ),
);
process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;

// Set HOME before the harness loads mvm and its process-wide paths.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when a bake starts a guest.
 */
await using _session = await templateSession(home,);

/**
 Folder mvm caches images and baked templates in.
 */
const IMAGES_DIR = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 Folder mvm keeps compiled dev-tools program archives in.
 */
const COMPILED_PROGRAMS_DIR = join(
  home,
  'cache',
  'mvm',
  'compiled-programs',
);

/**
 Folder mvm keeps each machine's folder and disk in.
 */
const MACHINES_DIR = join(
  home,
  '.local',
  'share',
  'mvm',
  'vms',
);

/**
 Folder for the stand-in `qemu-img` executable and its call record.
 */
const BIN_DIR = join(
  home,
  'bin',
);

/**
 Record of every `qemu-img` invocation.
 */
const QEMU_RECORD = join(
  home,
  'records',
  'qemu-img-calls.jsonl',
);

/**
 Bytes the stand-in `qemu-img` writes when it converts a template.
 */
const WHOLE_TEMPLATE = 'a whole template written by the stand-in\n';

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(
    import.meta.dirname,
    'fixture.fake-virsh.ts',
  ),
],);

await mkdir(
  BIN_DIR,
  { recursive: true, },
);
await mkdir(
  join(
    home,
    'records',
  ),
  { recursive: true, },
);
await writeFile(
  QEMU_RECORD,
  '',
);
/**
 Path of the stand-in `qemu-img`.
 */
const QEMU_IMG = join(
  BIN_DIR,
  'qemu-img',
);
await writeFile(
  QEMU_IMG,
  `#!${process.execPath}
const { appendFileSync, writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
appendFileSync(${JSON.stringify(QEMU_RECORD,)}, JSON.stringify(args) + '\\n');
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
`,
);
await chmod(
  QEMU_IMG,
  0o700,
);
process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([QEMU_IMG,],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
  claimDevToolsTemplateBake,
  devToolsRecipeOf,
  IMAGES,
  installedFixedImageTemplates,
  plainTemplateBakeRecipeDigest,
  plainTemplateFreshness,
  PODMAN_DEV_TOOLS_BAKE_LOCK_IMAGE,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
  TEMPLATE_BAKE_RECORD_VERSION,
  update,
  updatePodmanDevToolsImage,
  WINDOWS_EVALUATION_RENEWAL_AGE_MS,
  WINDOWS_PLAIN_IMAGES,
  windowsEvaluationTemplateIsDue,
  writeTemplateBakeRecord,
  withVirtualizationTools,
} = mvm;

/**
 One registry image, refusing a name the registry no longer holds or an image
 without one fixed file to download.

 @param name - registry image name

 @returns its fixed image specification
 */
function fixedImageOf(name: string,): FixedImageSpec {
  /**
   Registry lookup.
   */
  const spec = IMAGES[name];
  if ((spec === undefined) || (spec.osFamily === 'reactos'))
    throw new Error(`the registry holds no fixed image named ${name} any more`,);
  return spec;
}

/**
 One plain Windows image, refusing a name the registry no longer holds.

 @param name - registry name of a plain Windows image

 @returns its Windows image specification
 */
function plainWindowsSpecOf(name: string,): WindowsImageSpec {
  /**
   Registry lookup.
   */
  const spec = WINDOWS_PLAIN_IMAGES[name];
  if (spec === undefined)
    throw new Error(`the registry holds no plain Windows image named ${name} any more`,);
  return spec;
}

/**
 Alpine image the cases seed.
 */
const ALPINE = fixedImageOf('alpine',);

/**
 Fedora image the cases seed.
 */
const FEDORA = fixedImageOf('fedora',);

/**
 One Linux registry image, refusing a name whose entry is not Linux.

 @param name - registry image name

 @returns its Linux image specification
 */
function linuxImageOf(name: string,): LinuxImageSpec {
  /**
   Registry entry looked up by name.
   */
  const spec = fixedImageOf(name,);
  if (spec.osFamily !== 'linux')
    throw new Error(`the registry image named ${name} is not a Linux image any more`,);
  return spec;
}

/**
 Dev-tools Ubuntu image whose shared base image changes.
 */
const UBUNTU = linuxImageOf('ubuntu',);

/**
 Plain Ubuntu image sharing the Ubuntu base image.
 */
const UBUNTU_PLAIN = fixedImageOf('ubuntu-plain',);

/**
 Registry images a plain-image case seeds.
 */
const SEEDED_SPECS = [
  ALPINE,
  FEDORA,
  UBUNTU_PLAIN,
] as const;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 SHA-256 of one text, as a digest a fixed registry entry names.

 @param text - bytes to hash

 @returns lower-case hexadecimal SHA-256
 */
function sha256Of(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Bytes a seeded base image holds before this case changes it.

 @param spec - image whose base file is seeded

 @returns made-up base image bytes
 */
function baseBytesOf(spec: { readonly fileName: string; },): string {
  return `base image bytes of ${spec.fileName}\n`;
}

/**
 Replacement base image bytes a case gives one image.

 @param spec - image whose base bytes change

 @returns made-up replacement bytes
 */
function replacementBytesOf(spec: { readonly fileName: string; },): string {
  return `replacement bytes of ${spec.fileName}\n`;
}

/**
 Clears the images, machines and stand-in records folders.

 @returns nothing; the folders stand empty
 */
async function resetWorld(): Promise<void> {
  await Promise.all([
    rm(
      IMAGES_DIR,
      {
        force: true,
        recursive: true,
      },
    ),
    rm(
      COMPILED_PROGRAMS_DIR,
      {
        force: true,
        recursive: true,
      },
    ),
    rm(
      MACHINES_DIR,
      {
        force: true,
        recursive: true,
      },
    ),
  ],);
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await mkdir(
    MACHINES_DIR,
    { recursive: true, },
  );
  await writeFile(
    QEMU_RECORD,
    '',
  );
}

/**
 Writes a fresh stand-in `virsh` scenario for one template bake.

 @param name - folder name unique to this bake

 @returns the scenario folder
 */
async function writeScenario(name: string,): Promise<string> {
  /**
   The stand-in's state folder.
   */
  const state = join(
    home,
    name,
  );
  await rm(
    state,
    {
      force: true,
      recursive: true,
    },
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify({
      domains: [],
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  return state;
}

/**
 Stubs one registry image's integrity to the digest of chosen bytes.

 @param ctx - restores the registry stub when the case ends

 @param spec - registry image whose integrity is stubbed

 @param bytes - bytes the image's cached file holds
 */
function setFixedDigest(
  ctx: TestContext,
  spec: FixedImageSpec,
  bytes: string,
): void {
  ctx.sinon.stub(spec, 'integrity',)
    .value({
      algorithm: 'sha256',
      hex: sha256Of(bytes,),
    },);
}

/**
 Seeds a base image file, its undated template and the template's bake record
 without baking anything.

 @param spec - plain image specification

 @param bytes - base image bytes seeded

 @returns path of the seeded template
 */
async function seedPlainImage(
  {
    bytes,
    spec,
  }: {
    readonly bytes?: string;
    readonly spec: (typeof SEEDED_SPECS)[number];
  },
): Promise<string> {
  /**
   Base image bytes seeded unless this case names its own.
   */
  const baseBytes = bytes ?? baseBytesOf(spec,);
  await writeFile(
    join(
      IMAGES_DIR,
      spec.fileName,
    ),
    baseBytes,
  );
  /**
   Path of the seeded undated template.
   */
  const templatePath = join(
    IMAGES_DIR,
    spec.templateFileName,
  );
  await writeFile(
    templatePath,
    `old template bytes of ${spec.templateFileName}\n`,
  );
  await writeTemplateBakeRecord({
    record: {
      bakeRecipeDigest: plainTemplateBakeRecipeDigest(spec,),
      bakedAt: new Date().toISOString(),
      baseImageDigest: sha256Of(baseBytes,),
      version: TEMPLATE_BAKE_RECORD_VERSION,
    },
    templatePath,
  },);
  return templatePath;
}

/**
 The `qemu-img` argument lists recorded since the record was last cleared.

 @returns every argument list, oldest first
 */
async function qemuCalls(): Promise<readonly (readonly string[])[]> {
  /**
   Recorded lines.
   */
  const text = await readFile(
    QEMU_RECORD,
    'utf8',
  );
  if (text.trim() === '')
    return [];
  return text.trim()
    .split('\n',)
    .map(function parseCall(line,) {
      /**
       Parsed argument list, expected to hold strings.
       */
      const parsed: unknown = JSON.parse(line,);
      if ((!Array.isArray(parsed,)) || (!parsed.every(function isText(item,) {
        return ((typeof item) === 'string');
      },)))
        throw new Error('expected qemu-img arguments to be a string list',);
      return parsed;
    },);
}

/**
 Milliseconds between two counts of the looks at a held bake lock.
 */
const LOCK_LOOK_COUNT_MS = 20;

/**
 Waits until a held bake lock has been looked at twice.

 @param looks - looks made so far

 @returns whether two came before the last-resort bound
 */
async function lookedTwice(looks: () => number,): Promise<boolean> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    if (looks() >= 2)
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one pause between counts
    await wait(LOCK_LOOK_COUNT_MS,);
  }
  return false;
}

/**
 Number of whole template conversions a case ran.

 @returns count of `qemu-img convert` calls
 */
async function conversionsRan(): Promise<number> {
  return (await qemuCalls()).filter(function isConvert(args,) {
    return args[0] === 'convert';
  },).length;
}

/**
 Records the stand-in Podman state with the current dev-tools image already built.

 @param current - image reference the recipe digest names
 */
async function seedPodmanCurrent(current: string,): Promise<void> {
  await writeFile(
    join(
      FAKE_PODMAN_STATE,
      'state.json',
    ),
    JSON.stringify({
      builds: [],
      containers: [],
      images: [{ Created: Math.floor(Date.now() / 1_000), RepoTags: [current,], },],
    }),
  );
}

/**
 The URL a `fetch` argument names.

 @param input - first fetch argument

 @returns the URL as text
 */
function urlOf(input: Parameters<typeof fetch>[0],): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 What a path holds, or why it could not be read.

 @param path - absolute path to read

 @returns the bytes as text, or the failure's message
 */
async function contentOf(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return `unreadable: ${error.message}`;
    throw error;
  }
}

/**
 Selects the registry images one update renews through the package's test hook.

 @param names - comma-separated registry names

 @returns async disposable clearing the hook
 */
async function onlyImages(names: string,): Promise<AsyncDisposable> {
  process.env.MVM_TEST_UPDATE_ONLY_IMAGES = names;
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      Reflect.deleteProperty(
        process.env,
        'MVM_TEST_UPDATE_ONLY_IMAGES',
      );
    },
  };
}

/**
 A scripted `fetch` that records every URL and answers only the bodies it was
 given.

 @param answers - URL to response body

 @returns fetch replacement and the URLs it was asked for
 */
function scriptedFetch(answers: ReadonlyMap<string, string>,): {
  readonly fetch: typeof fetch;
  readonly urls: string[];
} {
  /**
   URLs this stub was asked for, in order.
   */
  const urls: string[] = [];
  return {
    fetch: async function answer(input,): Promise<Response> {
      /**
       URL this request names.
       */
      const url = urlOf(input,);
      urls.push(url,);
      /**
       Scripted body for this URL.
       */
      const body = answers.get(url,);
      if (body === undefined)
        throw new Error(`the stand-in has no answer for ${url}`,);
      return new Response(
        body,
        {
          headers: { 'content-length': String(body.length,), },
          status: 200,
        },
      );
    } as typeof fetch,
    urls,
  };
}

/**
 The stamp a dated template name carries for one clock reading.

 @param when - bake clock reading

 @returns the ISO stamp with clock colons written as dashes
 */
function stampOf(when: Date,): string {
  return when.toISOString()
    .replaceAll(
    ':',
    '-',
    );
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'update --only-what-changed',
      children: [
        it({
          name: 'downloads nothing, bakes nothing and installs nothing when no base image or recipe changed',
          fn: async ctx => {
            await resetWorld();
            /**
             Seeded template paths by registry name.
             */
            const templates = new Map<string, string>();
            for (const [name, spec,] of [
              ['alpine', ALPINE,],
              ['fedora', FEDORA,],
              ['ubuntu-plain', UBUNTU_PLAIN,],
            ] as const) {
              setFixedDigest(
                ctx,
                spec,
                baseBytesOf(spec,),
              );
              templates.set(
                name,
                // oxlint-disable-next-line no-await-in-loop -- one seeded image after the other
                await seedPlainImage({
                  bytes: baseBytesOf(spec,),
                  spec,
                },),
              );
            }
            /**
             URLs a fetch call asked for, empty when none did.
             */
            const fetched = scriptedFetch(new Map<string, string>(),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            await using _only = await onlyImages('alpine,fedora,ubuntu-plain',);

            await update({ onlyWhatChanged: true, },);

            expect(fetched.urls,).toEqual([],);
            expect(await qemuCalls(),).toEqual([],);
            for (const [name, spec,] of [
              ['alpine', ALPINE,],
              ['fedora', FEDORA,],
              ['ubuntu-plain', UBUNTU_PLAIN,],
            ] as const) {
              // oxlint-disable-next-line no-await-in-loop -- one seeded image checked after the other
              const installed = await installedFixedImageTemplates(spec,);
              expect(installed,).toHaveLength(1,);
              expect(installed[0]?.path,).toBe(templates.get(name,),);
              /**
               Path of the seeded base image.
               */
              const basePath = join(IMAGES_DIR, spec.fileName,);
              // oxlint-disable-next-line no-await-in-loop -- one seeded image checked after the other
              expect(await contentOf(basePath,),).toBe(baseBytesOf(spec,),);
            }
            expect((await readdir(IMAGES_DIR,)).filter(function isHidden(name,) {
              return name.startsWith('.',);
            },),).toEqual([],);
          },
        },),
        it({
          name: 'renews exactly the image whose base image changed and its templates',
          fn: async ctx => {
            await resetWorld();
            /**
             Seeded template paths by registry name.
             */
            const before = new Map<string, string>();
            for (const [name, spec,] of [
              ['alpine', ALPINE,],
              ['fedora', FEDORA,],
              ['ubuntu-plain', UBUNTU_PLAIN,],
            ] as const) {
              before.set(
                name,
                // oxlint-disable-next-line no-await-in-loop -- one seeded image after the other
                await seedPlainImage({
                  bytes: baseBytesOf(spec,),
                  spec,
                },),
              );
            }
            /**
             Replacement bytes for Alpine alone.
             */
            const replacement = replacementBytesOf(ALPINE,);
            setFixedDigest(
              ctx,
              ALPINE,
              replacement,
            );
            setFixedDigest(
              ctx,
              FEDORA,
              baseBytesOf(FEDORA,),
            );
            setFixedDigest(
              ctx,
              UBUNTU_PLAIN,
              baseBytesOf(UBUNTU_PLAIN,),
            );
            await writeScenario('virsh-state-alpine-renewal',);
            /**
             Scripted answers: only Alpine's publisher offers other bytes.
             */
            const fetched = scriptedFetch(new Map<string, string>([[
              ALPINE.url,
              replacement,
            ],],),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            await using _only = await onlyImages('alpine,fedora,ubuntu-plain',);

            await update({ onlyWhatChanged: true, },);

            expect(fetched.urls,).toEqual([ALPINE.url,],);
            expect(await conversionsRan(),).toBe(1,);
            /**
             Templates Alpine has after the renewal.
             */
            const renewed = await installedFixedImageTemplates(ALPINE,);
            expect(renewed,).toHaveLength(1,);
            expect(renewed[0]?.path,).not.toBe(before.get('alpine',),);
            if (renewed[0] !== undefined)
              expect(await contentOf(renewed[0].path,),).toBe(WHOLE_TEMPLATE,);
            expect(await contentOf(before.get('alpine',) ?? '',),).toContain('unreadable',);
            /**
             Path of Alpine's cached base image.
             */
            const alpineBasePath = join(IMAGES_DIR, ALPINE.fileName,);
            expect(await contentOf(alpineBasePath,),).toBe(replacement,);
            for (const [name, spec,] of [
              ['fedora', FEDORA,],
              ['ubuntu-plain', UBUNTU_PLAIN,],
            ] as const) {
              // oxlint-disable-next-line no-await-in-loop -- one untouched image checked after the other
              const installed = await installedFixedImageTemplates(spec,);
              expect(installed,).toHaveLength(1,);
              expect(installed[0]?.path,).toBe(before.get(name,),);
              /**
               Path of the untouched base image.
               */
              const basePath = join(IMAGES_DIR, spec.fileName,);
              // oxlint-disable-next-line no-await-in-loop -- one untouched image checked after the other
              expect(await contentOf(basePath,),).toBe(baseBytesOf(spec,),);
            }
          },
        },),
        it({
          name: 'renews the Ubuntu dev-tools template when only its base image changed',
          fn: async ctx => {
            await resetWorld();
            /**
             Seeded base image bytes of Ubuntu.
             */
            const before = baseBytesOf(UBUNTU,);
            await writeFile(
              join(
                IMAGES_DIR,
                UBUNTU.fileName,
              ),
              before,
            );
            /**
             Current dev-tools recipe digest of the copied lock.
             */
            const { digest, } = withVirtualizationTools({
              recipe: await devToolsRecipeOf({ root: LOCK_ROOT, },),
              system: 'ubuntu',
            },);
            /**
             Dev-tools template seeded for the current recipe digest.
             */
            const oldTemplate = join(
              IMAGES_DIR,
              `template-ubuntu-2026-12-23T00-00-00.000Z-${digest}.qcow2`,
            );
            await writeFile(
              oldTemplate,
              'old dev-tools template bytes\n',
            );
            await writeTemplateBakeRecord({
              record: {
                bakeRecipeDigest: digest,
                bakedAt: new Date().toISOString(),
                baseImageDigest: sha256Of(before,),
                version: TEMPLATE_BAKE_RECORD_VERSION,
              },
              templatePath: oldTemplate,
            },);
            /**
             Replacement base image bytes.
             */
            const replacement = replacementBytesOf(UBUNTU,);
            setFixedDigest(
              ctx,
              UBUNTU,
              replacement,
            );
            await writeScenario('virsh-state-ubuntu-renewal',);
            /**
             Scripted answers: only Ubuntu's publisher offers other bytes.
             */
            const fetched = scriptedFetch(new Map<string, string>([[
              UBUNTU.url,
              replacement,
            ],],),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            await using _only = await onlyImages('ubuntu',);

            await update({ onlyWhatChanged: true, },);

            expect(fetched.urls,).toEqual([UBUNTU.url,],);
            expect(await conversionsRan(),).toBe(1,);
            /**
             Dev-tools templates standing after the renewal.
             */
            const installed = await installedFixedImageTemplates(UBUNTU,);
            expect(installed,).toHaveLength(1,);
            expect(installed[0]?.path,).not.toBe(oldTemplate,);
            expect(await contentOf(oldTemplate,),).toContain('unreadable',);
            if (installed[0] !== undefined)
              expect(await contentOf(installed[0].path,),).toBe(WHOLE_TEMPLATE,);
            /**
             Path of Ubuntu's cached base image.
             */
            const ubuntuBasePath = join(IMAGES_DIR, UBUNTU.fileName,);
            expect(await contentOf(ubuntuBasePath,),).toBe(replacement,);
          },
        },),
        it({
          name: 'leaves a dev-tools template older than a day when its base image and recipe stand still',
          fn: async ctx => {
            await resetWorld();
            /**
             Seeded base image bytes of Ubuntu.
             */
            const before = baseBytesOf(UBUNTU,);
            await writeFile(
              join(
                IMAGES_DIR,
                UBUNTU.fileName,
              ),
              before,
            );
            setFixedDigest(
              ctx,
              UBUNTU,
              before,
            );
            /**
             Current dev-tools recipe digest of the copied lock.
             */
            const { digest, } = withVirtualizationTools({
              recipe: await devToolsRecipeOf({ root: LOCK_ROOT, },),
              system: 'ubuntu',
            },);
            /**
             Standing dev-tools template older than a day.
             */
            const oldTemplate = join(
              IMAGES_DIR,
              `template-ubuntu-2020-01-01T00-00-00.000Z-${digest}.qcow2`,
            );
            await writeFile(
              oldTemplate,
              'aged dev-tools template bytes\n',
            );
            await writeTemplateBakeRecord({
              record: {
                bakeRecipeDigest: digest,
                bakedAt: '2020-01-01T00:00:00.000Z',
                baseImageDigest: sha256Of(before,),
                version: TEMPLATE_BAKE_RECORD_VERSION,
              },
              templatePath: oldTemplate,
            },);
            await writeScenario('virsh-state-ubuntu-aged',);
            /**
             Scripted answers: the publisher offers the same bytes as the cache.
             */
            const fetched = scriptedFetch(new Map<string, string>(),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            await using _only = await onlyImages('ubuntu',);

            await update({ onlyWhatChanged: true, },);

            expect(await conversionsRan(),).toBe(0,);
            /**
             Dev-tools templates standing after the update.
             */
            const installed = await installedFixedImageTemplates(UBUNTU,);
            expect(installed,).toHaveLength(1,);
            expect(installed[0]?.path,).toBe(oldTemplate,);
          },
        },),
        it({
          name: 'leaves an image whose publisher cannot be reached as it is with one line while the others renew',
          fn: async ctx => {
            await resetWorld();
            await seedPlainImage({ spec: ALPINE, },);
            /**
             Old plain Ubuntu template bytes.
             */
            const ubuntuTemplatePath = await seedPlainImage({ spec: UBUNTU_PLAIN, },);
            /**
             Replacement bytes for Alpine, whose publisher answers.
             */
            const replacement = replacementBytesOf(ALPINE,);
            setFixedDigest(
              ctx,
              ALPINE,
              replacement,
            );
            await writeScenario('virsh-state-alpine-while-ubuntu-fails',);
            /**
             Ubuntu checksum address whose request fails.
             */
            const checksumUrl = new URL(
              'SHA256SUMS',
              UBUNTU_PLAIN.url,
            ).href;
            /**
             Scripted answers: Alpine's publisher answers, Ubuntu's fails.
             */
            const fetched = {
              fetch: async function answer(input,): Promise<Response> {
                /**
                 URL this request names.
                 */
                const url = urlOf(input,);
                fetched.urls.push(url,);
                if (url === checksumUrl)
                  throw new Error('scripted unreachable publisher',);
                if (url === ALPINE.url)
                  return new Response(
                    replacement,
                    {
                      headers: { 'content-length': String(replacement.length,), },
                      status: 200,
                    },
                  );
                throw new Error(`the stand-in has no answer for ${url}`,);
              } as typeof fetch,
              urls: [] as string[],
            };
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            /**
             Log lines this update printed.
             */
            const logged: string[] = [];
            ctx.sinon.stub(console, 'info',)
              .callsFake(function capture(message: unknown,): void {
                logged.push(String(message,),);
              },);
            await using _only = await onlyImages('alpine,ubuntu-plain',);

            await update({ onlyWhatChanged: true, },);

            expect(fetched.urls,).toContain(checksumUrl,);
            expect(fetched.urls,).toContain(ALPINE.url,);
            expect(logged.filter(function namesUnreachable(line,) {
              return line.includes('leaving ubuntu-plain as it is because its publisher could not be reached',);
            },),).toHaveLength(1,);
            /**
             Path of Ubuntu's cached plain base image.
             */
            const ubuntuPlainBasePath = join(IMAGES_DIR, UBUNTU_PLAIN.fileName,);
            expect(await contentOf(ubuntuPlainBasePath,),).toBe(baseBytesOf(UBUNTU_PLAIN,),);
            expect(await contentOf(ubuntuTemplatePath,),).toBe(
              `old template bytes of ${UBUNTU_PLAIN.templateFileName}\n`,
            );
            /**
             Path of Alpine's cached base image.
             */
            const alpineBasePath = join(IMAGES_DIR, ALPINE.fileName,);
            expect(await contentOf(alpineBasePath,),).toBe(replacement,);
            expect(await conversionsRan(),).toBe(1,);
          },
        },),
        it({
          name: 'an update whose program build hangs still renews the images that do not need it and ends red',
          fn: async ctx => {
            await resetWorld();
            await seedPlainImage({ spec: ALPINE, },);
            /**
             Seeded base image bytes of Ubuntu.
             */
            const before = baseBytesOf(UBUNTU,);
            await writeFile(
              join(
                IMAGES_DIR,
                UBUNTU.fileName,
              ),
              before,
            );
            /**
             Current dev-tools recipe digest of the copied lock.
             */
            const { digest, } = withVirtualizationTools({
              recipe: await devToolsRecipeOf({ root: LOCK_ROOT, },),
              system: 'ubuntu',
            },);
            /**
             Old dev-tools template stale only by Ubuntu's new base image.
             */
            const oldTemplate = join(
              IMAGES_DIR,
              `template-ubuntu-2026-12-23T00-00-00.000Z-${digest}.qcow2`,
            );
            await writeFile(
              oldTemplate,
              'old dev-tools template bytes\n',
            );
            await writeTemplateBakeRecord({
              record: {
                bakeRecipeDigest: digest,
                bakedAt: new Date().toISOString(),
                baseImageDigest: sha256Of(before,),
                version: TEMPLATE_BAKE_RECORD_VERSION,
              },
              templatePath: oldTemplate,
            },);
            /**
             Replacement bytes for both images.
             */
            const alpineReplacement = replacementBytesOf(ALPINE,);
            const ubuntuReplacement = replacementBytesOf(UBUNTU,);
            setFixedDigest(
              ctx,
              ALPINE,
              alpineReplacement,
            );
            setFixedDigest(
              ctx,
              UBUNTU,
              ubuntuReplacement,
            );
            await writeScenario('virsh-state-alpine-while-ubuntu-program-hangs',);
            /**
             Scripted answers: both publishers offer replacement bytes.
             */
            const fetched = scriptedFetch(new Map<string, string>([
              [ALPINE.url, alpineReplacement,],
              [UBUNTU.url, ubuntuReplacement,],
            ],),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            /**
             Stand-in builder that runs a real rented-machine build attempt with a hanging provider.
             */
            const hangBuilderPath = join(
              home,
              'hang-compiled-builder.ts',
            );
            /**
             File the hanging builder records what its build threw.
             */
            const hangBuilderErrorPath = join(
              home,
              'hang-compiled-builder-error.txt',
            );
            await writeFile(
              hangBuilderPath,
              `import { writeFileSync, } from 'node:fs';
import { buildOnRentedMachine, } from ${JSON.stringify(new URL('../dist/final/node/index.mjs', import.meta.url,).href,)};
const [name, key, release, url, sha256, destinationPath,] = process.argv.slice(2);
const provider = {
  kind: 'beam-container',
  name: 'stand-in',
  async create() {},
  async build() { await new Promise(function never(_resolve) {}); },
  async fetch() { return Buffer.alloc(0); },
  async destroy() {},
};
try {
  await buildOnRentedMachine({
    destinationPath,
    key,
    program: { base: 'ubuntu-26.04', buildLines: ['true'], name, release, sha256, url },
    providers: [provider],
  });
} catch (error) {
  writeFileSync(${JSON.stringify(hangBuilderErrorPath,)}, String(error));
  process.exitCode = 1;
}
`,
            );
            using _env = withEnvironmentVariables({
              changes: [
                {
                  name: COMPILED_PROGRAM_BUILDER_ENV,
                  value: JSON.stringify([process.execPath, hangBuilderPath,],),
                },
                {
                  name: COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
                  value: '200',
                },
              ],
            },);
            await using _only = await onlyImages('ubuntu,alpine',);

            const error: unknown = await (async function tryUpdate(): Promise<unknown> {
              try {
                await update({ onlyWhatChanged: true, },);
              }
              catch (reason: unknown) {
                return reason;
              }
              throw new Error('the update did not end red',);
            })();

            expect(error,).toBeInstanceOf(Error,);
            const { message, } = error as Error;
            expect(message,).toContain('ubuntu',);
            expect(await contentOf(hangBuilderErrorPath,),).toContain('the build of git 2.56.1',);
            /**
             Path of Alpine's cached base image.
             */
            const alpineBasePath = join(IMAGES_DIR, ALPINE.fileName,);
            expect(await contentOf(alpineBasePath,),).toBe(alpineReplacement,);
            expect(await conversionsRan(),).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'update without --only-what-changed',
      children: [
        it({
          name: 'renews the Podman dev-tools image as every update did before the flag',
          fn: async ctx => {
            await resetWorld();
            /**
             Recipe the Podman dev-tools image is built for.
             */
            const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
            /**
             Image reference that recipe names.
             */
            const current = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
            await writeFile(
              join(
                FAKE_PODMAN_STATE,
                'state.json',
              ),
              JSON.stringify({
                builds: [],
                containers: [],
                images: [],
              }),
            );
            /**
             Replacement Ubuntu bytes the publisher answers with.
             */
            const replacement = replacementBytesOf(UBUNTU,);
            setFixedDigest(
              ctx,
              UBUNTU,
              replacement,
            );
            await writeScenario('virsh-state-ubuntu-unconditional',);
            /**
             Scripted answers for the unconditional Ubuntu renewal.
             */
            const fetched = scriptedFetch(new Map<string, string>([[
              UBUNTU.url,
              replacement,
            ],],),);
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(fetched.fetch,);
            await using _only = await onlyImages('ubuntu',);

            await update();

            /**
             Stand-in Podman state after the update.
             */
            const podmanState = JSON.parse(await readFile(
              join(
                FAKE_PODMAN_STATE,
                'state.json',
              ),
              'utf8',
            ),) as { readonly images: readonly { readonly RepoTags: readonly string[] }[] };
            expect(podmanState.images.some(function namesCurrent(row,) {
              return row.RepoTags.includes(current,);
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'one Podman image build at a time',
      children: [
        it({
          name: 'waits for a standing Podman image bake lock before answering',
          fn: async ctx => {
            await resetWorld();
            /**
             Recipe the current Podman image reference carries.
             */
            const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
            /**
             Current image reference for that recipe.
             */
            const current = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
            await seedPodmanCurrent(current,);
            /**
             Claim standing for the other update's Podman image bake.
             */
            const claim = await claimDevToolsTemplateBake({
              directory: IMAGES_DIR,
              image: PODMAN_DEV_TOOLS_BAKE_LOCK_IMAGE,
              nowMs: Date.now(),
            },);
            expect(claim.claimed,).toBe(true,);
            if (!claim.claimed)
              throw new Error('expected the test to take the Podman image bake lock',);
            /**
             Whether the update answered while the lock stood.
             */
            let settled = false;
            /**
             Signals this process was asked to send: each look at the standing
             lock asks whether its holder, this process, still runs.
             */
            const signals = ctx.sinon.spy(
              process,
              'kill',
            );
            /**
             The waiting update's answer.
             */
            const pending = updatePodmanDevToolsImage()
              .then(function recorded(value,) {
                settled = true;
                return value;
              },);
            // A second look is an update that found the lock held and waited.
            expect(await lookedTwice(function looks(): number {
              return signals.getCalls()
                .filter(function asksAfterThisProcess(call,) {
                  return call.args[0] === process.pid;
                },)
                .length;
            },),).toBe(true,);
            expect(settled,).toBe(false,);
            await claim.release();
            expect(await pending,).toBe(current,);
          },
        },),
      ],
    },),
    describe({
      name: 'the Windows evaluation renewal age',
      children: [
        it({
          name: 'renews only once the template reached the age derived from the evaluation period',
          fn: async () => {
            expect(windowsEvaluationTemplateIsDue({
              bakedAtMs: 0,
              nowMs: WINDOWS_EVALUATION_RENEWAL_AGE_MS - 1,
            },),).toBe(false,);
            expect(windowsEvaluationTemplateIsDue({
              bakedAtMs: 0,
              nowMs: WINDOWS_EVALUATION_RENEWAL_AGE_MS,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'marks a plain Windows template stale by its age and keeps a fresh one current',
          fn: async () => {
            await resetWorld();
            /**
             Plain Windows image specification whose template age is checked.
             */
            const spec = plainWindowsSpecOf('windows-plain');
            if (spec === undefined)
              throw new Error('the registry holds no windows-plain entry any more',);
            /**
             Base image digest recorded on the template.
             */
            const baseDigest = sha256Of(baseBytesOf(spec,),);
            /**
             Clock reading at which the templates are judged.
             */
            const nowMs = Date.parse('2026-12-23T00:00:00.000Z',);
            /**
             Moment the aged template was baked, older than the renewal age.
             */
            const oldMoment = new Date(WINDOWS_EVALUATION_RENEWAL_AGE_MS + 1_000,);
            /**
             Age in milliseconds of the fresh template, one day.
             */
            const DAY_MS = 86_400_000;
            /**
             Moment the fresh template was baked.
             */
            const freshMoment = new Date(nowMs - DAY_MS,);
            /**
             Name of the aged dated template.
             */
            const oldName = `template-windows-${stampOf(oldMoment,)}.qcow2`;
            /**
             Name of the fresh dated template.
             */
            const freshName = `template-windows-${stampOf(freshMoment,)}.qcow2`;
            await writeFile(
              join(
                IMAGES_DIR,
                oldName,
              ),
              'aged windows template\n',
            );
            await writeTemplateBakeRecord({
              record: {
                bakeRecipeDigest: plainTemplateBakeRecipeDigest(spec,),
                bakedAt: oldMoment.toISOString(),
                baseImageDigest: baseDigest,
                version: TEMPLATE_BAKE_RECORD_VERSION,
              },
              templatePath: join(
                IMAGES_DIR,
                oldName,
              ),
            },);
            /**
             Freshness of the aged template at the current clock.
             */
            const aged = await plainTemplateFreshness({
              baseImageDigest: baseDigest,
              baseImageDownloaded: false,
              nowMs,
              spec,
            },);
            expect(aged.state,).toBe('stale',);
            await writeFile(
              join(
                IMAGES_DIR,
                freshName,
              ),
              'fresh windows template\n',
            );
            await writeTemplateBakeRecord({
              record: {
                bakeRecipeDigest: plainTemplateBakeRecipeDigest(spec,),
                bakedAt: freshMoment.toISOString(),
                baseImageDigest: baseDigest,
                version: TEMPLATE_BAKE_RECORD_VERSION,
              },
              templatePath: join(
                IMAGES_DIR,
                freshName,
              ),
            },);
            /**
             Freshness of the fresh template at the same clock.
             */
            const fresh = await plainTemplateFreshness({
              baseImageDigest: baseDigest,
              baseImageDownloaded: false,
              nowMs,
              spec,
            },);
            expect(fresh.state,).toBe('current',);
            expect(fresh.templatePath,).toBe(join(
              IMAGES_DIR,
              freshName,
            ),);
          },
        },),
      ],
    },),
  ],
},);

await rm(
  home,
  {
    force: true,
    recursive: true,
  },
);
