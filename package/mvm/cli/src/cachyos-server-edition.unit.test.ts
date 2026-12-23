/**
 Unit tests for the plain CachyOS Server Edition image: the x86-64 level comes
 from the glibc loader report (the same report the repository's container base
 image resolver reads), each level names its own release qcow2 and template, the
 image's user and shell match CachyOS's build files, and the unbuilt dev-tools
 name `cachyos` answers with the plain name.

 Every case reads the built package only; no guest, image or download exists.
 HOME and XDG_CACHE_HOME point at a disposable directory because the images and
 machines folders are derived from them when the package loads.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its images and machines folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-cachyos-server-edition-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  CACHYOS_DEV_TOOLS_IMAGES,
  CACHYOS_PLAIN_IMAGES,
  cachyosDevToolsImageForHost,
  cachyosPlainImageForHost,
  CachyosServerEditionUnsupportedHostError,
  IMAGE_FILE_NAMES_MVM_MADE,
  LoaderUnavailableError,
  PLAIN_CACHYOS_IMAGE_NAME,
  resolveRegistryImage,
  TEMPLATE_FILE_NAMES_MVM_BAKES,
} = mvm;

//endregion Disposable home

//region Fixtures

/**
 Loader report lines of a processor supporting v4, v3 and v2, as this host's
 `/lib64/ld-linux-x86-64.so.2 --help` prints them (the full capture is in
 `package/cachyos-image/core/src/cachyos-image.unit.test.ts`).
 */
const LOADER_V4 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4 (supported, searched)
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report lines of a processor supporting v3 and v2 but not v4.
 */
const LOADER_V3 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report lines of a processor supporting only v2.
 */
const LOADER_V2_ONLY = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3
  x86-64-v2 (supported, searched)
