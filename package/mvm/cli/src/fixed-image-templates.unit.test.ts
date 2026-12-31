/**
 Unit tests for the dated Linux and Windows templates: a create uses the newest
 template of its image above an undated one, an undated template is used when it
 is the only one and removed after a new dated bake when no disk names it, an old
 template is kept while a guest's disk names it and removed once none does, and
 every old template is kept when a disk under the machines folder cannot be read.

 Every case uses stand-ins only: `fixture.fake-virsh.ts` answers the bake's
 domain calls, and a scripted `qemu-img` writes the template conversion result.
 HOME and XDG_CACHE_HOME point at a disposable directory, because the images and
 machines folders are derived from them when the package loads.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  describe,
  expect,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

import type { FixedImageSpec, } from '../dist/final/node/index.mjs';
import { qcow2Header, } from './fixture.qcow2-header.ts';
import { it, } from './fixture.test-limits.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its images and machines folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-fixed-image-templates-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
process.env.MVM_DEV_TOOLS_LOCK_ROOT = home;

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when the bake starts a guest.
 */
await using _session = await templateSession(home,);

/**
 Stand-in `virsh` this package ships for its tests.
 */
process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  process.execPath,
  join(
    import.meta.dirname,
    'fixture.fake-virsh.ts',
  ),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  datedTemplateFileName,
  ensureTemplate,
  IMAGES,
  installedFixedImageTemplates,
  refreshTemplate,
  TEMPLATE_BAKE_RECORD_SUFFIX,
} = mvm;

/**
 Folder mvm caches downloaded images and baked templates in.
 */
