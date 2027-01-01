/**
 Removing one stored AWS dev-tools image and its snapshot by name, after
 proving it carries mvm's tag.

 An image without mvm's tag is never touched: it belongs to someone else, so the
 command refuses the name and removes nothing.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readRegions, } from './reads.ts';
import {
  deleteAwsStoredImage,
  listAwsStoredImages,
} from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes one mvm-made AWS dev-tools image and its snapshot by name, searching
 every enabled region.

 @param name - image name, as `mvm --backend aws leftovers` prints it

 @throws Error when no mvm-labelled image of that name exists or the delete fails

 @example
 ```ts
 await awsRemoveStoredImage({ name: 'mvm-devtools-20261223t120000z-0123456789ab' });
 ```
 */
export async function awsRemoveStoredImage({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: awsRemoveStoredImage.name,
    l,
  },);
  /**
   Regions enabled for the account.
   */
  const regions = await readRegions();
  for (const region of regions) {
    /**
     Images the region's listing holds.
     */
    // oxlint-disable-next-line no-await-in-loop -- one region at a time, stopping at the region that holds the image
    const images = await listAwsStoredImages(region,);
    /**
     Image of the name in this region, when one stands.
     */
    const found = images.find(function sameName(image,) {
      return image.name === name;
    },);
    if (found === undefined) continue;
    // oxlint-disable-next-line no-await-in-loop -- the one image found
    await deleteAwsStoredImage({
      image: found,
      region,
    },);
    rl.info(`removed the AWS dev-tools image ${name} and its snapshot in ${region}`,);
    return;
  }
  throw new Error(
    `no mvm-made AWS dev-tools image named ${name} exists in any enabled region; an image without the mvm=true tag is not mvm's and is never removed, so nothing was removed`,
  );
}
