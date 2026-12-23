/**
 The Windows desktop template bake installs onto the image's own 64G disk and
 hands Windows the desktop answer file, naming WIM image 2 and the desktop-only
 settings. The machine is the stand-in in `fixture.fake-virsh.ts`, `fetch`
 answers only the WinFsp release request with the cached file's digest, and a
 scripted `qemu-img` records the disk size and copies the answer ISO beside it.
 No real domain, guest or Windows installation exists in this file.
 
 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  type TestContext,
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its cache and data folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-windows-desktop-bake-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

// Set HOME before the harness loads mvm and its process-wide paths.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The template machine shares the private session every bake test uses.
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
  ensureTemplate,
  SESSION_DAEMON_ANSWER_DEADLINE_ENV,
  VIRSH_DEADLINE_MS,
  VIRTIO_WIN_DIGEST,
  VIRTIO_WIN_FILENAME,
  WINFSP_FILENAME,
  WINDOWS_PLAIN_IMAGES,
} = mvm;

// One late answer from a stand-in `virsh` is given the same two minutes every
// other `virsh` call gets, so the test waits for it instead of ending at the
// ten-second probe bound meant for a daemon that is stuck.
process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = String(VIRSH_DEADLINE_MS,);

/**
 Last resort against a stand-in that never finishes, twice the two-minute bound
 one `virsh` call gets so the product's own timeout names the stuck command first.
 */
const WINDOWS_BAKE_LAST_RESORT_MS = VIRSH_DEADLINE_MS * 2;

/**
 Folder mvm caches images, installers and baked templates in.
 */
const IMAGES_DIR = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 Folder this case keeps the copied answer ISO and `qemu-img` calls in.
 */
const RECORD_DIR = join(
  home,
  'records',
);

/**
 Bytes of the stand-in evaluation ISO.
 */
const WINDOWS_ISO_BYTES = 'stand-in Windows evaluation ISO bytes\n';

/**
 Bytes of the stand-in virtio-win ISO.
 */
const VIRTIO_WIN_BYTES = 'stand-in virtio-win ISO bytes\n';

/**
 Bytes of the stand-in WinFsp installer.
 */
const WINFSP_BYTES = 'stand-in WinFsp installer bytes\n';

/**
 Bytes the stand-in `qemu-img convert` writes as the baked template.
 */
const WHOLE_TEMPLATE = 'a whole desktop template written by the stand-in\n';

/**
 The WinFsp release metadata URL `ensureWinFsp` asks.
 */
const WINFSP_RELEASE_URL = 'https://api.github.com/repos/winfsp/winfsp/releases/latest';

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Digest of one stand-in file's bytes.

 @param text - bytes to hash

 @returns the SHA-256 hex digest
 */
