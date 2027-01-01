/**
 An update whose download or template bake fails leaves the cached images and
 templates it found, because each replacement is written beside the old file and
 renamed over it only when whole.

 Every case uses stand-ins only: a scripted `fetch` answers the registry URLs,
 the package's fake `virsh` answers the template bake's domain calls, and a
 `qemu-img` script writes the template conversion result the case asks for. No
 network request, real image, libvirt domain or guest exists in any case.

 HOME and XDG_CACHE_HOME point at a disposable directory, because the images and
 vms folders are derived from them when the package loads.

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
import {
  type TestContext,
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';


import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

import type { FixedImageSpec, } from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { qcow2Header, } from './fixture.qcow2-header.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its images and vms folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-update-leaves-working-images-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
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

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when the bake starts a guest.
 */
await using _session = await templateSession(home,);

/**
 Stand-in `virsh` this package ships for its tests.
 */
const FAKE_VIRSH_PATH = join(
  import.meta.dirname,
  'fixture.fake-virsh.ts',
);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  FAKE_VIRSH_PATH,
],);
await installCompiledProgramBuilder({ home, },);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  IMAGES,
  installedFixedImageTemplates,
  refreshTemplate,
  TEMPLATE_BAKE_RECORD_SUFFIX,
  update,
  VIRTIO_WIN_FILENAME,
  VIRTIO_WIN_DIGEST,
  VIRTIO_WIN_URL,
  WINFSP_FILENAME,
} = mvm;

/**
 The registry's entries with one fixed file to download, which an update always
 renews; the ReactOS template is renewed only when one is installed, and none is
 here.
 */
const FIXED_IMAGE_ENTRIES: readonly (readonly [string, FixedImageSpec,])[] = Object.entries(IMAGES,)
  .flatMap(function fixedOnly([name, spec,],): readonly (readonly [string, FixedImageSpec,])[] {
    return ((spec.osFamily === 'reactos')
      || ((spec.osFamily === 'windows') && (spec.devToolsLayer === true)))
      ? []
      : [[name, spec,],];
  },);

/**
 The registry's images with one fixed file to download.
 */
const FIXED_IMAGES: readonly FixedImageSpec[] = FIXED_IMAGE_ENTRIES.map(function specOf([, spec,],) {
  return spec;
},);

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
 Folder mvm caches downloaded images and baked templates in.
 */
const IMAGES_DIR = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 Folder for the stand-in `qemu-img` executable.
 */
const BIN_DIR = join(
  home,
  'bin',
);

/**
 Bytes a template conversion writes before failing, a scripted part rather than
 a capture of any program.
 */
const PARTIAL_TEMPLATE = 'half of a replacement template';

/**
 Bytes the successful template conversion writes, a made-up whole template.
 */
const WHOLE_TEMPLATE = 'a whole replacement template\n';

/**
 Exit statuses the Windows bakes' guest commands report when they succeed: for
 each Windows image, the installer's three commands and the check that the
 guest has a boot-start viostor service before the VirtIO verification boot.
 */
const WINDOWS_BAKE_COMMANDS_SUCCEED = [
  0,
  0,
  0,
  0,
] as const;
const WINDOWS_INSTALL_COMMANDS_SUCCEED = [
  ...WINDOWS_BAKE_COMMANDS_SUCCEED,
  ...WINDOWS_BAKE_COMMANDS_SUCCEED,
] as const;

/**
 The custom Linux spec whose template one case refreshes directly.
 */
const REFRESH_SPEC = {
  defaultUser: 'ubuntu',
  fileName: 'refresh-base.qcow2',
  integrity: {
    algorithm: 'sha256',
    hex: createHash('sha256',)
      .update(oldBytesOf('refresh-base.qcow2',),)
      .digest('hex',),
  },
  initSystem: 'systemd',
  osFamily: 'linux',
  shell: '/bin/bash',
  templateFileName: 'template-refresh.qcow2',
  url: 'https://example.invalid/refresh-base.qcow2',
} as const;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Bytes a cache file held before the update in every case.

 @param name - file name inside the images folder

 @returns made-up old bytes that name the file
 */
function oldBytesOf(name: string,): string {
  return `old bytes of ${name}\n`;
}

/**
 Bytes a replacement cache file holds once it is whole.

 @param name - file name inside the images folder

 @returns made-up new bytes that name the file
 */
function newBytesOf(name: string,): string {
  return `new bytes of ${name}\n`;
}

