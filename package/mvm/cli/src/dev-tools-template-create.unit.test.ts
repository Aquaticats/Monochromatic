/**
 Unit tests for a create's dev-tools template choice: with an empty images
 folder it returns the plain template at once and starts the background bake;
 with two lock folders whose locks differ the second create reuses the newest
 standing dev-tools template without baking and names the differing releases;
 only update removes an older template.

 Every bake uses the package's stand-ins only, and the background systemd-run
 start is recorded by a stand-in executable.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type TestContext,
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

import type { LinuxImageSpec, } from '../dist/final/node/index.mjs';

//region Disposable home and stand-ins

/**
 Workspace root holding the lock copied into each lock root.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);
/**
 Fixture base image bytes matching the test spec's digest.
 */
const BASE_IMAGE = 'base image bytes for the create template test\n';
/**
 Whole template bytes written by the stand-in qemu-img.
 */
const WHOLE_TEMPLATE = 'whole template written by the stand-in\n';
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-dev-tools-template-create-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);

const {
  createSandbox,
  fakeVirshEnv,
  runCli,
  templateSession,
  writeExecutable,
} = await import('./fixture.cli-harness.ts');
await using session = await templateSession(home,);
process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  process.execPath,
  join(import.meta.dirname, 'fixture.fake-virsh.ts',),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  devToolsPlainFallbackLine,
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  ensureLinuxTemplate,
  ensureTemplate,
  IMAGES,
  readDevToolsTemplateReleases,
} = mvm;

/**
 Registry entry for the Ubuntu image with dev tools, pointed at the fixture
 base image and its digest.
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

 @example
 ```ts
 await writeScenario('create-empty');
 ```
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
      domains: [
        { name: 'mvm-template-setup', state: 'shut off', },
      ],
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Writes a stand-in `qemu-img` that logs its conversions and writes a whole
 template.

 @returns nothing; sets `MVM_QEMU_IMG_COMMAND` and `MVM_DEV_TOOLS_QEMU_LOG`

 @example
 ```ts
 await writeQemuImg();
 ```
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
  appendFileSync(process.env.MVM_DEV_TOOLS_QEMU_LOG, 'convert\\n');
}
`,
  );
  await chmod(path, 0o700,);
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([path,],);
  process.env.MVM_DEV_TOOLS_QEMU_LOG = join(home, 'qemu-calls.log',);
}

/**
 Reads one file's text, or a fallback when the read fails.

 @param fallback - text to answer when the file cannot be read

 @param path - file path to read

 @returns the file's text, or the fallback

 @example
 ```ts
 await textOr({ fallback: '', path: '/x/systemd-run-calls.jsonl' });
 ```
 */
async function textOr({
  fallback,
  path,
}: {
  readonly fallback: string;
  readonly path: string;
},): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    // A stand-in that wrote no file yet answers with the fallback text.
    if (Error.isError(error,))
      return fallback;
    throw error;
  }
}

/**
 Reads the stand-in systemd-run's logged starts.

 @returns argument arrays, one per start

 @example
 ```ts
 const calls = await systemdRunCalls();
 ```
 */
