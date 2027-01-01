/**
 Choosing what a `create --image cachyos` boots at Google Cloud: the stored
 CachyOS dev-tools image the lifetime rules allow, or plain CachyOS while a bake
 runs beside the create, as the default Ubuntu create does.

 The stored image is taken whatever recipe made it, as the Ubuntu one is, but one
 made from another recipe than this checkout's also starts a bake, so a changed
 recipe reaches the next create. Of two fresh ones the image of this recipe wins.

 @module
 */

import {
  NO_RECIPE_DIGEST,
  storedImageAgeWords,
  storedImageChoiceOf,
  storedImageRecipeDigestOf,
} from '../stored-cloud-images/index.ts';
import { gcloudCachyosImageForCreate, } from './cachyos-image-for-create.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import { readGcloudStoredImagesAt, } from './stored-image-store.ts';

//region Shapes

/**
 What one CachyOS dev-tools create boots.

 @example
 ```ts
 const choice: GcloudCachyosDevToolsChoice = { imageName: 'mvm-cachyos-devtools-1-abc', startBake: false };
 ```
 */
export type GcloudCachyosDevToolsChoice = {
  /**
   Image in the project the machine boots.
   */
  readonly imageName: string;
  /**
   Whether the create starts one CachyOS dev-tools bake beside itself.
   */
  readonly startBake: boolean;
};

//endregion Shapes

//region Choosing

/**
 The image a `create --image cachyos` boots, saying why in a line.

 @param project - project the commands run in

 @param rl - logger

 @param zones - zones a plain image's small machine may stand in, the preferred one first

 @returns the image, and whether a bake starts beside the create

 @throws Error when the images cannot be listed, the lock cannot be read, or the plain image cannot be made

 @example
 ```ts
 const choice = await gcloudCachyosDevToolsImageForCreate({ project, rl, zones });
 ```
 */
export async function gcloudCachyosDevToolsImageForCreate({
  project,
  rl,
  zones,
}: {
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<GcloudCachyosDevToolsChoice> {
  /**
   Digest of the recipe this checkout makes, or the no-recipe sentinel.
   */
  const digest = await storedImageRecipeDigestOf({
    addVirtualizationTools: true,
    rl,
    system: 'cachyos',
  },);
  /**
   Time the stored images are aged at.
   */
  const nowMs = Date.now();
  /**
   Stored images, the expired ones removed.
   */
  const stored = await readGcloudStoredImagesAt({
    nowMs,
    project,
    rl,
  },);
  /**
   Fresh CachyOS dev-tools images, newest first.
   */
  const baked = stored.fresh
    .filter(function isCachyosDevTools(image,) {
      return image.guestSystem === 'cachyos-devtools';
    },);
  /**
   The newest image of this recipe, or else the newest of any, and whether a
   bake starts.
   */
  const {
    chosen,
    startBake,
  } = storedImageChoiceOf({
    ...((digest === NO_RECIPE_DIGEST) ? {} : { digest, }),
    images: baked,
  });
  if (chosen !== undefined) {
    rl.info(`booting the stored CachyOS dev-tools image ${chosen.name} (${
      storedImageAgeWords({
        image: chosen,
        nowMs,
      },)
    })`,);
    if (startBake) {
      rl.info(
        'it was made from another recipe than the one chromapm.lock.json makes here, so this create starts a CachyOS dev-tools image bake beside itself',
      );
    }
    return {
      imageName: chosen.name,
      startBake,
    };
  }
  if (digest === NO_RECIPE_DIGEST) {
    rl.info(
      'no CachyOS dev-tools image is stored, and no chromapm.lock.json was found to make one from, so this create boots plain CachyOS without the dev tools and starts no bake',
    );
  }
  else {
    /**
     Whether the listing met a CachyOS dev-tools image that expired.
     */
    const anyExpired = stored.expired
      .some(function isCachyosDevTools(image,) {
        return image.guestSystem === 'cachyos-devtools';
      },);
    rl.info(`${
      anyExpired ? 'every stored CachyOS dev-tools image is 24 hours old or older' : 'no CachyOS dev-tools image is stored'
    }, so this create boots plain CachyOS without the dev tools and starts a CachyOS dev-tools image bake beside itself`,);
  }
  return {
    imageName: await gcloudCachyosImageForCreate({
      project,
      rl,
      zones,
    },),
    startBake: digest !== NO_RECIPE_DIGEST,
  };
}

//endregion Choosing
