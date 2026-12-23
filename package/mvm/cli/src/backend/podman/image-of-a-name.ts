/**
 Turning mvm's own image names into what Podman can pull or run.

 `ubuntu`, `ubuntu-plain` and `cachyos-plain` name images of mvm's registry on every backend. Podman reads any word
 as an image reference, so it looked for `ubuntu-plain` in a registry and refused the create; the same holds for
 `cachyos-plain`, which becomes the CachyOS image for the x86-64 level this host's processor runs.

 @module
 */

import {
  resolveBaseImage,
  type ResolveBaseImageOptions,
} from '@monochromatic-dev/cachyos-image-core/ts';

import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
import { DEFAULT_IMAGE, } from '../../registry.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import { ensureDefaultPodmanImage, } from './default-image.ts';

/**
 Host inputs a caller may inject into the CachyOS image choice, for tests.
 */
export type PodmanCachyosImageOptions = Pick<ResolveBaseImageOptions, 'arch' | 'l' | 'readLoader'>;

/**
 Says which image a container is made from.

 @param image - image the caller named, or an empty text for none

 @param arch - host architecture in `process.arch` spelling, or the running process's when absent

 @param l - logger the CachyOS choice logs to, or the shared logger when absent

 @param readLoader - loader report reader, or the glibc loader when absent

 @returns the dev-tools image for no name and for mvm's default name, the plain Ubuntu image for its name, the
 CachyOS image for this host's x86-64 level for the plain CachyOS name, and any other name unchanged, because it is
 a reference Podman understands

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
    return await ensureDefaultPodmanImage();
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
