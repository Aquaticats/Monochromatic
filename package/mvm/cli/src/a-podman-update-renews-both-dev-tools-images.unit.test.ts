/**
 Unit tests for what `mvm --backend podman update --only-what-changed`, the
 command the daily update runs, renews: the Ubuntu dev-tools image always, the
 CachyOS one only when one of its images stands, each whether or not the other
 one failed.

 Every case runs the built `mvm` command with `fixture.fake-podman.ts` as
 Podman, a disposable home and a copy of the repository lock, so nothing on the
 machine's real Podman storage is touched.

 @module
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  devToolsRecipeOf,
  PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
} from '../dist/final/node/index.mjs';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { CLI_PATH, } from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';

//region Disposable world

/**
 Workspace root holding the lock copied into each lock root.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 One image row the stand-in starts with.
 */
type SeededImage = {
  readonly Created: number;
  readonly RepoTags: readonly string[];
};

/**
 One container row the stand-in starts with.
 */
type SeededContainer = {
  readonly Image: string;
  readonly Labels: Readonly<Record<string, string>>;
  readonly Names: readonly string[];
  readonly State: string;
};

/**
 What one update did: its exit status, both output streams, and the image
 references built and left standing.
 */
type UpdateRun = {
  readonly built: readonly string[];
  readonly left: readonly string[];
  readonly output: string;
  readonly status: number;
};

/**
 References the current lock names for both systems.
 */
const UBUNTU_CURRENT = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${
  (await devToolsRecipeOf({ root: REPO_ROOT, },)).digest
}`;
/**
 Reference the current lock names for the CachyOS image.
 */
const CACHYOS_CURRENT = `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:${
  (await devToolsRecipeOf({
    root: REPO_ROOT,
    system: 'cachyos',
  },)).digest
}`;
/**
 Older image of each system.
 */
const UBUNTU_OLD = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:older`;
/**
 Older CachyOS image.
 */
const CACHYOS_OLD = `${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:older`;

/**
 Runs the daily update's Podman command against a fresh stand-in world.

 @param containers - containers the stand-in starts with

 @param images - references of the images the stand-in starts with

 @param refusedBuildsOf - image names whose build the stand-in refuses

 @returns what the update did

 @example
 ```ts
 const run = await dailyPodmanUpdate({ images: [] });
 ```
 */