const IMAGES_DIR = join(
  home,
  'cache',
  'mvm',
  'images',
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
 Bytes a bake's conversion writes, a made-up whole template.
 */
const WHOLE_TEMPLATE = 'a whole template written by the stand-in\n';

/**
 Bake times whose dated names sort in a known order.
 */
const [OLDEST_BAKE, OLDER_BAKE, MIDDLE_BAKE,] = [
  new Date('2026-12-17T00:00:00.000Z',),
  new Date('2026-12-18T00:00:00.000Z',),
  new Date('2026-12-19T00:00:00.000Z',),
] as const;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Bytes of the test's local base image. Its checksum belongs to these bytes alone.
 */
const BASE_IMAGE = 'base image bytes\n';

/**
 Throws when the Ubuntu registry entry is not a fixed Linux image.

 @returns Ubuntu settings with a local test source and checksum

 @example
 ```ts
 const ubuntu = ubuntuSpec();
 ```
 */
function ubuntuSpec(): FixedImageSpec {
  /**
   The registry entry, absent only if the registry stopped holding it.
   */
  const spec = IMAGES['ubuntu-plain'];
  if ((spec === undefined) || (spec.osFamily === 'reactos'))
    throw new Error('the registry holds no fixed ubuntu-plain entry any more',);
  return {
    ...spec,
    url: 'https://images.invalid/test-ubuntu.img',
    integrity: {
      algorithm: 'sha256',
      hex: createHash('sha256',)
        .update(BASE_IMAGE,)
        .digest('hex',),
    },
  };
}

/**
 What a path holds, or why it could not be read.

 @param path - absolute path to read

 @returns the bytes as text, or the failure's message

 @example
 ```ts
 const text = await contentOf('/a/path');
 ```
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
 The images folder emptied and holding one base image for a bake.

 @param ctx - keep this bake offline even if the cache lookup regresses

 @returns nothing; the images folder holds only that base image
 */
async function seedBaseImage(ctx: TestContext,): Promise<void> {
  ctx.sinon
    .stub(globalThis, 'fetch',)
    .rejects(new Error('a template fixture must never request a real image',),);
  await rm(
    IMAGES_DIR,
    {
      force: true,
      recursive: true,
    },
  );
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await writeFile(
    join(
      IMAGES_DIR,
      ubuntu.fileName,
    ),
    BASE_IMAGE,
  );
}

/**
 Writes the scenario the stand-in `virsh` answers with for a bake: the template
 machine is shut off when the bake waits for it.

 @param name - folder name for this case's stand-in state

 @returns nothing; sets the stand-in's state directory for this process
 */
async function writeScenario(name: string,): Promise<void> {
  /**
   The stand-in's state directory for this case.
   */
  const state = join(
    home,
    name,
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
}

/**
 Writes a stand-in `qemu-img` whose `create` succeeds and whose `convert` writes
 a whole template.

 @returns the executable's path
 */
async function writeQemuImg(): Promise<string> {
  /**
   Folder for the stand-in executable.
   */
  const bin = join(
    home,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   Path of the stand-in executable.
   */
  const path = join(
    bin,
    'qemu-img',
  );
  await writeFile(
    path,
    `#!${process.execPath}
const { writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
`,
  );
  await chmod(
    path,
    0o700,
  );
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([path,],);
  return path;
}

/**
 Writes one guest disk under the machines folder that names a template as its
 backing file, or an unreadable disk when the name is `undefined`.

 @param machine - machine folder's name

 @param backing - absolute template path the disk names, or `undefined` for bytes
 that are not a qcow2 disk

 @returns the disk's path
 */
async function writeGuestDisk({
  backing,
  machine,
}: {
  readonly backing?: string;
  readonly machine: string;
},): Promise<string> {
  /**
   The machine's folder under the machines folder.
   */
  const folder = join(
    MACHINES_DIR,
    machine,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Path of the guest's disk.
   */
  const disk = join(
    folder,
    'disk.qcow2',
  );
  await writeFile(
    disk,
    (backing === undefined) ? 'not a qcow2 disk' : qcow2Header(backing,),
  );
  return disk;
}

//endregion Fixtures

const ubuntu = ubuntuSpec();
const OLDEST_NAME = datedTemplateFileName({
  spec: ubuntu,
  when: OLDEST_BAKE,
},);
const OLDER_NAME = datedTemplateFileName({
  spec: ubuntu,
  when: OLDER_BAKE,
},);
const MIDDLE_NAME = datedTemplateFileName({
  spec: ubuntu,
  when: MIDDLE_BAKE,
},);

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'the fixed-image template a create uses',
      children: [
        it({
          name: 'is the newest dated template, above an older dated one and an undated one',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            await Promise.all([
              writeFile(join(IMAGES_DIR, ubuntu.templateFileName,), 'undated template',),
              writeFile(join(IMAGES_DIR, OLDEST_NAME,), 'oldest dated template',),
              writeFile(join(IMAGES_DIR, MIDDLE_NAME,), 'newest dated template',),
            ],);

            /**
             The template path the create chose.
             */
            const chosen = await ensureTemplate(ubuntu,);

            expect(chosen,).toBe(join(IMAGES_DIR, MIDDLE_NAME,),);
          },
        },),
        it({
          name: 'lists dated templates newest name first and puts an undated one last',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            await Promise.all([
              writeFile(join(IMAGES_DIR, ubuntu.templateFileName,), 'undated template',),
              writeFile(join(IMAGES_DIR, OLDEST_NAME,), 'oldest dated template',),
              writeFile(join(IMAGES_DIR, OLDER_NAME,), 'older dated template',),
              writeFile(join(IMAGES_DIR, MIDDLE_NAME,), 'newest dated template',),
            ],);
            expect((await installedFixedImageTemplates(ubuntu,)).map(function nameOf(template,) {
              return template.name;
            },),).toEqual([
              MIDDLE_NAME,
              OLDER_NAME,
              OLDEST_NAME,
              ubuntu.templateFileName,
            ],);
          },
        },),
        it({
          name: 'is the undated template when it is the only one, and the bake after it removes it',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            /**
             Path of the undated template an earlier mvm baked.
             */
            const undatedPath = join(
              IMAGES_DIR,
              ubuntu.templateFileName,
            );
            await writeFile(undatedPath, 'old undated template',);

            const chosen = await ensureTemplate(ubuntu,);
            expect(chosen,).toBe(undatedPath,);

            await writeScenario('virsh-state-undated-removed',);
            await writeQemuImg();
            /**
             The new dated template the refresh baked.
             */
            const refreshed = await refreshTemplate({ spec: ubuntu, },);

            expect(refreshed,).not.toBe(undatedPath,);
            expect(refreshed,).toContain('template-ubuntu-',);
            expect(await contentOf(refreshed,),).toBe(WHOLE_TEMPLATE,);
            expect(await contentOf(undatedPath,),).toContain('unreadable',);
          },
        },),
        it({
          name: 'is never a file a person named like one, which a bake also leaves alone',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            /**
             A file in the images folder whose name only begins like a dated template.
             */
            const lookalikePath = join(
              IMAGES_DIR,
              'template-ubuntu-mine.qcow2',
            );
            await writeFile(lookalikePath, 'a person\'s own file',);
            /**
             Path of the undated template an earlier mvm baked.
             */
            const undatedPath = join(
              IMAGES_DIR,
              ubuntu.templateFileName,
            );
            await writeFile(undatedPath, 'old undated template',);

            expect(await ensureTemplate(ubuntu,),).toBe(undatedPath,);

            await writeScenario('virsh-state-lookalike-kept',);
            await writeQemuImg();
            await refreshTemplate({ spec: ubuntu, },);

            expect(await contentOf(lookalikePath,),).toBe('a person\'s own file',);
          },
        },),
      ],
    },),
    describe({
      name: refreshTemplate.name,
      children: [
        it({
          name: 'keeps an old template while a guest disk names it, and removes it once none does',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            /**
             Path of the old template the guest disk names.
             */
            const heldPath = join(
              IMAGES_DIR,
              OLDEST_NAME,
            );
            /**
             Path of the old template no disk names.
             */
            const unusedPath = join(
              IMAGES_DIR,
              OLDER_NAME,
            );
            await writeFile(heldPath, 'old template a guest holds',);
            await writeFile(unusedPath, 'old template no guest holds',);
            await rm(
              MACHINES_DIR,
              {
                force: true,
                recursive: true,
              },
            );
            await writeGuestDisk({
              backing: heldPath,
              machine: 'guest-a',
            },);
            await writeScenario('virsh-state-held-template',);
            await writeQemuImg();

            /**
             The first refresh's new dated template.
             */
            const first = await refreshTemplate({ spec: ubuntu, },);

            expect(await contentOf(heldPath,),).toBe('old template a guest holds',);
            expect(await contentOf(unusedPath,),).toContain('unreadable',);
            expect(await contentOf(first,),).toBe(WHOLE_TEMPLATE,);

            await rm(
              MACHINES_DIR,
              {
                force: true,
                recursive: true,
              },
            );
            await writeScenario('virsh-state-held-template-released',);
            /**
             The second refresh's new dated template.
             */
            const second = await refreshTemplate({ spec: ubuntu, },);

            expect(second,).not.toBe(first,);
            expect(await contentOf(heldPath,),).toContain('unreadable',);
            expect(await contentOf(first,),).toContain('unreadable',);
            expect(await contentOf(second,),).toBe(WHOLE_TEMPLATE,);
          },
        },),
        it({
          name: 'keeps every old template when a disk under the machines folder cannot be read',
          fn: async ctx => {
            await seedBaseImage(ctx,);
            /**
             Path of the old dated template.
             */
            const datedPath = join(
              IMAGES_DIR,
              OLDEST_NAME,
            );
            /**
             Path of the old undated template.
             */
            const undatedPath = join(
              IMAGES_DIR,
              ubuntu.templateFileName,
            );
            await writeFile(datedPath, 'old dated template',);
            await writeFile(undatedPath, 'old undated template',);
            await writeGuestDisk({ machine: 'guest-unreadable', },);
            await writeScenario('virsh-state-unreadable-disk',);
            await writeQemuImg();

            /**
             The new dated template this refresh baked.
             */
            const refreshed = await refreshTemplate({ spec: ubuntu, },);

            expect(await contentOf(datedPath,),).toBe('old dated template',);
            expect(await contentOf(undatedPath,),).toBe('old undated template',);
            expect(await contentOf(refreshed,),).toBe(WHOLE_TEMPLATE,);
            expect((await readdir(IMAGES_DIR,)).toSorted(),).toEqual([
              ubuntu.fileName,
              ubuntu.templateFileName,
              OLDEST_NAME,
              refreshed.slice(IMAGES_DIR.length + 1,),
              `${refreshed.slice(IMAGES_DIR.length + 1,)}${TEMPLATE_BAKE_RECORD_SUFFIX}`,
            ].toSorted(),);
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
