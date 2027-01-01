/**
 Choosing which image one AWS `run-commit` machine boots in its region: the
 newest stored dev-tools image under 24 hours old, or the plain Ubuntu 26.04
 image with a line saying why and a bake started beside the run.

 A run never fails because of a stored image: an unreadable listing falls back
 to Ubuntu and starts a bake.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  storedImageAgeWords,
} from '../stored-cloud-images/index.ts';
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
   Whether the region has no usable image, so a bake starts beside the run.
   */
  readonly startBake: boolean;
};

/**
 Reads one region's stored dev-tools images, sweeps the expired ones with their
 snapshots, and chooses the newest fresh one or falls back to Ubuntu.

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
  nowMs,
  region,
  rl,
}: {
  readonly nowMs: number;
  readonly region: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<AwsBootImageChoice> {
  try {
    /**
     Images the listing holds after its expired sweep.
     */
    const state = await readAwsStoredImagesAt({
      nowMs,
      region,
      rl,
    },);
    if (state.usable !== undefined) {
      return {
        imageId: state.usable
          .imageId,
        note: `booting the stored AWS dev-tools image ${state.usable
          .name} in ${region} (${
          storedImageAgeWords({
            image: state.usable,
            nowMs,
          },)
        })`,
        startBake: false,
        stored: state.usable,
      };
    }
    /**
     Whether the listing met an expired image.
     */
    const anyExpired = state.expired
      .length
      > 0;
    return {
      note: `${
        anyExpired
          ? 'every stored AWS dev-tools image is 24 hours old or older'
          : 'no stored AWS dev-tools image for Ubuntu 26.04 is stored'
      } in ${region}, so this run boots Ubuntu 26.04 and installs the dev tools; it starts an image bake beside itself`,
      startBake: true,
    };
  }
  catch (error: unknown) {
    /**
     Masked reason the listing failed.
     */
    const reason = maskAwsText(caughtValueText(error,),);
    rl.debug(`the AWS stored dev-tools image listing in ${region} failed: ${reason}`,);
    return {
      note: `the AWS stored dev-tools image listing in ${region} could not be read (${reason}), so this run boots Ubuntu 26.04 and starts an image bake beside itself`,
      startBake: true,
    };
  }
}

//endregion Choice
