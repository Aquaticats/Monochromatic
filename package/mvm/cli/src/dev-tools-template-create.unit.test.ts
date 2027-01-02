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

import { spawn as startProcess, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import { once, } from 'node:events';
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
  type TestContext,
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { SystemdRunCall, } from './fixture.cli-harness.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  waitForSystemdRunCalls,
} from './fixture.wait-for-systemd-run-calls.ts';

import type { LinuxImageSpec, } from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import {
  CLAIM_DELAY_ENV,
  STARTS_TO_MEET_ENV,
} from './fixture.fake-systemd-run.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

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
await installCompiledProgramBuilder({ home, },);

const {
  createSandbox,
  fakeVirshEnv,
  installFakeSystemdRun,
  runCli,
  templateSession,
  writeExecutable,
} = await import('./fixture.cli-harness.ts');
await using session = await templateSession(home,);
process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(import.meta.dirname, 'fixture.fake-virsh.ts',),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  clearDevToolsTemplateBakeFailure,
  datedTemplateFileName,
  devToolsImageChoiceOf,
  devToolsOtherRecipeLine,
  devToolsPlainFallbackLine,
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  ensureLinuxTemplate,
  ensureTemplate,
  ensureTemplateAt,
  IMAGES,
  readDevToolsTemplateReleases,
  recordDevToolsTemplateBakeFailure,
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
 Writes one standing dev-tools template of the Ubuntu dev-tools image with the
 given recipe digest and bake moment.

 @param digest - recipe digest the template name carries

 @param when - bake moment that dates the name

 @returns the template's absolute path

 @example
 ```ts
 const path = await writeStandingDevToolsTemplate({ digest: 'a'.repeat(32), when: new Date('2099-01-01T00:00:00.000Z') });
 ```
 */
async function writeStandingDevToolsTemplate({
  digest,
  when,
}: {
  readonly digest: string;
  readonly when: Date;
},): Promise<string> {
  /**
   Images folder of this test's disposable home.
   */
  const images = join(home, 'cache', 'mvm', 'images',);
  await mkdir(images, { recursive: true, },);
  /**
   Path of the standing template.
   */
  const path = join(
    images,
    datedTemplateFileName({
      digest,
      spec: devToolsUbuntuSpec(),
      when,
    },),
  );
  await writeFile(path, WHOLE_TEMPLATE,);
  return path;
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
      domains: [],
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
 Reads the stand-in systemd-run's logged starts. The local stand-in records no
 refusal, so every call is marked accepted.

 @returns recorded calls, one per start

 @example
 ```ts
 const calls = await systemdRunCalls();
 ```
 */
async function systemdRunCalls(): Promise<readonly SystemdRunCall[]> {
  /**
   Log text, empty before the first start.
   */
  const text = await textOr({ fallback: '', path: join(home, 'systemd-run-calls.jsonl',), },);
  return text.split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },)
    .map(function parsed(line,) {
      return {
        accepted: true,
        args: JSON.parse(line,) as readonly string[],
      };
    },);
}

/**
 Writes the repository's lock into a folder with one Node release.

 @param folder - folder the lock is written into

 @param nodeVersion - Node release to record; the repository's when absent

 @example
 ```ts
 await writeLockNamingNode({ folder, nodeVersion: '97.0.0' });
 ```
 */
async function writeLockNamingNode({
  folder,
  nodeVersion,
}: {
  readonly folder: string;
  readonly nodeVersion?: string;
},): Promise<void> {
  await mkdir(folder, { recursive: true, },);
  /**
   Path the copied lock is written to.
   */
  const lockPath = join(folder, 'chromapm.lock.json',);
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
  await writeLockNamingNode({
    folder: root,
    ...((nodeVersion === undefined) ? {} : { nodeVersion, }),
  },);
  return root;
}

/**
 Runs one Git command in a fixture repository.

 @param args - Git words

 @param cwd - fixture repository

 @throws Error when Git ends nonzero

 @example
 ```ts
 await gitInFixture({ args: ['init', '--quiet'], cwd });
 ```
 */
