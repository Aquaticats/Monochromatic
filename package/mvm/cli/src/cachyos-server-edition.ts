/**
 The plain CachyOS Server Edition image `cachyos-plain` boots: the release's
 `.qcow2` for the x86-64 level this computer's processor runs.

 The level comes from the glibc loader's report, the method the repository's
 container base image resolver uses (`package/test-harness/core-matrix/src/cachyos-image.ts`).
 The image facts come from CachyOS/Server-Edition's own build files:
 `mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg` creates user `cachyos`
 with shell `/bin/bash` on cloud-init's arch distro, `mkosi.profiles/cloud/mkosi.conf`
 installs `cloud-init` and `qemu-guest-agent`, and
 `mkosi.extra/usr/lib/systemd/system-preset/80-cachyos-server.preset` enables
 both services on systemd. The image carries no SELinux policy.

 @module
 */

import {
  type CachyosLevel,
  detectCachyosLevel,
  LoaderUnavailableError,
  readLoaderOutput,
} from '@monochromatic-dev/container-limit-core/ts/cachyos-level.ts';
import type { LinuxImageSpec, } from './registry.ts';

/**
 The loader-unavailable error the shared CPU level detector throws, exposed so
 callers and built-artifact tests catch the same class without a second copy.

 @internal
 */
export { LoaderUnavailableError, } from '@monochromatic-dev/container-limit-core/ts/cachyos-level.ts';

//region Constants

/**
 Registry name of the plain CachyOS Server Edition image.
 */
export const CACHYOS_PLAIN_IMAGE_NAME = 'cachyos-plain';

/**
 Base address of the release assets every CachyOS Server Edition image and its
 checksum list share; the release tag changes under these same file names.
 */
const CACHYOS_SERVER_EDITION_RELEASE_URL = 'https://github.com/CachyOS/Server-Edition/releases/latest/download';

/**
 Release file name of CachyOS Server Edition's `.qcow2` for one x86-64 level.
 */
const CACHYOS_SERVER_EDITION_FILE_NAME_BY_LEVEL: Readonly<Record<CachyosLevel, string>> = {
  v4: 'cachyos-server-x86-64-v4.qcow2',
  v3: 'cachyos-server-x86-64-v3.qcow2',
  plain: 'cachyos-server-x86-64.qcow2',
};

/**
 Template name of one level's image; the level stays in the name so a template
 baked on one computer is never reused for another processor level.
 */
const CACHYOS_SERVER_EDITION_TEMPLATE_NAME_BY_LEVEL: Readonly<Record<CachyosLevel, string>> = {
  v4: 'template-cachyos-plain-v4.qcow2',
  v3: 'template-cachyos-plain-v3.qcow2',
  plain: 'template-cachyos-plain.qcow2',
};

//endregion Constants

//region Errors

/**
 The host architecture has no CachyOS Server Edition image.

 CachyOS publishes Server Edition images for x86-64 only.
 */
export class CachyosServerEditionUnsupportedHostError extends Error {
  /**
   Architecture of the host that has no CachyOS Server Edition image.
   */
  readonly #arch: string;

  /**
   @param arch - `process.arch` value of the host
   */
  constructor({ arch, }: { readonly arch: string; },) {
    super(
      `mvm can make a CachyOS Server Edition guest only on an x86-64 computer: CachyOS publishes Server Edition images for x86-64 only, and this computer's architecture is "${arch}".`,
    );
    this.name = 'CachyosServerEditionUnsupportedHostError';
    this.#arch = arch;
  }

  /**
   Architecture of the host that has no image.

   @returns the architecture given at construction
   */
  get arch(): string {
    return this.#arch;
  }
}

//endregion Errors

//region Image specifications

/**
 Build one level's fixed Linux image specification.

 @param level - x86-64 microarchitecture level the image is built for

 @returns the registry image specification for that level
 */
