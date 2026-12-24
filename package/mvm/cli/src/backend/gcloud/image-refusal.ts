/**
 Which images Google Cloud's virtual machines cannot make.

 The create throws this answer and the backend declares it, so the virtual
 provider leaves Google Cloud out of exactly the requests a create here would
 refuse. When an image becomes makable here, take it out of the set below and
 both follow.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';

/**
 Images with a name of mvm's own that Google Cloud cannot make yet.
 */
const IMAGES_NOT_MADE_YET: ReadonlySet<string> = new Set([CACHYOS_IMAGE_NAME,],);

/**
 Says why Google Cloud's virtual machines cannot make an image.

 @param image - image the caller named, or empty text for none

 @returns the refusal, or empty text when Google Cloud can make the image

 @example
 ```ts
 gcloudImageRefusal({ image: 'cachyos-plain' }); // ''
 ```
 */
export function gcloudImageRefusal({ image, }: { readonly image: string; },): string {
  if (!IMAGES_NOT_MADE_YET.has(image,))
    return '';
  return `image "${image}" is not available on Google Cloud yet: the dev-tools CachyOS image is not built there; ask for the plain CachyOS Server Edition machine with --image ${PLAIN_CACHYOS_IMAGE_NAME}`;
}
