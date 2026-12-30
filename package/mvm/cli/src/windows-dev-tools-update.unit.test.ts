/**
 `mvm update` renews a Windows image's dev-tools layer only when the recipe
 digest changed: an unchanged digest keeps the cached template without starting a
 guest or downloading the Windows ISO, and a changed digest bakes a new layer and
 removes the old one no guest's disk names.

 Every case uses the package's stand-in `virsh`, a scripted `qemu-img`, a copied
 lock file in a disposable folder and a disposable home. No network request, real
 domain, ISO or Windows installation exists in any case.
 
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
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { it, } from './fixture.test-limits.ts';

//region Disposable home and stand-in tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its cache and data folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-windows-dev-tools-update-home-',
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
  IMAGES,
  update,
  windowsDevToolsRecipeOf,
  windowsDevToolsReleaseRecordPathOf,
} = mvm;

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
 Folder for this case's stand-in `qemu-img` record.
 */
const RECORD_DIR = join(
  home,
  'records',
);

/**
 Record of every `qemu-img` invocation.
 */
const QEMU_RECORD = join(
  RECORD_DIR,
  'qemu-img-calls.jsonl',
);

/**
 Bytes of the stand-in plain Windows template.
 */
const PLAIN_BYTES = 'stand-in plain Windows template bytes\n';

/**
 Bytes the stand-in `qemu-img convert` writes as a whole layer template.
 */
const WHOLE_TEMPLATE = 'a whole updated Windows dev tools template\n';

/**
 Version word of the old lock.
 */
const OLD_NODE_RELEASE = '99.1.2';

/**
 Version word of the new lock.
 */
const NEW_NODE_RELEASE = '99.9.9';

/**
 Version word of the pnpm lock pin, whose recorded Windows archive checksum
 matches the lock.
 */
const LOCK_PNPM_RELEASE = (JSON.parse(
  await readFile(new URL('../../../../chromapm.lock.json', import.meta.url,), 'utf8',),
) as { readonly tools: { readonly pnpm: { readonly version: string; }; }; }).tools.pnpm.version;

/**
 Version word of the stand-in nextest lock pin.
 */
const LOCK_NEXTEST_RELEASE = '0.8.7';

/**
 Version word of the stand-in Rust lock pin.
 */
const LOCK_RUST_RELEASE = 'nightly-2099-01-02';

//endregion Disposable home and stand-in tools

//region Fixtures

/**
 One lock file with every field the recipe reads.

 @param nodeRelease - node version word in the lock

 @returns lock file text

 @example
 ```ts
 const lock = lockTextOf({ nodeRelease: '99.1.2' });
 ```
 */
function lockTextOf({ nodeRelease, }: { readonly nodeRelease: string; },): string {
  return JSON.stringify({
    tools: {
      'android-sdk': {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('android-sdk',)
              .digest('hex',),
            url: 'https://example.invalid/android-commandlinetools.zip',
          },
        },
        env: {
          ANDROID_HOME: 'android-sdk/24.0',
          ANDROID_SDK_ROOT: 'android-sdk/24.0',
        },
        options: {
          androidPackages: ['platform-tools',],
        },
        version: '24.0',
      },
      'cargo:cargo-nextest': {
        version: LOCK_NEXTEST_RELEASE,
      },
      'cargo:monochromatic-lint': {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('linter',)
              .digest('hex',),
            url: 'https://example.invalid/linter.tar.gz',
          },
        },
        version: '1.2.3',
      },
      java: {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('java',)
              .digest('hex',),
            url: 'https://example.invalid/java.tar.gz',
          },
        },
        env: {
          JAVA_HOME: 'java/temurin-21.0.13.1+2.0.LTS',
        },
        version: 'temurin-21.0.13.1+2.0.LTS',
      },
      node: {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('node',)
              .digest('hex',),
            url: 'https://example.invalid/node.tar.gz',
          },
        },
        version: nodeRelease,
      },
      pants: {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('pants',)
              .digest('hex',),
            url: 'https://example.invalid/pants',
          },
        },
        version: '2.33.2',
      },
      pnpm: {
        artifacts: {
          'linux-x64': {
            sha256: createHash('sha256',)
              .update('pnpm',)
              .digest('hex',),
            url: 'https://example.invalid/pnpm.tar.gz',
          },
        },
        version: LOCK_PNPM_RELEASE,
      },
      rust: {
        options: {
          rustComponents: ['clippy', 'llvm-tools', 'rust-src', 'rustc-dev', 'rustfmt',],
        },
        version: LOCK_RUST_RELEASE,
      },
    },
  },);
}