function cachyosPlainImageOf(level: CachyosLevel,): LinuxImageSpec {
  /**
   File name of this level's image under the release assets folder.
   */
  const fileName = CACHYOS_SERVER_EDITION_FILE_NAME_BY_LEVEL[level];
  return {
    defaultUser: 'cachyos',
    fileName,
    integrity: 'cachyos-sha256sums',
    initSystem: 'systemd',
    osFamily: 'linux',
    shell: '/bin/bash',
    templateFileName: CACHYOS_SERVER_EDITION_TEMPLATE_NAME_BY_LEVEL[level],
    url: `${CACHYOS_SERVER_EDITION_RELEASE_URL}/${fileName}`,
  };
}

/**
 The plain CachyOS Server Edition image for every x86-64 level, kept out of
 {@link IMAGES} so a future dev-tools image and renewal can choose levels on
 their own terms.

 @example
 ```ts
 const v4 = CACHYOS_PLAIN_IMAGES.v4;
 v4.fileName; // => 'cachyos-server-x86-64-v4.qcow2'
 ```
 */
export const CACHYOS_PLAIN_IMAGES: Readonly<Record<CachyosLevel, LinuxImageSpec>> = {
  plain: cachyosPlainImageOf('plain',),
  v3: cachyosPlainImageOf('v3',),
  v4: cachyosPlainImageOf('v4',),
};

/**
 The image a host runs and the reason its level was chosen.

 @example
 ```ts
 const choice = await cachyosPlainImageForHost();
 choice.spec.fileName; // => the qcow2 for this computer's level
 ```
 */
export type CachyosPlainImageChoice = {
  /**
   Chosen x86-64 microarchitecture level.
   */
  readonly level: CachyosLevel;
  /**
   Why that level was chosen.
   */
  readonly reason: string;
  /**
   Image specification for that level.
   */
  readonly spec: LinuxImageSpec;
};

//endregion Image specifications

//region Choosing this computer's image

/**
 Runs the loader reader and turns its one expected failure into data.

 @param readLoader - Loader report reader

 @returns the report text, or the reason no report exists in `missing`

 @throws Error any failure other than {@link LoaderUnavailableError}
 */
async function readLoaderReport({
  readLoader,
}: {
  readonly readLoader: () => Promise<string>;
},): Promise<{
  readonly missing: string;
  readonly output: string;
}> {
  try {
    return {
      missing: '',
      output: await readLoader(),
    };
  }
  catch (error) {
    if (!(error instanceof LoaderUnavailableError))
      throw error;
    return {
      missing: error.message,
      output: '',
    };
  }
}

/**
 Picks the plain CachyOS Server Edition image for this computer's processor.

 The level is the highest one the glibc loader reports as `(supported, searched)`,
 falling back to the baseline image when no loader ran or reported no level.

 @param arch - Host architecture in `process.arch` spelling; defaults to this process's

 @param readLoader - Loader report reader; defaults to the glibc loader probe

 @returns the chosen level, why, and the image specification

 @throws CachyosServerEditionUnsupportedHostError on a host that is not x86-64

 @example
 ```ts
 const choice = await cachyosPlainImageForHost({ readLoader: async () => report });
 choice.level; // 'v4', 'v3' or 'plain'
 ```
 */
export async function cachyosPlainImageForHost({
  arch = process.arch,
  readLoader = readLoaderOutput,
}: {
  readonly arch?: string;
  readonly readLoader?: () => Promise<string>;
} = {},): Promise<CachyosPlainImageChoice> {
  if (arch !== 'x64')
    throw new CachyosServerEditionUnsupportedHostError({ arch, },);

  /**
   Loader report and the reason it is missing, absent when no loader ran.
   */
  const {
    missing,
    output,
  } = await readLoaderReport({ readLoader, },);
  if (missing !== '') {
    return {
      level: 'plain',
      reason: `no glibc loader ran, so the CPU level is unknown (${missing})`,
      spec: CACHYOS_PLAIN_IMAGES.plain,
    };
  }

  /**
   Highest supported level and why the loader report chose it.
   */
  const {
    level,
    reason,
  } = detectCachyosLevel(output,);
  return {
    level,
    reason,
    spec: CACHYOS_PLAIN_IMAGES[level],
  };
}

//endregion Choosing this computer's image