async function dailyPodmanUpdate({
  containers = [],
  images,
  refusedBuildsOf = [],
}: {
  readonly containers?: readonly SeededContainer[];
  readonly images: readonly string[];
  readonly refusedBuildsOf?: readonly string[];
},): Promise<UpdateRun> {
  /**
   Disposable folder for this run.
   */
  const home = await mkdtemp(join(scratchRoot(), 'mvm-podman-update-',),);
  await installCompiledProgramBuilder({ home, },);
  /**
   Stand-in state folder.
   */
  const state = join(home, 'fake-podman-state',);
  /**
   Lock root with a copy of the repository lock.
   */
  const lockRoot = join(home, 'lock-root',);
  await mkdir(state, { recursive: true, },);
  await mkdir(lockRoot, { recursive: true, },);
  await copyFile(join(REPO_ROOT, 'chromapm.lock.json',), join(lockRoot, 'chromapm.lock.json',),);
  /**
   Rows the stand-in lists before the update.
   */
  const seeded: readonly SeededImage[] = images.map(function row(reference, index,) {
    return {
      Created: index + 1,
      RepoTags: [reference,],
    };
  },);
  await writeFile(
    join(state, 'state.json',),
    JSON.stringify({
      builds: [],
      containers,
      images: seeded,
      refusedBuildsOf,
    },),
  );
  /**
   Exit status and output of the command.
   */
  const { output, status, } = await (async function run(): Promise<{ output: string; status: number; }> {
    try {
      /**
       Finished command.
       */
<<<<<<< HEAD
      const done = await spawn(
        process.execPath,
        [
          CLI_PATH,
          '--backend',
          'podman',
          'update',
          '--only-what-changed',
        ],
        {
          env: {
            HOME: home,
            XDG_CACHE_HOME: join(home, 'cache',),
            MVM_DEV_TOOLS_COMPILED_BUILDER: process.env.MVM_DEV_TOOLS_COMPILED_BUILDER ?? '',
            MVM_DEV_TOOLS_LOCK_ROOT: lockRoot,
            MVM_FAKE_PODMAN_DIR: state,
            MVM_PODMAN_COMMAND: JSON.stringify([
              process.execPath,
              join(import.meta.dirname, 'fixture.fake-podman.ts',),
            ],),
=======
      const done = await finishedInTime({
        running: spawn(
          process.execPath,
          [
            CLI_PATH,
            '--backend',
            'podman',
            'update',
            '--only-what-changed',
          ],
          {
            env: {
              HOME: home,
              XDG_CACHE_HOME: join(home, 'cache',),
              MVM_DEV_TOOLS_LOCK_ROOT: lockRoot,
              MVM_FAKE_PODMAN_DIR: state,
              MVM_PODMAN_COMMAND: JSON.stringify([
                process.execPath,
                join(import.meta.dirname, 'fixture.fake-podman.ts',),
              ],),
            },
>>>>>>> main
          },
        ),
      },);
      return {
        output: done.output,
        status: 0,
      };
    }
    catch (error) {
      if (!(error instanceof SubprocessError))
        throw error;
      return {
        output: error.output,
        status: error.exitCode ?? (-1),
      };
    }
  })();
  /**
   Stand-in state after the update.
   */
  const after = JSON.parse(await readFile(join(state, 'state.json',), 'utf8',),) as {
    builds: string[];
    images: SeededImage[];
  };
  return {
    built: after.builds.map(function taggedAs(words,) {
      /**
       Words of one build invocation.
       */
      const parts = words.split(' ',);
      return parts[parts.indexOf('--tag',) + 1] ?? '';
    },),
    left: after.images.map(function tag(row,) {
      return row.RepoTags[0] ?? '';
    },),
    output,
    status,
  };
}

//endregion Disposable world

await describe({
  name: 'mvm --backend podman update --only-what-changed',
  children: [
    it({
      name: 'builds no CachyOS image when none of its images stands',
      fn: async () => {
        /**
         Update on a computer that only ever used Ubuntu.
         */
        const run = await dailyPodmanUpdate({ images: [UBUNTU_OLD,], },);
        expect(run.status,).toBe(0,);
        expect(run.built,).toEqual([UBUNTU_CURRENT,],);
        expect(run.left,).toEqual([UBUNTU_CURRENT,],);
        expect(run.output,).toContain(`building podman dev-tools image ${UBUNTU_CURRENT}`,);
        expect(run.output,).toContain('no CachyOS dev-tools image stands, so none is built',);
      },
    },),
    it({
      name: 'builds the current CachyOS image after the Ubuntu one and removes the older one no container uses',
      fn: async () => {
        /**
         Update on a computer holding an older image of each system.
         */
        const run = await dailyPodmanUpdate({ images: [UBUNTU_OLD, CACHYOS_OLD,], },);
        expect(run.status,).toBe(0,);
        expect(run.built,).toEqual([UBUNTU_CURRENT, CACHYOS_CURRENT,],);
        expect(run.left,).toEqual([UBUNTU_CURRENT, CACHYOS_CURRENT,],);
        expect(run.output,).toContain(`removed the old podman dev-tools image ${CACHYOS_OLD}`,);
      },
    },),
    it({
      name: 'keeps an older CachyOS image a container uses, and says so',
      fn: async () => {
        /**
         Update while a container stands on the older CachyOS image.
         */
        const run = await dailyPodmanUpdate({
          containers: [
            { Image: CACHYOS_OLD, Labels: {}, Names: ['mvm-holds-old',], State: 'running', },
          ],
          images: [CACHYOS_OLD,],
        },);
        expect(run.status,).toBe(0,);
        expect(run.left,).toContain(CACHYOS_OLD,);
        expect(run.left,).toContain(CACHYOS_CURRENT,);
        expect(run.output,).toContain(`kept ${CACHYOS_OLD} because a container uses it`,);
      },
    },),
    it({
      name: 'renews the CachyOS image when the Ubuntu renewal failed, and fails',
      fn: async () => {
        /**
         Update whose Ubuntu build is refused.
         */
        const run = await dailyPodmanUpdate({
          images: [CACHYOS_OLD,],
          refusedBuildsOf: [PODMAN_DEV_TOOLS_IMAGE_NAME,],
        },);
        expect(run.status,).toBe(1,);
        expect(run.left,).toEqual([CACHYOS_CURRENT,],);
        expect(run.output,).toContain(`refuses to build ${UBUNTU_CURRENT}`,);
        expect(run.output,).toContain('renewing the ubuntu dev-tools image failed',);
        expect(run.output,).not.toContain('renewing the cachyos dev-tools image failed',);
      },
    },),
    it({
      name: 'keeps the renewed Ubuntu image when the CachyOS renewal failed, and fails',
      fn: async () => {
        /**
         Update whose CachyOS build is refused.
         */
        const run = await dailyPodmanUpdate({
          images: [UBUNTU_OLD, CACHYOS_OLD,],
          refusedBuildsOf: [PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,],
        },);
        expect(run.status,).toBe(1,);
        expect(run.left,).toEqual([CACHYOS_OLD, UBUNTU_CURRENT,],);
        expect(run.output,).toContain('renewing the cachyos dev-tools image failed',);
        expect(run.output,).not.toContain('renewing the ubuntu dev-tools image failed',);
      },
    },),
    it({
      name: 'reports both failures when both renewals failed',
      fn: async () => {
        /**
         Update whose two builds are refused.
         */
        const run = await dailyPodmanUpdate({
          images: [CACHYOS_OLD,],
          refusedBuildsOf: [PODMAN_DEV_TOOLS_IMAGE_NAME, PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,],
        },);
        expect(run.status,).toBe(1,);
        /**
         The final report, the last thing the command printed.
         */
        const report = run.output.slice(run.output.lastIndexOf('mvm: ',),);
        expect(report,).toContain(`renewing the ubuntu dev-tools image failed`,);
        expect(report,).toContain(`refuses to build ${UBUNTU_CURRENT}`,);
        expect(report,).toContain(`renewing the cachyos dev-tools image failed`,);
        expect(report,).toContain(`refuses to build ${CACHYOS_CURRENT}`,);
      },
    },),
  ],
},);
