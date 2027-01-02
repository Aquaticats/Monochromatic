/**
 The Podman image that carries the repository's dev tools: built locally on
 first use from one generated Containerfile, named by the recipe digest, and
 given to every container the Podman route starts when no image is named.

 @module
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { availableParallelism, } from 'node:os';
import { join, } from 'node:path';

import {
  resolveBaseImage,
  type ResolveBaseImageOptions,
} from '@monochromatic-dev/cachyos-image-core/ts';
import { imageBuildLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { CACHE_DIR, } from '../../config.ts';
import {
  COMPILED_PROGRAM_DELIVERY_FILES,
  COMPILED_PROGRAM_GUEST_DIR,
  compiledBaseOfCachyosImage,
  compiledProgramRecipeEntriesOf,
  devToolsCompiledProgramInputsOf,
  ensureDevToolsCompiledPrograms,
} from '../../dev-tools-compiled-programs.ts';
import { DEV_TOOLS_GUEST_SCRIPT_PATH, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import { devToolsPinsOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalScript,
} from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { writeDevToolsReleasesFile, } from '../../dev-tools-template-releases.ts';
import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/pacman-hooks-in-a-container.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import { LOWEST_CPU_SHARES, } from '../../priority-of-an-image-bake.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

//region Constants

/**
 Name prefix of every locally built Ubuntu dev-tools Podman image.
 */
export const PODMAN_DEV_TOOLS_IMAGE_NAME = 'localhost/mvm-dev-tools';

/**
 Name prefix of every locally built CachyOS dev-tools Podman image, beside the
 Ubuntu one so removing an older image of one system leaves the other's alone.
 */
export const PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME = 'localhost/mvm-dev-tools-cachyos';

/**
 Image name prefix of one system's locally built dev-tools Podman image.

 @param system - system the image prepares

 @returns repository name the reference's tag follows

 @example
 ```ts
 podmanDevToolsImageNameOf('cachyos'); // 'localhost/mvm-dev-tools-cachyos'
 ```
 */
export function podmanDevToolsImageNameOf(system: DevToolsSystem,): string {
  return system === 'cachyos'
    ? PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME
    : PODMAN_DEV_TOOLS_IMAGE_NAME;
}

/**
 Label every locally built dev-tools image carries, naming its recipe digest.
 */
export const PODMAN_DEV_TOOLS_LABEL = 'mvm.dev-tools.digest';

/**
 Memory one step of the image build may use.

 The steps of a whole build reached 1,573 MiB at most, on a workstation with 30 processors on 2026-12-23
 (`doc/ubuntu-dev-tools-bake-measurements.md`). Git is compiled with one job for each processor, so a larger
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

/**
 Host inputs a caller may inject into the CachyOS image choice, for tests.
 */
export type PodmanCachyosImageOptions = Pick<ResolveBaseImageOptions, 'arch' | 'l' | 'readLoader'>;

//endregion Shapes

//region Base image

/**
 The plain image a system's dev-tools image stands on: the fixed Ubuntu base
 image, or the CachyOS image for the x86-64 level this host runs.

 @param system - system the image prepares

 @param arch - host architecture in `process.arch` spelling, or the running process's when absent

 @param l - logger the CachyOS choice logs to, or the shared logger when absent

 @param readLoader - loader report reader, or the glibc loader when absent

 @returns full repository:tag reference of the plain base image

 @throws NoAlpineVariantError on a host that is not x86-64 when the system is CachyOS

 @example
 ```ts
 await podmanBaseImageOf({ arch: 'x64', system: 'ubuntu' }); // docker.io/library/ubuntu:26.04
 ```
 */
export async function podmanBaseImageOf({
  arch,
  l,
  readLoader,
  system,
}: {
  readonly system: DevToolsSystem;
} & PodmanCachyosImageOptions,): Promise<string> {
  if (system === 'ubuntu')
    return PODMAN_BASE_IMAGE;
  return (await resolveBaseImage({
    ...(arch === undefined ? {} : { arch, }),
    ...(l === undefined ? {} : { l, }),
    ...(readLoader === undefined ? {} : { readLoader, }),
    alpineVariant: false,
    imageName: CACHYOS_IMAGE_NAME,
  },)).image;
}

//endregion Base image

//region The Containerfile

/**
 The Containerfile text that bakes the dev-tools recipe into one system's plain
 image.

 @param baseImage - plain image the recipe stands on

 @param recipe - recipe to embed

 @param system - system whose package manager cleans its caches after the bake

 @returns one Containerfile text

 @example
 ```ts
 const containerfile = containerfileOf({ baseImage: PODMAN_BASE_IMAGE, recipe });
 ```
 */
