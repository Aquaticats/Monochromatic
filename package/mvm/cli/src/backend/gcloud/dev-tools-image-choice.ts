/**
 Choosing which image one Google Cloud create boots: the newest stored dev-tools
 image of this checkout's recipe under the lifetime rules, or the newest of any
 recipe with a bake started beside the create and the lines saying why.

 The listing is started before the machine-type plan is read, so its one
 `gcloud compute images list` call runs beside the plan's machine-type listing
 instead of after it. The expired images the listing meets are removed during
 the read. A create never fails because of a stored image: an unreadable listing
 falls back to the plain family, and a refused stored image is retried on it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  NO_RECIPE_DIGEST,
  type StoredCloudImage,
  storedImageAgeWords,
  storedImageChoiceOf,
  storedImageRecipeDigestOf,
} from '../stored-cloud-images/index.ts';
import {
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_PLAIN_IMAGE_NAME,
} from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  readGcloudStoredImagesAt,
  type GcloudStoredImagesState,
} from './stored-image-store.ts';
import { storedImageFitsBootDisk, } from './stored-image-labels.ts';
import type { GcloudProject, } from './runner.ts';

//region Shapes

/**
 What one read of the stored images answered: the state after the expired sweep,
 or why the listing could not be read.

 @example
 ```ts
 const listing = await lookUpGcloudStoredImages({ nowMs: Date.now(), project, rl });
 ```
 */
export type GcloudStoredImageListing =
  | {
    /**
     The listing could be read.
     */
    readonly ok: true;
    /**
     Fresh images, the usable one and what the expired sweep did.
     */
    readonly state: GcloudStoredImagesState;
  }
    | {
      /**
       The listing could not be read, so no stored image is chosen.
       */
      readonly ok: false;
      /**
       Caught failure text, masked.
       */
      readonly reason: string;
    };

/**
 What one create boots and whether a bake starts beside it.

 @example
 ```ts
 const choice: GcloudBootImageChoice = { notes: ['...'], startBake: true };
 ```
 */
