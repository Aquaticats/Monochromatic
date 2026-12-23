/**
 Naming and reading one Beam dev-tools template: its sealed name, its
 description carrying the full recipe digest, and how a listed template record
 becomes the provider-neutral stored image the lifetime rules read.

 Beam names are limited to 24 lowercase letters, digits and hyphens
 (`https://docs.beam.cloud/v2/vm/configuration`, read on 2026-12-23), so the
 name packs the made-at time and the leading digest characters into 24
 characters while the description carries the full digest.

 @module
 */

import {
  PLAIN_UBUNTU_IMAGE_NAME,
} from '../../dev-tools-image.ts';
import type { StoredCloudImage, } from '../stored-cloud-images/index.ts';

//region Constants

/**
 Registry image name that asks for Beam's plain Ubuntu image and starts no
 stored-template read or bake.
 */
export const BEAM_PLAIN_IMAGE_NAME: string = PLAIN_UBUNTU_IMAGE_NAME;

/**
 Prefix of every mvm dev-tools template, before its packed made-at time.
 */
export const BEAM_DEVTOOLS_TEMPLATE_PREFIX = 'mvm-dt-';

/**
 Longest template name Beam accepts, from its configuration page read on
 2026-12-23.
 */
const BEAM_TEMPLATE_NAME_MAX_CHARS = 24;

/**
 Base of the packed made-at time in a template name: lower-case base 36.
 */
const TIME_RADIX = 36;

/**
 Characters the packed made-at time fills in a template name.
 */
const TEMPLATE_TIME_DIGITS = 8;

/**
 Characters the digest fills in a template name; the full digest stays in the
 description.
 */
const TEMPLATE_DIGEST_DIGITS = 8;

/**
 Characters the packed made-at time fills in a bake machine name.
 */
const MACHINE_TIME_DIGITS = 6;

/**
 Milliseconds in one second, the unit a packed bake machine time is divided from.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Longest recipe digest a template description may carry.
 */
const MAX_DIGEST_CHARS = 64;

/**
 Returned when a template name carries no well-formed time and digest.
 */
const NO_NAME_PARTS: unique symbol = Symbol('template name carries an unparsed time and digest',);

/**
 Maximum value a packed time of one width can hold.

 @param digits - base-36 digits the time fills

 @returns the largest whole number the width holds
 */
function packedTimeLimit(digits: number,): number {
  return (TIME_RADIX ** digits) - 1;
}

/**
 Whether text is lower-case hexadecimal.

 @param text - candidate digest text

 @returns whether every character is a digit or lower-case hexadecimal letter
 */
function isLowerHex(text: string,): boolean {
  if (text === '')
    return false;
  for (const c of text) {
    /**
     Whether this character is a decimal digit.
     */
    const isDigit = (c >= '0') && (c <= '9');
    /**
     Whether this character is a lower-case hexadecimal letter.
     */
    const isLetter = (c >= 'a') && (c <= 'f');
    if ((!isDigit) && (!isLetter))
      return false;
  }
  return true;
}

/**
 Formats one non-negative integer in lower-case base 36, padded to a fixed
 width.

 @param digits - width to pad to

 @param value - integer to format

 @param what - name of the value in the error when it does not fit

 @returns the padded text

 @throws Error when the value is not a whole non-negative integer that fits
 */
function packedTimeOf({
  digits,
  value,
  what,
}: {
  readonly digits: number;
  readonly value: number;
  readonly what: string;
},): string {
  if ((!Number.isSafeInteger(value,)) || (value < 0)) {
    throw new Error(`${what} must be a non-negative whole number of milliseconds`,);
  }
  if (value > packedTimeLimit(digits,)) {
    throw new Error(`${what} is too large for ${String(digits,)} base-36 characters`,);
  }
  return Math.trunc(value,)
    .toString(TIME_RADIX,)
    .padStart(
    digits,
    '0',
    );
}

//endregion Constants

//region Naming

/**
 Builds the sealed name of one Beam dev-tools template: prefix, made-at time in
 base 36 and the leading digest characters, 24 characters in all.

 @param digest - recipe digest, lower-case hexadecimal

 @param madeAtMs - time the template was made, in milliseconds since the Unix epoch

 @returns the template name

 @throws Error when the digest is not lower-case hexadecimal or the time does not fit

 @example
 ```ts
 beamDevToolsTemplateNameOf({ digest: '0123456789abcdef0123456789abcdef', madeAtMs: 1_766_000_000_000 });
 ```
 */
