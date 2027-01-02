/**
 Unit tests for the Podman dev-tools image: its Containerfile runs the recipe
 and the machine-traces removal script, the default image is built on first
 use and reused afterwards, an old image goes only once no container uses it,
 and a lock-less run falls back to the plain Ubuntu image.

 Every case uses `fixture.fake-podman.ts` as the Podman command. HOME,
 XDG_CACHE_HOME and the fake-Podman state live in a disposable folder, and the
 lock is copied from the repository into a temporary lock root. The stateful
 scenarios run one after another inside one case because they share the
 stand-in's state folder.

 @module
 */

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
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { SystemdRunCall, } from './fixture.cli-harness.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  waitForSystemdRunCalls,
} from './fixture.wait-for-systemd-run-calls.ts';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-ins

/**
 Workspace root holding the lock copied into the lock root.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);
/**
 Disposable home for this test process.
 */
const home = await mkdtemp(join(scratchRoot(), 'mvm-dev-tools-podman-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);
const COMPILED_BUILDER_CALLS = await installCompiledProgramBuilder({ home, },);
/**
 Folder holding the stand-in Podman's state and calls log.
 */
const PODMAN_STATE = join(home, 'fake-podman-state',);
await mkdir(PODMAN_STATE, { recursive: true, },);
process.env.MVM_FAKE_PODMAN_DIR = PODMAN_STATE;
process.env.MVM_PODMAN_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  join(import.meta.dirname, 'fixture.fake-podman.ts',),
],);
/**
 Lock root with a copy of the repository lock.
 */
const LOCK_ROOT = join(home, 'lock-root',);
await mkdir(LOCK_ROOT, { recursive: true, },);
await copyFile(
  join(REPO_ROOT, 'chromapm.lock.json',),
  join(LOCK_ROOT, 'chromapm.lock.json',),
);
process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  CACHYOS_IMAGE_NAME,
  DEFAULT_IMAGE,
  DEV_TOOLS_BUILD_MEMORY,
  LOWEST_CPU_SHARES,
  LOWEST_PRIORITY_OF_A_BAKE_UNIT,
  PLAIN_UBUNTU_IMAGE_NAME,
  containerfileOf,
  devToolsRecipeOf,
  ensureDefaultPodmanImage,
  ensurePodmanDevToolsImage,
  listPodmanDevToolsImages,
  machineTracesRemovalScript,
  PODMAN_BASE_IMAGE,
  PODMAN_DEV_TOOLS_BAKE_UNIT,
  PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT,
  PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_LABEL,
  podmanCreate,
  podmanDevToolsImagesOf,
  podmanDevToolsImageNameOf,
  podmanImageNamed,
  podmanImagePlainFallbackLine,
  updatePodmanDevToolsImage,
} = mvm;

/**
 Loader report of a CPU with v4, v3 and v2, copied from the unit test fixture
 of `package/cachyos-image/core` (captured from the Ryzen 9 7950X host).
 */
const LOADER_V4 = `Usage: /lib64/ld-linux-x86-64.so.2 [OPTION...] EXECUTABLE-FILE [ARGS-FOR-PROGRAM...]
This program interpreter self-identifies as: /lib64/ld-linux-x86-64.so.2

Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4 (supported, searched)
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;
/**
 Loader report reader the CachyOS choices use, so no case depends on the host.
 */
const readLoaderV4 = async (): Promise<string> => LOADER_V4;

/**
 Folder holding the stand-in `systemd-run` executable.
 */
const FAKE_BIN = join(home, 'bin',);
await mkdir(FAKE_BIN, { recursive: true, },);
/**
 Log of stand-in systemd-run calls.
 */
const SYSTEMD_RUN_LOG = join(home, 'systemd-run-calls.jsonl',);
await writeFile(
  join(FAKE_BIN, 'systemd-run',),
  `#!${process.execPath}
