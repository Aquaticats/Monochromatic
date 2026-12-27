// The podman arguments, render choice, and default cache every guard inspection shares.
// What: one bounded container argv for a disposable package copy, with the crate path-dependency mounts the copy needs
// and the hardware or CPU Vulkan driver the machine can offer.
// Why: the guard scripts copied this argv into eleven files, so every missing path-dependency mount and every
// `/dev/dri` argument had to be mended in each of them; a guard inspection on a machine without a graphics card can
// build the `cpu-vulkan-for-tests` feature and render on Mesa's CPU driver instead.
import { existsSync } from 'node:fs';
import {
  cp,
  mkdir,
  realpath,
  stat
} from 'node:fs/promises';
import {
  join,
  resolve,
  sep
} from 'node:path';
import { pathDependencyVolumeArguments } from '../../../container-limit/core/src/crate-path-dependency-mounts.ts';
import { pathExists } from './async-file-system.ts';
import type { BoundedContainerLimits } from './run-bounded.ts';
import { gpuArguments } from './gpu-arguments.ts';

/**
 The Vulkan driver file Mesa's CPU rasterizer installs in the container image.
 */
const CPU_VULKAN_DRIVER = 'VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json';

/**
 The cache folder the default cache uses under the package's `target` folder.
 */
const DEFAULT_CACHE_FOLDER = 'guard-inspection-cache';

/**
 Which driver a guard inspection renders through.
 A script without a window test renders through none.
 */
export type GuardRenderMode = 'hardware' | 'cpu-vulkan-for-tests' | 'none';

/**
 Whether this host has the graphics card device node the hardware Vulkan driver needs.

 @returns whether the device folder exists

 @internal
 */
export function hostHasGraphicsCard(): boolean {
  return existsSync('/dev/dri',);
}

/**
 Choose the driver arguments and cargo feature a guard inspection uses.

 @param hasGraphicsCard - whether the host has `/dev/dri`

 @param needsGraphics - whether any selected test opens a window or a GPU device

 @returns hardware GPU, the CPU Vulkan test feature, or no driver at all

 @internal
 */
export function guardRenderModeOf({
  hasGraphicsCard,
  needsGraphics
}: {
  readonly hasGraphicsCard: boolean;
  readonly needsGraphics: boolean;
}): GuardRenderMode {
  if (!needsGraphics) return 'none';
  return hasGraphicsCard ? 'hardware' : 'cpu-vulkan-for-tests';
}

/**
 The podman arguments that expose the render driver the chosen mode names.

 @param mode - chosen render mode

 @returns podman arguments for the hardware device, Mesa's CPU driver file, or neither

 @internal
 */
export function guardRenderArguments(mode: GuardRenderMode): readonly string[] {
  if (mode === 'hardware') return gpuArguments;
  if (mode === 'cpu-vulkan-for-tests') return ['--env', CPU_VULKAN_DRIVER,];
  return [];
}

/**
 The cargo feature arguments that let the test build accept Mesa's CPU Vulkan adapter.

 @param mode - chosen render mode

 @returns `--features cpu-vulkan-for-tests` only in the CPU mode

 @internal
 */
export function guardFeatureArguments(mode: GuardRenderMode): readonly string[] {
  return mode === 'cpu-vulkan-for-tests' ? ['--features', 'cpu-vulkan-for-tests',] : [];
}

/**
 One output line naming which driver a guard inspection run uses.

 @param mode - chosen render mode

 @returns a line for standard output

 @internal
 */
export function guardRenderModeLine(mode: GuardRenderMode): string {
  if (mode === 'hardware') return 'GUARD_RENDER_MODE=hardware (/dev/dri, Radeon Vulkan driver)';
  if (mode === 'cpu-vulkan-for-tests') {
    return 'GUARD_RENDER_MODE=cpu-vulkan-for-tests (Mesa CPU Vulkan, no /dev/dri)';
  }
  return 'GUARD_RENDER_MODE=none (no window test)';
}

/**
 Everything one guard-inspection container argv is built from.

 - source - host folder of the disposable package copy, mounted at `/work`
 
 - cache - host Cargo target cache, mounted at `/work/target`

 - cargoHome - host Cargo home or the shared volume name, mounted at `/cargo`

 - packageFolder - host package folder whose Cargo.toml names path dependencies

 - repositoryRoot - repository root the path dependencies resolve against

 - containerLimits - bound and environment arguments from the container bound

 - renderMode - driver choice the container receives

 - command - command and arguments inside the container

 - image - container image the copy builds in

 - slintDebugInfo - whether to set SLINT_EMIT_DEBUG_INFO
 */
