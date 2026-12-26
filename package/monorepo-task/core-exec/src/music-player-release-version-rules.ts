/**
 The version rules of the "Detect version bump" step of `.github/workflows/music-player-release.yml`: reading the product
 version out of a Cargo manifest, computing its Android versionCode, and refusing the versions a release cannot publish.

 One version for the product: plain `MAJOR.MINOR.PATCH` with minor and patch at most 99, so the Android versionCode
 (`major * 10000 + minor * 100 + patch`) is unique and never decreases, the two manifests agree, and a version never goes
 down.

 @module
 */

import {
  say,
  StepExitError,
} from './github-actions-step-support.ts';

//region Constants and pure rules

/**
 The desktop manifest, which holds the product version every release names.
 */
export const DESKTOP_MANIFEST = 'package/music-player/desktop-app/Cargo.toml';

/**
 The Android native manifest, whose version must match the desktop one.
 */
export const ANDROID_MANIFEST = 'package/music-player/android-app/rust/Cargo.toml';

/**
 The number of dot-separated parts a plain version has.
 */
const VERSION_PART_COUNT = 3;

/**
 The weight a major version carries in the Android versionCode.
 */
const VERSION_CODE_MAJOR_WEIGHT = 10_000;

/**
 The weight a minor version carries in the Android versionCode.
 */
const VERSION_CODE_MINOR_WEIGHT = 100;

/**
 Whether a character is an ASCII digit.

 @param character - The single character to test

 @returns Whether it is `0` to `9`

 @example
 ```ts
 const digit = isAsciiDigit('7',); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether text is one or more ASCII digits.

 @param text - The text to test

 @returns Whether every character is an ASCII digit and there is one

 @example
 ```ts
 const digits = isDigits('115',); // true
 ```
 */
function isDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!isAsciiDigit(character,))
      return false;
  }
  return true;
}

/**
 Whether text is a plain decimal number without a leading zero, which `MAJOR`, `MINOR` and `PATCH` must be.

 @param text - The text to test

 @returns Whether it is digits with no leading zero unless it is `0`

 @example
 ```ts
 const plain = isPlainDecimal('12',); // true
 ```
 */
function isPlainDecimal(text: string,): boolean {
  return isDigits(text,) && ((text === '0') || (!text.startsWith('0')));
}

/**
 Whether a version is plain `MAJOR.MINOR.PATCH` with minor and patch at most 99.

 @param version - The version text to test

 @returns Whether the product may publish under it

 @example
 ```ts
 const plain = isProductVersion('0.1.21',); // true
 ```
 */
export function isProductVersion(version: string,): boolean {
  /**
   The version's dot-separated parts.
   */
  const parts = version.split('.',);
  if (parts.length !== VERSION_PART_COUNT)
    return false;
  /**
   The major, minor and patch texts, any of which is absent when the split left fewer parts.
   */
  const [major, minor, patch,] = parts;
  if ((major === undefined) || (minor === undefined)
    || (patch === undefined))
    return false;
  /**
   The largest minor version the versionCode's minor weight can hold.
   */
  const maxMinor = (VERSION_CODE_MAJOR_WEIGHT / VERSION_CODE_MINOR_WEIGHT) - 1;
  /**
   The largest patch version the versionCode's minor weight can hold.
   */
  const maxPatch = VERSION_CODE_MINOR_WEIGHT - 1;
  return isPlainDecimal(major,)
    && isPlainDecimal(minor,)
    && isPlainDecimal(patch,)
    && (Number(minor,) <= maxMinor)
    && (Number(patch,) <= maxPatch);
}

/**
 Whether a version has three numeric parts, which an earlier version only has to do to compare.

 @param version - The version text to test

 @returns Whether it has three dot-separated runs of digits

 @example
 ```ts
 const earlier = isEarlierVersion('00.1.21',); // true
 ```
 */
function isEarlierVersion(version: string,): boolean {
  /**
   The version's dot-separated parts.
   */
  const parts = version.split('.',);
  return (parts.length === VERSION_PART_COUNT) && parts.every(isDigits,);
}