async function systemdRunCalls(): Promise<readonly (readonly string[])[]> {
  /**
   Log text, empty before the first start.
   */
  const text = await textOr({ fallback: '', path: join(home, 'systemd-run-calls.jsonl',), },);
  return text.split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },)
    .map(function parsed(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Waits for one recorded stand-in systemd-run start naming a unit.

 @param unit - unit name to find

 @returns its arguments, or empty when none arrived before the deadline

 @example
 ```ts
 const call = await unitCallOf('mvm-libvirt-dev-tools-template-bake');
 ```
 */
async function unitCallOf(unit: string,): Promise<readonly string[]> {
  /**
   When this wait gives up unless the start arrived first.
   */
  const deadline = Date.now() + 2_000;
  while (Date.now() < deadline) {
    /**
     Recorded calls so far.
     */
    // oxlint-disable-next-line no-await-in-loop -- a short poll until the detached start arrives
    const calls = await systemdRunCalls();
    /**
     Call naming the unit, if one was recorded.
     */
    const found = calls.find(function namesUnit(args,) {
      return args.some(function unitArgument(arg,) {
        return arg === `--unit=${unit}`;
      },);
    },);
    if (found !== undefined)
      return found;
    // oxlint-disable-next-line no-await-in-loop -- a short poll until the detached start arrives
    await wait(20,);
  }
  return [];
}

/**
 Writes a lock root whose Node release is the given version.

 @param name - folder name under the test home

 @param nodeVersion - Node release to record; the repository's when absent

 @returns folder holding `chromapm.lock.json`

 @example
 ```ts
 const root = await writeLockRoot('lock-a');
 ```
 */
async function writeLockRoot(name: string, nodeVersion?: string,): Promise<string> {
  /**
   Folder holding the copied lock.
   */
  const root = join(home, name,);
  await mkdir(root, { recursive: true, },);
  /**
   Path the copied lock is written to.
   */
  const lockPath = join(root, 'chromapm.lock.json',);
  await copyFile(join(REPO_ROOT, 'chromapm.lock.json',), lockPath,);
  if (nodeVersion !== undefined) {
    /**
     Parsed lock text.
     */
    const lock = JSON.parse(await readFile(lockPath, 'utf8',),) as {
      tools: { node: { version: string; artifacts: Record<string, { url: string; sha256: string }> } };
    };
    lock.tools.node.version = nodeVersion;
    lock.tools.node.artifacts['linux-x64'] = {
      sha256: createHash('sha256',).update(nodeVersion,).digest('hex',),
      url: `https://nodejs.org/dist/v${nodeVersion}/node-v${nodeVersion}-linux-x64.tar.gz`,
    };
    await writeFile(lockPath, JSON.stringify(lock,),);
  }
  return root;
}

/**
 Writes the fixture base image at its cached path.

 @param ctx - keeps the bake offline

 @returns nothing; the images folder holds the fixture base image

 @example
 ```ts
 await seedBaseImage(ctx);
 ```
 */
async function seedBaseImage(ctx: TestContext,): Promise<void> {
  ctx.sinon.stub(globalThis, 'fetch',)
    .rejects(new Error('a template fixture must not request a real image',),);
  await mkdir(join(home, 'cache', 'mvm', 'images',), { recursive: true, },);
  await writeFile(join(home, 'cache', 'mvm', 'images', 'noble-server-cloudimg-amd64.img',), BASE_IMAGE,);
}

await writeExecutable({
  body: `const { appendFileSync } = require('node:fs');
appendFileSync(${JSON.stringify(join(home, 'systemd-run-calls.jsonl',),)}, JSON.stringify(process.argv.slice(2)) + '\\n');`,
  name: 'systemd-run',
  sandbox: session,
},);

//endregion Disposable home and stand-ins

await describe({
  name: 'a create chooses the dev-tools template',
  concurrency: 1,
  children: [
    it({
      name: 'uses the plain template at once with a one-line message and starts the bake when the images folder is empty',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-empty',);
        await writeQemuImg();
        /**
         Lock root the create reads.
         */
        const lockRoot = await writeLockRoot('lock-empty',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Template path the empty-folder create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one template file name tail with fixed dashes, digits and suffix; anchored with no nested quantifier over one short path.
        expect(chosen,).toMatch(/template-ubuntu-\d{4}-\d{2}-\d{2}T[^/]+\.qcow2$/u,);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one digest suffix of a file name, anchored over one short path with no nested quantifier.
        expect(chosen,).not.toMatch(/-[0-9a-f]{32}\.qcow2$/u,);
        /**
         qemu-img conversions the create ran; one plain bake only.
         */
        const converts = (await readFile(process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', 'utf8',)).trim()
          .split('\n',)
          .length;
        expect(converts,).toBe(1,);
        /**
         Recorded systemd-run unit start.
         */
        const call = await unitCallOf('mvm-libvirt-dev-tools-template-bake',);
        expect(call.length,).toBeGreaterThan(0,);
        expect(call,).toContain('--collect',);
        expect(call,).toContain('bake-dev-tools-template',);
        expect(call,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${lockRoot}`,);
        /**
         One-line fallback sentence the create logs.
         */
        const line = devToolsPlainFallbackLine({
          plainTemplatePath: chosen,
          root: lockRoot,
          started: true,
        },);
        expect(line,).not.toContain('\n',);
        expect(line,).toContain(chosen,);
        expect(line,).toContain('mvm-libvirt-dev-tools-template-bake',);
      },
    },),
    it({
      name: 'logs one line naming the differing releases in a CLI create and starts no bake beside it',
      timeout: 120_000,
      fn: async () => {
        /**
         Cache folder this test set, restored around the sandbox's socket path so it stays short.
         */
        const savedXdgCacheHome = process.env.XDG_CACHE_HOME;
        const savedHome = process.env.HOME;
        delete process.env.XDG_CACHE_HOME;
        delete process.env.HOME;
        /**
         Sandbox standing in for the host tools of this create.
         */
        const sandbox = await createSandbox({ virtiofsd: true, },);
        if (savedXdgCacheHome !== undefined)
          process.env.XDG_CACHE_HOME = savedXdgCacheHome;
        if (savedHome !== undefined)
          process.env.HOME = savedHome;
        await using _sandbox = sandbox;
        /**
         Images folder of the sandbox, under the cache folder the child is given.
         */
        const images = join(
          sandbox.home,
          'cache',
          'mvm',
          'images',
        );
        await mkdir(images, { recursive: true, },);
        /**
         Digest the standing template name carries.
         */
        const digest = 'a'.repeat(32,);
        /**
         Template path the create must pick.
         */
        const templatePath = join(
          images,
          `template-ubuntu-2026-12-23T00-00-00.000Z-${digest}.qcow2`,
        );
        await writeFile(templatePath, '',);
        /**
         Lock root of the caller.
         */
        const lockRoot = await writeLockRoot('cli-lock',);
        /**
         Release rows the caller's lock names.
         */
        const callerRows = await devToolsReleaseRowsFromLock({ root: lockRoot, },);
        await writeFile(
          `${templatePath}.releases`,
          JSON.stringify({ releases: { ...callerRows, node: '1.0.0', }, },),
        );
        await writeExecutable({
          body: [
            'const { writeFileSync } = require(\'node:fs\');',
            'const args = process.argv.slice(2);',
            'if (args[0] === \'create\') writeFileSync(args.at(-2), \'\');',
            'else if (args[0] === \'convert\') writeFileSync(args.at(-1), \'\');',
          ].join('\n',),
          name: 'qemu-img',
          sandbox,
        },);
        await writeExecutable({
          body: `const { appendFileSync } = require('node:fs');
appendFileSync(${JSON.stringify(join(sandbox.home, 'cli-systemd-run.jsonl',),)}, JSON.stringify(process.argv.slice(2)) + '\\n');`,
          name: 'systemd-run',
          sandbox,
        },);
        /**
         What the CLI create printed.
         */
        const result = await runCli({
          args: ['create', 'dev-01',],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_DEV_TOOLS_LOCK_ROOT: lockRoot,
            MVM_QEMU_IMG_COMMAND: JSON.stringify([join(sandbox.bin, 'qemu-img',)],),
            XDG_CACHE_HOME: join(sandbox.home, 'cache',),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(`${result.stdout}${result.stderr}`).toContain(
          `releases differing from ${lockRoot}/chromapm.lock.json: node 1.0.0 in the template, ${callerRows.node ?? ''} in the lock`,
        );
        const systemdCalls = await textOr({ fallback: '', path: join(sandbox.home, 'cli-systemd-run.jsonl',), },);
        expect(systemdCalls,).toBe('',);
      },
    },),
    it({
      name: 'reuses the newest standing template for a second lock without baking and names the differing releases',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-bake-a',);
        await writeQemuImg();
        /**
         Lock root A, whose template was baked first.
         */
        const rootA = await writeLockRoot('lock-a',);
        /**
         Lock root B, whose Node release differs and must not trigger a bake.
         */
        const rootB = await writeLockRoot('lock-b', '99.0.0',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = rootA;
        /**
         Template path baked for lock root A.
         */
        const templateA = await ensureLinuxTemplate(devToolsUbuntuSpec(),);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one digest suffix of a baked template name, anchored over one short path with no nested quantifier.
        expect(templateA,).toMatch(/-[0-9a-f]{32}\.qcow2$/u,);
        /**
         Release rows recorded beside template A.
         */
        const rowsA = await readDevToolsTemplateReleases({ templatePath: templateA, },);
        if ((typeof rowsA) === 'symbol')
          throw new Error('the release rows beside the baked template could not be read',);
        expect(rowsA.node,).toBeDefined();
        /**
         Release rows lock root B names.
         */
        const rowsB = await devToolsReleaseRowsFromLock({ root: rootB, },);
        expect(rowsB.node,).toBe('99.0.0',);
        expect(rowsA.node,).not.toBe(rowsB.node,);
        /**
         Convert count before the second lock's create.
         */
        const convertsBefore = (await readFile(process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', 'utf8',)).trim()
          .split('\n',)
          .length;
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = rootB;
        /**
         Template path the second lock's create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(templateA,);
        expect(
          (await readFile(process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', 'utf8',)).trim()
            .split('\n',)
            .length,
        ).toBe(convertsBefore,);
        /**
         One line naming the releases that differ.
         */
        const line = devToolsReleaseDiffLineOf({
          currentReleases: rowsB,
          lockRoot: rootB,
          templatePath: chosen,
          templateReleases: rowsA,
        },);
        expect(line,).not.toContain('\n',);
        expect(line,).toContain(`node ${rowsA.node} in the template, 99.0.0 in the lock`,);
        expect(await readFile(templateA, 'utf8',)).toBe(WHOLE_TEMPLATE,);
      },
    },),
  ],
},);