export function beamDevToolsTemplateNameOf({
  digest,
  madeAtMs,
}: {
  readonly digest: string;
  readonly madeAtMs: number;
},): string {
  if (!isLowerHex(digest,)) {
    throw new Error('the dev-tools recipe digest must be lower-case hexadecimal text',);
  }
  /**
   Packed made-at time in base 36.
   */
  const time = packedTimeOf({
    digits: TEMPLATE_TIME_DIGITS,
    value: madeAtMs,
    what: 'the dev-tools template made-at time',
  },);
  /**
   Name built from the parts.
   */
  const name = `${BEAM_DEVTOOLS_TEMPLATE_PREFIX}${time}-${digest.slice(
    0,
    TEMPLATE_DIGEST_DIGITS,
  )}`;
  if (name.length > BEAM_TEMPLATE_NAME_MAX_CHARS) {
    throw new Error(`the Beam dev-tools template name ${name} exceeds ${String(BEAM_TEMPLATE_NAME_MAX_CHARS,)} characters`,);
  }
  return name;
}

/**
 Builds the name of the small temporary machine one Beam dev-tools bake makes:
 `mvm-bake-`, eight digest characters and the baked time in base 36, 24
 characters in all.

 @param digest - recipe digest, lower-case hexadecimal

 @param nowMs - time the bake starts, in milliseconds since the Unix epoch

 @returns the full machine name with mvm's prefix

 @throws Error when the digest is not lower-case hexadecimal or the time does not fit

 @example
 ```ts
 beamBakeMachineNameOf({ digest: '0123456789abcdef0123456789abcdef', nowMs: 1_766_000_000_000 });
 ```
 */
export function beamBakeMachineNameOf({
  digest,
  nowMs,
}: {
  readonly digest: string;
  readonly nowMs: number;
},): string {
  if (!isLowerHex(digest,)) {
    throw new Error('the dev-tools recipe digest must be lower-case hexadecimal text',);
  }
  /**
   Packed start time in base 36.
   */
  const time = packedTimeOf({
    digits: MACHINE_TIME_DIGITS,
    value: Math.floor(nowMs / MILLISECONDS_PER_SECOND,),
    what: 'the dev-tools bake time in seconds',
  },);
  return `mvm-bake-${digest.slice(
    0,
    TEMPLATE_DIGEST_DIGITS,
  )}-${time}`;
}

/**
 Text put in a Beam dev-tools template's description: the wording that shows it
 is mvm's and the full recipe digest a listing can read back.

 @param digest - full recipe digest

 @param madeAtMs - time the template was made, in milliseconds since the Unix epoch

 @returns the description text

 @example
 ```ts
 beamDevToolsTemplateDescriptionOf({ digest: '0123', madeAtMs: 1_766_000_000_000 });
 ```
 */
export function beamDevToolsTemplateDescriptionOf({
  digest,
  madeAtMs,
}: {
  readonly digest: string;
  readonly madeAtMs: number;
},): string {
  return `mvm dev-tools template made at ${new Date(madeAtMs,)
    .toISOString()} from recipe digest ${digest}`;
}

/**
 Whether a template name belongs to mvm's dev-tools templates rather than a
 worktree run-commit template.

 @param name - template name from a Beam listing or a command

 @returns whether the name carries mvm's dev-tools prefix

 @example
 ```ts
 isBeamDevToolsTemplateName('mvm-dt-00000001-01234567'); // true
 isBeamDevToolsTemplateName('wt-0123456789ab'); // false
 ```
 */
export function isBeamDevToolsTemplateName(name: string,): boolean {
  return name.startsWith(BEAM_DEVTOOLS_TEMPLATE_PREFIX,);
}

//endregion Naming

//region Reading records

/**
 One template record read from a Beam listing.

 @example
 ```ts
 const record: BeamTemplateRecord = { name: 'wt-0123456789ab', description: '', createdAtMs: NaN };
 ```
 */
export type BeamTemplateRecord = {
  /**
   Template name Beam lists.
   */
  readonly name: string;
  /**
   Description Beam lists, empty text when none was listed.
   */
  readonly description: string;
  /**
   Creation time Beam lists, in milliseconds since the Unix epoch, or `NaN`
   when the listing carried none.
   */
  readonly createdAtMs: number;
};

/**
 Whether every character of a slice is in one allowed character range.

 @param text - text to inspect

 @param low - smallest allowed character

 @param high - largest allowed character

 @returns whether every character lies between low and high inclusive
 */
function allBetween({
  high,
  low,
  text,
}: {
  readonly high: string;
  readonly low: string;
  readonly text: string;
},): boolean {
  if (text === '')
    return false;
  for (const c of text) {
    if ((c < low) || (c > high))
      return false;
  }
  return true;
}