/**
 Reads the value of the first `version = "..."` line of the `[package]` table of one manifest text.

 @param manifest - The whole manifest text

 @returns The version text, or the empty string when the manifest has no such line

 @example
 ```ts
 const version = packageVersion('[package]\nversion = "0.1.15"\n',); // '0.1.15'
 ```
 */
export function packageVersion(manifest: string,): string {
  /**
   The manifest's own lines.
   */
  const lines = manifest.split('\n',);
  /**
   Where the `[package]` table starts, or -1 when the manifest has none.
   */
  const packageLine = lines.indexOf('[package]',);
  if (packageLine === (-1))
    return '';
  /**
   Where the table after `[package]` starts, or -1 when `[package]` is the last table.
   */
  const nextTable = lines.findIndex(function startsTable(
    line: string,
    index: number,
  ): boolean {
    return (index > packageLine) && line.startsWith('[',);
  },);
  /**
   Where the `[package]` table ends.
   */
  const end = nextTable === (-1) ? lines.length : nextTable;
  /**
   The first line of the table that declares `version = `.
   */
  const versionLine = lines.slice(
    packageLine + 1,
    end,
  )
    .find(function declaresVersion(line: string,): boolean {
      return line.startsWith('version = ',);
    },);
  if (versionLine === undefined)
    return '';
  /**
   The fields of the version line split on double quotes, whose second field is the version text.
   */
  const fields = versionLine.split('"',);
  return fields[1] ?? '';
}

/**
 Computes the Android versionCode of a version: major times 10000, minor times 100, plus patch.

 @param version - The version text

 @returns The versionCode number

 @example
 ```ts
 const code = versionCode('0.1.15',); // 115
 ```
 */
export function versionCode(version: string,): number {
  /**
   The version's three dot-separated numbers.
   */
  const [major = 0, minor = 0, patch = 0,] = version.split('.',)
    .map(Number,);
  return (major * VERSION_CODE_MAJOR_WEIGHT) + (minor * VERSION_CODE_MINOR_WEIGHT)
    + patch;
}

/**
 Says whether text holds a character other than ASCII whitespace, as `grep --quiet '[^[:space:]]'` asks of a file.

 @param text - The file's whole text

 @returns Whether a non-whitespace character stands in it

 @example
 ```ts
 const written = hasNonWhitespace('  \n\t',); // false
 ```
 */
export function hasNonWhitespace(text: string,): boolean {
  for (const character of text) {
    if (!' \t\n\v\f\r'.includes(character,))
      return true;
  }
  return false;
}

/**
 Fails the step when the two manifest versions or the version order break a release rule.

 @param after - Product version the desktop manifest holds now

 @param android - Product version the Android manifest holds now

 @param before - Product version the commit before a push held, empty when there was none

 @throws {@link StepExitError} With status 1 and the error line naming the input and the repair

 @example
 ```ts
 checkVersionRules({ after: '0.1.15', android: '0.1.15', before: '0.1.14', },);
 ```
 */
export function checkVersionRules(
  {
    after,
    android,
    before,
  }: {
    readonly after: string;
    readonly android: string;
    readonly before: string;
  },
): void {
  // One version for the product: it must be plain MAJOR.MINOR.PATCH so the Android versionCode
  // (major*10000 + minor*100 + patch) is unique and never decreases.
  if (!isProductVersion(after,)) {
    say(
      `::error::Version '${after}' in ${DESKTOP_MANIFEST} must be MAJOR.MINOR.PATCH with minor and patch at most 99.`,
    );
    throw new StepExitError(1,);
  }
  if (android !== after) {
    say(
      `::error::Version mismatch: ${DESKTOP_MANIFEST} has '${after}' but ${ANDROID_MANIFEST} has '${android}'. Bump both.`,
    );
    throw new StepExitError(1,);
  }
  /**
   The versionCode of the current version.
   */
  const code = versionCode(after,);
  if ((before !== '') && (before !== after)
    && isEarlierVersion(before,)
    && (versionCode(before,) >= code))
    {
    say(
      `::error::Version went from '${before}' to '${after}'; it must increase, or the Android versionCode would not.`,
    );
    throw new StepExitError(1,);
  }
}

//endregion Constants and pure rules
