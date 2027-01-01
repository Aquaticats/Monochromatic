/**
 The tags and name of the dev-tools image the AWS backend bakes and keeps.

 Every image mvm makes carries `mvm=true`, the time it was made, the base image
 and the recipe digest in its tags, as the Google Cloud image does, so a run can tell mvm's
 images from every other image in the account. The tag value rule is Amazon's:
 letters, digits, spaces and `+ - = . _ : / @`, at most 256 characters.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type { StoredCloudImage, } from '../stored-cloud-images/index.ts';

//region Constants

/**
 Tag key every image and snapshot mvm makes carries, with the value `true`.
 */
export const AWS_MVM_IMAGE_TAG_KEY: string = 'mvm';

/**
 Tag key holding the time the image was made, in milliseconds since the Unix
 epoch.
 */
export const AWS_STORED_IMAGE_MADE_AT_TAG: string = 'mvm-image-made-at';

/**
 Tag key holding the digest of the recipe and pins.
 */
export const AWS_STORED_IMAGE_DIGEST_TAG: string = 'mvm-image-digest';

/**
 Tag key holding the base image the image was baked from.
 */
export const AWS_STORED_IMAGE_BASE_TAG: string = 'mvm-image-base';

/**
 Prefix of every dev-tools image name mvm makes.
 */
export const AWS_STORED_IMAGE_NAME_PREFIX: string = 'mvm-devtools-';

/**
 Longest Amazon EC2 image name, in characters.
 */
const MAX_IMAGE_NAME_LENGTH = 128;

/**
 Hexadecimal characters of the recipe digest a name carries.
 */
const NAME_DIGEST_LENGTH = 12;

/**
 Hexadecimal characters of the recipe digest the bake machine name carries.
 */
const MACHINE_NAME_DIGEST_LENGTH = 8;

//endregion Constants

//region Tags and names

/**
 One tag as Amazon takes it.
 */
export type AwsImageTag = {
  readonly Key: string;
  readonly Value: string;
};

/**
 The tags one dev-tools image and its snapshot carry: mvm's tag, the time it
 was made, the base image and the recipe digest.

 @param base - base image the image is baked from

 @param digest - hexadecimal recipe digest

 @param madeAtMs - time the image is made, in milliseconds since the Unix epoch

 @returns the tags

 @example
 ```ts
 awsStoredImageTags({ base: 'ubuntu-resolute-26.04-amd64', digest: '0123456789abcdef', madeAtMs: 1_767_000_000_000 });
 ```
 */
export function awsStoredImageTags({
  base,
  digest,
  madeAtMs,
}: {
  readonly base: string;
  readonly digest: string;
  readonly madeAtMs: number;
},): readonly AwsImageTag[] {
  if (base === '')
    throw new Error('a stored AWS dev-tools image needs a base image for its tag',);
  if (digest === '')
    throw new Error('a stored AWS dev-tools image needs a recipe digest for its tag',);
  return [
    {
      Key: AWS_MVM_IMAGE_TAG_KEY,
      Value: 'true',
    },
    {
      Key: AWS_STORED_IMAGE_BASE_TAG,
      Value: base,
    },
    {
      Key: AWS_STORED_IMAGE_MADE_AT_TAG,
      Value: String(madeAtMs,),
    },
    {
      Key: AWS_STORED_IMAGE_DIGEST_TAG,
      Value: digest,
    },
  ];
}

/**
 The name one dev-tools image carries: its date and clock time in UTC and the
 first characters of the recipe digest, as the Google Cloud image is named.

 @param digest - hexadecimal recipe digest

 @param nowMs - time the image is made, in milliseconds since the Unix epoch

 @returns the image name

 @throws Error when the resulting name exceeds Amazon's limit

 @example
 ```ts
 awsStoredImageNameOf({ digest: '0123456789abcdef0123456789abcdef', nowMs: Date.UTC(2026, 11, 23, 12) });
 // 'mvm-devtools-20261223t120000z-0123456789ab'
 ```
 */
