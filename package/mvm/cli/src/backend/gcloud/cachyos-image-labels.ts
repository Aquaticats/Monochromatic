/**
 Name and labels of the plain CachyOS image mvm keeps at Google Cloud.

 The image's `mvm` label holds `cachyos-plain` rather than `true`: a create of
 a mvm that knows nothing of CachyOS lists `labels.mvm=true` and boots the
 newest image it finds as its Ubuntu dev-tools image, so it must not find this
 one there.

 @module
 */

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
 Characters of the digest the image's name and label carry.
 */
const DIGEST_LENGTH = 12;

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

//endregion Labels and names
