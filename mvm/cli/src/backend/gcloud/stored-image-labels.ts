/**
 The labels, name and disk-size check of the dev-tools image the Google Cloud
 backend bakes and keeps.

 Every image mvm makes carries `mvm=true`, the time it was made, the base image
 family it was baked from and the recipe digest in its labels, so a create can
 tell mvm's images from every other image in the project and a person can read
 what it was made from. Compute Engine
 labels allow only lowercase letters, digits, underscores and hyphens in values
 of at most 63 characters (`gcloud compute images create --help`, read
 2026-12-26).

 @module
 */

import type { StoredCloudImage, } from '../stored-cloud-images/index.ts';

//region Constants

/**
 Label key every image mvm makes carries, with the value `true`.
 */
export const MVM_IMAGE_LABEL_KEY: string = 'mvm';

/**
 Label key holding the time the image was made, in milliseconds since the Unix
 epoch.
 */
export const STORED_IMAGE_MADE_AT_LABEL: string = 'mvm-image-made-at';

/**
 Label key holding the digest of the recipe and pins.
 */
export const STORED_IMAGE_DIGEST_LABEL: string = 'mvm-image-digest';

/**
 Label key holding the public image family the image was baked from.
 */
export const STORED_IMAGE_BASE_LABEL: string = 'mvm-image-base';

/**
 Longest Compute Engine label value, in characters.
 */
const MAX_LABEL_VALUE_LENGTH = 63;

/**
 Longest Compute Engine image name, in characters.
 */
const MAX_IMAGE_NAME_LENGTH = 63;

/**
 Prefix of every dev-tools image name mvm makes.
 */
export const STORED_IMAGE_NAME_PREFIX: string = 'mvm-devtools-';

/**
 Whether a character may stand in a Compute Engine label value: a lowercase
 letter, a digit, an underscore or a hyphen.

 @param character - character to inspect

 @returns whether the character is allowed

 @example
 ```ts
 isLabelValueCharacter('a'); // true
 isLabelValueCharacter('A'); // false
 ```
 */
function isLabelValueCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-');
}

/**
 Hexadecimal characters of the recipe digest a name carries.
 */
const NAME_DIGEST_LENGTH = 12;

/**
 Hexadecimal characters of the recipe digest the bake machine name carries.
 */
const MACHINE_NAME_DIGEST_LENGTH = 8;

//endregion Constants

//region Labels and names

/**
 Ensures a text can stand as a Compute Engine label value.

 @param value - candidate label value

 @param what - what the value names, for the refusal

 @throws Error when the value is empty, longer than 63 characters, or holds a character outside lowercase letters, digits, underscores and hyphens

 @example
 ```ts
 assertLabelValue({ value: '0123456789abcdef', what: 'recipe digest' });
 ```
 */
function assertLabelValue({
  value,
  what,
}: {
  readonly value: string;
  readonly what: string;
},): void {
  if ((value.length === 0) || (value.length > MAX_LABEL_VALUE_LENGTH)
    || (!value.split('',)
      .every(isLabelValueCharacter,))) {
    throw new Error(
      `${what} cannot go into a Google Cloud label: a label value is 1 to ${String(MAX_LABEL_VALUE_LENGTH,)} characters of lowercase letters, digits, underscores and hyphens, and "${value}" is not`,
    );
  }
}

/**
 The `--labels` value one dev-tools image carries: mvm's label, the time it was
 made, the base image family and the recipe digest.

 @param base - public image family the image was baked from

 @param digest - hexadecimal recipe digest

 @param madeAtMs - time the image was made, in milliseconds since the Unix epoch

 @returns the comma-separated label list

 @throws Error when the base family or digest cannot go into a label value

 @example
 ```ts
 storedImageLabels({ base: 'ubuntu-2604-lts-amd64', digest: '0123456789abcdef0123456789abcdef', madeAtMs: 1_767_000_000_000 });
 ```
 */
