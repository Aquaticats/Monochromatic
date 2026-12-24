/**
 Removing one stored dev-tools image mvm made in the Google Cloud project, after
 proving it carries mvm's label.

 An image without mvm's label is never touched: it belongs to someone else, so
 the command refuses the name and removes nothing.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { storedImageKindWords, } from './cachyos-image-labels.ts';
import {
  deleteGcloudStoredImage,
  listGcloudStoredImages,
} from './stored-image-store.ts';
import { resolveGcloudProject, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes one mvm-made Google Cloud dev-tools image by name.

 @param name - image name, as `mvm --backend gcloud leftovers` prints it

 @throws Error when no mvm-labelled image of that name exists or the delete fails

 @example
 ```ts
 await gcloudRemoveStoredImage({ name: 'mvm-devtools-20261223t120000z-0123456789ab' });
 ```
 */
export async function gcloudRemoveStoredImage({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: gcloudRemoveStoredImage.name,
    l,
  },);
  /**
   Project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Every dev-tools image mvm labelled in the project.
   */
  const images = await listGcloudStoredImages({ project, },);
  /**
   Image standing under the typed name, when one does.
   */
  const found = images.find(function sameName(image,) {
    return image.name === name;
  },);
  if (found === undefined) {
    throw new Error(
      `no mvm-made Google Cloud dev-tools image named ${name} exists in the project; an image without the mvm=true label is not mvm's and is never removed, so nothing was removed`,
    );
  }
  await deleteGcloudStoredImage({
    imageName: name,
    project,
  },);
  rl.info(`removed the Google Cloud ${storedImageKindWords(found,)} image ${name}`,);
}