export type GuardPodmanRun = {
  readonly source: string;
  readonly cache: string;
  readonly cargoHome: string;
  readonly packageFolder: string;
  readonly repositoryRoot?: string;
  readonly containerLimits: BoundedContainerLimits;
  readonly renderMode: GuardRenderMode;
  readonly command: readonly string[];
  readonly image?: string;
  readonly slintDebugInfo?: boolean;
};

/**
 Build the podman argv of one guard-inspection run.

 @param options - copy, caches, package and repository folders, bound, render mode, and command

 @returns podman arguments ready for `spawnProcess({ program: 'podman', args })`

 @internal
 */
export function guardPodmanArguments({
  source,
  cache,
  cargoHome,
  packageFolder,
  repositoryRoot = resolve(packageFolder, '../../..',),
  containerLimits,
  renderMode,
  command,
  image = 'localhost/monochromatic/ide',
  slintDebugInfo = renderMode !== 'none'
}: GuardPodmanRun): string[] {
  return [
    'run',
    '--rm',
    '--network=none',
    ...containerLimits.limitArguments,
    '--security-opt',
    'label=disable',
    '--volume',
    `${source}:/work`,
    '--volume',
    `${cache}:/work/target`,
    '--volume',
    `${cargoHome}:/cargo`,
    ...pathDependencyVolumeArguments({
      crateFolder: packageFolder,
      containerCrateFolder: '/work',
      repositoryRoot,
      mounts: [{
        hostFolder: 'package/ide/app',
        containerFolder: '/work'
      },],
    },),
    '--workdir',
    '/work',
    ...containerLimits.environmentArguments,
    ...(slintDebugInfo ? ['--env', 'SLINT_EMIT_DEBUG_INFO=1',] : []),
    ...guardRenderArguments(renderMode),
    '--env',
    'HELIX_RUNTIME=/work/target/debug/runtime',
    image,
    ...command,
  ];
}

/**
 Resolve the guard Cargo target cache, making the default one under the package's build folder when the caller gives none.

 An explicit cache must still be a disposable folder below the private agent scratch root. The default
 `target/guard-inspection-cache` is seeded with the package's prepared `debug/runtime` folder and `crate-licenses.json`,
 which the build script embeds.

 @param value - `usage_cache` value, or nothing for the default

 @param privateRoot - private agent scratch root explicit caches have to sit below

 @param packageFolder - host package folder holding `target`

 @returns resolved cache folder path

 @throws when an explicit cache is not a disposable folder below the scratch root, or the default lacks the prepared artifacts

 @internal
 */
export async function resolveGuardCache({
  value,
  privateRoot,
  packageFolder
}: {
  readonly value: string | undefined;
  readonly privateRoot: string;
  readonly packageFolder: string;
}): Promise<string> {
  if ((value !== undefined) && (value !== '')) {
    const cache = await realpath(value,);
    if ((!cache.startsWith((await realpath(privateRoot,)) + sep))
      || (!(await stat(cache,)).isDirectory())) {
      throw new Error(`Target cache must be a disposable directory below ${privateRoot}`);
    }
    return cache;
  }
  const target = join(packageFolder, 'target',);
  const cache = join(target, DEFAULT_CACHE_FOLDER,);
  const runtimeSource = join(target, 'debug', 'runtime',);
  const licensesSource = join(target, 'crate-licenses.json',);
  if (!(await pathExists(runtimeSource,)) || !(await pathExists(licensesSource,))) {
    throw new Error(
      `The default guard cache needs ${runtimeSource} and ${licensesSource}; build //package/ide/app:runtime and //package/ide/app:notices first, or pass a cache that holds debug/runtime and crate-licenses.json`,
    );
  }
  await mkdir(join(cache, 'debug',), { recursive: true },);
  if (!(await pathExists(join(cache, 'debug', 'runtime',)))) {
    await cp(runtimeSource, join(cache, 'debug', 'runtime',), { recursive: true },);
  }
  const licenses = join(cache, 'crate-licenses.json',);
  if (!(await pathExists(licenses,))) await cp(licensesSource, licenses,);
  return await realpath(cache,);
}
