/**
 Which images Beam's virtual machines cannot make.

 The create throws this answer and the backend declares it, so the virtual
 provider leaves Beam out of exactly the requests a create here would refuse.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';

/**
 Says why Beam's virtual machines cannot make an image.

 @param image - image the caller named, or empty text for none

 @returns the refusal, or empty text when a Beam machine can boot the image

 @example
 ```ts
 beamImageRefusal({ image: 'cachyos-plain' }); // "Beam's virtual machines need Debian or Ubuntu ..."
 ```
 */
export function beamImageRefusal({ image, }: { readonly image: string; },): string {
  if ((image !== CACHYOS_IMAGE_NAME) && (image !== PLAIN_CACHYOS_IMAGE_NAME))
    return '';
  return `Beam's virtual machines need Debian or Ubuntu as their root, so the ${image} image cannot boot on the beam backend: for CachyOS at Beam use --backend beam-container create --image ${PLAIN_CACHYOS_IMAGE_NAME}, which makes a container`;
}