/**
 Writes a disposable lock root with a chosen node pin.

 @param nodeRelease - node version word in the fixture lock

 @returns folder holding `chromapm.lock.json`

 @example
 ```ts
 const root = await writeLockRoot({ nodeRelease: '99.1.2' });
 ```
 */
async function writeLockRoot({ nodeRelease, }: { readonly nodeRelease: string; },): Promise<string> {
  /**
   Folder holding the stand-in lock.
   */
  const root = await mkdtemp(join(
    home,
    'lock-root-',
  ),);
  await writeFile(
    join(root, 'chromapm.lock.json',),
    lockTextOf({ nodeRelease, },),
  );
  return root;
}

/**
 Writes the scripted `qemu-img` that records its arguments, creates the disk it
 is asked for, and writes a whole template on conversion.

 @returns path of the executable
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
const { appendFileSync, writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
appendFileSync(${JSON.stringify(QEMU_RECORD,)}, JSON.stringify(args) + '\\n');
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
 Writes the stand-in `virsh` scenario for a successful install.

 @param name - folder name for this case's stand-in state

 @returns state directory carrying the scenario and guest files
 */
async function writeScenario({ name, }: { readonly name: string; },): Promise<string> {
  /**
   State directory for this case.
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
      execExitCode: 0,
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  return state;
}

/**
 Clears the images, machines and qemu-img records folders and seeds the plain
 Windows template.

 @returns plain template path
 */
async function resetWorld(): Promise<string> {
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
    rm(
      RECORD_DIR,
      {
        force: true,
        recursive: true,
      },
    ),
  ],);
  await Promise.all([
    mkdir(
      IMAGES_DIR,
      { recursive: true, },
    ),
    mkdir(
      MACHINES_DIR,
      { recursive: true, },
    ),
    mkdir(
      RECORD_DIR,
      { recursive: true, },
    ),
  ],);
  await writeFile(
    QEMU_RECORD,
    '',
  );
  /**
   Plain template path.
   */
  const plainPath = join(
    IMAGES_DIR,
    'template-windows.qcow2',
  );
  await writeFile(plainPath, PLAIN_BYTES,);
  return plainPath;
}

/**
 Runs one async callback with the process working directory changed, restoring
 it when the scope ends.

 @param path - working directory inside the callback

 @returns async disposable restoring the earlier directory

 @example
 ```ts
 await using _cwd = await changeDirectory(root);
 ```
 */
async function changeDirectory(path: string,): Promise<AsyncDisposable> {
  /**
   Earlier working directory restored on disposal.
   */
  const previous = process.cwd();
  process.chdir(path,);
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      process.chdir(previous,);
    },
  };
}

/**
 Runs one async callback with `MVM_TEST_UPDATE_ONLY_IMAGES` set to windows,
 deleting the variable when the scope ends.

 @returns async disposable clearing the variable

 @example
 ```ts
 await using _only = await updateOnlyWindows();
 ```
 */
async function updateOnlyWindows(): Promise<AsyncDisposable> {
  process.env.MVM_TEST_UPDATE_ONLY_IMAGES = 'windows';
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      Reflect.deleteProperty(process.env, 'MVM_TEST_UPDATE_ONLY_IMAGES',);
    },
  };
}

/**
 The `qemu-img` argument lists this case recorded.

 @returns every argument list, oldest first
 */
async function qemuCalls(): Promise<readonly (readonly string[])[]> {
  const text = await readFile(QEMU_RECORD, 'utf8',);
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
        return (typeof item) === 'string';
      },)))
        throw new Error('expected qemu-img arguments to be a string list',);
      return parsed;
    },);
}

//endregion Fixtures

