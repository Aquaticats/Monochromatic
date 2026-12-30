/**
 The Windows dev-tools layer: a create takes the newest layer template that
 stands whatever digest it has and names the releases that differ, or uses the
 plain template and starts one background bake when none stands; a failed bake
 leaves the next create on the plain template; update bakes a changed digest
 and removes an older layer only when no guest's disk names it; and a host
 without `chromapm.lock.json` falls back to the plain template with one line.

 Every case uses the package's stand-in `virsh`, stand-in `systemd-run`, a
 scripted `qemu-img` and a disposable home. No real domain, guest, ISO or
 Windows installation exists in this file.
 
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
import {
  delimiter,
  join,
  resolve as resolvePath,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

import { qcow2Header, } from './fixture.qcow2-header.ts';
import {
  waitForSystemdRunCalls,
} from './fixture.wait-for-systemd-run-calls.ts';
import { it, } from './fixture.test-limits.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its cache and data folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-windows-dev-tools-bake-home-',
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
  ensureWindowsDevToolsTemplate,
  IMAGES,
  installedWindowsDevToolsTemplates,
  refreshWindowsDevToolsTemplate,
  bakeWindowsDevToolsTemplate,
  runWindowsDevToolsBakeFromEnvironment,
  WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV,
  WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV,
  windowsDevToolsPlainFallbackLine,
  windowsDevToolsRecipeOf,
  writeWindowsDevToolsReleaseRecord,
} = mvm;

/**
 Folder the stand-in `systemd-run` records its calls in.
 */
const SYSTEMD_RUN_STATE_DIR = join(
  home,
  'fake-systemd-run-state',
);

/**
 Folder holding the stand-in `systemd-run` executable.
 */
const SYSTEMD_RUN_BIN_DIR = join(
  home,
  'fake-systemd-run-bin',
);

/**
 The process `PATH` before this file's stand-in was added.
 */
const ORIGINAL_PATH = process.env.PATH ?? '';

await mkdir(
  SYSTEMD_RUN_BIN_DIR,
  { recursive: true, },
);
await writeFile(
  join(SYSTEMD_RUN_BIN_DIR, 'systemd-run',),
  `#!${process.execPath}
const { appendFileSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const args = process.argv.slice(2);
const state = process.env.MVM_TEST_SYSTEMD_RUN_STATE;
if (state === undefined) { throw new Error('MVM_TEST_SYSTEMD_RUN_STATE is not set'); }
const unitArgument = args.find((argument) => argument.startsWith('--unit='));
const unit = unitArgument === undefined ? '' : unitArgument.slice('--unit='.length);
const delayMs = Number(process.env.MVM_TEST_SYSTEMD_RUN_DELAY_MS ?? '0');
if (delayMs > 0) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, delayMs); }
let accepted = false;
if (unit === '') {
  accepted = true;
}
else {
  try {
    writeFileSync(join(state, 'unit-' + unit + '.started'), 'started', { flag: 'wx' });
    accepted = true;
  }
  catch (error) {
    if (error.code !== 'EEXIST') { throw error; }
  }
}
appendFileSync(join(state, 'calls.jsonl'), JSON.stringify({ accepted, args }) + '\\n');
process.exit(accepted ? 0 : 1);
`,
);
await chmod(
  join(SYSTEMD_RUN_BIN_DIR, 'systemd-run',),
  0o700,
);
process.env.PATH = [
  SYSTEMD_RUN_BIN_DIR,
  ORIGINAL_PATH,
].join(delimiter,);
process.env.MVM_TEST_SYSTEMD_RUN_STATE = SYSTEMD_RUN_STATE_DIR;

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
 Folder this case keeps its stand-in `qemu-img` record in.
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
 Bytes of the stand-in plain Server Core template.
 */
const PLAIN_BYTES = 'stand-in plain Windows template bytes\n';

/**
 Bytes of the stand-in plain desktop template.
 */
const PLAIN_DESKTOP_BYTES = 'stand-in plain Windows desktop template bytes\n';

/**
 Bytes the stand-in `qemu-img convert` writes as a whole layer template.
 */
const WHOLE_TEMPLATE = 'a whole Windows dev tools template written by the stand-in\n';

/**
 Version word of the stand-in lock.
 */
const LOCK_NODE_RELEASE = '99.1.2';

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

/**
 Folder of the repository whose lock the create-path case reads.
 */
