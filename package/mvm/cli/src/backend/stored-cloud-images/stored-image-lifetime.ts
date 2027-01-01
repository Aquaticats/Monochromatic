/**
 The provider-neutral lifetime rules of a dev-tools image a cloud backend
 stores: which stored image a create may use, which images are expired, and how
 old one is in words a person reads.

 The owner decided on 2026-12-23: "We make every such image expire in 24h - this
 is also to ensure the image never gets too stale."
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`, section
 "In a cloud, an image lives for 24 hours"). From 24 hours on no create uses an
 image, whatever its digest says, and mvm removes an expired image of its own
 when a command meets one. Every function here takes the current time as
 `nowMs`, so a test moves time without waiting.

 @module
 */

import {
  HOURS_PER_DAY,
  MINUTES_PER_HOUR,
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

//region Constants

/**
 How long an image a cloud backend stores may be used, in milliseconds: 24
 hours, the owner's decision of 2026-12-23
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`, section
 "In a cloud, an image lives for 24 hours").
 */
export const STORED_IMAGE_LIFETIME_MS: number = MS_PER_DAY;

//endregion Constants

//region Shapes

/**
 One image a cloud backend stores, with only the facts the lifetime rules read.

 @example
 ```ts
 const image: StoredCloudImage = {
   architecture: 'X86_64',
   digest: '0123456789abcdef0123456789abcdef',
   diskSizeGb: 50,
   madeAtMs: Date.now(),
   madeByMvm: true,
   name: 'mvm-devtools-20261223t120000z-0123456789ab',
 };
 ```
 */
export type StoredCloudImage = {
  /**
   Provider name of the image.
   */
  readonly name: string;
  /**
   Whether the image carries mvm's own label; an image without it is never
   chosen, aged or removed.
   */
  readonly madeByMvm: boolean;
  /**
   Time the image was made, in milliseconds since the Unix epoch, or `NaN` when
   the provider could not read it.
   */
  readonly madeAtMs: number;
  /**
   Digest naming the recipe and pins the image was made from, or empty text
   when the provider read none.
   */
  readonly digest: string;
  /**
   Base image the image was baked from, when the provider records it.
   */
  readonly base?: string;
  /**
   Disk size the image needs, in gibibytes, when the provider knows it.
   */
  readonly diskSizeGb?: number;
  /**
   Machine architecture the image runs, when the provider knows it.
   */
  readonly architecture?: string;
  /**
   System the image holds when it is not the backend's dev-tools image, so a
   create of one never takes the other.
   */
  readonly guestSystem?: 'cachyos-devtools' | 'cachyos-plain';
};

/**
 The stored images one backend holds, split by the lifetime rules at one time.

 @example
 ```ts
 const at = storedImagesAt({ images, nowMs: Date.now() });
 ```
 */
export type StoredCloudImagesAt = {
  /**
   Images under 24 hours old, newest first, the one a create may use first.
   */
  readonly fresh: readonly StoredCloudImage[];
  /**
   Images made by mvm that are 24 hours old or older, the ones to remove.
   */
  readonly expired: readonly StoredCloudImage[];
  /**
   The newest usable image, the only one a create may use, when one stands.
   */
  readonly usable?: StoredCloudImage;
};

//endregion Shapes

//region Lifetime rules

/**
 Whether one stored image is expired at one time: 24 hours old or older counts
 as expired, as the owner's decision says.

 @param image - stored image to judge

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the image is expired

 @example
 ```ts
 isStoredCloudImageExpired({ image, nowMs: image.madeAtMs + STORED_IMAGE_LIFETIME_MS }); // true
 ```
 */
export function isStoredCloudImageExpired({
  image,
  nowMs,
}: {
  readonly image: StoredCloudImage;
  readonly nowMs: number;
},): boolean {
  if (!image.madeByMvm)
    return false;
  if (!Number.isFinite(image.madeAtMs,))
    return false;
  return (nowMs - image.madeAtMs) >= STORED_IMAGE_LIFETIME_MS;
}

/**
 Whether one stored image is fresh enough for a create to use at one time.

 @param image - stored image to judge

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the image was made by mvm and is under 24 hours old

 @example
 ```ts
 isStoredCloudImageFresh({ image, nowMs: image.madeAtMs + 1 }); // true
 ```
 */
export function isStoredCloudImageFresh({
  image,
  nowMs,
}: {
  readonly image: StoredCloudImage;
  readonly nowMs: number;
},): boolean {
  if (!image.madeByMvm)
    return false;
  if (!Number.isFinite(image.madeAtMs,))
    return false;
  return (nowMs - image.madeAtMs) < STORED_IMAGE_LIFETIME_MS;
}

/**
 Splits one backend's stored images at one time into the fresh images newest
 first, the expired images to remove, and the single usable image a create may
 start, ignoring every image without mvm's label.

 @param images - every image the backend listed

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the fresh and expired images and the newest usable one

 @example
 ```ts
 const at = storedImagesAt({ images, nowMs: Date.now() });
 const chosen = at.usable;
 ```
 */
export function storedImagesAt({
  images,
  nowMs,
}: {
  readonly images: readonly StoredCloudImage[];
  readonly nowMs: number;
},): StoredCloudImagesAt {
  /**
   Images carrying mvm's label whose made-at time could be read.
   */
  const owned = images.filter(function ownedImage(image,) {
    return image.madeByMvm && Number.isFinite(image.madeAtMs,);
  },);
  /**
   Images that are 24 hours old or older.
   */
  const expired = owned.filter(function expiredImage(image,) {
    return isStoredCloudImageExpired({
      image,
      nowMs,
    },);
  },);
  /**
   Images a create may still use, newest first and ties broken by name.
   */
  const fresh = owned
    .filter(function freshImage(image,) {
      return isStoredCloudImageFresh({
        image,
        nowMs,
      },);
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      if (left.madeAtMs !== right.madeAtMs)
        return right.madeAtMs - left.madeAtMs;
      return left.name
        .localeCompare(right.name,);
    },);
  /**
   The newest fresh image, when one stands.
   */
  const [usable,] = fresh;
  return {
    expired,
    fresh,
    ...((usable === undefined) ? {} : { usable, }),
  };
}

/**
 One stored image's age in words a person reads, such as "23 hours old" or
 "45 minutes old".

 @param image - stored image whose age is asked

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the age in words

 @example
 ```ts
 storedImageAgeWords({ image, nowMs: image.madeAtMs + 3_600_000 }); // '1 hour old'
 ```
 */
export function storedImageAgeWords({
  image,
  nowMs,
}: {
  readonly image: StoredCloudImage;
  readonly nowMs: number;
},): string {
  if (!Number.isFinite(image.madeAtMs,))
    return 'of unknown age';
  /**
   Whole elapsed milliseconds, never negative for a timestamp slightly ahead of
   this clock.
   */
  const elapsedMs = Math.max(
    0,
    nowMs - image.madeAtMs,
  );
  /**
   Whole minutes elapsed.
   */
  const minutes = Math.floor(elapsedMs / MS_PER_MINUTE,);
  if (minutes < 1)
    return 'less than a minute old';
  if (minutes < MINUTES_PER_HOUR)
    return `${String(minutes,)} minute${(minutes === 1) ? '' : 's'} old`;
  /**
   Whole hours elapsed.
   */
  const hours = Math.floor(
    minutes / MINUTES_PER_HOUR,
  );
  if (hours < HOURS_PER_DAY)
    return `${String(hours,)} hour${(hours === 1) ? '' : 's'} old`;
  /**
   Whole days elapsed.
   */
  const days = Math.floor(
    hours / HOURS_PER_DAY,
  );
  return `${String(days,)} day${(days === 1) ? '' : 's'} old`;
}

//endregion Lifetime rules
