/**
 Choosing which saved template one Beam create boots: the newest stored
 dev-tools template the lifetime rules allow, or Beam's plain Ubuntu image when
 none may be used, with the lines saying why.

 The expired templates the listing meets are removed during the read. A create
 never fails because of a stored template: an unreadable listing falls back to
 the plain image, and a refused stored template is retried on it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type StoredCloudImage,
  storedImageAgeWords,
} from '../stored-cloud-images/index.ts';
import type { BeamLog, } from './machine-presence.ts';
import { BEAM_PLAIN_IMAGE_NAME, } from './stored-image-names.ts';
import {
  type BeamStoredImagesState,
  readBeamTemplatesAt,
} from './stored-image-store.ts';

//region Shapes

/**
 What one read of the stored templates answered: the state after the expired
 sweep, or why the listing could not be read.

 @example
 ```ts
 const listing = await lookUpBeamStoredImages({ nowMs: Date.now(), rl });
 ```
 */
export type BeamStoredImageListing =
  | {
    /**
     The listing could be read.
     */
    readonly ok: true;
    /**
     Fresh templates, the usable one and what the expired sweep did.
     */
    readonly state: BeamStoredImagesState;
  }
    | {
      /**
       The listing could not be read, so no stored template is chosen.
       */
      readonly ok: false;
      /**
       Error text explaining why the listing could not be read.
       */
      readonly reason: string;
    };

/**
 What one Beam create boots and whether a bake starts beside it.

 @example
 ```ts
 const choice: BeamBootImageChoice = { notes: ['...'], startBake: true };
 ```
 */
export type BeamBootImageChoice = {
  /**
   Saved template the create passes to `--template`, when one is chosen; absent
   to keep the caller's image or Beam's plain default.
   */
  readonly bootTemplate?: string;
  /**
   Name of the stored dev-tools template chosen, absent when none was.
   */
  readonly storedImageName?: string;
  /**
   Lines the create prints about the image choice.
   */
  readonly notes: readonly string[];
  /**
   Whether the create starts one bake beside itself.
   */
  readonly startBake: boolean;
};

//endregion Shapes

//region Listing and choice

/**
 Describes one stored template in the words a create line uses.

 @param image - stored template chosen

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the template's name and age
 */
function storedImageLine({
  image,
  nowMs,
}: {
  readonly image: StoredCloudImage;
  readonly nowMs: number;
},): string {
  return `${image.name} (${
    storedImageAgeWords({
      image,
      nowMs,
    },)
  })`;
}

/**
 Reads the stored Beam dev-tools templates once and sweeps the expired ones the
 listing meets, catching every failure into the answer so a create never fails
 because of a stored template.

 @param nowMs - current time in milliseconds since the Unix epoch

 @param rl - logger the expired sweeps and read failures report through

 @returns the templates state, or why the listing could not be read

 @example
 ```ts
 const listing = await lookUpBeamStoredImages({ nowMs: Date.now(), rl });
 ```
 */
export async function lookUpBeamStoredImages({
  nowMs,
  rl,
}: {
  readonly nowMs: number;
  readonly rl: BeamLog;
},): Promise<BeamStoredImageListing> {
  try {
    /**
     Templates state after the expired sweep.
     */
    const state = await readBeamTemplatesAt({
      nowMs,
      rl,
    },);
    return {
      ok: true,
      state,
    };
  }
  catch (error: unknown) {
    /**
     Caught failure text.
     */
    const reason = caughtValueText(error,);
    rl.debug(`the Beam stored dev-tools template listing could not be read: ${reason}`,);
    return {
      ok: false,
      reason,
    };
  }
}

/**
 Chooses which template or image one Beam create boots from the listing read
 before its first create attempt, saying why when the plain image is taken
 instead.

 `--image ubuntu-plain` asks for Beam's plain image and starts no bake; any
 other named image or `ubuntu` keeps what it asks for and starts no bake and no
 stored-template read.

 @param image - image the caller named, if any

 @param listing - the stored-template read, or absent when the caller named an image

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the template the create starts and whether a bake starts beside it

 @example
 ```ts
 const choice = beamBootImageOf({ listing, nowMs: Date.now() });
 ```
 */
export function beamBootImageOf({
  image,
  listing,
  nowMs,
}: {
  readonly image?: string;
  readonly listing?: BeamStoredImageListing;
  readonly nowMs: number;
},): BeamBootImageChoice {
  if (image === BEAM_PLAIN_IMAGE_NAME) {
    return {
      notes: [],
      startBake: false,
    };
  }
  if ((image !== undefined) && (image !== '')
    && (image !== 'ubuntu')) {
    return {
      notes: [],
      startBake: false,
    };
  }
  if (listing === undefined) {
    return {
      notes: [],
      startBake: false,
    };
  }
  if (!listing.ok) {
    return {
      notes: [
        `the Beam template listing could not be read (${listing.reason}), so this create boots Beam's plain Ubuntu image and starts a dev-tools template bake beside itself`,
      ],
      startBake: true,
    };
  }
  /**
   Newest template the lifetime rules allow, when one stands.
   */
  const {usable} = listing.state;
  if (usable === undefined) {
    /**
     Whether the listing met any template that expired.
     */
    const anyExpired = listing.state
      .expired
      .length
      > 0;
    return {
      notes: [
        `${anyExpired ? 'every stored dev-tools template is 24 hours old or older' : 'no dev-tools template is stored'}, so this create boots Beam's plain Ubuntu image and starts a dev-tools template bake beside itself`,
      ],
      startBake: true,
    };
  }
  return {
    bootTemplate: usable.name,
    notes: [`booting the stored Beam dev-tools template ${storedImageLine({
      image: usable,
      nowMs,
    },)}`,],
    startBake: false,
    storedImageName: usable.name,
  };
}

//endregion Listing and choice
