/**
 A template conversion that fails partway leaves no file at the cached template
 path, so the next run bakes the template again instead of taking a truncated
 image for a complete one.

 The host tools are stand-ins this file writes: `fixture.fake-virsh.ts` answers
 the guest agent and the shutdown wait, and a `qemu-img` executable writes a
 scripted part of the template and exits nonzero, or writes it whole and exits
 zero as the control. No libvirt domain, no guest and no real image exists in any
 case. HOME and XDG_CACHE_HOME point at a disposable directory, because the vms
 and images folders are derived from them when the package loads.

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
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  basename,
  join,
} from 'node:path';


import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its vms and cache folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-cut-off-template-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
await installCompiledProgramBuilder({ home, },);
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
const FAKE_VIRSH_PATH = join(
  import.meta.dirname,
  'fixture.fake-virsh.ts',
);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  FAKE_VIRSH_PATH,
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const { ensureLinuxTemplate, } = mvm;

/**
 Folder mvm caches downloaded images and baked templates in.
 */
const IMAGES = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 Name of the image whose template the bake converts.
 */
const IMAGE_FILE_NAME = 'cut-off-base.qcow2';

/**
 Name of the template the bake converts into.
 */
const TEMPLATE_FILE_NAME = 'template-cut-off.qcow2';

/**
 Bytes a whole converted template holds; a boundary value made up for this test.
 */
const WHOLE_TEMPLATE = 'the bytes a whole template holds\n'.repeat(32,);

/**
 Bytes the failing stand-in writes before it exits; a scripted part, not a capture.
 */
const PARTIAL_TEMPLATE = 'half of a template';

/**
 The Linux image spec the bake is handed.
 */
const SPEC = {
  defaultUser: 'ubuntu',
  fileName: IMAGE_FILE_NAME,
  // seedCache writes an empty stand-in image.
  integrity: { algorithm: 'sha256', hex: createHash('sha256',).digest('hex',), },
  initSystem: 'systemd',
  osFamily: 'linux',
  shell: '/bin/bash',
  templateFileName: TEMPLATE_FILE_NAME,
  url: 'https://example.invalid/cut-off-base.qcow2',
} as const;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Writes the scenario the stand-in `virsh` answers with for one case: no domain
 stands before the bake, and no virtiofs share is involved. Each case gets its own state
 directory, because the stand-in's recorded undefined definitions outlive one bake.

 @param state - state directory this case's stand-in reads and writes

 @param shutdownRequestsLost - shutdown requests that never reach the guest
 */
async function writeScenario(
  state: string,
  { shutdownRequestsLost = 0, }: { readonly shutdownRequestsLost?: number; } = {},
): Promise<void> {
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
      shutdownRequestsLost,
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Writes the cached base image the bake creates its overlay from.

 @returns the path written
 */
async function writeBaseImage(): Promise<string> {
  await mkdir(
    IMAGES,
    { recursive: true, },
  );
  /**
   Path of the cached base image.
   */
  const baseImage = join(
    IMAGES,
    IMAGE_FILE_NAME,
  );
  await writeFile(
    baseImage,
    '',
  );
  return baseImage;
}

/**
 Writes a stand-in `qemu-img` whose `create` succeeds and whose `convert` writes
 the part of a template it is given and then exits with the given status.

 @param status - exit status the convert reports; zero means a whole template

 @param content - bytes the convert writes to the path it was given

 @returns path of the executable

 @example
 ```ts
 const qemuImg = await writeQemuImg({ content: PARTIAL_TEMPLATE, status: 1 });
 ```
 */
async function writeQemuImg({
  content,
  status,
}: {
  readonly content: string;
  readonly status: number;
},): Promise<string> {
  /**
   Folder for the stand-in executables.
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
   Path of this case's stand-in.
   */
  const path = join(
    bin,
    `qemu-img-${String(status,)}-${String(content.length,)}`,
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

//endregion Fixtures

await describe({
  name: 'a template conversion that was cut off leaves no cached template',
  concurrency: 1,
  children: [
    it({
      name: 'leaves the cached template path absent when the conversion fails partway',
      fn: async () => {
        await writeScenario(join(
          home,
          'virsh-state-partial',
        ),);
        await writeBaseImage();
        /**
         Stand-in `qemu-img` that writes part of the template and exits nonzero.
         */
        const qemuImg = await writeQemuImg({
          content: PARTIAL_TEMPLATE,
          status: 1,
        },);
        process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
        /**
         What the failed bake threw.
         */
        let caught: unknown;
        try {
          await ensureLinuxTemplate(SPEC,);
        }
        catch (error) {
          caught = error;
        }
        expect(Error.isError(caught,),).toBe(true,);
        /**
         Every name in the images folder, which holds the base image and no
         template file, whole or partial.
         */
        const entries = await readdir(IMAGES,);
        expect(entries,).toContain(IMAGE_FILE_NAME,);
        expect(entries,).not.toContain(TEMPLATE_FILE_NAME,);
        expect(entries.filter(function isNotBaseImage(name,) {
          return name !== IMAGE_FILE_NAME;
        },),).toStrictEqual([],);
        expect(entries.filter(function isPartFile(name,) {
          return name.startsWith('.',);
        },),).toStrictEqual([],);
      },
    },),

    it({
      name: 'caches a whole converted template and returns its path',
      fn: async () => {
        await writeScenario(join(
          home,
          'virsh-state-whole',
        ),);
        await writeBaseImage();
        /**
         Stand-in `qemu-img` that writes the whole template and exits zero.
         */
        const qemuImg = await writeQemuImg({
          content: WHOLE_TEMPLATE,
          status: 0,
        },);
        process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
        /**
         Path the bake answered.
         */
        const templatePath = await ensureLinuxTemplate(SPEC,);
        expect(templatePath,).not.toBe(join(
          IMAGES,
          TEMPLATE_FILE_NAME,
        ),);
        expect(basename(templatePath,)
          .startsWith('template-cut-off-',),).toBe(true,);
        expect(templatePath.endsWith('.qcow2',),).toBe(true,);
        expect(await readFile(templatePath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        /**
         Every name in the images folder, which holds no part file and no undated
         template beside the complete dated one.
         */
        const entries = await readdir(IMAGES,);
        expect(entries,).toContain(basename(templatePath,),);
        expect(entries,).not.toContain(TEMPLATE_FILE_NAME,);
        expect(entries.filter(function isPartFile(name,) {
          return name.startsWith('.',);
        },),).toStrictEqual([],);
      },
    },),

    it({
      name: 'asks the guest again when the first shutdown request was lost, and keeps the bake',
      fn: async () => {
        /**
         State directory of this case's stand-in.
         */
        const state = join(
          home,
          'virsh-state-lost-request',
        );
        await writeScenario(
          state,
          { shutdownRequestsLost: 1, },
        );
        await writeBaseImage();
        process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([
          await writeQemuImg({
            content: WHOLE_TEMPLATE,
            status: 0,
          },),
        ],);
        /**
         Path the bake answered.
         */
        const templatePath = await ensureLinuxTemplate(SPEC,);
        expect(await readFile(templatePath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        /**
         Every `virsh` call of the bake.
         */
        const calls = await readFile(
          join(
            state,
            'calls.jsonl',
          ),
          'utf8',
        );
        expect(calls.split('guest-shutdown',).length - 1,).toBe(2,);
      },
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
