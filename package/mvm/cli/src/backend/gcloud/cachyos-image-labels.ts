/**
 Names and labels of the two CachyOS images mvm keeps at Google Cloud: the plain
 one and the one with the dev tools baked in.

 Their `mvm` label holds `cachyos-plain` and `cachyos-devtools` rather than
 `true`: a create of a mvm that knows nothing of CachyOS lists
 `labels.mvm=true` and boots the newest image it finds as its Ubuntu dev-tools
 image, so it must find neither of them there, and one that knows the plain
 image alone lists neither the baked one.

 @module
 */

import type { StoredCloudImage, } from '../stored-cloud-images/index.ts';
import {
  MVM_IMAGE_LABEL_KEY,
  STORED_IMAGE_DIGEST_LABEL,
  STORED_IMAGE_MADE_AT_LABEL,
} from './stored-image-labels.ts';

//region Constants

/**
 Value of the `mvm` label on the plain CachyOS image.
 */
export const CACHYOS_IMAGE_LABEL_VALUE: string = 'cachyos-plain';

/**
 Prefix of the plain CachyOS image's name.
 */
export const CACHYOS_IMAGE_NAME_PREFIX: string = 'mvm-cachyos-plain-';

/**
 Characters of the digest a CachyOS image's name carries, and the plain image's
 label.
 */
const DIGEST_LENGTH = 12;

/**
 Value of the `mvm` label on the CachyOS dev-tools image.
 */
export const CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE: string = 'cachyos-devtools';

/**
 Prefix of the CachyOS dev-tools image's name.
 */
export const CACHYOS_DEV_TOOLS_IMAGE_NAME_PREFIX: string = 'mvm-cachyos-devtools-';

//endregion Constants

//region Labels and names

/**
 The `--labels` value of one plain CachyOS image.

 @param digest - hexadecimal digest of the script that wrote the image

 @param madeAtMs - time the image was made, in milliseconds since the Unix epoch

 @returns the comma-separated label list

 @example
 ```ts
 cachyosImageLabels({ digest, madeAtMs: Date.now() });
 ```
 */
export function cachyosImageLabels({
  digest,
  madeAtMs,
}: {
  readonly digest: string;
  readonly madeAtMs: number;
},): string {
  return [
    `${MVM_IMAGE_LABEL_KEY}=${CACHYOS_IMAGE_LABEL_VALUE}`,
    `${STORED_IMAGE_MADE_AT_LABEL}=${String(madeAtMs,)}`,
    `${STORED_IMAGE_DIGEST_LABEL}=${digest.slice(
      0,
      DIGEST_LENGTH,
    )}`,
  ].join(',',);
}

/**
 The name of one plain CachyOS image: the time it was made and the digest.

 @param digest - hexadecimal digest of the script that writes the image

 @param nowMs - time the image is made, in milliseconds since the Unix epoch

 @returns the Compute Engine image name

 @example
 ```ts
 cachyosImageNameOf({ digest: '0123456789abcdef', nowMs: Date.UTC(2026, 11, 23) });
 // 'mvm-cachyos-plain-1798156800000-0123456789ab'
 ```
 */
export function cachyosImageNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  return `${CACHYOS_IMAGE_NAME_PREFIX}${String(nowMs,)}-${digest.slice(
    0,
    DIGEST_LENGTH,
  )}`;
}

/**
 The `--labels` value of one CachyOS dev-tools image. The digest label holds the
 whole recipe digest, which a create compares with its own.

 @param digest - hexadecimal recipe digest

 @param madeAtMs - time the image was made, in milliseconds since the Unix epoch

 @returns the comma-separated label list

 @example
 ```ts
 cachyosDevToolsImageLabels({ digest, madeAtMs: Date.now() });
 ```
 */
export function cachyosDevToolsImageLabels({
  digest,
  madeAtMs,
}: {
  readonly digest: string;
  readonly madeAtMs: number;
},): string {
  return [
    `${MVM_IMAGE_LABEL_KEY}=${CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE}`,
    `${STORED_IMAGE_MADE_AT_LABEL}=${String(madeAtMs,)}`,
    `${STORED_IMAGE_DIGEST_LABEL}=${digest}`,
  ].join(',',);
}

/**
 The name of one CachyOS dev-tools image: the time it was made and the digest.

 @param digest - hexadecimal recipe digest

 @param nowMs - time the image is made, in milliseconds since the Unix epoch

 @returns the Compute Engine image name

 @example
 ```ts
 cachyosDevToolsImageNameOf({ digest: '0123456789abcdef', nowMs: Date.UTC(2026, 11, 23) });
 // 'mvm-cachyos-devtools-1798156800000-0123456789ab'
 ```
 */
export function cachyosDevToolsImageNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  return `${CACHYOS_DEV_TOOLS_IMAGE_NAME_PREFIX}${String(nowMs,)}-${digest.slice(
    0,
    DIGEST_LENGTH,
  )}`;
}

/**
 What a line calls one stored image.

 @param guestSystem - system the image holds, absent for the Ubuntu dev-tools one

 @returns the words before `image`

 @example
 ```ts
 storedImageKindWords({}); // 'dev-tools'
 ```
 */
export function storedImageKindWords({ guestSystem, }: Pick<StoredCloudImage, 'guestSystem'>,): string {
  if (guestSystem === 'cachyos-plain')
    return 'plain CachyOS';
  return (guestSystem === 'cachyos-devtools') ? 'CachyOS dev-tools' : 'dev-tools';
}

//endregion Labels and names