export type GcloudBootImageChoice = {
  /**
   `--image=` value the create passes, when it starts a stored image; absent to
   keep the image the caller named or the plain default family.
   */
  readonly bootImage?: string;
  /**
   Project holding {@link bootImage}, when one is chosen.
   */
  readonly imageProject?: string;
  /**
   Name of the stored image chosen, absent when none was.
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
 Describes one stored image in the words a create line uses.

 @param image - stored image chosen

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the image's name and age

 @example
 ```ts
 storedImageLine({ image, nowMs: Date.now() });
 ```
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
 Reads the stored dev-tools images once and sweeps the expired ones the listing
 meets, catching every failure into the answer so a create never fails because
 of a stored image.

 @param nowMs - current time in milliseconds since the Unix epoch

 @param project - project holding the stored images

 @param rl - logger the expired sweeps and read failures report through

 @returns the images state, or why the listing could not be read

 @example
 ```ts
 const listing = await lookUpGcloudStoredImages({ nowMs: Date.now(), project, rl });
 ```
 */
export async function lookUpGcloudStoredImages({
  nowMs,
  project,
  rl,
}: {
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
},): Promise<GcloudStoredImageListing> {
  try {
    /**
     Images state after the expired sweep.
     */
    const state = await readGcloudStoredImagesAt({
      nowMs,
      project,
      rl,
    },);
    return {
      ok: true,
      state,
    };
  }
  catch (error: unknown) {
    /**
     Caught failure text, masked by the listing reader.
     */
    const reason = caughtValueText(error,);
    rl.debug(`the Google Cloud stored dev-tools image listing could not be read: ${reason}`,);
    return {
      ok: false,
      reason,
    };
  }
}

/**
 Digest of the Ubuntu recipe the Google Cloud bake writes, absent when no
 lock was found or the recipe cannot be read.

 @param rl - logger the read reports through

 @returns the recipe digest, or {@link NO_RECIPE_DIGEST} when the lock is absent or unreadable

 @example
 ```ts
 const digest = await gcloudUbuntuDevToolsDigestOf({ rl });
 ```
 */
export async function gcloudUbuntuDevToolsDigestOf({
  rl,
}: {
  readonly rl: GcloudLog;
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
 Chooses which image one Google Cloud create boots from the listing read beside
 its plan, saying why when the plain Ubuntu family is taken instead.

 `--image` names keep the image they name; `--image ubuntu-plain` asks for the
 plain family and starts no bake; an arm64 create, and a create whose boot disk
 is too small for the stored image, keep the plain family with no bake.

 @param architecture - architecture of the machine type the create would take

 @param bootDiskGb - boot disk size the create asks for, in gibibytes

 @param digest - digest of this checkout's recipe, absent when no lock was found

 @param image - image the caller named, if any

 @param listing - the stored-image read, or absent when the caller named an image

 @param nowMs - current time in milliseconds since the Unix epoch

 @param project - project holding the stored images

 @param runCommit - whether a run-commit command asks, which also installs the missing dev tools on its machine

 @returns the image the create starts and whether a bake starts beside it

 @example
 ```ts
 const choice = gcloudBootImageOf({ architecture: 'X86_64', bootDiskGb: 50, listing, nowMs: Date.now(), project });
 ```
 */
export function gcloudBootImageOf({
  architecture,
  bootDiskGb = GCLOUD_BOOT_DISK_SIZE_GB,
  digest,
  image,
  listing,
  nowMs,
  project,
  runCommit = false,
}: {
  readonly architecture: string;
  readonly bootDiskGb?: number;
  readonly digest?: string;
  readonly image?: string;
  readonly listing?: GcloudStoredImageListing;
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly runCommit?: boolean;
},): GcloudBootImageChoice {
  if (image === GCLOUD_PLAIN_IMAGE_NAME) {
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
  if (architecture.toUpperCase() === 'ARM64') {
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
  /**
   Whether this checkout's recipe is known, so a bake can be started.
   */
  const recipeKnown = (digest !== undefined) && (digest !== '');
  if (!listing.ok) {
    return {
      notes: [
        recipeKnown
          ? `the Google Cloud image listing could not be read (${listing.reason}), so this create boots the plain Ubuntu family and starts a dev-tools image bake beside itself`
          : `the Google Cloud image listing could not be read (${listing.reason}), so this create boots the plain Ubuntu family and starts no bake because no chromapm.lock.json was found`,
      ],
      startBake: recipeKnown,
    };
  }
  /**
   The listing state after its expired sweep.
   */
  const { state, } = listing;
  /**
   Fresh images the listing holds.
   */
  const { fresh, } = state;
  /**
   Fresh dev-tools images of the default Ubuntu family, newest first.
   */
  const eligible = fresh
    .filter(function isDevTools(candidate,) {
      return (candidate.guestSystem === undefined)
        && (candidate.base === GCLOUD_DEFAULT_IMAGE_FAMILY);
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
  if (chosen === undefined) {
    /**
     Whether the listing met any image that expired.
     */
    const anyExpired = listing.state
      .expired
      .some(function isDevToolsImage(expired,) {
        return expired.guestSystem === undefined;
      },);
    /**
     Why no image is used.
     */
    const why = anyExpired
      ? 'every stored dev-tools image is 24 hours old or older'
      : 'no dev-tools image is stored';
    return {
      notes: [
        recipeKnown
          ? `${why}, so this create boots the plain Ubuntu family and starts a dev-tools image bake beside itself`
          : `${why}, and no chromapm.lock.json was found to make one from, so this create boots the plain Ubuntu family and starts no bake`,
      ],
      startBake: recipeKnown,
    };
  }
  if (!storedImageFitsBootDisk({
    bootDiskGb,
    image: chosen,
  },)) {
    return {
      notes: [
        `the stored dev-tools image ${storedImageLine({
          image: chosen,
          nowMs,
        },)} needs a ${String(chosen.diskSizeGb ?? 0,)} GiB disk and this create asks for ${String(bootDiskGb,)} GiB, so it boots the plain Ubuntu family and starts no bake`,
      ],
      startBake: false,
    };
  }
  return {
    bootImage: chosen.name,
    imageProject: project.id,
    notes: [
      `booting the stored Google Cloud dev-tools image ${storedImageLine({
        image: chosen,
        nowMs,
      },)}`,
      ...((startBake)
        ? [runCommit
          ? 'it was made from another recipe than the one chromapm.lock.json makes here, so the missing dev tools are installed on this machine, and this run starts a dev-tools image bake beside itself'
          : 'it was made from another recipe than the one chromapm.lock.json makes here, so this create starts a dev-tools image bake beside itself',]
        : []),
    ],
    startBake,
    storedImageName: chosen.name,
  };
}

//endregion Listing and choice
