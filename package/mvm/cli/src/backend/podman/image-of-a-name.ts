/**
 Turning mvm's own image names into what Podman can pull or run.

 `ubuntu`, `ubuntu-plain`, `cachyos` and `cachyos-plain` name images of mvm's registry on every backend. Podman reads
 any word as an image reference, so it looked for `ubuntu-plain` in a registry and refused the create; the same holds
 for `cachyos-plain`, which becomes the CachyOS image for the x86-64 level this host's processor runs, and for
 `cachyos`, which chooses the CachyOS dev-tools image.

 @module
 */

import {
  resolveBaseImage,
} from '@monochromatic-dev/cachyos-image-core/ts';

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
import { DEFAULT_IMAGE, } from '../../registry.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import { ensureDefaultPodmanImage, } from './default-image.ts';
import type { PodmanCachyosImageOptions, } from './dev-tools-image.ts';

/**
 Says which image a container is made from.

 @param image - image the caller named, or an empty text for none

 @param arch - host architecture in `process.arch` spelling, or the running process's when absent

 @param l - logger the CachyOS choice logs to, or the shared logger when absent

 @param readLoader - loader report reader, or the glibc loader when absent

 @returns the Ubuntu dev-tools image for no name and for mvm's default name, the CachyOS dev-tools image for
 `cachyos`, the plain Ubuntu image for its name, the CachyOS image for this host's x86-64 level for the plain CachyOS
 name, and any other name unchanged, because it is a reference Podman understands

 @throws Error when the lock cannot be read, or {@link NoAlpineVariantError} on a host that is not x86-64 when
 `cachyos-plain` is named

 @example
 ```ts
 const image = await podmanImageNamed({ image: 'ubuntu-plain', }); // docker.io/library/ubuntu:24.04
 ```
 */
export async function podmanImageNamed({
  arch,
  image,
  l,
  readLoader,
}: {
  readonly image: string;
} & PodmanCachyosImageOptions,): Promise<string> {
  if ((image === '') || (image === DEFAULT_IMAGE))
    return await ensureDefaultPodmanImage({ system: 'ubuntu', },);
  if (image === CACHYOS_IMAGE_NAME)
    return await ensureDefaultPodmanImage({
      ...(arch === undefined ? {} : { arch, }),
      ...(l === undefined ? {} : { l, }),
      ...(readLoader === undefined ? {} : { readLoader, }),
      system: 'cachyos',
    },);
  if (image === PLAIN_UBUNTU_IMAGE_NAME)
    return PODMAN_BASE_IMAGE;
  if (image === PLAIN_CACHYOS_IMAGE_NAME)
    return (await resolveBaseImage({
      ...(arch === undefined ? {} : { arch, }),
      ...(l === undefined ? {} : { l, }),
      ...(readLoader === undefined ? {} : { readLoader, }),
      alpineVariant: false,
      imageName: PLAIN_CACHYOS_IMAGE_NAME,
    },)).image;
  return image;
}
