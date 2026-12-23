/**
 Telling a create refusal that names the stored dev-tools image apart from a
 capacity, quota or name refusal, so a create can fall back to the plain Ubuntu
 family instead of failing because of a stored image.

 @module
 */

import type { GcloudAnswer, } from './runner.ts';

//region Classification

/**
 Whether a failed create refused the stored image it was asked to boot.

 Only called when the create booted a stored image, so any answer naming the
 image, an image path or the image field falls back to the plain family. A
 timeout, a capacity refusal, a quota refusal and a name conflict are not image
 refusals.

 @param answer - what the failed create answered

 @param imageName - name of the stored image the create booted

 @returns whether the refusal names the image or an image resource

 @example
 ```ts
 isStoredImageRefusal({ answer, imageName: 'mvm-devtools-20261223t120000z-0123456789ab' }); // true for a not-found answer
 ```
 */
export function isStoredImageRefusal({
  answer,
  imageName,
}: {
  readonly answer: GcloudAnswer;
  readonly imageName: string;
},): boolean {
  if (answer.timedOut)
    return false;
  if ((answer.status !== undefined) && (answer.status === 0))
    return false;
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  if (text.includes(imageName.toLowerCase(),))
    return true;
  if (text.includes('/images/',))
    return true;
  if (text.includes('sourceimage',))
    return true;
  return text.includes('image not found',)
    || text.includes('image resource',)
    || text.includes('invalid image',);
}

//endregion Classification
