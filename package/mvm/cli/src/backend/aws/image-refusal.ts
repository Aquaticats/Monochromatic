/**
 The one sentence the AWS backend refuses an image with.

 @module
 */

/**
 Says why the AWS backend cannot boot a named image: it boots Ubuntu 26.04 only
 so far.

 @param image - image the caller named

 @returns the reason, or empty text when AWS boots it

 @example
 ```ts
 awsImageRefusal({ image: 'ubuntu' }); // ''
 ```
 */
export function awsImageRefusal({ image, }: { readonly image: string; },): string {
  return (image === '')
    || (image === 'ubuntu')
    || (image === 'default')
    ? ''
    : `the aws backend boots Ubuntu 26.04 only so far: leave out --image, which named "${image}"`;
}
