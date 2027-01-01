/**
 Choosing which image one AWS create or `run-commit` machine boots in its
 region: the newest stored dev-tools image of this checkout's recipe under 24
 hours old, or the newest of any recipe with a bake started beside it, or the
 plain Ubuntu 26.04 image with a line saying why.

 A run never fails because of a stored image: an unreadable listing falls back
 to Ubuntu, with a bake when this checkout's recipe is known.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  NO_RECIPE_DIGEST,
  storedImageAgeWords,
  storedImageChoiceOf,
  storedImageRecipeDigestOf,
} from '../stored-cloud-images/index.ts';
import { AWS_UBUNTU_IMAGE_BASE, } from './machine-settings.ts';
import {
  readAwsStoredImagesAt,
  type AwsStoredImage,
} from './stored-image-store.ts';
import { maskAwsText, } from './masking.ts';

//region Choice

/**
 What one run boots in one region and why.
 */
export type AwsBootImageChoice = {
  /**
   Amazon id of the stored dev-tools image, absent for the plain Ubuntu image.
   */
  readonly imageId?: string;
  /**
   Stored image chosen, when one was.
   */
  readonly stored?: AwsStoredImage;
  /**
   One line a person reads about the choice.
   */
  readonly note: string;
  /**
   Whether a bake starts beside the run.
   */
  readonly startBake: boolean;
};

/**
 Digest of the Ubuntu recipe the AWS bake writes, absent when no lock was found
 or the recipe cannot be read.

 @param rl - logger the read reports through

 @returns the recipe digest, or {@link NO_RECIPE_DIGEST} when the lock is absent or unreadable

 @example
 ```ts
 const digest = await awsUbuntuDevToolsDigestOf({ rl });
 ```
 */
export async function awsUbuntuDevToolsDigestOf({
  rl,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<string | typeof NO_RECIPE_DIGEST> {
  try {
    return await storedImageRecipeDigestOf({
      addVirtualizationTools: true,
      lockOnMain: true,
      rl,
      system: 'ubuntu',
    },);
  }
  catch (error: unknown) {
    /**
     Caught failure text.
     */
    const reason = caughtValueText(error,);
    rl.debug(`the dev-tools recipe digest could not be read: ${reason}`,);
    return NO_RECIPE_DIGEST;
  }
}

/**
 Reads one region's stored dev-tools images, sweeps the expired ones with their
 snapshots, and chooses the newest fresh image of this checkout's recipe, else
 the newest fresh image of any recipe, or falls back to Ubuntu.

 @param digest - digest of this checkout's recipe, absent when no lock was found

 @param nowMs - current time in milliseconds since the Unix epoch

 @param region - region the machine would stand in

 @param rl - logger the listing and sweep report through

 @returns the choice and its line

 @example
 ```ts
 const choice = await awsBootImageForRegion({ nowMs: Date.now(), region: 'us-east-1', rl });
 ```
 */
export async function awsBootImageForRegion({
  digest,
  nowMs,
  region,
  rl,
}: {
  readonly digest?: string;
  readonly nowMs: number;
  readonly region: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<AwsBootImageChoice> {
  /**
   Whether this checkout's recipe is known, so a bake can be started.
   */
  const recipeKnown = (digest !== undefined) && (digest !== '');
  try {
    /**
     Images the listing holds after its expired sweep.
     */
    const state = await readAwsStoredImagesAt({
      nowMs,
      region,
      rl,
    },);
    /**
     Fresh dev-tools images of the current Ubuntu base, newest first.
     */
    const eligible = state.fresh
      .filter(function isCurrentBase(image,) {
        return image.base === AWS_UBUNTU_IMAGE_BASE;
      },);
    /**
     Image this recipe makes or else the newest fresh one, and whether a bake
     starts.
     */
    const {
      chosen,
      startBake,
    } = storedImageChoiceOf({
      ...((digest === undefined) ? {} : { digest, }),
      images: eligible,
    });
    if (chosen !== undefined) {
      /**
       Sentence naming the stored image and its age.
       */
      const booting = `booting the stored AWS dev-tools image ${chosen
        .name} in ${region} (${
        storedImageAgeWords({
          image: chosen,
          nowMs,
        },)
      })`;
      return {
        imageId: chosen.imageId,
        note: (startBake)
          ? `${booting}; it was made from another recipe than the one chromapm.lock.json makes here, so this run starts an AWS dev-tools image bake beside itself`
          : booting,
        startBake,
        stored: chosen,
      };
    }
    /**
     Whether the listing met an expired image.
     */
    const anyExpired = state.expired
      .length
      > 0;
    /**
     Why no image is used.
     */
    const why = `${
      anyExpired
        ? 'every stored AWS dev-tools image is 24 hours old or older'
        : 'no stored AWS dev-tools image for Ubuntu 26.04 is stored'
    } in ${region}, so this run boots Ubuntu 26.04 and installs the dev tools`;
    return {
      note: (recipeKnown)
        ? `${why}; it starts an image bake beside itself`
        : `${why}; no chromapm.lock.json was found here, so it starts no image bake`,
      startBake: recipeKnown,
    };
  }
  catch (error: unknown) {
    /**
     Masked reason the listing failed.
     */
    const reason = maskAwsText(caughtValueText(error,),);
    rl.debug(`the AWS stored dev-tools image listing in ${region} failed: ${reason}`,);
    return {
      note: (recipeKnown)
        ? `the AWS stored dev-tools image listing in ${region} could not be read (${reason}), so this run boots Ubuntu 26.04 and starts an image bake beside itself`
        : `the AWS stored dev-tools image listing in ${region} could not be read (${reason}), so this run boots Ubuntu 26.04 and starts no image bake because no chromapm.lock.json was found`,
      startBake: recipeKnown,
    };
  }
}

//endregion Choice