/**
 Reads the made-at time and leading digest out of one mvm dev-tools template
 name.

 @param name - template name to parse

 @returns the time and leading digest, or the absent sentinel when the name is
 not a well-formed dev-tools template name
 */
function namePartsOf(name: string,): {
  readonly digest: string;
  readonly madeAtMs: number;
} | typeof NO_NAME_PARTS {
  if (!name.startsWith(BEAM_DEVTOOLS_TEMPLATE_PREFIX,))
    return NO_NAME_PARTS;
  /**
   Text after the prefix, expected as a packed time, a hyphen and a digest.
   */
  const rest = name.slice(BEAM_DEVTOOLS_TEMPLATE_PREFIX.length,);
  if (rest.length !== ((2 * TEMPLATE_DIGEST_DIGITS) + 1))
    return NO_NAME_PARTS;
  /**
   Packed time text.
   */
  const timeText = rest.slice(
    0,
    TEMPLATE_TIME_DIGITS,
  );
  /**
   Separator character between the packed time and digest.
   */
  const separator = rest[TEMPLATE_TIME_DIGITS];
  /**
   Leading digest characters after the separator.
   */
  const digest = rest.slice(TEMPLATE_TIME_DIGITS + 1,);
  if (separator !== '-')
    return NO_NAME_PARTS;
  if (!allBetween({
    high: 'z',
    low: '0',
    text: timeText,
  },))
    return NO_NAME_PARTS;
  if (!allBetween({
    high: 'f',
    low: '0',
    text: digest,
  },))
    return NO_NAME_PARTS;
  /**
   Decoded time in milliseconds.
   */
  const madeAtMs = Number.parseInt(
    timeText,
    TIME_RADIX,
  );
  if (!Number.isSafeInteger(madeAtMs,))
    return NO_NAME_PARTS;
  return {
    digest,
    madeAtMs,
  };
}

/**
 Full digest carried by a Beam dev-tools template description, when one is.

 @param description - description text from a template record

 @returns the lower-case digest, or empty text when none was found
 */
function descriptionDigestOf(description: string,): string {
  /**
   Wording every description mvm writes before the digest.
   */
  const marker = 'recipe digest ';
  /**
   Position of that wording in the description, or -1 when it is absent.
   */
  const markerAt = description.toLowerCase()
    .indexOf(marker,);
  if (markerAt === (-1))
    return '';
  /**
   Text after the wording.
   */
  const rest = description.slice(markerAt + marker.length,);
  /**
   Lower-case hexadecimal characters collected from the start of the rest.
   */
  let digest = '';
  for (const c of rest.toLowerCase()) {
    if ((c < '0') || ((c > '9') && (c < 'a'))
      || (c > 'f'))
      break;
    digest += c;
  }
  if ((digest.length < TEMPLATE_DIGEST_DIGITS) || (digest.length > MAX_DIGEST_CHARS))
    return '';
  return digest;
}

/**
 Turns one listed Beam template into the provider-neutral stored image the
 lifetime rules read. A template without mvm's dev-tools prefix is never marked
 as mvm's, so the rules never use, age or remove a worktree run-commit template.

 @param record - template record from a Beam listing

 @returns the stored image description

 @example
 ```ts
 const image = storedImageOfBeamTemplateRecord({ name: 'mvm-dt-00000001-01234567', description: '', createdAtMs: NaN });
 ```
 */
export function storedImageOfBeamTemplateRecord(record: BeamTemplateRecord,): StoredCloudImage {
  /**
   Whether the name carries mvm's dev-tools prefix.
   */
  const madeByMvm = isBeamDevToolsTemplateName(record.name,);
  /**
   Time and digest the name carries, or the absent sentinel.
   */
  const parts = madeByMvm ? namePartsOf(record.name,) : NO_NAME_PARTS;
  /**
   Digest the description carries, empty when it carries none.
   */
  const describedDigest = descriptionDigestOf(record.description,);
  /**
   Full digest from the description, or the name's leading digest when the
   description carries none.
   */
  const digest = (describedDigest !== '')
    ? describedDigest
    : ((parts === NO_NAME_PARTS) ? '' : parts.digest);
  /**
   Made-at time: the exact time in the name, or the listing's creation time for
   a malformed own name.
   */
  const madeAtMs = (parts === NO_NAME_PARTS) ? record.createdAtMs : parts.madeAtMs;
  return {
    digest,
    madeAtMs,
    madeByMvm,
    name: record.name,
  };
}

//endregion Reading records