async function gitInFixture({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<void> {
  /**
   Git process, its words printed to nowhere.
   */
  const child = startProcess(
    standingGitProgram,
    ['-C', cwd, ...args,],
    {
      cwd,
      env: fixtureGitEnvironment(),
      stdio: 'ignore',
    },
  );
  /**
   Exit status of that process.
   */
  const closed: readonly unknown[] = await once(child, 'close',);
  if (closed[0] !== 0)
    throw new Error(`git ${args.join(' ',)} ended ${String(closed[0],)} in ${cwd}`,);
}

/**
 Writes a lock root holding a Git repository whose `main` branch and whose
 working folder name the given Node releases.

 @param branch - branch the working folder holds, absent to stay on `main`

 @param mainNodeVersion - Node release the `main` branch's lock names

 @param name - folder name under the test home

 @param workNodeVersion - Node release the working folder's lock names; `mainNodeVersion` when absent

 @returns folder holding `chromapm.lock.json` and the Git repository

 @example
 ```ts
 const root = await writeGitLockRoot({ mainNodeVersion: '98.0.0', branch: 'behind', workNodeVersion: '97.0.0', name: 'lock-behind' });
 ```
 */
async function writeGitLockRoot({
  branch,
  mainNodeVersion,
  name,
  workNodeVersion = mainNodeVersion,
}: {
  readonly branch?: string;
  readonly mainNodeVersion: string;
  readonly name: string;
  readonly workNodeVersion?: string;
},): Promise<string> {
  /**
   Folder holding the repository and its lock.
   */
  const root = join(home, name,);
  await writeLockNamingNode({
    folder: root,
    nodeVersion: mainNodeVersion,
  },);
  for (const args of [
    ['init', '--quiet', '--initial-branch=main',],
    ['config', 'user.email', 'control@example.invalid',],
    ['config', 'user.name', 'a control',],
    ['add', '--', 'chromapm.lock.json',],
    ['commit', '--quiet', '--message', 'the lock on main', '--', 'chromapm.lock.json',],
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command needs the one before it
    await gitInFixture({ args, cwd: root, },);
  }
  if (branch === undefined)
    return root;
  await gitInFixture({
    args: ['switch', '--quiet', '--create', branch,],
    cwd: root,
  },);
  await writeLockNamingNode({
    folder: root,
    nodeVersion: workNodeVersion,
  },);
  for (const args of [
    ['add', '--', 'chromapm.lock.json',],
    ['commit', '--quiet', '--message', 'the lock on the branch', '--', 'chromapm.lock.json',],
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command needs the one before it
    await gitInFixture({ args, cwd: root, },);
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
  await writeFile(join(home, 'cache', 'mvm', 'images', 'resolute-server-cloudimg-amd64.img',), BASE_IMAGE,);
}

const SIMPLE_SYSTEMD_RUN_BODY = `const { appendFileSync } = require('node:fs');
appendFileSync(${JSON.stringify(join(home, 'systemd-run-calls.jsonl',),)}, JSON.stringify(process.argv.slice(2)) + '\\n');`;

await writeExecutable({
  body: SIMPLE_SYSTEMD_RUN_BODY,
  name: 'systemd-run',
  sandbox: session,
},);

//endregion Disposable home and stand-ins

await describe({
  name: 'a create chooses the dev-tools template',
  concurrency: 1,
  children: [
    it({
      name: 'uses the Ubuntu 26.04 cloud image for local machines',
      fn: async () => {
        for (const name of ['ubuntu', 'ubuntu-plain',] as const) {
          const spec = IMAGES[name];
          if ((spec === undefined) || (spec.osFamily !== 'linux'))
            throw new Error(`the registry holds no ${name} Linux image any more`,);
          expect(spec.fileName,).toBe('resolute-server-cloudimg-amd64.img',);
          expect(spec.url,).toBe('https://cloud-images.ubuntu.com/resolute/current/resolute-server-cloudimg-amd64.img',);
        }
      },
    },),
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
        const call = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: 'mvm-libvirt-dev-tools-template-bake',
        },);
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
      name: 'uses a dev-tools template older than a day, says how old it is, and starts a bake',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-aged-dev-tools',);
        await writeQemuImg();
        /**
         Lock root the create reads.
         */
        const lockRoot = await writeLockRoot('lock-aged-dev-tools',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Recipe choice the lock root names.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        if (choice.kind !== 'dev-tools')
          throw new Error('the lock root names no dev-tools recipe',);
        /**
         Clock reading this create judges the template by.
         */
        const nowMs = Date.parse('2027-01-02T00:00:00.000Z',);
        /**
         Standing dev-tools template more than a day old.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: choice.digest,
          when: new Date(nowMs - (25 * MS_PER_HOUR),),
        },);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Lines the create logged.
         */
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',)
          .callsFake(function capture(message: unknown,): void {
            logged.push(String(message,),);
          },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplateAt({ nowMs, spec: devToolsUbuntuSpec(), },);
        expect(chosen,).toBe(standing,);
        expect(await readFile(standing, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        expect(logged.filter(function namesAge(line,) {
          return line.includes(standing,) && line.includes('1 day old');
        },),).toHaveLength(1,);
        /**
         Recorded systemd-run unit start.
         */
        const call = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: 'mvm-libvirt-dev-tools-template-bake',
        },);
        expect(call,).toContain('bake-dev-tools-template',);
      },
    },),
    it({
      name: 'logs the differing releases and the bake a CLI create starts for a template of another recipe',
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
         Clock reading the standing template was baked at, an hour before this run.
         */
        const bakedMoment = new Date(Date.now() - MS_PER_HOUR,);
        /**
         Template path the create must pick.
         */
        const templatePath = join(
          images,
          `template-ubuntu-${bakedMoment.toISOString().replaceAll(':', '-')}-${digest}.qcow2`,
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
        expect(`${result.stdout}${result.stderr}`).toContain('made from another recipe');
        expect(`${result.stdout}${result.stderr}`).toContain('a new dev-tools template is being made');
        const systemdCalls = await textOr({ fallback: '', path: join(sandbox.home, 'cli-systemd-run.jsonl',), },);
        expect(systemdCalls,).toContain('bake-dev-tools-template');
        expect(systemdCalls,).toContain('mvm-libvirt-dev-tools-template-bake');
      },
    },),
    it({
      name: 'reuses the newest standing template for a second lock without a second qemu conversion and names the differing releases',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-bake-a',);
        await writeQemuImg();
        /**
         Lock root A, whose template was baked first.
         */
        const rootA = await writeLockRoot('lock-a',);
        /**
         Lock root B, whose Node release differs and starts a background bake
         beside the reused template.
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
    it({
      name: 'takes the newest template of its own recipe even when a newer template of another recipe stands',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-recipe-pick',);
        await writeQemuImg();
        /**
         Lock root whose recipe differs from the repository lock's.
         */
        const lockRoot = await writeLockRoot('lock-recipe-pick', '98.0.0',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Recipe choice the lock root names.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        if (choice.kind !== 'dev-tools')
          throw new Error('the lock root names no dev-tools recipe',);
        /**
         Older standing template carrying this lock's recipe digest.
         */
        const own = await writeStandingDevToolsTemplate({
          digest: choice.digest,
          when: new Date('2099-01-01T00:00:00.000Z',),
        },);
        /**
         Newer standing template carrying another recipe digest.
         */
        const other = await writeStandingDevToolsTemplate({
          digest: '3'.repeat(32,),
          when: new Date('2099-01-02T00:00:00.000Z',),
        },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(own,);
        await rm(own, { force: true, },);
        await rm(other, { force: true, },);
      },
    },),
    it({
      name: 'boots the newest template of another recipe at once and starts a bake beside it',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-other-recipe',);
        await writeQemuImg();
        /**
         Lock root whose recipe differs from every standing template.
         */
        const lockRoot = await writeLockRoot('lock-other-recipe', '97.0.0',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Newest standing template, made from another recipe.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: '4'.repeat(32,),
          when: new Date('2100-01-01T00:00:00.000Z',),
        },);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         qemu-img conversions before this create.
         */
        const convertsBefore = (await textOr({ fallback: '', path: process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', },)).trim()
          .split('\n',)
          .filter(function kept(row,) {
            return row !== '';
          },)
          .length;
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(standing,);
        /**
         One line the create logs about the template of another recipe.
         */
        const line = devToolsOtherRecipeLine({
          root: lockRoot,
          started: true,
          system: 'ubuntu',
          templatePath: standing,
        },);
        expect(line,).toContain(standing,);
        expect(line,).toContain('another recipe',);
        expect(line,).toContain('a new dev-tools template is being made',);
        /**
         Recorded systemd-run unit start.
         */
        const call = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: 'mvm-libvirt-dev-tools-template-bake',
        },);
        expect(call,).toContain('bake-dev-tools-template',);
        expect(call,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${lockRoot}`,);
        expect(
          (await textOr({ fallback: '', path: process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', },)).trim()
            .split('\n',)
            .filter(function kept(row,) {
              return row !== '';
            },)
            .length,
        ).toBe(convertsBefore,);
        await rm(standing, { force: true, },);
      },
    },),
    it({
      name: 'starts no second bake after an earlier bake of this recipe failed',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-failed-bake',);
        await writeQemuImg();
        /**
         Lock root whose recipe differs from every standing template.
         */
        const lockRoot = await writeLockRoot('lock-failed-bake', '96.0.0',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Recipe choice the lock root names.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        if (choice.kind !== 'dev-tools')
          throw new Error('the lock root names no dev-tools recipe',);
        await recordDevToolsTemplateBakeFailure({
          digest: choice.digest,
          system: 'ubuntu',
        },);
        /**
         Standing template made from another recipe.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: '5'.repeat(32,),
          when: new Date('2100-01-01T00:00:00.000Z',),
        },);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(standing,);
        /**
         One line naming the earlier failed bake.
         */
        const line = devToolsOtherRecipeLine({
          failedBefore: true,
          root: lockRoot,
          started: false,
          system: 'ubuntu',
          templatePath: standing,
        },);
        expect(line,).toContain('earlier bake',);
        expect(await systemdRunCalls(),).toEqual([],);
        await clearDevToolsTemplateBakeFailure({ system: 'ubuntu', },);
        await rm(standing, { force: true, },);
      },
    },),
    it({
      name: 'starts a bake when this checkout\'s lock equals the lock on main',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-main-equal',);
        await writeQemuImg();
        /**
         Lock root whose repository main branch and working folder share one lock.
         */
        const lockRoot = await writeGitLockRoot({
          mainNodeVersion: '97.0.0',
          name: 'lock-main-equal',
        },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Standing template made from another recipe.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: '6'.repeat(32,),
          when: new Date('2100-01-01T00:00:00.000Z',),
        },);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(standing,);
        /**
         Recorded systemd-run unit start.
         */
        const call = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: 'mvm-libvirt-dev-tools-template-bake',
        },);
        expect(call,).toContain('bake-dev-tools-template',);
        await rm(standing, { force: true, },);
      },
    },),
    it({
      name: 'takes the newest template of any recipe and starts no bake when this checkout\'s lock is older than main\'s',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-behind-main',);
        await writeQemuImg();
        /**
         Lock root whose main branch names a newer Node release than the working folder.
         */
        const lockRoot = await writeGitLockRoot({
          branch: 'behind',
          mainNodeVersion: '98.0.0',
          name: 'lock-behind-main',
          workNodeVersion: '97.0.0',
        },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Newest standing template, made from another recipe.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: '7'.repeat(32,),
          when: new Date('2100-01-01T00:00:00.000Z',),
        },);
        /**
         One line saying no image is baked and how to bake one by hand.
         */
        const line = devToolsOtherRecipeLine({
          offMain: true,
          root: lockRoot,
          started: false,
          system: 'ubuntu',
          templatePath: standing,
        },);
        expect(line,).toContain('no image is baked for this worktree\'s recipe',);
        expect(line,).toContain('mvm --backend libvirt update --only-what-changed',);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(standing,);
        expect(await systemdRunCalls(),).toEqual([],);
        await rm(standing, { force: true, },);
      },
    },),
    it({
      name: 'takes the newest template of its own recipe and starts no bake when this branch changes the recipe',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        await writeScenario('create-changed-recipe',);
        await writeQemuImg();
        /**
         Lock root whose main branch and changed branch name different Node releases.
         */
        const lockRoot = await writeGitLockRoot({
          branch: 'changed-recipe',
          mainNodeVersion: '96.0.0',
          name: 'lock-changed-recipe',
          workNodeVersion: '95.0.0',
        },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Recipe choice this branch's lock names.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        if (choice.kind !== 'dev-tools')
          throw new Error('the lock root names no dev-tools recipe',);
        /**
         Older standing template carrying this branch's recipe digest.
         */
        const own = await writeStandingDevToolsTemplate({
          digest: choice.digest,
          when: new Date('2099-01-01T00:00:00.000Z',),
        },);
        /**
         Newer standing template carrying another recipe digest.
         */
        const other = await writeStandingDevToolsTemplate({
          digest: '8'.repeat(32,),
          when: new Date('2100-01-01T00:00:00.000Z',),
        },);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Template path the create chose.
         */
        const chosen = await ensureTemplate(devToolsUbuntuSpec(),);
        expect(chosen,).toBe(own,);
        expect(await systemdRunCalls(),).toEqual([],);
        await rm(own, { force: true, },);
        await rm(other, { force: true, },);
      },
    },),
    it({
      name: 'starts one bake for two creates of an old template, and the next create uses the template that bake wrote',
      fn: async ctx => {
        await seedBaseImage(ctx,);
        const stateName = 'create-old-template-renewed';
        await writeScenario(stateName,);
        await writeQemuImg();
        /**
         Lock root the creates and bake read.
         */
        const lockRoot = await writeLockRoot('lock-old-template-renewed', '95.0.0',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockRoot;
        /**
         Recipe choice the lock root names.
         */
        const choice = await devToolsImageChoiceOf({ spec: devToolsUbuntuSpec(), },);
        if (choice.kind !== 'dev-tools')
          throw new Error('the lock root names no dev-tools recipe',);
        /**
         Clock reading these creates judge the template by.
         */
        const nowMs = Date.now();
        /**
         Standing dev-tools template more than a day old.
         */
        const standing = await writeStandingDevToolsTemplate({
          digest: choice.digest,
          when: new Date(nowMs - (25 * MS_PER_HOUR),),
        },);
        await installFakeSystemdRun({ sandbox: session, },);
        const previousDelay = process.env[CLAIM_DELAY_ENV];
        const previousMeet = process.env[STARTS_TO_MEET_ENV];
        process.env[CLAIM_DELAY_ENV] = '10';
        process.env[STARTS_TO_MEET_ENV] = '2';
        await using _restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (previousDelay === undefined)
              Reflect.deleteProperty(process.env, CLAIM_DELAY_ENV,);
            else
              process.env[CLAIM_DELAY_ENV] = previousDelay;
            if (previousMeet === undefined)
              Reflect.deleteProperty(process.env, STARTS_TO_MEET_ENV,);
            else
              process.env[STARTS_TO_MEET_ENV] = previousMeet;
            await writeExecutable({
              body: SIMPLE_SYSTEMD_RUN_BODY,
              name: 'systemd-run',
              sandbox: session,
            },);
          },
        };
        /**
         Templates the two creates chose.
         */
        const chosen = await Promise.all([
          ensureTemplateAt({ nowMs, spec: devToolsUbuntuSpec(), },),
          ensureTemplateAt({ nowMs, spec: devToolsUbuntuSpec(), },),
        ],);
        expect(chosen,).toEqual([standing, standing,],);
        /**
         Reads the fake systemd-run calls of this case.
         */
        const readCalls = async (): Promise<readonly SystemdRunCall[]> => {
          /**
           Call log text, empty before the first start.
           */
          const text = await textOr({
            fallback: '',
            path: join(home, stateName, 'systemd-run-calls.jsonl',),
          },);
          return text.split('\n',)
            .filter(function kept(line,) {
              return line !== '';
            },)
            .map(function parsed(line,) {
              return JSON.parse(line,) as SystemdRunCall;
            },);
        };
        /**
         Calls both starts recorded.
         */
        const calls = await waitForSystemdRunCalls({ atLeast: chosen.length, readCalls, },);
        /**
         Calls that named the template bake unit.
         */
        const unitCalls = calls.filter(function namedBake(call,) {
          return call.args.includes('--unit=mvm-libvirt-dev-tools-template-bake',);
        },);
        expect(unitCalls,).toHaveLength(chosen.length,);
        expect(unitCalls.filter(function accepted(call,) {
          return call.accepted;
        },),).toHaveLength(1,);
        /**
         qemu-img conversions before the bake runs.
         */
        const convertsBefore = (await textOr({ fallback: '', path: process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', },)).trim()
          .split('\n',)
          .filter(function kept(row,) {
            return row !== '';
          },)
          .length;
        await ensureLinuxTemplate(devToolsUbuntuSpec(),);
        expect(
          (await textOr({ fallback: '', path: process.env.MVM_DEV_TOOLS_QEMU_LOG ?? '', },)).trim()
            .split('\n',)
            .filter(function kept(row,) {
              return row !== '';
            },)
            .length,
        ).toBe(convertsBefore + 1,);
        /**
         Template the next create chooses.
         */
        const next = await ensureTemplateAt({ nowMs: Date.now(), spec: devToolsUbuntuSpec(), },);
        expect(next,).not.toBe(standing,);
        expect(await readFile(next, 'utf8',),).toBe(WHOLE_TEMPLATE,);
        expect(await readCalls(),).toHaveLength(calls.length,);
      },
    },),
  ],
},);