export function storedImageLabels({
  base,
  digest,
  madeAtMs,
}: {
  readonly base: string;
  readonly digest: string;
  readonly madeAtMs: number;
},): string {
  assertLabelValue({
    value: base,
    what: 'the base image family',
  },);
  assertLabelValue({
    value: digest,
    what: 'the recipe digest',
  },);
  return [
    `${MVM_IMAGE_LABEL_KEY}=true`,
    `${STORED_IMAGE_MADE_AT_LABEL}=${String(madeAtMs,)}`,
    `${STORED_IMAGE_BASE_LABEL}=${base}`,
    `${STORED_IMAGE_DIGEST_LABEL}=${digest}`,
  ].join(',',);
}

/**
 The name one dev-tools image carries: its date and clock time in UTC and the
 first characters of the recipe digest.

 @param digest - hexadecimal recipe digest

 @param nowMs - time the image is made, in milliseconds since the Unix epoch

 @returns the Compute Engine image name

 @throws Error when the resulting name exceeds 63 characters

 @example
 ```ts
 storedImageNameOf({ digest: '0123456789abcdef0123456789abcdef', nowMs: Date.UTC(2026, 11, 23, 12) });
 // 'mvm-devtools-20261223t120000z-0123456789ab'
 ```
 */
export function storedImageNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  /**
   ISO timestamp of the moment, such as `2026-12-23T12:34:56.789Z`.
   */
  const iso = new Date(nowMs,)
    .toISOString();
  /**
   Date and time parts of the ISO timestamp, such as `2026-12-23` and
   `12:34:56.789Z`.
   */
  const [datePart = '', timePart = '',] = iso.split('T',);
  /**
   Clock part of the ISO timestamp, without its fractional seconds.
   */
  const [clockPart = '',] = timePart.split('.',);
  /**
   Compact lowercase timestamp the name carries.
   */
  const stamp = `${datePart.split('-',)
    .join('')}t${clockPart.split(':')
      .join('')}z`;
  /**
   Complete image name.
   */
  const name = `${STORED_IMAGE_NAME_PREFIX}${stamp}-${digest.slice(
    0,
    NAME_DIGEST_LENGTH,
  )}`;
  if (name.length > MAX_IMAGE_NAME_LENGTH) {
    throw new Error(
      `the dev-tools image name ${name} exceeds ${String(MAX_IMAGE_NAME_LENGTH,)} characters`,
    );
  }
  return name;
}

/**
 The name, without mvm's prefix, of the small temporary machine one bake makes,
 unique per digest and start time so a bake never collides with a standing
 machine of its own.

 @param digest - hexadecimal recipe digest

 @param nowMs - time the bake starts, in milliseconds since the Unix epoch

 @returns the instance name a create turns into a Compute Engine machine name

 @throws Error when the resulting name exceeds 63 characters

 @example
 ```ts
 bakeMachineNameOf({ digest: '0123456789abcdef', nowMs: 1_767_000_000_000 });
 ```
 */
export function bakeMachineNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  /**
   Name without mvm's prefix.
   */
  const name = `bake-${digest.slice(
    0,
    MACHINE_NAME_DIGEST_LENGTH,
  )}-${String(nowMs,)}`;
  if (name.length > MAX_IMAGE_NAME_LENGTH) {
    throw new Error(
      `the image bake machine name ${name} exceeds ${String(MAX_IMAGE_NAME_LENGTH,)} characters`,
    );
  }
  return name;
}

//endregion Labels and names

//region Suitability

/**
 Whether a create's boot disk is large enough to start from one stored image.

 @param image - stored image the create would use

 @param bootDiskGb - boot disk size the create asks for, in gibibytes

 @returns whether the create's boot disk meets or exceeds the image's disk

 @example
 ```ts
 storedImageFitsBootDisk({ bootDiskGb: 50, image }); // true for a 50 GiB image
 ```
 */
export function storedImageFitsBootDisk({
  bootDiskGb,
  image,
}: {
  readonly bootDiskGb: number;
  readonly image: StoredCloudImage;
},): boolean {
  if (image.diskSizeGb === undefined)
    return true;
  return image.diskSizeGb <= bootDiskGb;
}

//endregion Suitability
