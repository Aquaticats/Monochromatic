/**
 When a local dev-tools image is too old for a create to use, and when the
 nightly update renews it before it gets that old.

 The owner decided on 2026-12-23 that every stored dev-tools image expires after
 24 hours, "to ensure the image never gets too stale"
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`,
 section "In a cloud, an image lives for 24 hours").

 @module
 */

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

//region Constants

/**
 How old a local dev-tools image may be before a create stops using it: 24
 hours, the same lifetime every stored dev-tools image has.
 */
export const LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS: number = MS_PER_DAY;

/**
 Age at which the nightly update renews a local dev-tools image before its
 lifetime ends: half a day, so the next nightly update rebuilds the previous
 night's image even when that update or its bake ran hours after the timer.
 */
export const LOCAL_DEV_TOOLS_IMAGE_NIGHTLY_RENEWAL_AGE_MS: number = MS_PER_DAY / 2;

//endregion Constants

//region Checks

/**
 Whether a local dev-tools image has reached the point where a create stops
 using it.

 @param madeAtMs - moment the image was made, in milliseconds since the Unix epoch

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns whether the image is a day old or older

 @example
 ```ts
 localDevToolsImageIsTooOld({ madeAtMs: 0, nowMs: LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS }); // true
 ```
 */
export function localDevToolsImageIsTooOld({
  madeAtMs,
  nowMs,
}: {
  readonly madeAtMs: number;
  readonly nowMs: number;
},): boolean {
  if (!Number.isFinite(madeAtMs,))
    return true;
  return (nowMs - madeAtMs) >= LOCAL_DEV_TOOLS_IMAGE_LIFETIME_MS;
}

/**
 Whether the nightly update renews a local dev-tools image now so it does not
 reach its lifetime before the next night.

 @param madeAtMs - moment the image was made, in milliseconds since the Unix epoch

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns whether the image reached the renewal age

 @example
 ```ts
 localDevToolsImageNeedsNightlyRenewal({ madeAtMs: 0, nowMs: LOCAL_DEV_TOOLS_IMAGE_NIGHTLY_RENEWAL_AGE_MS }); // true
 ```
 */
export function localDevToolsImageNeedsNightlyRenewal({
  madeAtMs,
  nowMs,
}: {
  readonly madeAtMs: number;
  readonly nowMs: number;
},): boolean {
  if (!Number.isFinite(madeAtMs,))
    return true;
  return (nowMs - madeAtMs) >= LOCAL_DEV_TOOLS_IMAGE_NIGHTLY_RENEWAL_AGE_MS;
}

//endregion Checks