const { appendFileSync } = require('node:fs');
appendFileSync(${JSON.stringify(SYSTEMD_RUN_LOG,)}, JSON.stringify(process.argv.slice(2)) + '\\n');
`,
);
await chmod(join(FAKE_BIN, 'systemd-run',), 0o700,);
process.env.PATH = `${FAKE_BIN}:${process.env.PATH ?? ''}`;

//endregion Disposable home and stand-ins

//region Helpers

/**
 Reads one file's text, or a fallback when the read fails.

 @param fallback - text to answer when the file cannot be read

 @param path - file path to read

 @returns the file's text, or the fallback

 @example
 ```ts
 await textOr({ fallback: '', path: '/x/calls.jsonl' });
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
 Reads the stand-in's recorded invocations.

 @returns one argument array per Podman call

 @example
 ```ts
 const calls = await podmanCalls();
 ```
 */
async function podmanCalls(): Promise<readonly (readonly string[])[]> {
  /**
   Calls log text, empty before the first call.
   */
  const text = await textOr({ fallback: '', path: join(PODMAN_STATE, 'calls.jsonl',), },);
  return text.split('\n',)
    .filter(function kept(line,) {
      return line !== '';
    },)
    .map(function parsed(line,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Reads the recorded stand-in systemd-run calls. The local stand-in records no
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
  const text = await textOr({ fallback: '', path: SYSTEMD_RUN_LOG, },);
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
 Reads the stand-in's image rows.

 @returns image rows in the stand-in state

 @example
 ```ts
 const images = await fakeImages();
 ```
 */
async function fakeImages(): Promise<readonly { RepoTags: string[] }[]> {
  /**
   State text written by the stand-in.
   */
  const text = await textOr({
    fallback: '{"builds":[],"containers":[],"images":[]}',
    path: join(PODMAN_STATE, 'state.json',),
  },);
  return (JSON.parse(text,) as { images: { RepoTags: string[] }[] }).images;
}

/**
 Writes the stand-in's state before one step.

 @param state - image and container rows to start with

 @example
 ```ts
 await writeFakeState({ images: [], containers: [] });
 ```
 */
async function writeFakeState(state: {
  readonly builds?: readonly string[];
  readonly containers?: readonly { Image: string; Labels: Record<string, string>; Names: string[]; State: string }[];
  readonly images?: readonly { Created: number; RepoTags: string[] }[];
},): Promise<void> {
  await writeFile(
    join(PODMAN_STATE, 'state.json',),
    JSON.stringify({
      builds: state.builds ?? [],
      containers: state.containers ?? [],
      images: state.images ?? [],
    },),
  );
}

//endregion Helpers

await describe({
  name: 'Podman dev-tools image',
  concurrency: 1,
  children: [
    it({
      name: 'parses only one system\'s dev-tools image tags newest first and runs both bake scripts from its Containerfile',
      fn: async () => {
        /**
         Listing rows with mixed repositories and both Podman tag fields.
         */
        const rows = podmanDevToolsImagesOf({
          stdout: JSON.stringify([
            { Created: 10, RepoTags: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`,], },
            { Created: 20, Names: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:new`,], },
            { Created: 30, RepoTags: ['docker.io/library/ubuntu:26.04',], },
          ],),
        },);
        expect(rows,).toEqual([
          { created: 20, reference: `${PODMAN_DEV_TOOLS_IMAGE_NAME}:new`, },
          { created: 10, reference: `${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`, },
        ],);
        /**
         Recipe the image holds.
         */
        const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        expect(PODMAN_BASE_IMAGE,).toBe('docker.io/library/ubuntu:26.04',);
        expect(PODMAN_DEV_TOOLS_IMAGE_NAME,).toBe('localhost/mvm-dev-tools',);
        expect(podmanDevToolsImageNameOf('ubuntu',),).toBe(PODMAN_DEV_TOOLS_IMAGE_NAME,);
        expect(PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,).not.toBe(PODMAN_DEV_TOOLS_IMAGE_NAME,);
        expect(podmanDevToolsImageNameOf('cachyos',),).toBe(PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,);
        expect(
          podmanDevToolsImagesOf({
            stdout: JSON.stringify([
              { Created: 10, RepoTags: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`,], },
              { Created: 20, RepoTags: [`${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:new`,], },
            ],),
            system: 'cachyos',
          },),
        ).toEqual([
          { created: 20, reference: `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:new`, },
        ],);
        expect(
          podmanDevToolsImagesOf({
            stdout: JSON.stringify([
              { Created: 10, RepoTags: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`,], },
              { Created: 20, RepoTags: [`${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:new`,], },
            ],),
          },),
        ).toEqual([
          { created: 10, reference: `${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`, },
        ],);
        /**
         Containerfile text generated for the recipe.
         */
        const text = containerfileOf({
          baseImage: PODMAN_BASE_IMAGE,
          recipe,
        },);
        expect(text,).toContain(`FROM ${PODMAN_BASE_IMAGE}`,);
        expect(text,).toContain(`LABEL ${PODMAN_DEV_TOOLS_LABEL}="${recipe.digest}"`,);
        expect(text,).toContain('COPY mvm-dev-tools-recipe.sh /root/mvm-dev-tools-recipe.sh',);
        expect(text,).toContain('COPY mvm-machine-traces-removal.sh /root/mvm-machine-traces-removal.sh',);
        expect(text.indexOf('/bin/sh /root/mvm-dev-tools-recipe.sh',),).toBeGreaterThan(-1,);
        expect(text.indexOf('/bin/sh /root/mvm-machine-traces-removal.sh',),).toBeGreaterThan(
          text.indexOf('/bin/sh /root/mvm-dev-tools-recipe.sh',),
        );
        expect(text,).toContain('rm --force /root/mvm-dev-tools-recipe.sh /root/mvm-machine-traces-removal.sh',);
        expect(text,).not.toContain('dd if=/dev/zero',);
        /**
         Recipe the CachyOS image holds, whose digest differs from Ubuntu's.
         */
        const cachyosRecipe = await devToolsRecipeOf({
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        expect(cachyosRecipe.digest,).not.toBe(recipe.digest,);
        /**
         CachyOS Containerfile text, standing on the resolved CachyOS base image.
         */
        const cachyosText = containerfileOf({
          baseImage: 'docker.io/cachyos/cachyos-v4:latest',
          recipe: cachyosRecipe,
          system: 'cachyos',
        },);
        expect(cachyosText,).toContain('FROM docker.io/cachyos/cachyos-v4:latest',);
        expect(cachyosText,).toContain(`LABEL ${PODMAN_DEV_TOOLS_LABEL}="${cachyosRecipe.digest}"`,);
        expect(cachyosText,).toContain('rm --recursive --force /var/cache/pacman/pkg/* /var/lib/pacman/sync/*',);
        expect(cachyosText,).not.toContain('apt-get',);
      },
    },),
    it({
      name: 'sets pacman to run hooks in the CachyOS container image, before the recipe installs, and in no other image',
      fn: async () => {
        /**
         CachyOS recipe, which virtual machine bakes run as well.
         */
        const recipe = await devToolsRecipeOf({
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        const lines = containerfileOf({
          baseImage: 'docker.io/cachyos/cachyos-v4:latest',
          recipe,
          system: 'cachyos',
        },).split('\n',);
        /**
         Position of the step that writes the option.
         */
        const setting = lines.findIndex(function writesTheOption(line,) {
          return line.startsWith('RUN ',) && line.includes('DisableSandboxNetwork',);
        },);
        /**
         Position of the step that runs the recipe.
         */
        const installing = lines.findIndex(function runsTheRecipe(line,) {
          return line.includes('/bin/sh /root/mvm-dev-tools-recipe.sh',);
        },);
        expect(setting,).toBeGreaterThan(-1,);
        expect(setting,).toBeLessThan(installing,);
        // Only the network part of pacman's sandbox, never the whole of it.
        expect(lines[setting]?.split('DisableSandbox',).length,)
          .toBe(lines[setting]?.split('DisableSandboxNetwork',).length,);
        // A virtual machine runs the recipe and the trace removal, and keeps pacman's sandbox.
        expect(recipe.script,).not.toContain('DisableSandboxNetwork',);
        expect(machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service', },),)
          .not.toContain('DisableSandboxNetwork',);
        expect(
          containerfileOf({
            baseImage: PODMAN_BASE_IMAGE,
            recipe: await devToolsRecipeOf({ root: LOCK_ROOT, },),
          },),
        ).not.toContain('pacman',);
      },
    },),
    it({
      name: 'uses the plain image and starts a unit when none stands, reuses the newest image for another lock, falls back without a lock, and prunes only unused old images in update',
      fn: async () => {
        await writeFakeState({},);
        /**
         Recipe whose digest names the current image.
         */
        const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        /**
         Reference the background build must produce.
         */
        const current = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
        expect(await ensureDefaultPodmanImage(),).toBe(PODMAN_BASE_IMAGE,);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(0,);
        /**
         The recorded unit start that bakes beside the create.
         */
        const unitCall = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: PODMAN_DEV_TOOLS_BAKE_UNIT,
        },);
        expect(unitCall.length,).toBeGreaterThan(0,);
        expect(unitCall,).toContain('--collect',);
        expect(unitCall,).toContain('bake-dev-tools-image',);
        for (const property of LOWEST_PRIORITY_OF_A_BAKE_UNIT)
          expect(unitCall,).toContain(property,);
        expect(unitCall,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${LOCK_ROOT}`,);
        /**
         One-line fallback sentence the create logs.
         */
        const line = podmanImagePlainFallbackLine({ root: LOCK_ROOT, started: true, },);
        expect(line,).not.toContain('\n',);
        expect(line,).toContain(PODMAN_BASE_IMAGE,);
        expect(line,).toContain(PODMAN_DEV_TOOLS_BAKE_UNIT,);
        await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(1,);
        expect(await ensureDefaultPodmanImage(),).toBe(current,);
        /**
         The one build, whose steps run in groups of their own beside the unit and so need the weight themselves.
         */
        const builds = (await podmanCalls()).filter(function build(args,) {
          return args[0] === 'build';
        },);
        expect(builds.length,).toBe(1,);
        expect((builds[0] ?? []).join(' ',),).toContain(`--cpu-shares ${LOWEST_CPU_SHARES}`,);
        expect(builds[0],).toContain(`--memory=${DEV_TOOLS_BUILD_MEMORY}`,);
        expect(await podmanImageNamed({ image: '', },),).toBe(current,);
        expect(await podmanImageNamed({ image: DEFAULT_IMAGE, },),).toBe(current,);
        expect(await podmanImageNamed({ image: PLAIN_UBUNTU_IMAGE_NAME, },),).toBe(PODMAN_BASE_IMAGE,);
        expect(await podmanImageNamed({ image: 'docker.io/library/alpine:3', },),).toBe('docker.io/library/alpine:3',);
        await podmanCreate({ image: PLAIN_UBUNTU_IMAGE_NAME, name: 'plain-by-name', },);
        expect(
          (await podmanCalls()).some(function createsFromTheBaseImage(args,) {
            return args.includes('create',) && args.includes(PODMAN_BASE_IMAGE,);
          },),
        ).toBe(true,);
        await podmanCreate({ image: '', name: 'dev-tools-default', },);
        expect(
          await readFile(join(PODMAN_STATE, 'state.json',), 'utf8',),
        ).toContain(current,);

        /**
         Second lock root whose Node release differs; the standing image is reused.
         */
        const lockB = join(home, 'lock-b',);
        await mkdir(lockB, { recursive: true, },);
        /**
         Parsed copy of the lock.
         */
        const lockText = JSON.parse(await readFile(join(LOCK_ROOT, 'chromapm.lock.json',), 'utf8',),) as {
          tools: { node: { version: string } };
        };
        lockText.tools.node.version = '99.0.0';
        await writeFile(join(lockB, 'chromapm.lock.json',), JSON.stringify(lockText,),);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = lockB;
        expect(await ensureDefaultPodmanImage(),).toBe(current,);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(1,);

        /**
         Folder with no lock above it for the plain fallback.
         */
        const noLock = join(home, 'no-lock',);
        await mkdir(noLock, { recursive: true, },);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = noLock;
        /**
         Image chosen when no lock is found.
         */
        const plain = await ensureDefaultPodmanImage();
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;
        expect(plain,).toBe(PODMAN_BASE_IMAGE,);

        /**
         Older reference the update must prune when no container uses it.
         */
        const old = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:older`;
        await writeFakeState({
          images: [
            { Created: 1, RepoTags: [old,], },
          ],
        },);
        expect(await updatePodmanDevToolsImage(),).toBe(current,);
        expect(
          (await fakeImages()).map(function tag(row,) {
            return row.RepoTags[0];
          },),
        ).toEqual([current,],);
        await writeFakeState({
          containers: [
            { Image: old, Labels: {}, Names: ['mvm-holds-old',], State: 'running', },
          ],
          images: [
            { Created: 1, RepoTags: [old,], },
          ],
        },);
        await updatePodmanDevToolsImage();
        expect(
          (await fakeImages()).some(function oldKept(row,) {
            return row.RepoTags.includes(old,);
          },),
        ).toBe(true,);
        expect((await listPodmanDevToolsImages()).length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'uses the plain image and starts a bake when only a dev-tools image older than a day stands',
      fn: async ctx => {
        await writeFakeState({},);
        await writeFile(join(PODMAN_STATE, 'calls.jsonl',), '',);
        await rm(join(home, 'systemd-run-calls.jsonl',), { force: true, },);
        /**
         Recipe the current image carries.
         */
        const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        const current = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
        /**
         Clock reading this create judges the image by.
         */
        const nowMs = Date.parse('2027-01-02T00:00:00.000Z',);
        await writeFakeState({
          images: [{
            Created: Math.floor((nowMs - (25 * MS_PER_HOUR)) / 1_000,),
            RepoTags: [current,],
          },],
        },);
        /**
         Lines the create logged.
         */
        const logged: string[] = [];
        ctx.sinon.stub(console, 'info',)
          .callsFake(function capture(message: unknown,): void {
            logged.push(String(message,),);
          },);
        expect(await ensureDefaultPodmanImage({ nowMs, },),).toBe(PODMAN_BASE_IMAGE,);
        expect(logged.some(function namesExpired(line,) {
          return line.includes(current,) && line.includes('older than a day',);
        },),).toBe(true,);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(0,);
        const unitCall = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: PODMAN_DEV_TOOLS_BAKE_UNIT,
        },);
        expect(unitCall,).toContain('bake-dev-tools-image',);
      },
    },),
    it({
      name: 'renews a current dev-tools image on the nightly update before it is a day old, and leaves a fresh one',
      fn: async () => {
        await writeFakeState({},);
        await writeFile(join(PODMAN_STATE, 'calls.jsonl',), '',);
        /**
         Recipe the current image carries.
         */
        const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        const current = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
        /**
         Clock reading the update judges the image by.
         */
        const nowMs = Date.parse('2027-01-02T00:00:00.000Z',);
        /**
         Creation time of an image made thirteen hours before that reading.
         */
        const agedCreated = Math.floor((nowMs - (13 * MS_PER_HOUR)) / 1_000,);
        await writeFakeState({
          images: [{
            Created: agedCreated,
            RepoTags: [current,],
          },],
        },);
        expect(await updatePodmanDevToolsImage({ nowMs, },),).toBe(current,);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(1,);
        await writeFile(join(PODMAN_STATE, 'calls.jsonl',), '',);
        await writeFakeState({
          images: [{
            Created: Math.floor((nowMs - MS_PER_HOUR) / 1_000,),
            RepoTags: [current,],
          },],
        },);
        expect(await updatePodmanDevToolsImage({ nowMs, },),).toBe(current,);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(0,);
      },
    },),
    it({
      name: 'starts a CachyOS bake when no image stands, takes the CachyOS image once built, and leaves the Ubuntu image and its name as they were',
      fn: async () => {
        await writeFakeState({},);
        await writeFile(join(PODMAN_STATE, 'calls.jsonl',), '',);
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;
        /**
         Recipe the CachyOS image holds.
         */
        const recipe = await devToolsRecipeOf({
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        /**
         Reference the CachyOS background build must produce.
         */
        const current = `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:${recipe.digest}`;
        /**
         Image chosen for the CachyOS name while no image stands.
         */
        const beforeBake = await podmanImageNamed({
          arch: 'x64',
          image: CACHYOS_IMAGE_NAME,
          readLoader: readLoaderV4,
        },);
        expect(beforeBake,).toBe('docker.io/cachyos/cachyos-v4:latest',);
        expect(await listPodmanDevToolsImages('cachyos',),).toEqual([],);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(0,);
        /**
         The recorded CachyOS unit start that bakes beside the create.
         */
        const unitCall = await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT,
        },);
        expect(unitCall,).toContain('bake-dev-tools-image',);
        expect(unitCall,).toContain('--system',);
        expect(unitCall,).toContain('cachyos',);
        expect(unitCall,).toContain(`--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${LOCK_ROOT}`,);
        /**
         One-line fallback sentence naming the plain CachyOS image and its unit.
         */
        const line = podmanImagePlainFallbackLine({
          plainImage: beforeBake,
          root: LOCK_ROOT,
          started: true,
          unitName: PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT,
        },);
        expect(line,).toContain(beforeBake,);
        expect(line,).toContain(PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT,);
        await ensurePodmanDevToolsImage({
          arch: 'x64',
          readLoader: readLoaderV4,
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        /**
         The one build of the CachyOS image.
         */
        const builds = (await podmanCalls()).filter(function build(args,) {
          return args[0] === 'build';
        },);
        expect(builds.length,).toBe(1,);
        expect(builds[0],).toContain(current,);
        expect(builds[0],).toContain(`${PODMAN_DEV_TOOLS_LABEL}=${recipe.digest}`,);
        expect(
          await podmanImageNamed({
            arch: 'x64',
            image: CACHYOS_IMAGE_NAME,
            readLoader: readLoaderV4,
          },),
        ).toBe(current,);
        expect(
          (await podmanCalls()).filter(function build(args,) {
            return args[0] === 'build';
          },).length,
        ).toBe(1,);
        expect(await listPodmanDevToolsImages(),).toEqual([],);
        expect((await listPodmanDevToolsImages('cachyos',)).length,).toBe(1,);
        /**
         Ubuntu's default image still stands on its own name and base image.
         */
        expect(await ensureDefaultPodmanImage(),).toBe(PODMAN_BASE_IMAGE,);
        await waitForSystemdRunCalls({
          readCalls: systemdRunCalls,
          unitName: PODMAN_DEV_TOOLS_BAKE_UNIT,
        },);
      },
    },),
    it({
      name: 'makes a keyring without its private half in the CachyOS image it builds, and in no Ubuntu one',
      fn: async () => {
        await writeFakeState({},);
        await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        await ensurePodmanDevToolsImage({
          arch: 'x64',
          readLoader: readLoaderV4,
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        /**
         Removal scripts of the two builds, as the builds were given them.
         */
        const [ubuntuTraces, cachyosTraces,] = (JSON.parse(
          await readFile(join(PODMAN_STATE, 'state.json',), 'utf8',),
        ) as { builtTraces: string[] }).builtTraces;
        expect(ubuntuTraces,).not.toContain('gnupg',);
        /**
         Lines of the CachyOS build's removal.
         */
        const lines = (cachyosTraces ?? '').split('\n',);
        /**
         Where each step stands, in the order they must run.
         */
        const steps = [
          'rm --recursive --force /etc/pacman.d/gnupg',
          'pacman-key --init',
          'pacman-key --populate archlinux cachyos',
          'gpgconf --homedir /etc/pacman.d/gnupg --kill all',
          'rm --recursive --force /etc/pacman.d/gnupg/private-keys-v1.d /etc/pacman.d/gnupg/openpgp-revocs.d',
        ].map(function placeOf(step,) {
          return lines.indexOf(step,);
        },);
        expect(steps,).not.toContain(-1,);
        expect(steps,).toEqual(steps.toSorted(function ascending(one, other,) {
          return one - other;
        },),);
        expect(cachyosTraces,).not.toContain('systemctl',);
      },
    },),
    it({
      name: 'removing an older image of one system leaves the other system\'s images alone',
      fn: async () => {
        process.env.MVM_DEV_TOOLS_LOCK_ROOT = LOCK_ROOT;
        /**
         Ubuntu recipe digest and current reference.
         */
        const ubuntuRecipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        const ubuntuCurrent = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${ubuntuRecipe.digest}`;
        /**
         CachyOS recipe digest and current reference.
         */
        const cachyosRecipe = await devToolsRecipeOf({
          root: LOCK_ROOT,
          system: 'cachyos',
        },);
        const cachyosCurrent = `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:${cachyosRecipe.digest}`;
        /**
         Older image references of both systems.
         */
        const ubuntuOld = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:older`;
        const cachyosOld = `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:older`;
        const nowSeconds = Math.floor(Date.now() / 1_000,);
        await writeFakeState({
          images: [
            { Created: nowSeconds - 7_200, RepoTags: [ubuntuOld,], },
            { Created: nowSeconds - 3_600, RepoTags: [cachyosCurrent,], },
            { Created: nowSeconds - 1_800, RepoTags: [cachyosOld,], },
          ],
        },);
        expect(await updatePodmanDevToolsImage({ system: 'cachyos', },),).toBe(cachyosCurrent,);
        /**
         References left in the stand-in after the CachyOS update.
         */
        const afterCachyosUpdate = (await fakeImages()).map(function tag(row,) {
          return row.RepoTags[0];
        },);
        expect(afterCachyosUpdate,).toContain(cachyosCurrent,);
        expect(afterCachyosUpdate,).not.toContain(cachyosOld,);
        expect(afterCachyosUpdate,).toContain(ubuntuOld,);
        await writeFakeState({
          images: [
            { Created: nowSeconds - 7_200, RepoTags: [ubuntuOld,], },
            { Created: nowSeconds - 3_600, RepoTags: [ubuntuCurrent,], },
            { Created: nowSeconds - 1_800, RepoTags: [cachyosOld,], },
            { Created: nowSeconds - 900, RepoTags: [cachyosCurrent,], },
          ],
        },);
        expect(await updatePodmanDevToolsImage(),).toBe(ubuntuCurrent,);
        /**
         References left in the stand-in after the Ubuntu update.
         */
        const afterUbuntuUpdate = (await fakeImages()).map(function tag(row,) {
          return row.RepoTags[0];
        },);
        expect(afterUbuntuUpdate,).toContain(ubuntuCurrent,);
        expect(afterUbuntuUpdate,).not.toContain(ubuntuOld,);
        expect(afterUbuntuUpdate,).toContain(cachyosCurrent,);
        expect(afterUbuntuUpdate,).toContain(cachyosOld,);
      },
    },),
    it({
      name: 'a podman bake asks no compiler on this computer and the stand-in counts none in its recipe',
      fn: async () => {
        await writeFakeState({},);
        await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        /**
         Full stand-in state after the build.
         */
        const state = JSON.parse(await readFile(join(PODMAN_STATE, 'state.json',), 'utf8',),) as {
          builtRecipes: string[];
          compilerInvocations: number[];
        };
        expect(state.compilerInvocations.at(-1,),).toBe(0,);
        expect(state.builtRecipes.at(-1,),).not.toContain('./configure',);
      },
    },),
    it({
      name: 'a failed remote build of a compiled program leaves the old image standing',
      fn: async () => {
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'fail-cache',);
        /**
         Stand-in builder that fails every request.
         */
        const failing = join(home, 'failing-builder',);
        await writeFile(failing, `#!${process.execPath}\nprocess.exit(1);\n`,);
        await chmod(failing, 0o700,);
        process.env.MVM_DEV_TOOLS_COMPILED_BUILDER = JSON.stringify([failing,],);
        /**
         Old image reference that must stay.
         */
        const old = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:older`;
        await writeFakeState({
          images: [
            { Created: 1, RepoTags: [old,], },
          ],
        },);
        let failed = false;
        try {
          await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
          failed = true;
        }
        expect(failed,).toBe(true,);
        expect((await fakeImages()).map(function tag(row,) {
          return row.RepoTags[0];
        },),).toEqual([old,],);
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'compiled-ok',);
        process.env.MVM_DEV_TOOLS_COMPILED_BUILDER = JSON.stringify([join(home, 'compiled-builder-bin', 'build-program',),],);
      },
    },),
    it({
      name: 'the renewal keeps the image from before when no compiled program can be built',
      fn: async () => {
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = await mkdtemp(join(home, 'renew-fail-cache-',),);
        /**
         Stand-in builder that fails every request.
         */
        const failing = join(home, 'renew-failing-builder',);
        await writeFile(failing, `#!${process.execPath}\nprocess.exit(1);\n`,);
        await chmod(failing, 0o700,);
        process.env.MVM_DEV_TOOLS_COMPILED_BUILDER = JSON.stringify([failing,],);
        /**
         Old image reference the renewal must keep.
         */
        const old = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:older`;
        await writeFakeState({
          images: [
            { Created: 1, RepoTags: [old,], },
          ],
        },);
        let failed = false;
        try {
          await updatePodmanDevToolsImage();
        }
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
          failed = true;
        }
        expect(failed,).toBe(true,);
        expect((await fakeImages()).map(function tag(row,) {
          return row.RepoTags[0];
        },),).toEqual([old,],);
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'compiled-ok',);
        process.env.MVM_DEV_TOOLS_COMPILED_BUILDER = JSON.stringify([join(home, 'compiled-builder-bin', 'build-program',),],);
      },
    },),
    it({
      name: 'a second bake with the same compiled key asks the builder for nothing',
      fn: async () => {
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'once-cache',);
        process.env.MVM_DEV_TOOLS_COMPILED_BUILDER = JSON.stringify([join(home, 'compiled-builder-bin', 'build-program',),],);
        await writeFile(COMPILED_BUILDER_CALLS, '',);
        await writeFakeState({},);
        await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        /**
         Calls the builder received for the first bake.
         */
        const firstCalls = (await readFile(COMPILED_BUILDER_CALLS, 'utf8',)).split('\n',)
          .filter(function kept(line,) {
            return line !== '';
          },).length;
        expect(firstCalls,).toBeGreaterThan(0,);
        await writeFakeState({},);
        await ensurePodmanDevToolsImage({ root: LOCK_ROOT, },);
        /**
         Calls the builder received after the second bake.
         */
        const secondCalls = (await readFile(COMPILED_BUILDER_CALLS, 'utf8',)).split('\n',)
          .filter(function kept(line,) {
            return line !== '';
          },).length;
        expect(secondCalls,).toBe(firstCalls,);
        process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'compiled-ok',);
      },
    },),
  ],
},);