await describe({
  name: 'mvm update for the Windows dev tools layer',
  concurrency: 1,
  children: [
    it({
      name: 'keeps the cached template and downloads nothing when the lock digest is unchanged',
      fn: async ctx => {
        /**
         Plain template the layer stands on.
         */
        const plainPath = await resetWorld();
        await writeQemuImg();
        /**
         State directory of the stand-in `virsh`.
         */
        const state = await writeScenario({ name: 'virsh-state-update-same-digest', },);
        /**
         Lock root with the current node pin.
         */
        const root = await writeLockRoot({ nodeRelease: OLD_NODE_RELEASE, },);
        /**
         Recipe digest of this lock and plain template.
         */
        const {digest} = (await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root,
        },));
        /**
         Template the current digest already has.
         */
        const templatePath = join(
          IMAGES_DIR,
          `template-windows-dev-tools-${digest}-2026-12-23T00-00-00.000Z.qcow2`,
        );
        await writeFile(templatePath, 'current layer template\n',);
        /**
         Fetch stub that fails if an update asks for any URL.
         */
        ctx.sinon
          .stub(globalThis, 'fetch',)
          .callsFake(async function refuseFetch() {
            throw new Error('update must not download for an unchanged dev tools digest',);
          },);
        await using _only = await updateOnlyWindows();
        await using _cwd = await changeDirectory(root,);

        await update();

        expect(await readFile(templatePath, 'utf8',),).toBe('current layer template\n',);
        expect(await qemuCalls(),).toEqual([],);
        expect(await readdir(
          join(
            state,
            'guest',
            'C',
          ),
        ),).toEqual([],);
      },
    },),

    it({
      name: 'bakes a new layer over the plain template when the lock digest changed and removes the old one',
      fn: async ctx => {
        /**
         Plain template both digests stand on.
         */
        const plainPath = await resetWorld();
        await writeQemuImg();
        /**
         State directory of the stand-in `virsh`.
         */
        const state = await writeScenario({ name: 'virsh-state-update-new-digest', },);
        /**
         Old lock root with the earlier node pin.
         */
        const oldRoot = await writeLockRoot({ nodeRelease: OLD_NODE_RELEASE, },);
        /**
         New lock root whose node pin changed the recipe digest.
         */
        const newRoot = await writeLockRoot({ nodeRelease: NEW_NODE_RELEASE, },);
        /**
         Registry digest of the old lock.
         */
        const oldDigest = (await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root: oldRoot,
        },)).digest;
        /**
         Registry digest of the new lock.
         */
        const newDigest = (await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root: newRoot,
        },)).digest;
        expect(newDigest,).not.toBe(oldDigest,);
        /**
         Old layer template standing beside the plain one.
         */
        const oldPath = join(
          IMAGES_DIR,
          `template-windows-dev-tools-${oldDigest}-2026-12-23T00-00-00.000Z.qcow2`,
        );
        await writeFile(oldPath, 'old layer template\n',);
        await writeFile(
          windowsDevToolsReleaseRecordPathOf(oldPath,),
          '{}\n',
        );
        /**
         Fetch stub that fails if an update asks for any URL.
         */
        ctx.sinon
          .stub(globalThis, 'fetch',)
          .callsFake(async function refuseFetch() {
            throw new Error('update must not download for a dev tools layer update',);
          },);
        await using _only = await updateOnlyWindows();
        await using _cwd = await changeDirectory(newRoot,);

        await update();

        /**
         Names in the images folder after the update.
         */
        const names = await readdir(IMAGES_DIR,);
        expect(names,).toContain('template-windows.qcow2',);
        expect(names,).not.toContain(`template-windows-dev-tools-${oldDigest}-2026-12-23T00-00-00.000Z.qcow2`,);
        expect(names,).not.toContain(`template-windows-dev-tools-${oldDigest}-2026-12-23T00-00-00.000Z.qcow2.releases.json`,);
        /**
         New layer template the update published.
         */
        const newName = names.find(function isNewLayer(name,) {
          return name.startsWith(`template-windows-dev-tools-${newDigest}-`,);
        },);
        expect(newName,).toBeDefined();
        if (newName !== undefined)
          expect(await readFile(join(IMAGES_DIR, newName,), 'utf8',),).toBe(WHOLE_TEMPLATE,);
        /**
         Install script the bake pushed into the guest.
         */
        const pushed = await readFile(
          join(
            state,
            'guest',
            'C',
            'mvm-dev-tools-install.ps1',
          ),
          'utf8',
        );
        expect(pushed,).toContain(`digest=${newDigest}`,);
        expect(pushed,).toContain(`node=${NEW_NODE_RELEASE}`,);
        /**
         The Server Core registry entry the update refreshed.
         */
        const spec = IMAGES.windows;
        expect(spec,).toBeDefined();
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
