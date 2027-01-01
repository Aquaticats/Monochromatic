/**
 Choosing which image one Google Cloud create boots: the newest stored dev-tools
 image the lifetime rules allow, or the plain Ubuntu family when none may be
 used, with the lines saying why.

 The listing is started before the machine-type plan is read, so its one
 `gcloud compute images list` call runs beside the plan's machine-type listing
 instead of after it. The expired images the listing meets are removed during
 the read. A create never fails because of a stored image: an unreadable listing
 falls back to the plain family, and a refused stored image is retried on it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type StoredCloudImage,
  storedImageAgeWords,
} from '../stored-cloud-images/index.ts';
import {
  GCLOUD_BOOT_DISK_SIZE_GB,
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
 Chooses which image one Google Cloud create boots from the listing read beside
 its plan, saying why when the plain Ubuntu family is taken instead.

 `--image` names keep the image they name; `--image ubuntu-plain` asks for the
 plain family and starts no bake; an arm64 create, and a create whose boot disk
 is too small for the stored image, keep the plain family with no bake.

 @param architecture - architecture of the machine type the create would take

 @param bootDiskGb - boot disk size the create asks for, in gibibytes

 @param image - image the caller named, if any

 @param listing - the stored-image read, or absent when the caller named an image

 @param nowMs - current time in milliseconds since the Unix epoch

 @param project - project holding the stored images

 @returns the image the create starts and whether a bake starts beside it

 @example
 ```ts
 const choice = gcloudBootImageOf({ architecture: 'X86_64', bootDiskGb: 50, listing, nowMs: Date.now(), project });
 ```
 */
export function gcloudBootImageOf({
  architecture,
  bootDiskGb = GCLOUD_BOOT_DISK_SIZE_GB,
  image,
  listing,
  nowMs,
  project,
  refuseTooSmallDisk = false,
}: {
  readonly architecture: string;
  readonly bootDiskGb?: number;
  readonly image?: string;
  readonly listing?: GcloudStoredImageListing;
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly refuseTooSmallDisk?: boolean;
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
  if (!listing.ok) {
    return {
      notes: [
        `the Google Cloud image listing could not be read (${listing.reason}), so this create boots the plain Ubuntu family and starts a dev-tools image bake beside itself`,
      ],
      startBake: true,
    };
  }
  /**
   Newest image the lifetime rules allow, when one stands.
   */
  const { usable } = listing.state;
  if (usable === undefined) {
    /**
     Whether the listing met any image that expired.
     */
    const anyExpired = listing.state
      .expired
      .some(function isDevTools(expired,) {
        return expired.guestSystem === undefined;
      },);
    return {
      notes: [
        `${anyExpired ? 'every stored dev-tools image is 24 hours old or older' : 'no dev-tools image is stored'}, so this create boots the plain Ubuntu family and starts a dev-tools image bake beside itself`,
      ],
      startBake: true,
    };
  }
  if (!storedImageFitsBootDisk({
    bootDiskGb,
    image: usable,
  },)) {
    /**
     Disk size the stored image needs, in gibibytes.
     */
    const needs = usable.diskSizeGb ?? 0;
    if (refuseTooSmallDisk) {
      throw new Error(
        `the stored dev-tools image ${usable.name} needs a ${String(needs,)} GiB disk and this create asks for ${String(bootDiskGb,)} GiB`,
      );
    }
    return {
      notes: [
        `the stored dev-tools image ${storedImageLine({
          image: usable,
          nowMs,
        },)} needs a ${String(needs,)} GiB disk and this create asks for ${String(bootDiskGb,)} GiB, so it boots the plain Ubuntu family and starts no bake`,
      ],
      startBake: false,
    };
  }
  return {
    bootImage: usable.name,
    imageProject: project.id,
    notes: [`booting the stored Google Cloud dev-tools image ${storedImageLine({
      image: usable,
      nowMs,
    },)}`,],
    startBake: false,
    storedImageName: usable.name,
  };
}

//endregion Listing and choice