const REPO_ROOT = resolvePath(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Text in the failure error naming the non-zero guest status.
 */
const ERROR_STATUS_ONE = 'status 1';

//endregion Disposable home and stand-in host tools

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
            sha256: 'e'.repeat(64,),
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
            sha256: 'b'.repeat(64,),
            url: 'https://example.invalid/linter.tar.gz',
          },
        },
        version: '1.2.3',
      },
      java: {
        artifacts: {
          'linux-x64': {
            sha256: 'd'.repeat(64,),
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
            sha256: 'a'.repeat(64,),
            url: 'https://example.invalid/node.tar.gz',
          },
        },
        version: nodeRelease,
      },
      pants: {
        artifacts: {
          'linux-x64': {
            sha256: 'f'.repeat(64,),
            url: 'https://example.invalid/pants',
          },
        },
        version: '2.33.2',
      },
      pnpm: {
        artifacts: {
          'linux-x64': {
            sha256: 'c'.repeat(64,),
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
 A digest derived from a label, so test names carry no unexplained hex blob.

 @param label - text the digest stands for

 @returns thirty-two hex characters

 @example
 ```ts
 const oldDigest = digestOf('old-bake');
 ```
 */
function digestOf(label: string,): string {
  return createHash('sha256',)
    .update(label,)
    .digest('hex',)
    .slice(
    0,
    32,
    );
}

/**
 A stand-in dated template name carrying one digest.

 @param digest - recipe digest

 @returns template file name inside the images folder

 @example
 ```ts
 const name = layerTemplateNameOf('0123456789abcdef0123456789abcdef');
 ```
 */
function layerTemplateNameOf(digest: string,): string {
  return `template-windows-dev-tools-${digest}-2026-12-23T00-00-00.000Z.qcow2`;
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
 Writes the stand-in `virsh` scenario for one case.

 @param execExitCode - status the scripted install command reports

 @param name - folder name for this case's stand-in state

 @param shutdownHangsUntilStart - starts before which the guest ignores a shutdown request

 @returns state directory carrying the scenario and guest files

 @example
 ```ts
 const state = await writeScenario({ execExitCode: 0, name: 'success' });
 ```
 */
async function writeScenario({
  execExitCode,
  name,
  shutdownHangsUntilStart = 0,
}: {
  readonly execExitCode: number;
  readonly name: string;
  readonly shutdownHangsUntilStart?: number;
},): Promise<string> {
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
      execExitCode,
      shutdownHangsUntilStart,
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  return state;
}

/**
 Clears the images, machines and qemu-img records folders for one case.

 @returns nothing; the folders are empty and present
 */
async function resetWorld(): Promise<void> {
  Reflect.deleteProperty(process.env, 'MVM_TEST_SYSTEMD_RUN_DELAY_MS',);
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
    rm(
      SYSTEMD_RUN_STATE_DIR,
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
    mkdir(
      SYSTEMD_RUN_STATE_DIR,
      { recursive: true, },
    ),
  ],);
  await writeFile(
    QEMU_RECORD,
    '',
  );
}

/**
 The stand-in `systemd-run` calls this case recorded.

 @returns every call, oldest first
 */
async function systemdRunCalls(): Promise<readonly { readonly accepted: boolean; readonly args: readonly string[]; }[]> {
  try {
    /**
     Raw stand-in call log.
     */
    const text = await readFile(
      join(
        SYSTEMD_RUN_STATE_DIR,
        'calls.jsonl',
      ),
      'utf8',
    );
    return text.trim()
      .split('\n',)
      .filter(function isLine(line,) {
        return line !== '';
      },)
      .map(function parseCall(line,) {
        /**
         Parsed call, checked to hold the shape this test writes.
         */
        const parsed: unknown = JSON.parse(line,);
        if (((typeof parsed) !== 'object')
          || (parsed === null)
          || (!('accepted' in parsed))
          || (!('args' in parsed))
          || (!Array.isArray(parsed.args,)))
          throw new Error(`the stand-in systemd-run wrote a line this test cannot read: ${line}`,);
        return {
          accepted: parsed.accepted === true,
          args: parsed.args
            .filter(function isText(argument: unknown,): argument is string {
              return (typeof argument) === 'string';
            },),
        };
      },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Seeds the plain Windows template the layer stands on.

 @param bytes - bytes of the stand-in plain template

 @param name - file name of the plain template

 @returns plain template path

 @example
 ```ts
 const plain = await seedPlainTemplate({ bytes: PLAIN_BYTES, name: 'template-windows.qcow2' });
 ```
 */
async function seedPlainTemplate({
  bytes,
  name,
}: {
  readonly bytes: string;
  readonly name: string;
},): Promise<string> {
  /**
   Path of the seeded plain template.
   */
  const path = join(
    IMAGES_DIR,
    name,
  );
  await writeFile(path, bytes,);
  return path;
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

/**
 Saves the current number of lines in a `jsonl` record file.

 @param path - file whose length to read

 @returns line count, zero when the file is absent
 */
async function lineCountOf(path: string,): Promise<number> {
  try {
    const text = await readFile(path, 'utf8',);
    return (text.trim() === '') ? 0 : text.trim()
      .split('\n',).length;
  }
  catch (error) {
    if (Error.isError(error,))
      return 0;
    throw error;
  }
}

//endregion Fixtures

/**
 Limits of a shutdown wait counted in looks at the guest: a guest that does not
 go off at once counts as hanging by the next look.
 */
const HANGS_AT_ONCE = {
  askAgainMs: 1,
  leastMs: 0,
  pollIntervalMs: 1,
  progressBytes: 100,
  stallMs: 1,
};

await describe({
  name: 'the Windows dev tools layer bake',
  concurrency: 1,
  children: [
    it({
      name: 'uses the plain template and starts one background bake when no layer stands',
      fn: async ctx => {
        await resetWorld();
        await writeQemuImg();
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        const state = await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-first-use',
        },);
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          logged.push(String(message,),);
        },);

        const templatePath = await ensureWindowsDevToolsTemplate({
          root: REPO_ROOT,
          spec,
        },);
        const calls = await waitForSystemdRunCalls({
          atLeast: 1,
          readCalls: systemdRunCalls,
        },);

        expect(templatePath,).toBe(plainPath,);
        expect(await qemuCalls(),).toEqual([],);
        expect(calls,).toHaveLength(1,);
        expect(calls[0]?.accepted,).toBe(true,);
        expect(calls[0]?.args,).toContain('--user',);
        expect(calls[0]?.args,).toContain('--unit=mvm-windows-dev-tools-bake-windows',);
        expect(calls[0]?.args,).toContain('--collect',);
        expect(calls[0]?.args,).toContain('--expand-environment=no',);
        expect(calls[0]?.args,).toContain(`--setenv=${WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV}=${REPO_ROOT}`,);
        expect(calls[0]?.args,).toContain(`--setenv=${WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV}=windows`,);
        expect(calls[0]?.args,).toContain('bake-windows-dev-tools',);
        expect(logged.filter(function namesPlainWhileBake(line,) {
          return line.includes('no Windows dev tools layer template stands',);
        },),).toHaveLength(1,);
        expect(logged.join('\n',),).toContain(plainPath,);
        expect(logged.join('\n',),).toContain('started a dev-tools layer bake in background unit mvm-windows-dev-tools-bake-windows.service',);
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
      name: 'takes the newest layer template whatever its digest and names the differing releases without baking',
      fn: async ctx => {
        await resetWorld();
        await writeQemuImg();
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        const oldRoot = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        const newRoot = await writeLockRoot({ nodeRelease: '99.9.9', },);
        const oldRecipe = await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root: oldRoot,
        },);
        const newerPath = join(
          IMAGES_DIR,
          `template-windows-dev-tools-${oldRecipe.digest}-2026-12-23T10-00-00.000Z.qcow2`,
        );
        await writeFile(newerPath, 'newer old-digest layer template\n',);
        await writeWindowsDevToolsReleaseRecord({
          digest: oldRecipe.digest,
          pins: oldRecipe.pins,
          templatePath: newerPath,
        },);
        const olderPath = join(
          IMAGES_DIR,
          `template-windows-dev-tools-${digestOf('older-layer',)}-2026-12-22T10-00-00.000Z.qcow2`,
        );
        await writeFile(olderPath, 'older layer template\n',);
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          logged.push(String(message,),);
        },);

        const answer = await ensureWindowsDevToolsTemplate({
          root: newRoot,
          spec,
        },);

        expect(answer,).toBe(newerPath,);
        expect(await systemdRunCalls(),).toEqual([],);
        expect(await qemuCalls(),).toEqual([],);
        expect(await readFile(newerPath, 'utf8',),).toBe('newer old-digest layer template\n',);
        expect(await readFile(olderPath, 'utf8',),).toBe('older layer template\n',);
        const useLine = logged.find(function namesCached(line,) {
          return line.includes('using cached template',);
        },);
        expect(useLine,).toBeDefined();
        expect(useLine,).toContain(newerPath,);
        expect(useLine,).toContain('its releases differ from chromapm.lock.json',);
        expect(useLine,).toContain(`node: template ${LOCK_NODE_RELEASE}, chromapm.lock.json 99.9.9`,);
      },
    },),

    it({
      name: 'says when a cached layer record matches the lock or is missing',
      fn: async ctx => {
        await resetWorld();
        await writeQemuImg();
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        const root = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        const recipe = await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root,
        },);
        const templatePath = join(
          IMAGES_DIR,
          `template-windows-dev-tools-${recipe.digest}-2026-12-23T10-00-00.000Z.qcow2`,
        );
        await writeFile(templatePath, 'layer template\n',);
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          logged.push(String(message,),);
        },);

        await ensureWindowsDevToolsTemplate({
          root,
          spec,
        },);
        expect(logged.join('\n',),).toContain('its release record is missing',);
        await writeWindowsDevToolsReleaseRecord({
          digest: recipe.digest,
          pins: recipe.pins,
          templatePath,
        },);
        logged.length = 0;
        await ensureWindowsDevToolsTemplate({
          root,
          spec,
        },);
        expect(logged.join('\n',),).toContain('its releases match chromapm.lock.json',);
        expect(await systemdRunCalls(),).toEqual([],);
        expect(await qemuCalls(),).toEqual([],);
      },
    },),

    it({
      name: 'starts one bake when several creates start together',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-race',
        },);
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        const firstRoot = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        const secondRoot = await writeLockRoot({ nodeRelease: '99.9.9', },);
        process.env.MVM_TEST_SYSTEMD_RUN_DELAY_MS = '200';
        /**
         Plain template both creates fall back to.
         */
        const plainPath = join(
          IMAGES_DIR,
          'template-windows.qcow2',
        );

        const answers = await Promise.all([
          ensureWindowsDevToolsTemplate({
            root: firstRoot,
            spec,
          },),
          ensureWindowsDevToolsTemplate({
            root: secondRoot,
            spec,
          },),
        ],);
        const calls = await waitForSystemdRunCalls({
          atLeast: 2,
          readCalls: systemdRunCalls,
        },);

        expect(answers,).toEqual([
          plainPath,
          plainPath,
        ],);
        expect(calls.filter(function accepted(call,) {
          return call.accepted;
        },),).toHaveLength(1,);
        expect(calls.filter(function refused(call,) {
          return !call.accepted;
        },),).toHaveLength(1,);
        expect(calls[0]?.args,).toContain('--unit=mvm-windows-dev-tools-bake-windows',);
        expect(calls[1]?.args,).toContain('--unit=mvm-windows-dev-tools-bake-windows',);
      },
    },),

    it({
      name: 'leaves the next create on the plain template with one line after a failed bake',
      fn: async ctx => {
        await resetWorld();
        await writeQemuImg();
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        await writeScenario({
          execExitCode: 1,
          name: 'virsh-state-background-failure',
        },);
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        const root = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        process.env[WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV] = root;
        process.env[WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV] = 'windows';
        let caught: unknown;
        try {
          await runWindowsDevToolsBakeFromEnvironment();
        }
        catch (error) {
          caught = error;
        }
        Reflect.deleteProperty(process.env, WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV,);
        Reflect.deleteProperty(process.env, WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV,);
        expect(Error.isError(caught,),).toBe(true,);
        if (Error.isError(caught,))
          expect(caught.message,).toContain(ERROR_STATUS_ONE,);
        const namesAfterFailure = await readdir(IMAGES_DIR,);
        expect(namesAfterFailure,).toEqual(['template-windows.qcow2',]);
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          logged.push(String(message,),);
        },);

        const answer = await ensureWindowsDevToolsTemplate({
          root,
          spec,
        },);
        const calls = await waitForSystemdRunCalls({
          atLeast: 1,
          readCalls: systemdRunCalls,
        },);

        expect(answer,).toBe(plainPath,);
        expect(calls.filter(function accepted(call,) {
          return call.accepted;
        },),).toHaveLength(1,);
        expect(logged.filter(function namesPlainWhileBake(line,) {
          return line.includes('no Windows dev tools layer template stands',);
        },),).toHaveLength(1,);
        expect(logged.join('\n',),).toContain(plainPath,);
        expect(await readdir(IMAGES_DIR,),).toEqual(['template-windows.qcow2',]);
      },
    },),

    it({
      name: 'saves the layer after switching a hanging guest off and shutting it down on a second boot',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain template the layer stands on.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        // The layer's one boot hangs in its shutdown; the second one does not.
        const state = await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-layer-hanging-shutdown',
          shutdownHangsUntilStart: 2,
        },);
        /**
         The Server Core registry entry.
         */
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        /**
         Published layer template.
         */
        const templatePath = await bakeWindowsDevToolsTemplate({
          plainTemplatePath: plainPath,
          recipe: await windowsDevToolsRecipeOf({
            plainTemplatePath: plainPath,
            root: REPO_ROOT,
          },),
          rl: {
            debug: function debug(): void {},
            info: function info(): void {},
          },
          shutdownLimits: HANGS_AT_ONCE,
          spec,
        },);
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
        expect(calls.split('"start"',).length - 1,).toBe(2,);
      },
    },),

    it({
      name: 'builds a 64G desktop layer overlay over the desktop plain template',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain desktop template the layer stands on.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_DESKTOP_BYTES,
          name: 'template-windows-desktop.qcow2',
        },);
        await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-desktop-layer',
        },);
        /**
         The desktop registry entry.
         */
        const spec = IMAGES['windows-desktop'];
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows-desktop entry any more',);

        /**
         Path of the published desktop layer template.
         */
        const templatePath = await refreshWindowsDevToolsTemplate({
          root: REPO_ROOT,
          spec,
        },);

        expect(templatePath,).toContain('template-windows-desktop-dev-tools-',);
        expect(await readFile(templatePath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        expect(await readFile(plainPath, 'utf8',),).toBe(PLAIN_DESKTOP_BYTES,);
        /**
         The overlay creation call.
         */
        const createCall = (await qemuCalls()).find(function isCreate(call,) {
          return (call[0] === 'create') && call.includes('-b',);
        },);
        expect(createCall,).toBeDefined();
        expect(createCall,).toContain(plainPath,);
        expect(createCall,).toContain('64G',);
      },
    },),

    it({
      name: 'bakes a new digest and removes the old template when no guest disk names it',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain template both digests stand on.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-digest-change',
        },);
        /**
         Old lock root with the earlier node pin.
         */
        const oldRoot = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        /**
         New lock root whose node pin changed the recipe digest.
         */
        const newRoot = await writeLockRoot({ nodeRelease: '99.9.9', },);
        /**
         The Server Core registry entry.
         */
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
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
         Path of the old layer template standing beside the plain one.
         */
        const oldPath = join(
          IMAGES_DIR,
          layerTemplateNameOf(oldDigest,),
        );
        await writeFile(oldPath, 'old layer template bytes\n',);

        /**
         Path the refreshed layer published.
         */
        const newPath = await refreshWindowsDevToolsTemplate({
          root: newRoot,
          spec,
        },);

        expect(newPath,).toContain(join(
          IMAGES_DIR,
          `template-windows-dev-tools-${newDigest}-`,
        ),);
        expect(await readFile(newPath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        expect(await readdir(IMAGES_DIR,),).toContain('template-windows.qcow2',);
        expect(await readdir(IMAGES_DIR,),).not.toContain(layerTemplateNameOf(oldDigest,),);
        expect(await readFile(plainPath, 'utf8',),).toBe(PLAIN_BYTES,);
      },
    },),

    it({
      name: 'keeps an old digest template when a guest disk names it and still publishes the new one',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain template both digests stand on.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-guest-holds-old',
        },);
        /**
         Old lock root with the earlier node pin.
         */
        const oldRoot = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        /**
         New lock root whose node pin changed the recipe digest.
         */
        const newRoot = await writeLockRoot({ nodeRelease: '99.9.9', },);
        /**
         The Server Core registry entry.
         */
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        /**
         Registry digest of the old lock.
         */
        const oldDigest = (await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root: oldRoot,
        },)).digest;
        /**
         Path of the old layer template a guest disk will name.
         */
        const oldPath = join(
          IMAGES_DIR,
          layerTemplateNameOf(oldDigest,),
        );
        await writeFile(oldPath, 'old layer template bytes\n',);
        /**
         Machine folder of the guest holding a disk on the old template.
         */
        const guestFolder = join(
          MACHINES_DIR,
          'guest-holding-old-layer',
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
          qcow2Header(oldPath,),
        );

        /**
         Path the refreshed layer published.
         */
        const newPath = await refreshWindowsDevToolsTemplate({
          root: newRoot,
          spec,
        },);

        expect(newPath,).not.toBe(oldPath,);
        expect(await readFile(newPath, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        expect(await readFile(oldPath, 'utf8',),).toBe('old layer template bytes\n',);
      },
    },),

    it({
      name: 'leaves the old template whole and publishes no new one when the guest install fails',
      fn: async () => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain template both digests stand on.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        await writeScenario({
          execExitCode: 1,
          name: 'virsh-state-failed-install',
        },);
        /**
         Old lock root with the earlier node pin.
         */
        const oldRoot = await writeLockRoot({ nodeRelease: LOCK_NODE_RELEASE, },);
        /**
         New lock root whose node pin changed the recipe digest.
         */
        const newRoot = await writeLockRoot({ nodeRelease: '99.9.9', },);
        /**
         The Server Core registry entry.
         */
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        /**
         Registry digest of the old lock.
         */
        const oldDigest = (await windowsDevToolsRecipeOf({
          plainTemplatePath: plainPath,
          root: oldRoot,
        },)).digest;
        /**
         Path of the old template that must stay whole.
         */
        const oldPath = join(
          IMAGES_DIR,
          layerTemplateNameOf(oldDigest,),
        );
        await writeFile(oldPath, 'old layer template bytes\n',);
        /**
         What the failed bake threw.
         */
        let caught: unknown;
        try {
          await refreshWindowsDevToolsTemplate({
            root: newRoot,
            spec,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(Error.isError(caught,),).toBe(true,);
        if (Error.isError(caught,)) {
          expect(caught.message,).toContain(ERROR_STATUS_ONE,);
          expect(caught.message,).toContain('The template was not saved',);
          expect(caught.message,).toContain('Last output:',);
        }
        /**
         Names in the images folder after the failed bake.
         */
        const namesAfter = await readdir(IMAGES_DIR,);
        expect(namesAfter,).toContain(layerTemplateNameOf(oldDigest,),);
        expect(namesAfter,).toContain('template-windows.qcow2',);
        expect(namesAfter.filter(function isNew(name,) {
          return name.startsWith('template-windows-dev-tools-',)
            && (name !== layerTemplateNameOf(oldDigest,));
        },),).toEqual([],);
        expect(await readFile(oldPath, 'utf8',),).toBe('old layer template bytes\n',);
        expect(await readFile(plainPath, 'utf8',),).toBe(PLAIN_BYTES,);
        expect((await qemuCalls()).some(function isConvert(call,) {
          return call[0] === 'convert';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'uses the plain template and logs one explanatory line when no lock file is found',
      fn: async ctx => {
        await resetWorld();
        await writeQemuImg();
        /**
         Plain template the fallback uses.
         */
        const plainPath = await seedPlainTemplate({
          bytes: PLAIN_BYTES,
          name: 'template-windows.qcow2',
        },);
        /**
         Folder with no lock file at or above it.
         */
        const noLockRoot = await mkdtemp(join(
          home,
          'no-lock-',
        ),);
        await writeScenario({
          execExitCode: 0,
          name: 'virsh-state-no-lock',
        },);
        /**
         The Server Core registry entry.
         */
        const spec = IMAGES.windows;
        if ((spec === undefined) || (spec.osFamily !== 'windows'))
          throw new Error('the registry holds no windows entry any more',);
        /**
         Messages logged to the console sink during the fallback.
         */
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          logged.push(String(message,),);
        },);

        /**
         Path the fallback answered.
         */
        const answer = await ensureWindowsDevToolsTemplate({
          root: noLockRoot,
          spec,
        },);
        await new Promise(function wait(resolve,) {
          setTimeout(resolve, 10,);
        },);

        expect(answer,).toBe(plainPath,);
        expect(await qemuCalls(),).toEqual([],);
        expect(logged.filter(function mentionsFallback(line,) {
          return line.includes('no chromapm.lock.json',);
        },),).toHaveLength(1,);
        /**
         The one line itself, named by the exported builder.
         */
        const line = windowsDevToolsPlainFallbackLine({
          plainTemplatePath: plainPath,
          root: noLockRoot,
        },);
        expect(line,).toContain(noLockRoot,);
        expect(line,).toContain(plainPath,);
        expect(line,).toContain('without the dev tools layer',);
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
