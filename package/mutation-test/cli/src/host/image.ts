/**
 Runtime image identity and build.
 
 The image bakes the whole repository with a frozen pnpm install; its
 tag derives from the lockfile and Containerfile contents so dependency
 or runtime changes rebuild while unrelated edits reuse the cache.
 Its base is the newest CachyOS image the host CPU runs
 (doc/decision/container-base-distro.md), which is part of the tag too.
 
 @example
 ```ts
 const image = await ensureRuntimeImage({ repoRoot, skipImageBuild: false });
 ```
 */

import type { Dirent, } from 'node:fs';
import { createHash, } from 'node:crypto';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  imageBuildLimitArguments,
  type ImageBuildLimits,
} from '@monochromatic-dev/container-limit-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  CACHYOS_IMAGE_BUILD_ARGUMENT_NAME,
  resolveBaseImage,
} from '@monochromatic-dev/test-harness-core-matrix/ts';

import {
  createRuntimeImageContext,
} from './image-context.ts';
import {
  RUNTIME_IMAGE_CONTAINER_IGNOREFILE,
  RUNTIME_IMAGE_CONTAINERFILE,
} from './image-context-excludes.ts';

/**
 Module logger for host-side image management.
 */
const l = tagged({ tag: 'mutation-test', },);

//region Image constants

/**
 Bound of the runtime image build: 4 GiB and 4 CPUs, the bound `package-paused/terminal/app` has put on the build of its Ghostty and
 Slint image (adopted for this CachyOS image, not measured).
 `podman build` has no process or disk-weight option, so the bound is memory and the CFS quota only.
 */
export const RUNTIME_IMAGE_BUILD_LIMITS: ImageBuildLimits = {
  memory: '4g',
  cpus: 4,
};

/**
 Local image repository name for the mutation runtime.
 */
const IMAGE_REPOSITORY = 'localhost/mutation-test-runtime';

/**
 Containerfile path inside the staged build context.
 */
const CONTAINERFILE = RUNTIME_IMAGE_CONTAINERFILE;

/**
 Build-context ignore file path inside the staged build context.

 Building from the repo root without it sweeps node_modules, .git, and
 dist into the context (multi-GB layer commit, measured 36 minute
 upload before failing); the staged context uses the same list as its
 rsync excludes.
 */
const CONTAINER_IGNOREFILE = RUNTIME_IMAGE_CONTAINER_IGNOREFILE;

/**
 Tag hash length keeping references short yet distinct.
 */
const TAG_HEX_LENGTH = 12;

/**
 Path of the repository's shared image builder program relative to the repository root.
 */
const SHARED_IMAGE_BUILDER_PATH = 'package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts';

/**
 Build temporary directory on tmpfs, so Buildah's build-context overlay mounts on a guest whose root is overlayfs
 (doc/troubleshooting/podman-build-context-overlay-mount-fails-on-an-overlay-root.md).
 */
const RUNTIME_IMAGE_BUILD_TEMP_DIRECTORY = '/dev/shm';

//endregion Image constants

//region Content hashing

/**
 Recursively lists files under one directory, sorted for stable hashes.
 
 @param dir - Absolute directory.
 
 @returns Sorted absolute file paths.
 
 @example
 ```ts
 await listFilesSorted('/repo/package/mutation-test/cli/src');
 ```
 */
async function listFilesSorted(dir: string,): Promise<readonly string[]> {
  /**
   Directory entries at this level.
   */
  const entries = await readdir(
    dir,
    { withFileTypes: true, },
  );
  /**
   Files from this level and below.
   */
  const nested = await Promise.all(entries.map(
    async function collect(entry: ForeignBorrowed<Dirent>,): Promise<readonly string[]> {
      /**
       Absolute path of this entry.
       */
      const absolute = join(
        dir,
        entry.name,
      );
      return entry.isDirectory() ? await listFilesSorted(absolute,) : [absolute,];
    },
  ),);
  return nested.flat()
    .toSorted();
}

/**
 Computes the image reference for the current repo state.
 
 The hash covers dependency identity (lockfile), build recipe
 (Containerfile plus ignore list), this package's own sources,
 because containers execute the baked copy of that source (without the
 source hash a container-side change would silently reuse stale images),
 and the base image, so hosts on different CPU levels never share an image
 built for another level.

 @param options - Repository root and the resolved base image reference.

 @returns Image reference including content-derived tag.

 @example
 ```ts
 await imageReference({ repoRoot, baseImage: 'docker.io/cachyos/cachyos-v4:latest' });
 // 'localhost/mutation-test-runtime:3fc9...'
 ```
 */
export async function imageReference(options: {
  readonly repoRoot: string;
  readonly baseImage: string;
},): Promise<string> {
  /**
   Content hash over inputs that must trigger a rebuild.
   */
  const hash = createHash('sha256',);
  hash.update(options.baseImage,);
  /**
   Source directories inside the container's execution closure; host
   orchestration changes must not force image rebuilds.
   */
  const containerSourceDirs = await Promise.all([
    'package/mutation-test/cli/src/container',
    'package/mutation-test/cli/src/engine',
  ].map(async function list(dir,): Promise<readonly string[]> {
    return await listFilesSorted(join(
      options.repoRoot,
      dir,
    ),);
  },),);
  /**
   This package's container-executed source files, baked into the image.
   */
  const sourceFiles = [
    ...containerSourceDirs.flat(),
    join(
      options.repoRoot,
      'package/mutation-test/cli/src/shard-schema.ts',
    ),
    join(
      options.repoRoot,
      'package/mutation-test/cli/src/mounts.ts',
    ),
  ]
    .filter(function keepRuntime(file,): boolean {
      return !file.endsWith('.test.ts',);
    },)
    .toSorted();
  /**
   Rebuild-triggering input files, read concurrently.
   */
  const inputs = await Promise.all([
    join(
      options.repoRoot,
      'pnpm-lock.yaml',
    ),
    join(
      options.repoRoot,
      CONTAINERFILE,
    ),
    join(
      options.repoRoot,
      CONTAINER_IGNOREFILE,
    ),
    ...sourceFiles,
  ].map(async function readInput(input,): Promise<Buffer> {
    return await readFile(input,);
  },),);

  for (const content of inputs)
    hash.update(content,);

  return `${IMAGE_REPOSITORY}:${hash.digest('hex',)
    .slice(
      0,
      TAG_HEX_LENGTH,
    )}`;
}

