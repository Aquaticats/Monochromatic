/**
 Turning mvm's own image names into what Podman can pull or run.

 `ubuntu` and `ubuntu-plain` name images of mvm's registry on every backend. Podman reads any word as an image
 reference, so it looked for `ubuntu-plain` in a registry and refused the create.

 @module
 */

import { PLAIN_UBUNTU_IMAGE_NAME, } from '../../dev-tools-image.ts';
import { DEFAULT_IMAGE, } from '../../registry.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import { ensureDefaultPodmanImage, } from './default-image.ts';

/**
 Says which image a container is made from.

 @param image - image the caller named, or an empty text for none

 @returns the dev-tools image for no name and for mvm's default name, the plain Ubuntu image for its name, and any other
 name unchanged, because it is a reference Podman understands

 @throws Error when the lock cannot be read

 @example
 ```ts
 const image = await podmanImageNamed('ubuntu-plain',); // docker.io/library/ubuntu:24.04
 ```
 */
export async function podmanImageNamed(image: string,): Promise<string> {
  if ((image === '') || (image === DEFAULT_IMAGE))
    return await ensureDefaultPodmanImage();
  if (image === PLAIN_UBUNTU_IMAGE_NAME)
    return PODMAN_BASE_IMAGE;
  return image;
}