export function containerfileOf({
  baseImage,
  recipe,
  system = 'ubuntu',
}: {
  readonly baseImage: string;
  readonly recipe: DevToolsRecipe;
  readonly system?: DevToolsSystem;
},): string {
  /**
   Package manager cache cleanup the system's own manager performs, after the
   recipe and machine-traces scripts ran.
   */
  const cleanup = system === 'cachyos'
    ? 'rm --recursive --force /var/cache/pacman/pkg/* /var/lib/pacman/sync/*'
    : 'apt-get clean && rm --recursive --force /var/lib/apt/lists/*';
  /**
   Keys of finished program archives the recipe installs.
   */
  const compiledProgramKeys = Object.keys(recipe.compiledPrograms ?? {},);
  return [
    `FROM ${baseImage}`,
    `LABEL ${PODMAN_DEV_TOOLS_LABEL}="${recipe.digest}"`,
    ...(system === 'ubuntu' ? ['ENV DEBIAN_FRONTEND=noninteractive',] : []),
    // Before the recipe, so that no install of the build or of a container has its hooks refused.
    ...(system === 'cachyos' ? [`RUN ${PACMAN_HOOKS_IN_A_CONTAINER_COMMAND}`,] : []),
    ...((compiledProgramKeys.length === 0)
      ? []
      : [
        `RUN mkdir --parents ${COMPILED_PROGRAM_GUEST_DIR}`,
        ...COMPILED_PROGRAM_DELIVERY_FILES.flatMap(function copiesOf(file,) {
          return [
            `COPY ${file.archiveName} ${COMPILED_PROGRAM_GUEST_DIR}/${file.archiveName}`,
            `COPY ${file.checksumName} ${COMPILED_PROGRAM_GUEST_DIR}/${file.checksumName}`,
          ];
        },),
      ]),
    `COPY mvm-dev-tools-recipe.sh ${DEV_TOOLS_GUEST_SCRIPT_PATH}`,
    `COPY mvm-machine-traces-removal.sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH}`,
    `RUN chmod 0755 ${DEV_TOOLS_GUEST_SCRIPT_PATH} ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && /bin/sh ${DEV_TOOLS_GUEST_SCRIPT_PATH} && /bin/sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && rm --force ${DEV_TOOLS_GUEST_SCRIPT_PATH} ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && ${cleanup}`,
    '',
  ].join('\n',);
}

//endregion The Containerfile

//region First-use build

/**
 The locally built dev-tools image for one system's recipe, built on first use.

 The reference carries the system's image name and the recipe digest, so an image
 already built for the same recipe is reused without a build, and a lock change
 builds a new image beside it.

 @param rebuild - build the image again even when the reference already exists

 @param root - folder holding the repository's `chromapm.lock.json`

 @param system - system the image prepares, Ubuntu when omitted

 @param arch - host architecture in `process.arch` spelling, or the running process's when absent

 @param l - logger the CachyOS image choice logs to, or the shared logger when absent

 @param readLoader - loader report reader, or the glibc loader when absent

 @returns the recipe and the image reference a container is created from

 @throws {@link ContainerRouteFailureError} when `podman build` fails

 @example
 ```ts
 const image = await ensurePodmanDevToolsImage({ root: process.cwd() });
 ```
 */
export async function ensurePodmanDevToolsImage({
  arch,
  l,
  readLoader,
  rebuild = false,
  root,
  system = 'ubuntu',
}: {
  readonly rebuild?: boolean;
  readonly root: string;
  readonly system?: DevToolsSystem;
} & PodmanCachyosImageOptions,): Promise<PodmanDevToolsImage> {
  /**
   Recipe whose digest names the image; its script is made with the finished
   archives below once a build is needed.
   */
  const recipe = await devToolsRecipeOf({
    root,
    system,
  },);
  /**
   Digest-named reference, reused when the image already exists.
   */
  const reference = `${podmanDevToolsImageNameOf(system,)}:${recipe.digest}`;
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
  if ((existing.status === 0) && (!rebuild)) {
    await writeDevToolsReleasesFile({
      path: podmanDevToolsReleasesPathOf(recipe.digest,),
      root,
    },);
    return {
      recipe,
      reference,
    };
  }
  /**
   Pins of the recipe.
   */
  const pins = await devToolsPinsOf({ root, },);
  /**
   Plain image the Containerfile's first line names.
   */
  const baseImage = await podmanBaseImageOf({
    ...(arch === undefined ? {} : { arch, }),
    ...(l === undefined ? {} : { l, }),
    ...(readLoader === undefined ? {} : { readLoader, }),
    system,
  },);
  /**
   Base word the compiled archives must fit: for CachyOS the x86-64 processor
   level this image uses.
   */
  const compiledBase = (system === 'cachyos')
    ? compiledBaseOfCachyosImage(baseImage,)
    : undefined;
  /**
   Finished archives of the two compiled programs, built in a container of the
   base only when the cache lacks them.
   */
  const compiled = await ensureDevToolsCompiledPrograms({
    programs: devToolsCompiledProgramInputsOf({
      ...(compiledBase === undefined ? {} : { base: compiledBase, }),
      pins,
      system,
    },),
  },);
  /**
   Recipe the image holds, installing the finished archives.
   */
  const builtRecipe = await devToolsRecipeOf({
    compiledPrograms: compiledProgramRecipeEntriesOf(compiled,),
    root,
    system,
  },);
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
    containerfileOf({
      baseImage,
      recipe: builtRecipe,
      system,
    },),
  );
  await writeFile(
    join(
      buildDir,
      'mvm-dev-tools-recipe.sh',
    ),
    builtRecipe.script,
  );
  await writeFile(
    join(
      buildDir,
      'mvm-machine-traces-removal.sh',
    ),
    machineTracesRemovalScript((system === 'cachyos') ? { pacmanKeyringMadeBy: 'image-build', } : {},),
  );
  for (const file of COMPILED_PROGRAM_DELIVERY_FILES) {
    /**
     One finished program archive copied into the build context.
     */
    const program = compiled.get(file.program,);
    if (program === undefined)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one archive at a time into the build folder
    await copyFile(
      program.archivePath,
      join(
        buildDir,
        file.archiveName,
      ),
    );
    // oxlint-disable-next-line no-await-in-loop -- one checksum beside its archive
    await writeFile(
      join(
        buildDir,
        file.checksumName,
      ),
      `${program.sha256}\n`,
    );
  }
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
      }: ${podmanOutputExcerpt(built,)}`,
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