/**
 What a path holds, or why it could not be read.

 @param path - absolute path to read

 @returns the bytes as text, or the failure's message

 @example
 ```ts
 const read = await contentOf('/a/path');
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
 The entry names inside a folder, sorted; none when the folder is absent.

 @param folder - absolute path to list

 @returns entry names, or an empty list when the folder is absent
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error) {
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 Writes the scenario the stand-in `virsh` answers with: no domain stands before
 the bake.

 @param state - state directory this case's stand-in reads and writes

 @returns nothing; sets the stand-in's state directory for this process
 */
async function writeScenario(state: string,): Promise<void> {
  await mkdir(
    join(
      state,
      'guest',
      'C',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify({
      domains: [],
      execExitCodes: WINDOWS_INSTALL_COMMANDS_SUCCEED,
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Seeds the images folder with an old base image, old template and old virtio ISO
 for every registry entry.

 @returns nothing; overwrites the images folder rebuilt for one case
 */
async function seedOldCache(ctx: TestContext,): Promise<void> {
  // Each synthetic response has its own fingerprint. The production pins stay
  // intact outside this sandbox and every real verifier still runs.
  for (const spec of FIXED_IMAGES) {
    const hex = createHash('sha256',)
      .update(newBytesOf(spec.fileName,),)
      .digest('hex',);
    ctx.sinon.stub(spec, 'integrity',).value({ algorithm: 'sha256', hex, },);
  }
  const driverHex = createHash('sha256',)
    .update(newBytesOf(VIRTIO_WIN_FILENAME,),)
    .digest('hex',);
  ctx.sinon.stub(VIRTIO_WIN_DIGEST, 'hex',).value(driverHex,);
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
  /**
   Every cache file an update replaces, named by the registry and the shared
   virtio ISO.
   */
  const names = [
    ...FIXED_IMAGES
      .map(function baseName(spec,): string {
        return spec.fileName;
      },),
    ...FIXED_IMAGES
      .map(function templateName(spec,): string {
        return spec.templateFileName;
      },),
    VIRTIO_WIN_FILENAME,
    WINFSP_FILENAME,
  ];
  await Promise.all(names.map(async function writeOne(name,): Promise<void> {
    await writeFile(
      join(
        IMAGES_DIR,
        name,
      ),
      oldBytesOf(name,),
    );
  },),);
}

/**
 Writes a stand-in `qemu-img` whose `create` succeeds and whose `convert` writes
 the scripted content to the temporary template path and exits with the scripted
 status.

 @param content - bytes the convert writes to the path it was given

 @param status - exit status the convert reports; zero means a whole template

 @returns path of the executable
 */
async function writeQemuImg({
  content,
  status,
}: {
  readonly content: string;
  readonly status: number;
},): Promise<string> {
  await mkdir(
    BIN_DIR,
    { recursive: true, },
  );
  /**
   Path of the stand-in executable.
   */
  const path = join(
    BIN_DIR,
    'qemu-img',
  );
  await writeFile(
    path,
    `#!${process.execPath}
const { writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') {
  writeFileSync(args.at(-1), ${JSON.stringify(content,)});
  process.exitCode = ${String(status,)};
}
`,
  );
  await chmod(
    path,
    0o700,
  );
  return path;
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
 A stand-in `fetch` answering every registry URL with its replacement bytes,
 and failing one URL when a case asks for that.

 @param failureUrl - URL whose request rejects instead of answering, when given

 @returns a fetch replacement that makes no network connection

 @example
 ```ts
 ctx.sinon.stub(globalThis, 'fetch').value(registryFetch({ failureUrl: IMAGES.alpine.url }));
 ```
 */
function registryFetch({
  failureUrl,
}: {
  readonly failureUrl?: string;
}): typeof fetch {
  /**
   Replacement body for every URL a full update asks for.
   */
  const bodies = new Map<string, string>([
    [
      'https://api.github.com/repos/winfsp/winfsp/releases/latest',
      JSON.stringify({
        assets: [{
          name: 'winfsp-stand-in.msi',
          browser_download_url: 'https://github.com/winfsp/winfsp/releases/download/test/winfsp-stand-in.msi',
          digest: `sha256:${createHash('sha256',)
            .update(oldBytesOf(WINFSP_FILENAME,),)
            .digest('hex',)}`,
        },],
      },),
    ],
    [
      VIRTIO_WIN_URL,
      newBytesOf(VIRTIO_WIN_FILENAME,),
    ],
    ...FIXED_IMAGES
      .map(function bodyOf(spec,): readonly [string, string] {
        return [
          spec.url,
          newBytesOf(spec.fileName,),
        ];
      },),
  ]);
  return async function answer(input,): Promise<Response> {
    /**
     URL this request names.
     */
    const url = urlOf(input,);
    if (url === failureUrl)
      throw new Error(`scripted download failure for ${url}`,);
    /**
     Scripted bytes for this URL, absent only when the update asked for a URL
     the registry does not name.
     */
    const body = bodies.get(url,);
    if (body === undefined)
      throw new Error(`the stand-in has no answer for ${url}`,);
    return new Response(
      body,
      {
        headers: { 'content-length': String(body.length,), },
        status: 200,
      },
    );
  } as typeof fetch;
}

/**
 The registry entry the update reaches first, whose template bake the failure
 case stops.

 @returns the first entry's name and spec

 @throws Error when the registry is empty
 */
function firstImage(): readonly [
  string,
  FixedImageSpec,
] {
  /**
   First registry entry, absent only if the registry became empty.
   */
  const [entry,] = FIXED_IMAGE_ENTRIES;
  if (entry === undefined)
    throw new Error('the image registry is empty',);
  return entry;
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: update.name,
      children: [
        it({
          name: 'leaves every cached template it found when the first replacement bake fails',
          fn: async ctx => {
            await seedOldCache(ctx,);
            await writeScenario(join(
              home,
              'virsh-state-bake-fails',
            ),);
            /**
             Stand-in `qemu-img` whose conversion fails after writing part of the
             temporary file.
             */
            const qemuImg = await writeQemuImg({
              content: PARTIAL_TEMPLATE,
              status: 1,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
            ctx.sinon
              .stub(globalThis, 'fetch',)
              .value(registryFetch({},),);
            /**
             The entry whose template bake fails, which is the first update
             reaches.
             */
            const [failedName,] = firstImage();

            /**
             What the failed update threw.
             */
            let caught: unknown;
            try {
              await update();
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);

            await Promise.all(FIXED_IMAGE_ENTRIES
              .map(async function checkImage([name, spec,],): Promise<void> {
                /**
                 Bytes the cached template holds after the failed update.
                 */
                const templateText = await contentOf(join(
                  IMAGES_DIR,
                  spec.templateFileName,
                ),);
                expect(templateText,).toBe(oldBytesOf(spec.templateFileName,),);
                /**
                 Bytes the cached base image holds after the failed update.
                 */
                const baseText = await contentOf(join(
                  IMAGES_DIR,
                  spec.fileName,
                ),);
                expect(baseText,).toBe(
                  (name === failedName)
                    ? newBytesOf(spec.fileName,)
                    : oldBytesOf(spec.fileName,),
                );
              },),);
            /**
             Bytes the refreshed virtio-win ISO holds after the failed update.
             */
            const virtioText = await contentOf(join(
              IMAGES_DIR,
              VIRTIO_WIN_FILENAME,
            ),);
            expect(virtioText,).toBe(oldBytesOf(VIRTIO_WIN_FILENAME,),);
            expect((await namesIn(IMAGES_DIR,))
              .filter(function isHidden(name,): boolean {
                return name.startsWith('.',);
              },),).toEqual([],);
          },
        },),
        it({
          name: 'leaves every cached template and base image it found when the first replacement download fails',
          fn: async ctx => {
            await seedOldCache(ctx,);
            /**
             The entry whose base image download fails, which is the first update
             reaches.
             */
            const [, firstSpec,] = firstImage();
            ctx.sinon
              .stub(globalThis, 'fetch',)
              .value(registryFetch({ failureUrl: firstSpec.url, },),);

            /**
             What the failed update threw.
             */
            let caught: unknown;
            try {
              await update();
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);

            await Promise.all(FIXED_IMAGES
              .map(async function checkImage(spec,): Promise<void> {
                /**
                 Bytes the cached template holds after the failed update.
                 */
                const templateText = await contentOf(join(
                  IMAGES_DIR,
                  spec.templateFileName,
                ),);
                expect(templateText,).toBe(oldBytesOf(spec.templateFileName,),);
                /**
                 Bytes the cached base image holds after the failed update.
                 */
                const baseText = await contentOf(join(
                  IMAGES_DIR,
                  spec.fileName,
                ),);
                expect(baseText,).toBe(oldBytesOf(spec.fileName,),);
              },),);
            /**
             Bytes the refreshed virtio-win ISO holds after the failed update.
             */
            const virtioText = await contentOf(join(
              IMAGES_DIR,
              VIRTIO_WIN_FILENAME,
            ),);
            expect(virtioText,).toBe(oldBytesOf(VIRTIO_WIN_FILENAME,),);
          },
        },),
        it({
          name: 'renews every non-layered fixed-image template under a new dated name and keeps an old one a guest holds',
          fn: async ctx => {
            await seedOldCache(ctx,);
            await using _hook = {
              async [Symbol.asyncDispose](): Promise<void> {
                Reflect.deleteProperty(process.env, 'MVM_TEST_UPDATE_ONLY_IMAGES',);
              },
            };
            process.env.MVM_TEST_UPDATE_ONLY_IMAGES = FIXED_IMAGE_ENTRIES
              .map(function nameOf([name,],): string {
                return name;
              },)
              .join(',',);
            await writeScenario(join(
              home,
              'virsh-state-dated-templates',
            ),);
            /**
             Stand-in `qemu-img` that writes a whole template for every bake.
             */
            const qemuImg = await writeQemuImg({
              content: WHOLE_TEMPLATE,
              status: 0,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
            ctx.sinon
              .stub(globalThis, 'fetch',)
              .value(registryFetch({},),);
            /**
             The one old template a guest's disk names, the first fixed image's.
             */
            const [heldName, heldSpec,] = firstImage();
            /**
             The guest's folder under the machines folder.
             */
            const guestFolder = join(
              MACHINES_DIR,
              `guest-on-${heldName}`,
            );
            await mkdir(
              guestFolder,
              { recursive: true, },
            );
            await writeFile(
              join(
                guestFolder,
                'disk.qcow2',
              ),
              qcow2Header(join(
                IMAGES_DIR,
                heldSpec.templateFileName,
              ),),
            );

            await update();
            await rm(
              MACHINES_DIR,
              {
                force: true,
                recursive: true,
              },
            );

            await Promise.all(FIXED_IMAGE_ENTRIES
              .map(async function checkImage([name, spec,],): Promise<void> {
                /**
                 Names standing in the images folder for this image.
                 */
                const names = await namesIn(IMAGES_DIR,);
                /**
                 The dated templates of this image.
                 */
                const dated = (await installedFixedImageTemplates(spec,))
                  .filter(function isDated(template,) {
                    return template.dated;
                  },)
                  .map(function nameOf(template,) {
                    return template.name;
                  },);
                expect(dated,).toHaveLength(1,);
                /**
                 Bytes the new dated template holds.
                 */
                const newTemplateText = await contentOf(join(
                  IMAGES_DIR,
                  dated[0] ?? '',
                ),);
                expect(newTemplateText,).toBe(WHOLE_TEMPLATE,);
                if (name === heldName) {
                  /**
                   Bytes the old template the guest holds still has.
                   */
                  const heldTemplateText = await contentOf(join(
                    IMAGES_DIR,
                    spec.templateFileName,
                  ),);
                  expect(heldTemplateText,).toBe(oldBytesOf(spec.templateFileName,),);
                }
                else {
                  expect(names,).not.toContain(spec.templateFileName,);
                }
                expect(
                  await contentOf(join(
                    IMAGES_DIR,
                    spec.fileName,
                  ),),
                ).toBe(newBytesOf(spec.fileName,),);
              },),);
          },
        },),
        it({
          name: 'renews only the images the hook names, leaving the rest of the cache as it was',
          fn: async ctx => {
            await seedOldCache(ctx,);
            await writeScenario(join(
              home,
              'virsh-state-hook-one-image',
            ),);
            /**
             Stand-in `qemu-img` that writes a whole template for the one bake.
             */
            const qemuImg = await writeQemuImg({
              content: WHOLE_TEMPLATE,
              status: 0,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
            ctx.sinon
              .stub(globalThis, 'fetch',)
              .value(registryFetch({},),);
            /**
             The one image the test hook renews.
             */
            const [renewedName, renewedSpec,] = firstImage();
            await using _hook = {
              async [Symbol.asyncDispose](): Promise<void> {
                Reflect.deleteProperty(process.env, 'MVM_TEST_UPDATE_ONLY_IMAGES',);
              },
            };
            process.env.MVM_TEST_UPDATE_ONLY_IMAGES = renewedName;
            await update();
            /**
             Names standing in the images folder after the hooked update.
             */
            const names = await namesIn(IMAGES_DIR,);

            await Promise.all(FIXED_IMAGE_ENTRIES
              .map(async function checkImage([name, spec,],): Promise<void> {
                /**
                 The dated templates of this image.
                 */
                const dated = (await installedFixedImageTemplates(spec,))
                  .filter(function isDated(template,) {
                    return template.dated;
                  },)
                  .map(function nameOf(template,) {
                    return template.name;
                  },);
                if (name === renewedName) {
                  expect(dated,).toHaveLength(1,);
                  /**
                   Bytes the renewed dated template holds.
                   */
                  const renewedText = await contentOf(join(
                    IMAGES_DIR,
                    dated[0] ?? '',
                  ),);
                  expect(renewedText,).toBe(WHOLE_TEMPLATE,);
                  expect(names,).not.toContain(spec.templateFileName,);
                  /**
                   Bytes the renewed base image holds.
                   */
                  const renewedBase = await contentOf(join(
                    IMAGES_DIR,
                    spec.fileName,
                  ),);
                  expect(renewedBase,).toBe(newBytesOf(spec.fileName,),);
                  return;
                }
                expect(dated,).toHaveLength(0,);
                /**
                 Bytes the untouched old template holds.
                 */
                const untouchedTemplate = await contentOf(join(
                  IMAGES_DIR,
                  spec.templateFileName,
                ),);
                expect(untouchedTemplate,).toBe(oldBytesOf(spec.templateFileName,),);
                /**
                 Bytes the untouched base image holds.
                 */
                const untouchedBase = await contentOf(join(
                  IMAGES_DIR,
                  spec.fileName,
                ),);
                expect(untouchedBase,).toBe(oldBytesOf(spec.fileName,),);
              },),);
            expect(renewedSpec.templateFileName,).toContain('template-',);
          },
        },),
      ],
    },),
    describe({
      name: refreshTemplate.name,
      children: [
        it({
          name: 'bakes a whole new dated template and removes the old undated one when no guest holds it',
          fn: async () => {
            await Promise.all([
              rm(
                IMAGES_DIR,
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
            await writeFile(
              join(
                IMAGES_DIR,
                REFRESH_SPEC.fileName,
              ),
              oldBytesOf(REFRESH_SPEC.fileName,),
            );
            await writeFile(
              join(
                IMAGES_DIR,
                REFRESH_SPEC.templateFileName,
              ),
              oldBytesOf(REFRESH_SPEC.templateFileName,),
            );
            await writeScenario(join(
              home,
              'virsh-state-refresh-succeeds',
            ),);
            /**
             Stand-in `qemu-img` whose conversion writes a whole replacement
             template and exits zero.
             */
            const qemuImg = await writeQemuImg({
              content: WHOLE_TEMPLATE,
              status: 0,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);

            /**
             Path the refresh answered.
             */
            const templatePath = await refreshTemplate({ spec: REFRESH_SPEC, },);

            expect(templatePath,).not.toBe(join(
              IMAGES_DIR,
              REFRESH_SPEC.templateFileName,
            ),);
            expect(templatePath,).toContain('template-refresh-',);
            /**
             Bytes the refreshed template holds.
             */
            const templateText = await contentOf(templatePath,);
            expect(templateText,).toBe(WHOLE_TEMPLATE,);
            /**
             Bytes the base image still holds, untouched by the template refresh.
             */
            const baseText = await contentOf(join(
              IMAGES_DIR,
              REFRESH_SPEC.fileName,
            ),);
            expect(baseText,).toBe(oldBytesOf(REFRESH_SPEC.fileName,),);
            expect(await namesIn(IMAGES_DIR,),).toEqual([
              REFRESH_SPEC.fileName,
              templatePath.slice(IMAGES_DIR.length + 1,),
              `${templatePath.slice(IMAGES_DIR.length + 1,)}${TEMPLATE_BAKE_RECORD_SUFFIX}`,
            ].toSorted(),);
            /**
             What the removed undated template path now answers.
             */
            const oldTemplateText = await contentOf(join(
              IMAGES_DIR,
              REFRESH_SPEC.templateFileName,
            ),);
            expect(oldTemplateText,).toContain('unreadable',);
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
