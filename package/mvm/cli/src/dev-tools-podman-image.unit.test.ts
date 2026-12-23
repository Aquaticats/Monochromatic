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
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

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
/**
 Folder holding the stand-in Podman's state and calls log.
 */
const PODMAN_STATE = join(home, 'fake-podman-state',);
await mkdir(PODMAN_STATE, { recursive: true, },);
process.env.MVM_FAKE_PODMAN_DIR = PODMAN_STATE;
process.env.MVM_PODMAN_COMMAND = JSON.stringify([
  process.execPath,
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
  PODMAN_BASE_IMAGE,
  PODMAN_DEV_TOOLS_BAKE_UNIT,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_LABEL,
  podmanCreate,
  podmanDevToolsImagesOf,
  podmanImageNamed,
  podmanImagePlainFallbackLine,
  updatePodmanDevToolsImage,
} = mvm;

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
 Reads the recorded stand-in systemd-run calls.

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
  const text = await textOr({ fallback: '', path: SYSTEMD_RUN_LOG, },);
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
 const call = await unitCallOf('mvm-podman-dev-tools-image-bake');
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
  children: [
    it({
      name: 'parses only dev-tools image tags newest first and runs both bake scripts from its Containerfile',
      fn: async () => {
        /**
         Listing rows with mixed repositories and both Podman tag fields.
         */
        const rows = podmanDevToolsImagesOf(JSON.stringify([
          { Created: 10, RepoTags: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`,], },
          { Created: 20, Names: [`${PODMAN_DEV_TOOLS_IMAGE_NAME}:new`,], },
          { Created: 30, RepoTags: ['docker.io/library/ubuntu:24.04',], },
        ],),);
        expect(rows,).toEqual([
          { created: 20, reference: `${PODMAN_DEV_TOOLS_IMAGE_NAME}:new`, },
          { created: 10, reference: `${PODMAN_DEV_TOOLS_IMAGE_NAME}:old`, },
        ],);
        /**
         Recipe the image holds.
         */
        const recipe = await devToolsRecipeOf({ root: LOCK_ROOT, },);
        /**
         Containerfile text generated for the recipe.
         */
        const text = containerfileOf(recipe,);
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
        const unitCall = await unitCallOf(PODMAN_DEV_TOOLS_BAKE_UNIT,);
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
        expect(await podmanImageNamed('',),).toBe(current,);
        expect(await podmanImageNamed(DEFAULT_IMAGE,),).toBe(current,);
        expect(await podmanImageNamed(PLAIN_UBUNTU_IMAGE_NAME,),).toBe(PODMAN_BASE_IMAGE,);
        expect(await podmanImageNamed('docker.io/library/alpine:3',),).toBe('docker.io/library/alpine:3',);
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
  ],
},);