export function awsStoredImageNameOf({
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
   Date and time parts of the ISO timestamp.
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
  const name = `${AWS_STORED_IMAGE_NAME_PREFIX}${stamp}-${digest.slice(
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
 The name, without mvm's prefix, of the small temporary machine one bake makes.

 @param digest - hexadecimal recipe digest

 @param nowMs - time the bake starts, in milliseconds since the Unix epoch

 @returns the instance name under mvm's prefix

 @throws Error when the resulting name exceeds Amazon's limit

 @example
 ```ts
 awsBakeMachineNameOf({ digest: '0123456789abcdef0123456789abcdef', nowMs: 1_767_000_000_000 });
 // 'bake-01234567-1767000000000'
 ```
 */
export function awsBakeMachineNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  return `bake-${digest.slice(
    0,
    MACHINE_NAME_DIGEST_LENGTH,
  )}-${String(nowMs,)}`;
}

//endregion Tags and names

//region Reading

/**
 The tags of one image read from an `ec2 describe-images` record.

 @param raw - tags field of the record

 @returns tags by key

 @example
 ```ts
 awsImageTagsOf([{ Key: 'mvm', Value: 'true' }]); // Map { 'mvm' => 'true' }
 ```
 */
export function awsImageTagsOf(raw: unknown,): ReadonlyMap<string, string> {
  /**
   Tags keyed by their key.
   */
  const tags = new Map<string, string>();
  if (!Array.isArray(raw,))
    return tags;
  for (const entry of raw) {
    if (!isRecord(entry,)) continue;
    /**
     Key of this tag entry.
     */
    const key = entry.Key;
    /**
     Value of this tag entry.
     */
    const value = entry.Value;
    if (((typeof key) === 'string') && ((typeof value) === 'string'))
      tags.set(
        key,
        value,
      );
  }
  return tags;
}

/**
 Sentinel for tags of an image that does not carry mvm's tag.
 */
export const AWS_IMAGE_NOT_MVMS: unique symbol = Symbol('returned when an AWS image does not carry mvm\'s tag');

/**
 Whether tag text is a run of decimal digits holding a number.

 @param text - made-at tag text

 @returns whether it is one or more ASCII digits
 */
function isDecimalDigits(text: string,): boolean {
  if (text === '') return false;
  return text.split('',)
    .every(function isDigit(character,) {
      return (character >= '0') && (character <= '9');
    },);
}

/**
 The stored-image facts an image's tags name, or {@link AWS_IMAGE_NOT_MVMS}
 when the image does not carry mvm's tag.

 @param name - provider image name

 @param tags - image tags

 @returns the stored-image facts, or {@link AWS_IMAGE_NOT_MVMS} for another account's image

 @example
 ```ts
 const facts = awsStoredImageOfTags({ name: 'mvm-devtools-20261223t120000z-0123456789ab', tags: awsImageTagsOf([{ Key: 'mvm', Value: 'true' }]) });
 ```
 */
export function awsStoredImageOfTags({
  name,
  tags,
}: {
  readonly name: string;
  readonly tags: ReadonlyMap<string, string>;
},): StoredCloudImage | typeof AWS_IMAGE_NOT_MVMS {
  if (tags.get(AWS_MVM_IMAGE_TAG_KEY,) !== 'true')
    return AWS_IMAGE_NOT_MVMS;
  /**
   Made-at tag text, empty when absent.
   */
  const raw = tags.get(AWS_STORED_IMAGE_MADE_AT_TAG,) ?? '';
  /**
   Time the image was made, or NaN when the tag names none.
   */
  const madeAtMs = (isDecimalDigits(raw,)) ? Math.trunc(Number(raw,),) : Number.NaN;
  /**
   Base image tag text, empty when absent.
   */
  const base = tags.get(AWS_STORED_IMAGE_BASE_TAG,) ?? '';
  return {
    ...((base === '') ? {} : { base, }),
    digest: tags.get(AWS_STORED_IMAGE_DIGEST_TAG,) ?? '',
    madeAtMs,
    madeByMvm: true,
    name,
  };
}

//endregion Reading
