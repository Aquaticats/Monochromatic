/**
 Name validation shared by the backends that require a DNS-label machine name.

 @module
 */

import { VM_PREFIX, } from '../config.ts';

//region Shared DNS label helpers

/**
 Maximum length of a Beam machine or template name, `mvm-` included, in
 lowercase letters, digits and hyphens, starting and ending with a letter or
 digit (`https://docs.beam.cloud/v2/vm/configuration`, read on 2026-12-23).
 */
export const BEAM_FULL_NAME_MAX_CHARS = 24;

/**
 Maximum length of a Beam template name as passed to Beam, without mvm's
 machine prefix: Beam's SDK says "VM and artifact names are at most 24
 lowercase letters, digits and hyphens, starting with a letter"
 (`https://docs.beam.cloud/v2/vm/sdk`, read on 2026-12-26).
 */
const MAX_BEAM_TEMPLATE_NAME_LENGTH = 24;

/**
 Checks whether `c` is allowed in a hostname label body: ASCII alphanumeric or
 hyphen.

 @param c - single-character string to inspect

 @returns whether `c` is `[A-Za-z0-9-]`

 @example
 ```ts
 isHostnameChar('a'); // true
 isHostnameChar('_'); // false
 ```
 */
function isHostnameChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= 'A') && (c <= 'Z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

//endregion Shared DNS label helpers

//region Beam names

/**
 The sentence saying how Beam's name limit counts mvm's prefix and how many
 characters a person may give, shared by the early validation and the
 translation of Beam's own refusal.

 @param limit - Beam's limit on the full machine name, including mvm's prefix

 @returns the sentence naming both the full limit and the remaining characters

 @example
 ```ts
 beamNameLimitSentence(24); // 'Beam allows at most 24 characters ... Use at most 20 characters ...'
 ```
 */
export function beamNameLimitSentence(limit: number,): string {
  /**
   Characters left for the name the person gives mvm.
   */
  const available = limit - VM_PREFIX.length;
  return `Beam allows at most ${String(limit,)} characters for the full machine name including mvm's ${VM_PREFIX} prefix; mvm adds the ${VM_PREFIX} prefix before asking Beam. Use at most ${String(available,)} characters for the name you give mvm, using lowercase letters, digits or hyphens with no leading or trailing hyphen`;
}

/**
 Validates a VM name so the resulting `mvm-<name>` is a valid RFC 1123 label,
 the same rule the other cloud backends apply: non-empty, only `[A-Za-z0-9-]`,
 no leading or trailing hyphen, within the single-label length limit.

 @param name - candidate VM name without the mvm- prefix

 @throws Error when the resulting name is invalid

 @example
 ```ts
 validateBeamName('dev-01'); // OK
 validateBeamName('dev_01'); // throws (underscore)
 ```
 */
export function validateBeamName(name: string,): void {
  /**
   Full machine name; the constraints below apply to this single label.
   */
  const fullName = `${VM_PREFIX}${name}`;
  if (name.length === 0) {
    throw new Error('invalid VM name: must not be empty',);
  }
  if (fullName.length > BEAM_FULL_NAME_MAX_CHARS) {
    throw new Error(
      `invalid VM name "${name}": machine name ${fullName} exceeds Beam's name limit: ${beamNameLimitSentence(BEAM_FULL_NAME_MAX_CHARS,)}`,
    );
  }
  if (name.startsWith('-',) || name.endsWith('-',)) {
    throw new Error(
      `invalid VM name "${name}": must not start or end with a hyphen`,
    );
  }
  for (const c of name) {
    if (!isHostnameChar(c,)) {
      throw new Error(
        `invalid VM name "${name}": only letters, digits, and hyphens are allowed (no underscores or periods) for Beam machine names`,
      );
    }
  }
}


/**
 Validates a Beam template name: non-empty, only `[A-Za-z0-9-]`, no leading or
 trailing hyphen, and at most 24 characters as Beam's artifact rule says.

 @param name - candidate template name

 @throws Error when the name is invalid

 @example
 ```ts
 validateBeamTemplateName('memory-0e03e855'); // OK
 ```
 */
export function validateBeamTemplateName(name: string,): void {
  if (name.length === 0)
    throw new Error('invalid template name: must not be empty',);
  if (name.length > MAX_BEAM_TEMPLATE_NAME_LENGTH) {
    throw new Error(
      `invalid template name "${name}": template name exceeds ${String(MAX_BEAM_TEMPLATE_NAME_LENGTH,)} characters`,
    );
  }
  if (name.startsWith('-',) || name.endsWith('-',))
    throw new Error(`invalid template name "${name}": must not start or end with a hyphen`,);
  for (const c of name) {
    if (!isHostnameChar(c,))
      throw new Error(`invalid template name "${name}": only letters, digits, and hyphens are allowed for Beam template names`,);
  }
}

//endregion Beam names

//region Google Cloud names

/**
 Maximum length of a Compute Engine instance or disk name, `mvm-` included, in
 lowercase letters, digits and hyphens, starting with a letter and ending with
 a letter or digit (`https://cloud.google.com/compute/docs/instances/naming-rules`,
 read on 2026-12-25).
 */
const MAX_GCLOUD_NAME_LENGTH = 63;

/**
 Whether `c` is allowed in a Compute Engine instance name: a lowercase ASCII
 letter, a decimal digit or a hyphen.

 @param c - character to inspect

 @returns whether `c` is allowed

 @example
 ```ts
 isGcloudNameChar('a'); // true
 isGcloudNameChar('A'); // false
 ```
 */
function isGcloudNameChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

/**
 Validates a VM name so the resulting `mvm-<name>` is a valid Compute Engine
 instance name: at most 63 characters of lowercase letters, digits and hyphens,
 starting with a letter after mvm's prefix and ending with a letter or digit.

 @param name - candidate VM name without the mvm- prefix

 @throws Error when the resulting name is invalid

 @example
 ```ts
 validateGcloudName('dev-01'); // OK
 validateGcloudName('dev_01'); // throws (underscore)
 ```
 */
export function validateGcloudName(name: string,): void {
  /**
   Full Compute Engine instance name the create would use.
   */
  const fullName = `${VM_PREFIX}${name}`;
  if (name.length === 0) {
    throw new Error('invalid VM name: must not be empty',);
  }
  if (fullName.length > MAX_GCLOUD_NAME_LENGTH) {
    throw new Error(
      `invalid VM name "${name}": machine name ${fullName} exceeds ${String(MAX_GCLOUD_NAME_LENGTH,)} characters`,
    );
  }
  /**
   First character of the caller's name, which must be a lowercase letter.
   */
  const first = name.split('',)[0] ?? '';
  if (!((first >= 'a') && (first <= 'z'))) {
    throw new Error(
      `invalid VM name "${name}": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix`,
    );
  }
  if (name.endsWith('-',)) {
    throw new Error(
      `invalid VM name "${name}": Google Compute Engine names must end with a letter or digit, not a hyphen`,
    );
  }
  for (const c of name) {
    if (!isGcloudNameChar(c,)) {
      throw new Error(
        `invalid VM name "${name}": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names`,
      );
    }
  }
}

//endregion Google Cloud names
