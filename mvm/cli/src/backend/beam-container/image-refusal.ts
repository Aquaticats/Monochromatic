/**
 Which images a Beam container sandbox cannot be made from.

 The create throws this answer and the backend declares it, so the virtual
 provider leaves the sandbox out of exactly the requests a create here would
 refuse.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';

/**
 Says why a Beam container sandbox cannot be made from an image.

 @param image - image the caller named, or empty text for none

 @returns the refusal, or empty text for no image, `default` or `cachyos-plain`

 @example
 ```ts
 beamContainerImageRefusal({ image: 'cachyos-plain' }); // ''
 ```
 */
export function beamContainerImageRefusal({ image, }: { readonly image: string; },): string {
  if (image === CACHYOS_IMAGE_NAME) {
    return `the ${image} image with the dev tools is not made at Beam: use --image ${PLAIN_CACHYOS_IMAGE_NAME} here, or --backend podman --image ${image}`;
  }
  if ((image === '')
    || (image === 'default')
    || (image === PLAIN_CACHYOS_IMAGE_NAME))
    return '';
  return `Beam's container CLI takes no image reference, so the ${image} image cannot be chosen there; use --image ${PLAIN_CACHYOS_IMAGE_NAME}, omit the image, or run the job on Podman or Cloud Run`;
}
