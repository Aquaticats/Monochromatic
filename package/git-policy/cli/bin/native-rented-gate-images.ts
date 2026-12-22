/**
 The two images a rented gate builds and the bounds its two containers run under, each step the gate's own module.

 The base is the pull of the CachyOS image this machine's CPU runs and the derived base the gate's own
 `native-test-base.ts` makes from it; the test image is the gate's own Containerfile, built from a build context this
 module fills with the snapshot, the vendored sources and the Containerfile. The bounds are
 `bin/native-gate-container-limits.ts`'s, which are the ones this workstation measured, so a container on a rented
 machine is held to what the gate's own record says it needs: four CPUs, 8 GiB for the build, 4 GiB for the suite and
 8 GiB for Clippy, and 256 processes per test thread.

 One option is this module's own rather than the gate's measured bounds: the containers run with AppArmor off
 (`--security-opt apparmor=unconfined`). The engine installs its default container profile into the kernel whenever it
 runs as root (`go.podman.io/common/pkg/apparmor`, `InstallDefault`), and that profile carries `deny mount,`
 (`apparmor_linux_template.go`, the line inside `defaultProfileTemplate`), which refuses every mount a control makes in
 a namespace of its own with `EACCES`: the crate's `MountTmpfs` skip prints `errno: 13` and the executable's own
 controls print `unshare: cannot change root filesystem propagation: Permission denied`. A rootless engine cannot load
 that profile at all (`InstallDefault` answers `ErrApparmorRootless`), which is why the same container on this
 workstation is `unconfined` and every one of those controls passes there: turning the profile off is what makes a
 rented gate's container the container the gate already is at home, and it takes away nothing the gate had.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  buildLimitArguments,
  diskWeightArguments,
  parallelJobs,
} from './container-limits.ts';
import {
  gateContainerBounds,
  gateContainerLimits,
  gateLimitsFrom,
} from './native-gate-container-limits.ts';
import type { GateSyscallProfile, } from './native-gate-syscall-profile.ts';
import {
  imageRootDirectory,
  writeDependencyStubs,
} from './native-layered-build.ts';
import {
  rentedGateStepDeadlineMilliseconds,
  stepOf,
} from './native-rented-gate-step.ts';
import {
  vendorLockedDependencies,
} from './native-scanner-snapshot.ts';
import {
  copySourceSnapshot,
} from './native-test-snapshot.ts';
import {
  ensureTestBase,
  pullCachyosLatest,
  type PulledCachyos,
} from '@monochromatic-dev/test-container-core/ts/native-test-base.ts';
import {
  testContainerfile,
} from './native-test-containerfile.ts';
import {
  repositorySettingsFileName,
} from './native-test-settings-file.ts';
import {
  NativeVerificationError,
  podmanBuildEnvironment,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import {
  wrapperCrates,
} from './native-wrapper-snapshot.ts';

/**
 The container bounds this gate runs under, read from the gate's own limit module and never from the machine's size.

 @returns the limits of the suite, of Clippy and of the build, which are the gate's measured ones

 @example
 ```ts
 const bounds = gateBoundsForThisRun();
 ```
 */
export function gateBoundsForThisRun(): ReturnType<typeof gateLimitsFrom> {
  return gateLimitsFrom({
    given: gateContainerLimits,
    givenFlags: [],
  },);
}

/**
 Pull the CachyOS image this machine's CPU runs, which is the base every stage of the gate starts from.

 @returns the image reference the pull used and the ID of the copy the machine holds

 @example
 ```ts
 const pulled = await pullTheBase();
 ```
 */
export async function pullTheBase(): Promise<PulledCachyos> {
  return await pullCachyosLatest();
}

/**
 Make sure the derived base image exists, building it only when the machine has not held one for these inputs.

 @param pulled - the CachyOS image the pull left on the machine

 @returns the derived base's content-addressed ID, which the test image's build starts from

 @example
 ```ts
 const base = await ensureTheBase({ pulled });
 ```
 */
export async function ensureTheBase({ pulled, }: { readonly pulled: PulledCachyos; },): Promise<string> {
  /**
   The bounds this run's containers carry, whose suite bound the base build is given as the gate gives it.
   */
  const bounds = gateBoundsForThisRun();
  await stepOf({
    name: 'base image',
    run: async function ensureBase(): Promise<number> {
      await ensureTestBase({
        limits: bounds.limits,
        source: pulled,
      },);
      return 0;
    },
  },);
  return (await ensureTestBase({
    limits: bounds.limits,
    source: pulled,
  },)).id;
}

/**
 The build context the test image is built from: the snapshot, the vendored sources and the Containerfile.

 The image has no network, so every registry source it compiles is vendored here, out of the machine's own Cargo cache,
 which the gate's script filled with `cargo fetch` before this run started.

 @param context - the empty folder the context is written into

 @param base - the content-addressed base image every stage starts from

 @param jobs - the compile jobs the build is given, which follows the gate's own CPU count

 @throws NativeVerificationError when a copy, a vendoring or the Containerfile write failed

 @example
 ```ts
 await writeTheBuildContext({ context, base, jobs: 4 });
 ```
 */