`;

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: cachyosPlainImageForHost.name,
      children: [
        it({
          name: 'chooses v4 from a loader report whose processor supports v4',
          fn: async () => {
            const choice = await cachyosPlainImageForHost({
              arch: 'x64',
              readLoader: async () => LOADER_V4,
            },);
            expect(choice.level,).toBe('v4',);
            expect(choice.reason,).toContain('x86-64-v4',);
            expect(choice.spec.fileName,).toBe('cachyos-server-x86-64-v4.qcow2',);
            expect(choice.spec.url,).toBe(
              'https://github.com/CachyOS/Server-Edition/releases/latest/download/cachyos-server-x86-64-v4.qcow2',
            );
            expect(choice.spec.templateFileName,).toBe('template-cachyos-plain-v4.qcow2',);
          },
        },),
        it({
          name: 'chooses v3 from a loader report whose processor supports v3 and not v4',
          fn: async () => {
            const choice = await cachyosPlainImageForHost({
              arch: 'x64',
              readLoader: async () => LOADER_V3,
            },);
            expect(choice.level,).toBe('v3',);
            expect(choice.reason,).toContain('x86-64-v3',);
            expect(choice.spec.fileName,).toBe('cachyos-server-x86-64-v3.qcow2',);
            expect(choice.spec.templateFileName,).toBe('template-cachyos-plain-v3.qcow2',);
          },
        },),
        it({
          name: 'chooses the plain baseline when the loader supports only v2',
          fn: async () => {
            const choice = await cachyosPlainImageForHost({
              arch: 'x64',
              readLoader: async () => LOADER_V2_ONLY,
            },);
            expect(choice.level,).toBe('plain',);
            expect(choice.reason,).toContain('neither v4 nor v3',);
            expect(choice.spec.fileName,).toBe('cachyos-server-x86-64.qcow2',);
            expect(choice.spec.templateFileName,).toBe('template-cachyos-plain.qcow2',);
          },
        },),
        it({
          name: 'falls back to the plain baseline when no glibc loader ran',
          fn: async () => {
            const choice = await cachyosPlainImageForHost({
              arch: 'x64',
              readLoader: async () => {
                throw new LoaderUnavailableError('no loader at either path',);
              },
            },);
            expect(choice.level,).toBe('plain',);
            expect(choice.reason,).toContain('no glibc loader ran',);
            expect(choice.spec,).toBe(CACHYOS_PLAIN_IMAGES.plain,);
          },
        },),
        it({
          name: 'propagates an unexpected loader reader failure instead of falling back',
          fn: async () => {
            let caught: unknown;
            try {
              await cachyosPlainImageForHost({
                arch: 'x64',
                readLoader: async () => {
                  throw new Error('disk on fire',);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toBe('disk on fire',);
          },
        },),
        it({
          name: 'refuses a non-x86-64 host with a sentence naming its architecture',
          fn: async () => {
            let caught: unknown;
            try {
              await cachyosPlainImageForHost({
                arch: 'arm64',
                readLoader: async () => LOADER_V4,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(CachyosServerEditionUnsupportedHostError,);
            expect((caught as Error).message,).toContain('x86-64',);
            expect((caught as Error).message,).toContain('arm64',);
            expect((caught as InstanceType<typeof CachyosServerEditionUnsupportedHostError>).arch,).toBe('arm64',);
          },
        },),
      ],
    },),

    describe({
      name: 'the plain CachyOS Server Edition images',
      children: [
        it({
          name: 'set the image user, shell, init system and release checksum source from CachyOS build files',
          fn: async () => {
            for (const spec of Object.values(CACHYOS_PLAIN_IMAGES,)) {
              expect(spec.osFamily,).toBe('linux',);
              expect(spec.defaultUser,).toBe('cachyos',);
              expect(spec.shell,).toBe('/bin/bash',);
              expect(spec.initSystem,).toBe('systemd',);
              expect(spec.integrity,).toBe('cachyos-sha256sums',);
              expect(spec.devTools,).toBeUndefined();
            }
          },
        },),
        it({
          name: 'keep every level image and template in the names mvm may move from the old images folder',
          fn: async () => {
            for (const spec of Object.values(CACHYOS_PLAIN_IMAGES,)) {
              expect(IMAGE_FILE_NAMES_MVM_MADE.has(spec.fileName,),).toBe(true,);
              expect(TEMPLATE_FILE_NAMES_MVM_BAKES.has(spec.templateFileName,),).toBe(true,);
            }
          },
        },),
      ],
    },),

    describe({
      name: 'the CachyOS Server Edition images with the dev tools',
      children: [
        it({
          name: 'set devTools and the cachyos recipe system on the plain image of every level',
          fn: async () => {
            for (const level of ['plain', 'v3', 'v4',] as const) {
              /**
               Plain specification of this level.
               */
              const plain = CACHYOS_PLAIN_IMAGES[level];
              /**
               Dev-tools specification of this level.
               */
              const devTools = CACHYOS_DEV_TOOLS_IMAGES[level];
              expect(devTools.fileName,).toBe(plain.fileName,);
              expect(devTools.url,).toBe(plain.url,);
              expect(devTools.templateFileName,).toBe(plain.templateFileName,);
              expect(devTools.defaultUser,).toBe(plain.defaultUser,);
              expect(devTools.devTools,).toBe(true,);
              expect(devTools.devToolsSystem,).toBe('cachyos',);
            }
          },
        },),
        it({
          name: 'keeps every level dev-tools image and template in the names mvm may move from the old images folder',
          fn: async () => {
            for (const spec of Object.values(CACHYOS_DEV_TOOLS_IMAGES,)) {
              expect(IMAGE_FILE_NAMES_MVM_MADE.has(spec.fileName,),).toBe(true,);
              expect(TEMPLATE_FILE_NAMES_MVM_BAKES.has(spec.templateFileName,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'picks the dev-tools specification of the level the loader reports',
          fn: async () => {
            /**
             Dev-tools choice for a processor reporting v3.
             */
            const choice = await cachyosDevToolsImageForHost({
              arch: 'x64',
              readLoader: async () => LOADER_V3,
            },);
            expect(choice.level,).toBe('v3',);
            expect(choice.spec,).toBe(CACHYOS_DEV_TOOLS_IMAGES.v3,);
          },
        },),
      ],
    },),

    describe({
      name: resolveRegistryImage.name,
      children: [
        it({
          name: 'answers cachyos with the dev-tools CachyOS image for this host',
          skip: (process.arch !== 'x64')
            ? 'CachyOS publishes Server Edition images for x86-64 only'
            : false,
          fn: async () => {
            /**
             Resolved registry image for the name cachyos.
             */
            const resolved = await resolveRegistryImage('cachyos',);
            expect(resolved.kind,).toBe('registry',);
            if (resolved.kind !== 'registry')
              return;
            expect(resolved.spec.osFamily,).toBe('linux',);
            if (resolved.spec.osFamily !== 'linux')
              return;
            expect(resolved.spec.devTools,).toBe(true,);
            expect(resolved.spec.devToolsSystem,).toBe('cachyos',);
            expect(Object.values(CACHYOS_DEV_TOOLS_IMAGES,),).toContain(resolved.spec,);
          },
        },),
        it({
          name: 'lists cachyos and cachyos-plain among the built-in images of an unknown identifier refusal',
          fn: async () => {
            let caught: unknown;
            try {
              await resolveRegistryImage('no-such-image',);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('cachyos',);
            expect((caught as Error).message,).toContain(PLAIN_CACHYOS_IMAGE_NAME,);
          },
        },),
      ],
    },),
  ],
},);
