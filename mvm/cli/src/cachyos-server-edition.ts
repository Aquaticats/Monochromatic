/**
 The CachyOS Server Edition images: `cachyos-plain` boots the release's `.qcow2`
 for the x86-64 level this computer's processor runs, and `cachyos` bakes the
 repository's dev tools into a template of that same image.

 The level comes from the repository's CachyOS base image choice
 (`package/cachyos-image/core/src/cachyos-image.ts`), the same one container
 builds use. The image facts come from CachyOS/Server-Edition's own build files:
 `mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg` creates user `cachyos`
 with shell `/bin/bash` on cloud-init's arch distro, `mkosi.profiles/cloud/mkosi.conf`
 installs `cloud-init` and `qemu-guest-agent`, and
 `mkosi.extra/usr/lib/systemd/system-preset/80-cachyos-server.preset` enables
 both services on systemd. The image carries no SELinux policy.

 @module
 */

import {
  type BaseImageKind,
  type CachyosLevel,
  LoaderUnavailableError,
  readLoaderOutput,
  resolveBaseImage,
} from '@monochromatic-dev/cachyos-image-core/ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from './plain-cachyos-image-name.ts';
import type { LinuxImageSpec, } from './registry.ts';

/**
 The loader-unavailable error the shared CPU level detector throws, exposed so
 callers and built-artifact tests catch the same class without a second copy.

 @internal
 */
export { LoaderUnavailableError, } from '@monochromatic-dev/cachyos-image-core/ts';

//region Constants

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
    pacmanKeyringMadeBy: 'boot-service',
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
 Build one level's CachyOS dev-tools image specification: the same release
 qcow2 and template name as its plain sibling, with the repository's dev tools
 baked into a dated template whose name carries the recipe digest.

 @param level - x86-64 microarchitecture level the image is built for

 @returns the registry image specification for that level
 */
function cachyosDevToolsImageOf(level: CachyosLevel,): LinuxImageSpec {
  return {
    ...cachyosPlainImageOf(level,),
    devTools: true,
    devToolsSystem: 'cachyos',
  };
}

/**
 The CachyOS dev-tools image for every x86-64 level. Its template name shares
 the plain image's stem, so a dated dev-tools template carries the recipe
 digest after its bake stamp while a plain template carries none.

 @example
 ```ts
 const v4 = CACHYOS_DEV_TOOLS_IMAGES.v4;
 v4.devTools; // => true
 ```
 */
export const CACHYOS_DEV_TOOLS_IMAGES: Readonly<Record<CachyosLevel, LinuxImageSpec>> = {
  plain: cachyosDevToolsImageOf('plain',),
  v3: cachyosDevToolsImageOf('v3',),
  v4: cachyosDevToolsImageOf('v4',),
};

/**
 The image a host runs and the reason its level was chosen.

 @example
 ```ts
 const choice = await cachyosPlainImageForHost();
 choice.spec.fileName; // => the qcow2 for this computer's level
 ```
 */
export type CachyosImageChoice = {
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
 Turns the shared CachyOS base image kind into the x86-64 level this image
 registry keys on.

 @param kind - Base image kind chosen by the shared resolver

 @returns the x86-64 level whose release image that kind names
 */
function cachyosLevelOfKind(kind: BaseImageKind,): CachyosLevel {
  if (kind === 'cachyos-v4') return 'v4';
  if (kind === 'cachyos-v3') return 'v3';
  if (kind === 'cachyos') return 'plain';
  throw new Error(`"${PLAIN_CACHYOS_IMAGE_NAME}" has no CachyOS Server Edition image for base image kind "${kind}"`,);
}

/**
 Picks one set of CachyOS Server Edition images for this computer's processor.

 The level is the one the repository's CachyOS base image resolver chooses, falling
 back to the baseline image when no loader ran or reported no level.

 @param arch - Host architecture in `process.arch` spelling; defaults to this process's

 @param images - Image specifications keyed by x86-64 level

 @param readLoader - Loader report reader; defaults to the glibc loader probe

 @returns the chosen level, why, and the image specification

 @throws CachyosServerEditionUnsupportedHostError on a host that is not x86-64
 */
async function cachyosImageChoiceForHost({
  arch = process.arch,
  images,
  readLoader = readLoaderOutput,
}: {
  readonly arch?: string;
  readonly images: Readonly<Record<CachyosLevel, LinuxImageSpec>>;
  readonly readLoader?: () => Promise<string>;
},): Promise<CachyosImageChoice> {
  if (arch !== 'x64')
    throw new CachyosServerEditionUnsupportedHostError({ arch, },);
  /**
   Base image choice the repository's CachyOS resolver makes for this host.
   */
  const resolution = await resolveBaseImage({
    alpineVariant: false,
    arch,
    imageName: PLAIN_CACHYOS_IMAGE_NAME,
    readLoader,
  },);
  /**
   x86-64 level named by the resolved CachyOS base image.
   */
  const level = cachyosLevelOfKind(resolution.kind,);
  return {
    level,
    reason: resolution.reason,
    spec: images[level],
  };
}

/**
 Picks the plain CachyOS Server Edition image for this computer's processor.

 The level is the one the repository's CachyOS base image resolver chooses, falling
 back to the baseline image when no loader ran or reported no level.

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
} = {},): Promise<CachyosImageChoice> {
  return await cachyosImageChoiceForHost({
    arch,
    images: CACHYOS_PLAIN_IMAGES,
    readLoader,
  },);
}

/**
 Picks the CachyOS dev-tools image for this computer's processor.

 @param arch - Host architecture in `process.arch` spelling; defaults to this process's

 @param readLoader - Loader report reader; defaults to the glibc loader probe

 @returns the chosen level, why, and the image specification

 @throws CachyosServerEditionUnsupportedHostError on a host that is not x86-64

 @example
 ```ts
 const choice = await cachyosDevToolsImageForHost({ readLoader: async () => report });
 choice.spec.devTools; // => true
 ```
 */
export async function cachyosDevToolsImageForHost({
  arch = process.arch,
  readLoader = readLoaderOutput,
}: {
  readonly arch?: string;
  readonly readLoader?: () => Promise<string>;
} = {},): Promise<CachyosImageChoice> {
  return await cachyosImageChoiceForHost({
    arch,
    images: CACHYOS_DEV_TOOLS_IMAGES,
    readLoader,
  },);
}

//endregion Choosing this computer's image