export async function writeTheBuildContext({
  context,
  base,
  jobs,
}: {
  readonly context: string;
  readonly base: string;
  readonly jobs: number;
},): Promise<void> {
  await copySourceSnapshot({ context, },);
  await writeDependencyStubs({
    treeRoot: context,
    crates: wrapperCrates,
  },);
  await vendorLockedDependencies({
    context,
    vendorName: `${imageRootDirectory}/vendor`,
    configName: `${imageRootDirectory}/.cargo`,
  },);
  await writeFile(
    join(
      context,
      'Containerfile',
    ),
    testContainerfile({
      base,
      jobs,
      settingsFile: await repositorySettingsFileName(),
    }),
  );
}

/**
 What one image build came to: the image it wrote, or the status its build ended with.
 */
export type BuiltImage = {
  /**
   Marks a build that wrote its image.
   */
  readonly kind: 'built';
  /**
   The image's content-addressed ID, which every check after the build runs from.
   */
  readonly image: string;
} | {
  /**
   Marks a build that ended nonzero, whose status the report already printed.
   */
  readonly kind: 'failed';
};

/**
 Build the test image and answer its content-addressed ID.

 @param base - the derived base's ID, which the build starts from

 @param context - the filled build context

 @param testImage - the reference this build writes

 @returns the image's ID, or that its build failed

 @throws NativeVerificationError when the build answered zero and the machine holds no such image

 @example
 ```ts
 const built = await buildTheTestImage({ base, context, testImage });
 ```
 */
export async function buildTheTestImage({
  base,
  context,
  testImage,
}: {
  readonly base: string;
  readonly context: string;
  readonly testImage: string;
},): Promise<BuiltImage> {
  /**
   The bounds this run's containers carry, whose build bound the image build is given.
   */
  const bounds = gateBoundsForThisRun();
  /**
   The build's report, whose last layers are the compile.
   */
  const compile = await stepOf({
    name: 'compile',
    run: async function buildTheImage(): Promise<number> {
      await writeTheBuildContext({
        context,
        base,
        jobs: parallelJobs(bounds.limits,),
      },);
      return (await runCommand({
        command: 'podman',
        args: [
          'build',
          '--network=none',
          '--http-proxy=false',
          '--pull=never',
          ...buildLimitArguments(bounds.buildLimits),
          '--tag',
          testImage,
          context,
        ],
        allowFailure: true,
        deadlineMilliseconds: rentedGateStepDeadlineMilliseconds,
        env: podmanBuildEnvironment(),
      },)).status ?? 1;
    },
  },);
  if (compile.status !== 0)
    return { kind: 'failed', };
  /**
   What `podman image inspect` printed about the image just built.
   */
  const inspected = await runCommand({
    command: 'podman',
    args: [
      'image',
      'inspect',
      testImage,
      '--format',
      '{{.Id}}',
    ],
    capture: true,
  },);
  /**
   The image's own ID, which every check after the build runs from.
   */
  const image = inspected.stdout
    .trim();
  if (image === '')
    throw new NativeVerificationError(`the build of ${testImage} finished but the machine holds no such image`);
  return {
    kind: 'built',
    image,
  };
}

/**
 The bounds both gate containers share: removed on exit, no network, no AppArmor confinement, and the statement that
 they allow the two mount-number calls the crate's sweep needs.

 `--security-opt apparmor=unconfined` is here because the engine confines a container with the profile it installs when
 it runs as root, and that profile refuses every `mount` with `EACCES`; the controls of this crate make mounts inside
 user and mount namespaces of their own, so every one of them would be refused. Measured on a rented machine on
 2026-12-01: the same container answers `apparmor=containers-default-0.70.0 (enforce)` and refuses, then answers
 `apparmor=unconfined` and mounts, with `memory.max`, `cpu.max` and `pids.max` read back unchanged from inside it. A
 rootless engine installs no profile at all, so this is the state the gate's container has on this workstation.

 @param syscallProfile - the profile this run's containers carry, as the gate's own module derived it

 @returns each container's complete `podman run` bounds

 @example
 ```ts
 const bounds = containerBoundsOf({ syscallProfile });
 ```
 */
export function containerBoundsOf({
  includeDiskWeight = true,
  syscallProfile,
}: {
  readonly includeDiskWeight?: boolean;
  readonly syscallProfile: GateSyscallProfile;
},): {
  readonly suite: readonly string[];
  readonly clippy: readonly string[];
} {
  /**
   The bounds this run's containers carry, which are the gate's measured ones.
   */
  const bounds = gateBoundsForThisRun();
  /**
   The complete arguments of both containers before a machine without a disk-weight file drops that bound.
   */
  const complete = gateContainerBounds({
    shared: [
      '--rm',
      '--init',
      '--network=none',
      // The engine's own container profile refuses every mount with `EACCES` when the engine is rootful, and every one
      // of the crate's namespace controls mounts something; a rootless engine loads no profile, so this states the
      // confinement the gate's container already has on this workstation. See this module's doc for what was measured.
      '--security-opt',
      'apparmor=unconfined',
      ...syscallProfile.arguments,
    ],
    limits: bounds.limits,
    clippyLimits: bounds.clippyLimits,
  },);
  if (includeDiskWeight)
    return complete;
  /**
   The disk-weight arguments this kernel cannot set, derived from the shared list so a change there moves this too.
   */
  const weights: ReadonlySet<string> = new Set(diskWeightArguments(),);
  return {
    suite: complete.suite
      .filter(function notDiskWeight(argument: string,): boolean {
        return !weights.has(argument,);
      },),
    clippy: complete.clippy
      .filter(function notDiskWeight(argument: string,): boolean {
        return !weights.has(argument,);
      },),
  };
}
