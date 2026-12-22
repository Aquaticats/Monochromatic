/**
 The base images of the container runners: the newest CachyOS image the host CPU runs, on its `latest` tag, plus what
 each runner needs from the network. The gate's base (`native-test-base.Containerfile`) adds the Rust toolchain, the
 build tools and the tools the tests start (Git, Node, pnpm, strace, cargo-nextest), plus the pinned browserslist data
 tarballs an offline `file-enforcer check` resolves against; the end-to-end base
 (`e2e/concurrent-commits.Containerfile`) adds Node and Git. Every tool is a current pacman package, with no pin (owner
 decisions of 2026-11-04, recorded in both Containerfiles), except the Rust toolchain: pacman has no dated nightly, so
 the gate's base installs the name `chromapm.lock.json` records, read here by the lock's own reader and passed as the
 build argument `RUST_TOOLCHAIN` (owner decision of 2026-11-15: "Everything nightly").

 The gate image builds without network from a content-addressed base, but the repository's container base rule
 (`doc/decision/container-base-distro.md`) forbids pinning a base to a version or a digest. This module keeps both:
 each run pulls the `latest` tag once, and the derived base image is named after what that pull returned, the
 Containerfile text and the build arguments. A pull that returns the image already held, an unchanged Containerfile and
 unchanged arguments find the derived base present and build nothing; an upstream update, or a change to the
 Containerfile or the arguments, builds a new derived base with network, and every later step of the gate stays offline
 and cached on that base's ID.
 */

import { readFile, } from 'node:fs/promises';

import {
  LockedRustToolchainError,
  RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
  readLockedRustToolchain,
} from '@monochromatic-dev/test-harness-core-matrix/ts/locked-rust-toolchain.ts';

