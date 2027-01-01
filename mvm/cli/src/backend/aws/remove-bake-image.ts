/**
 Removing the image a cut-off or failed bake left, by what the bake learned of
 it, or by its id or name when the bake ended before Amazon named its id.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { AwsCreatedImage, } from './create-stored-image.ts';
import {
  deleteAwsStoredImage,
  listAwsStoredImages,
} from './stored-image-store.ts';

/**
 Removes one image this bake made, looking its snapshot ids up when it knows
 only its id or name.

 @param image - what was created, or absent when no id was learned

 @param imageId - Amazon id learned, when any

 @param imageName - name the image carries

 @param region - region the image stands in

 @param rl - logger

 @example
 ```ts
 await removeBakeImage({ imageName: 'mvm-devtools-20261223t120000z-0123456789ab', region: 'us-east-1', rl });
 ```
 */
export async function removeBakeImage({
  image,
  imageId,
  imageName,
  region,
  rl,
}: {
  readonly image?: AwsCreatedImage;
  readonly imageId?: string;
  readonly imageName: string;
  readonly region: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void
  };
},): Promise<void> {
  if (image !== undefined) {
    await deleteAwsStoredImage({
      image: {
        ...image,
        digest: '',
        madeAtMs: 0,
        madeByMvm: true,
        name: image.imageName,
      },
      region,
    },);
    return;
  }
  try {
    /**
     Images the listing holds, to find the one this bake made.
     */
    const listed = await listAwsStoredImages(region,);
    /**
     Image with this bake's id or name.
     */
    const named = listed.find(function sameImage(candidate,) {
      return (candidate.name === imageName)
        || ((imageId !== undefined) && (candidate.imageId === imageId));
    },);
    if (named !== undefined)
      await deleteAwsStoredImage({
        image: named,
        region,
      },);
  }
  catch (error: unknown) {
    rl.debug(`looking for the failed bake's image ${imageName} failed: ${caughtValueText(error,)}`,);
  }
}