function sha256Of(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Seeds the cached image, VirtIO ISO and WinFsp installer, and pins their digests
 to the scripted bytes.

 @param ctx - stubs the registry's integrity values and blocks any other fetch

 @returns nothing; the cache holds the three files
 */
async function seedCache(ctx: TestContext,): Promise<void> {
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
  await mkdir(
    RECORD_DIR,
    { recursive: true, },
  );
  /**
   The desktop registry entry whose fixed digests are scripted for these bytes.
   */
  const spec = WINDOWS_PLAIN_IMAGES['windows-desktop-plain'];
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the registry holds no windows-desktop-plain entry any more',);
  ctx.sinon
    .stub(spec, 'integrity',)
    .value({
      algorithm: 'sha256',
      hex: sha256Of(WINDOWS_ISO_BYTES,),
    },);
  ctx.sinon
    .stub(VIRTIO_WIN_DIGEST, 'hex',)
    .value(sha256Of(VIRTIO_WIN_BYTES,),);
  await Promise.all([
    writeFile(join(IMAGES_DIR, spec.fileName,), WINDOWS_ISO_BYTES,),
    writeFile(join(IMAGES_DIR, VIRTIO_WIN_FILENAME,), VIRTIO_WIN_BYTES,),
    writeFile(join(IMAGES_DIR, WINFSP_FILENAME,), WINFSP_BYTES,),
  ],);
  ctx.sinon
    .stub(globalThis, 'fetch',)
    .callsFake(async function answer(input,) {
      /**
       URL this request names.
       */
      const url = (typeof input) === 'string'
        ? input
        : ((input instanceof URL) ? input.href : input.url);
      if (url !== WINFSP_RELEASE_URL)
        throw new Error(`a desktop bake test must not fetch ${url}`,);
      return Response.json(
        {
          assets: [{
            name: 'winfsp-stand-in.msi',
            browser_download_url: 'https://github.com/winfsp/winfsp/releases/download/test/winfsp-stand-in.msi',
            digest: `sha256:${sha256Of(WINFSP_BYTES,)}`,
          },],
        },
        {
          headers: { 'content-type': 'application/json', },
          status: 200,
        },
      );
    },);
}

/**
 Writes the stand-in `qemu-img` that records its arguments, creates the disk it
 is asked for, copies the answer ISO beside the disk before cleanup, and writes a
 whole template on conversion.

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
const { appendFileSync, copyFileSync, writeFileSync } = require('node:fs');
const { dirname, join } = require('node:path');
const args = process.argv.slice(2);
appendFileSync(join(${JSON.stringify(RECORD_DIR,)}, 'qemu-img-calls.jsonl'), JSON.stringify(args) + '\\n');
if (args[0] === 'create') writeFileSync(args.at(-2), '');
else if (args[0] === 'convert') {
  const disk = args.at(-2);
  copyFileSync(join(dirname(disk), 'autounattend.iso'), join(${JSON.stringify(RECORD_DIR,)}, 'autounattend.iso'));
  writeFileSync(args.at(-1), ${JSON.stringify(WHOLE_TEMPLATE,)});
}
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
 Writes the stand-in `virsh` scenario: the template machine is shut off when
 waited on, and its four guest commands report success.

 @param name - folder name for this case's stand-in state

 @returns nothing; sets the stand-in's state directory for this process
 */
async function writeScenario(name: string,): Promise<void> {
  /**
   State directory for this case.
   */
  const state = join(
    home,
    name,
  );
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
      domains: [
        {
          name: 'mvm-template-setup',
          state: 'shut off',
        },
      ],
      execExitCodes: [
        0,
        0,
        0,
        0,
      ],
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'a windows-desktop template bake',
      children: [
        it({
          name: 'creates a 64G disk and hands Windows the desktop answer file with WIM image 2',
          timeout: WINDOWS_BAKE_LAST_RESORT_MS,
          fn: async ctx => {
            await seedCache(ctx,);
            await writeQemuImg();
            await writeScenario('virsh-state-desktop-bake',);
            /**
             The desktop registry entry.
             */
            const spec = WINDOWS_PLAIN_IMAGES['windows-desktop-plain'];
            if ((spec === undefined) || (spec.osFamily !== 'windows'))
              throw new Error('the registry holds no windows-desktop-plain entry any more',);

            /**
             Path of the template this bake published.
             */
            const templatePath = await ensureTemplate(spec,);

            expect(templatePath,).toContain(join(IMAGES_DIR, 'template-windows-desktop-'),);
            expect(await readFile(templatePath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
            /**
             Every `qemu-img` argument list the bake made.
             */
            const calls = (await readFile(
              join(RECORD_DIR, 'qemu-img-calls.jsonl',),
              'utf8',
            )).trim()
              .split('\n',)
              .map(function parseCall(line,) {
                /**
                 Parsed argument list, expected to hold strings.
                 */
                const parsed: unknown = JSON.parse(line,);
                if ((!Array.isArray(parsed,)) || (!parsed.every(function isText(item,) {
                  return (typeof item) === 'string';
                },)))
                  throw new Error('expected qemu-img arguments to be a string list',);
                return parsed;
              },);
            /**
             The install disk's creation call, the first `create` the bake makes.
             */
            const diskCreate = calls.find(function isDiskCreate(call,) {
              return (call[0] === 'create') && call.some(function isDiskPath(arg,) {
                return arg.endsWith('disk.qcow2',);
              },);
            },);
            expect(diskCreate,).toContain('64G',);
            /**
             The answer ISO the bake attached, copied before cleanup.
             */
            const answerIso = await readFile(
              join(RECORD_DIR, 'autounattend.iso',),
              'latin1',
            );
            expect(answerIso,).toContain('FilterAdministratorToken',);
            expect(answerIso,).toContain('DoNotOpenServerManagerAtLogon',);
            expect(answerIso,).toContain('<Value>2</Value>',);
            expect(answerIso,).not.toContain('<Value>1</Value>',);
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