import { createNativeContext, } from './native-container-scratch.ts';
import {
  buildLimitArguments,
  type ContainerLimits,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/container-limits.ts';
import {
  NativeVerificationError,
  podmanBuildEnvironment,
  runCommand,
} from './native-verification-process.ts';
import {
  type PulledCachyos,
  type TestBase,
  gateContainerfilePath,
  gateRepository,
  browserslistDataLockPath,
  browserslistDataLockArgument,
  browserslistDataDownloadArgument,
  browserslistDataDownloadPath,
  endToEndContainerfilePath,
  endToEndRepository,
  testBaseTag,
  localImageIds,
  pullCachyosLatest,
} from './native-test-base-the-base-image.ts';

export {
  type PulledCachyos,
  type TestBase,
  browserslistDataLockPath,
  browserslistDataDownloadPath,
  testBaseTag,
  pullCachyosLatest,
} from './native-test-base-the-base-image.ts';

/**
 Build a derived base image on the pulled CachyOS image, with network for the package manager.

 @param tag - reference to give the image

 @param containerfilePath - Containerfile that reads the base through a build argument

 @param cachyosImage - CachyOS image reference passed as the Containerfile's base argument

 @param limits - container limits of the build

 @param buildArguments - `NAME=value` arguments the Containerfile reads, which carry a file the build context lacks

 @throws NativeVerificationError when the build fails
 */
async function buildDerivedImage({
  tag,
  containerfilePath,
  cachyosImage,
  limits,
  buildArguments,
}: {
  readonly tag: string;
  readonly containerfilePath: string;
  readonly cachyosImage: string;
  readonly limits: ContainerLimits;
  readonly buildArguments: readonly string[];
},): Promise<void> {
  // The Containerfiles copy nothing, so an empty directory is the whole context.
  /**
   Empty build context, removed when the build ends.
   */
  await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-base-', });
  await runCommand({
    command: 'podman',
    args: [
      'build',
      '--pull=never',
      '--build-arg',
      `CACHYOS_IMAGE=${cachyosImage}`,
      ...buildArguments.flatMap(function buildArgument(argument) {
        return [
          '--build-arg',
          argument,
        ];
      }),
      ...buildLimitArguments(limits),
      '--tag',
      tag,
      '--file',
      containerfilePath,
      context.path,
    ],
    env: podmanBuildEnvironment(),
  });
}

/**
 Make sure the derived image for a pulled CachyOS image exists, building it only when this host has not yet.

 @param repository - image repository of the derived image

 @param containerfilePath - Containerfile the derived image is built from

 @param source - the CachyOS image the derived image starts from

 @param limits - container limits of a build, if one is needed

 @param buildArguments - `NAME=value` arguments the build is given, which the tag names too

 @returns the derived image and whether this run built it

 @throws NativeVerificationError when the build fails
 */
async function ensureDerivedImage({
  repository,
  containerfilePath,
  source,
  limits,
  buildArguments,
}: {
  readonly repository: string;
  readonly containerfilePath: string;
  readonly source: PulledCachyos;
  readonly limits: ContainerLimits;
  readonly buildArguments: readonly string[];
},): Promise<TestBase> {
  /**
   Reference of the derived image for these inputs.
   */
  const tag = testBaseTag({
    repository,
    cachyosImageId: source.cachyosImageId,
    containerfileText: await readFile(
      containerfilePath,
      'utf8',
    ),
    buildArgumentsText: buildArguments.join('\n'),
  });
  /**
   ID of a derived image an earlier run built, when there is one.
   */
  const [existing] = await localImageIds(tag);
  if (existing !== undefined) {
    return {
      ...source,
      id: existing,
      tag,
      built: false,
    };
  }
  await buildDerivedImage({
    tag,
    containerfilePath,
    cachyosImage: source.cachyosImage,
    limits,
    buildArguments,
  });
  /**
   ID of the image just built.
   */
  const [id] = await localImageIds(tag);
  if (id === undefined)
    throw new NativeVerificationError(`The build of ${tag} finished but the host holds no such image.`);
  return {
    ...source,
    id,
    tag,
    built: true,
  };
}

/**
 The Rust toolchain the repository's nearest lock records, which the gate base installs and compiles the crate with.

 Why the lock and not the caller's environment: the image is the gate's compiler, and a name taken from the shell a
 person ran the gate in would compile the crate with a toolchain no other gate ran
 (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`: "Everything nightly." and "the lock's
 nightly is always the latest nightly anyway."), read from the lock so no date of this package's own decides it.

 @returns the dated nightly the lock records, such as `nightly-2026-11-30`

 @throws NativeVerificationError when no lock is above this module or the lock records no Rust toolchain, naming what to
 run

 @example
 ```ts
 const toolchain = await lockedRustToolchain();
 ```
 */
async function lockedRustToolchain(): Promise<string> {
  try {
    return await readLockedRustToolchain(import.meta.dirname,);
  }
  catch (error) {
    if (!(error instanceof LockedRustToolchainError))
      throw error;
    throw new NativeVerificationError(`The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: ${error.message}. Run this from inside the repository that holds the lock.`,);
  }
}

/**
 Make sure the gate's base image for the registry's current CachyOS image exists, and return its ID.

 The image compiles with the Rust toolchain the lock names, which it installs from the build argument `RUST_TOOLCHAIN`;
 the base's tag covers that value, so a lock that moved the date builds a base rather than reusing the night before's.

 @param limits - container limits of a build, if one is needed

 @param source - the pulled CachyOS image; pulled now when absent

 @returns the gate's base image and whether this run built it

 @throws NativeVerificationError when the host is not x86-64, the pull fails with no local copy, or the build fails

 @example
 ```ts
 const base = await ensureTestBase({ limits: containerLimits });
 console.log(base.id);
 ```
 */
export async function ensureTestBase({
  limits,
  source,
}: {
  readonly limits: ContainerLimits;
  readonly source?: PulledCachyos;
},): Promise<TestBase> {
  /**
   Text of the browserslist data lock, which the build reads through an argument: the Containerfile copies nothing from
   its build context.
   */
  const browserslistDataLockText = await readFile(
    browserslistDataLockPath,
    'utf8',
  );
  /**
   Text of the program the download step runs, which the build reads through an argument for the same reason.
   */
  const browserslistDataDownloadText = await readFile(
    browserslistDataDownloadPath,
    'utf8',
  );
  return ensureDerivedImage({
    repository: gateRepository,
    containerfilePath: gateContainerfilePath,
    source: source ?? await pullCachyosLatest(),
    limits,
    // The texts are build arguments because the Containerfile copies nothing from its build context, and the tag names
    // every argument too: a changed lock, a changed program, or a lock that moved the Rust toolchain's date builds a
    // new base instead of leaving a cache any of them no longer matches.
    buildArguments: [
      `${browserslistDataLockArgument}=${browserslistDataLockText}`,
      `${browserslistDataDownloadArgument}=${browserslistDataDownloadText}`,
      `${RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}=${await lockedRustToolchain()}`,
    ],
  });
}

/**
 Make sure the end-to-end suite's base image for the registry's current CachyOS image exists, and return its ID.

 @param limits - container limits of a build, if one is needed

 @param source - the pulled CachyOS image; pulled now when absent

 @returns the end-to-end base image and whether this run built it

 @throws NativeVerificationError when the host is not x86-64, the pull fails with no local copy, or the build fails

 @example
 ```ts
 const base = await ensureEndToEndBase({ limits: containerLimits });
 console.log(base.tag);
 ```
 */
export async function ensureEndToEndBase({
  limits,
  source,
}: {
  readonly limits: ContainerLimits;
  readonly source?: PulledCachyos;
},): Promise<TestBase> {
  return ensureDerivedImage({
    repository: endToEndRepository,
    containerfilePath: endToEndContainerfilePath,
    source: source ?? await pullCachyosLatest(),
    limits,
    buildArguments: [],
  });
}
