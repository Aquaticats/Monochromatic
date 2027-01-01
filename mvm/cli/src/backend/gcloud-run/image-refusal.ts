/**
 Which images a Google Cloud Run job cannot run.

 The backend declares this for the virtual provider. A job takes any container
 image reference, but mvm's own CachyOS names are not references, and no code
 here turns them into one.

 @module
 */

import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';

/**
 Says why a Cloud Run job cannot run an image.

 @param image - image the caller named, or empty text for none

 @returns the reason, or empty text for any other word, which is passed to Cloud Run as an image reference

 @example
 ```ts
 gcloudRunImageRefusal({ image: 'alpine' }); // ''
 ```
 */
export function gcloudRunImageRefusal({ image, }: { readonly image: string; },): string {
  if ((image !== CACHYOS_IMAGE_NAME) && (image !== PLAIN_CACHYOS_IMAGE_NAME))
    return '';
  return `Cloud Run runs a container image reference, and mvm has none there for its ${image} image`;
}
