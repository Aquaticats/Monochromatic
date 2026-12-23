/**
 The Podman image that carries the repository's dev tools: built locally on
 first use from one generated Containerfile, named by the recipe digest, and
 given to every container the Podman route starts when no image is named.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { availableParallelism, } from 'node:os';
import { join, } from 'node:path';

import { imageBuildLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';

import { CACHE_DIR, } from '../../config.ts';
import {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
} from '../../dev-tools-recipe-paths.ts';
import {
  devToolsRecipeOf,
  machineTracesRemovalScript,
  type DevToolsRecipe,
} from '../../dev-tools-recipe.ts';
import { writeDevToolsReleasesFile, } from '../../dev-tools-template-releases.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import { LOWEST_CPU_SHARES, } from '../../priority-of-an-image-bake.ts';
import { runPodman, } from './runner.ts';

//region Constants

/**
 Name prefix of every locally built dev-tools Podman image.
 */
export const PODMAN_DEV_TOOLS_IMAGE_NAME = 'localhost/mvm-dev-tools';

/**
 Label every locally built dev-tools image carries, naming its recipe digest.
 */
export const PODMAN_DEV_TOOLS_LABEL = 'mvm.dev-tools.digest';

/**
 Memory one step of the image build may use.

 The steps of a whole build reached 1,573 MiB at most, on a workstation with 30 processors on 2026-12-23
 (`doc/ubuntu-dev-tools-bake-measurements.md`). Git and OpenSSH are compiled with one job for each processor, so a larger
 machine needs more, and the limit leaves room for more than twice the measured peak. The build keeps every processor,
 because its weight already puts it behind all other work.
 */
export const DEV_TOOLS_BUILD_MEMORY = '4g';

/**
 Milliseconds one `podman build` may run before mvm stops it.
 */
const BUILD_TIMEOUT_MS = 3_600_000;

/**
 Folder holding the release list recorded for each built dev-tools image digest.
 */
const PODMAN_RELEASES_FOLDER = 'podman-dev-tools-releases';

/**
 Path holding the release list one built image digest was made from.

 @param digest - recipe digest the image carries

 @returns file path inside the cache folder

 @example
 ```ts
 podmanDevToolsReleasesPathOf('a'.repeat(32));
 ```
 */
export function podmanDevToolsReleasesPathOf(digest: string,): string {
  return join(
    CACHE_DIR,
    PODMAN_RELEASES_FOLDER,
    digest,
  );
}

/**
 Milliseconds one `podman image inspect` may run.
 */
const INSPECT_TIMEOUT_MS = 60_000;

//endregion Constants

//region Shapes

/**
 One dev-tools Podman image: the recipe it holds and the reference a container
 is created from.
 */
export type PodmanDevToolsImage = {
  /**
   Recipe the image holds.
   */
  readonly recipe: DevToolsRecipe;
  /**
   Full Podman image reference a container is created from.
   */
  readonly reference: string;
};

//endregion Shapes

//region The Containerfile

/**
 The Containerfile text that bakes the dev-tools recipe into the plain Ubuntu
 image.

 @param recipe - recipe to embed

 @returns one Containerfile text

 @example
 ```ts
 const containerfile = containerfileOf(recipe);
 ```
 */
export function containerfileOf(recipe: DevToolsRecipe,): string {
  return [
    `FROM ${PODMAN_BASE_IMAGE}`,
    `LABEL ${PODMAN_DEV_TOOLS_LABEL}="${recipe.digest}"`,
    'ENV DEBIAN_FRONTEND=noninteractive',
    `COPY mvm-dev-tools-recipe.sh ${DEV_TOOLS_GUEST_SCRIPT_PATH}`,
    `COPY mvm-machine-traces-removal.sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH}`,
    `RUN chmod 0755 ${DEV_TOOLS_GUEST_SCRIPT_PATH} ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && /bin/sh ${DEV_TOOLS_GUEST_SCRIPT_PATH} && /bin/sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && rm --force ${DEV_TOOLS_GUEST_SCRIPT_PATH} ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && apt-get clean && rm --recursive --force /var/lib/apt/lists/*`,
    '',
  ].join('\n',);
}

//endregion The Containerfile

//region First-use build

/**
 The locally built dev-tools image for one recipe, built on first use.

 The reference carries the recipe digest, so an image already built for the same
 recipe is reused without a build, and a lock change builds a new image beside
 it.

 @param root - folder holding the repository's `chromapm.lock.json`

 @returns the recipe and the image reference a container is created from

 @throws {@link ContainerRouteFailureError} when `podman build` fails

 @example
 ```ts
 const image = await ensurePodmanDevToolsImage({ root: process.cwd() });
 ```
 */
export async function ensurePodmanDevToolsImage({
  root,
}: {
  readonly root: string;
},): Promise<PodmanDevToolsImage> {
  /**
   The recipe the image holds.
   */
  const recipe = await devToolsRecipeOf({ root, },);
  /**
   Digest-named reference, reused when the image already exists.
   */
  const reference = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
  /**
   What `podman image inspect` answered about the named image.
   */
  const existing = await runPodman({
    args: [
      'image',
      'inspect',
      reference,
    ],
    deadlineMs: INSPECT_TIMEOUT_MS,
  },);
  if (existing.status === 0) {
    await writeDevToolsReleasesFile({
      path: podmanDevToolsReleasesPathOf(recipe.digest,),
      root,
    },);
    return {
      recipe,
      reference,
    };
  }
  await mkdir(
    CACHE_DIR,
    { recursive: true, },
  );
  /**
   Temporary build folder under mvm's cache holding the Containerfile and
   recipe script.
   */
  const buildDir = await mkdtemp(join(
    CACHE_DIR,
    'podman-dev-tools-build-',
  ),);
  /**
   Cleanup that removes the temporary build folder when the build ends.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        buildDir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  await writeFile(
    join(
      buildDir,
      'Containerfile',
    ),
    containerfileOf(recipe,),
  );
  await writeFile(
    join(
      buildDir,
      'mvm-dev-tools-recipe.sh',
    ),
    recipe.script,
  );
  await writeFile(
    join(
      buildDir,
      'mvm-machine-traces-removal.sh',
    ),
    machineTracesRemovalScript(),
  );
  /**
   What `podman build` answered.
   */
  const built = await runPodman({
    args: [
      'build',
      ...imageBuildLimitArguments({
        memory: DEV_TOOLS_BUILD_MEMORY,
        cpus: availableParallelism(),
      },),
      '--cpu-shares',
      LOWEST_CPU_SHARES,
      '--tag',
      reference,
      '--label',
      `${PODMAN_DEV_TOOLS_LABEL}=${recipe.digest}`,
      '--file',
      join(
        buildDir,
        'Containerfile',
      ),
      buildDir,
    ],
    deadlineMs: BUILD_TIMEOUT_MS,
  },);
  if (built.status !== 0) {
    throw new ContainerRouteFailureError({
      kind: 'request',
      message: `podman build of the dev-tools image ${reference} exited ${
        String(built.status ?? 'without a status',)
      }: ${`${built.stderr}${built.stdout}`.trim()}`,
    },);
  }
  await writeDevToolsReleasesFile({
    path: podmanDevToolsReleasesPathOf(recipe.digest,),
    root,
  },);
  return {
    recipe,
    reference,
  };
}

//endregion First-use build