//endregion Content hashing

//region Local image probe

/**
 Returns whether an image reference exists locally.
 
 @param reference - Image reference to probe.
 
 @returns Whether podman knows the image.
 
 @example
 ```ts
 await imageExists('localhost/mutation-test-runtime:abc');
 ```
 */
async function imageExists(reference: string,): Promise<boolean> {
  try {
    await spawn(
      'podman',
      [
        'image',
        'exists',
        reference,
      ],
    );
    return true;
  }
  catch (error) {
    tagged({
      tag: imageExists.name,
      l,
    },)
      .debug(`image probe negative for ${reference}: ${String(error,)}`,);
    return false;
  }
}

//endregion Local image probe

//region Build arguments

/**
 Arguments the repository's shared image builder receives to build the runtime image.

The staged context already applies `containerignore`, so the builder needs no separate ignore file. The base image is
only the `CACHYOS_IMAGE` build argument: naming it as a local base image would digest the base image's id, which changes
when a first build pulls the remote base image and would make the second unchanged build rebuild.

 @param contextDirectory - absolute path of the staged build context

 @param baseImage - CachyOS image the Containerfile starts from

 @param reference - content-derived tag of the image

 @returns shared image builder arguments with the memory and CFS bounds

 @example
 ```ts
 const args = runtimeImageBuildArguments({ contextDirectory: '/context', baseImage: 'docker.io/cachyos/cachyos-v4:latest', reference: 'localhost/x:1' });
 ```
 */
export function runtimeImageBuildArguments({
  contextDirectory,
  baseImage,
  reference,
}: {
  readonly contextDirectory: string;
  readonly baseImage: string;
  readonly reference: string;
},): readonly string[] {
  return [
    '--image',
    reference,
    '--containerfile',
    join(
      contextDirectory,
      CONTAINERFILE,
    ),
    '--context',
    contextDirectory,
    ...imageBuildLimitArguments(RUNTIME_IMAGE_BUILD_LIMITS,)
      .map(function asBoundingFlag(flag,): string {
        return `--bounding-flag=${flag}`;
      },),
    '--',
    '--build-arg',
    `${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}=${baseImage}`,
  ];
}

/**
 Environment the shared image builder runs with, so its `podman build` scaffolding stays on tmpfs.

 @param environment - the caller's environment

 @returns the caller's environment with `TMPDIR` on tmpfs

 @example
 ```ts
 const environment = runtimeImageBuildEnvironment(process.env);
 ```
 */
export function runtimeImageBuildEnvironment(environment: ForeignBorrowed<NodeJS.ProcessEnv>,): NodeJS.ProcessEnv {
  return {
    ...environment,
    TMPDIR: RUNTIME_IMAGE_BUILD_TEMP_DIRECTORY,
  };
}

//endregion Build arguments

//region Image resolution

/**
 Ensures the runtime image exists, building it when needed.
 
 @param options - Repository root and build-skip toggle.
 
 @returns Usable image reference.
 
 @throws Error when skipping the build but no image exists.

 @throws NoAlpineVariantError (from test-harness-core-matrix) on a host that is not x86-64,
 because this image has no Alpine variant.

 @example
 ```ts
 const image = await ensureRuntimeImage({ repoRoot, skipImageBuild: false });
 ```
 */
export async function ensureRuntimeImage(options: {
  readonly repoRoot: string;
  readonly skipImageBuild: boolean;
},): Promise<string> {
  /**
   Logger scoped to image resolution.
   */
  const rl = tagged({
    tag: ensureRuntimeImage.name,
    l,
  },);
  /**
   Base image this host's CPU level runs.
   */
  const base = await resolveBaseImage({
    imageName: IMAGE_REPOSITORY,
    alpineVariant: false,
  },);
  rl.info(`base image ${base.image}: ${base.reason}`,);
  /**
   Content-derived image reference for the current repo state and base.
   */
  const reference = await imageReference({
    repoRoot: options.repoRoot,
    baseImage: base.image,
  },);

  if (options.skipImageBuild) {
    if (await imageExists(reference,)) {
      rl.info(`reusing image ${reference}`,);
      return reference;
    }
    throw new Error(`image ${reference} missing and --skip-image-build was set`,);
  }

  rl.info(`ensuring image ${reference}`,);
  /**
   Staged build context, disposed after the build ends.
   */
  await using context = await createRuntimeImageContext({ repoRoot: options.repoRoot, },);
  await spawn(
    process.execPath,
    [
      join(
        options.repoRoot,
        SHARED_IMAGE_BUILDER_PATH,
      ),
      ...runtimeImageBuildArguments({
        contextDirectory: context.path,
        baseImage: base.image,
        reference,
      },),
    ],
    {
      cwd: options.repoRoot,
      env: runtimeImageBuildEnvironment(process.env,),
      stdout: 'inherit',
      stderr: 'inherit',
    },
  );
  return reference;
}

//endregion Image resolution
