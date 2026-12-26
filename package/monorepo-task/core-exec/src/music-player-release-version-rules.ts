/**
 The version rules of the "Detect version bump" step of `.github/workflows/music-player-release.yml`: reading the product
 version out of a Cargo manifest, computing its Android versionCode, and refusing the versions a release cannot publish.

 One version for the product: `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`, with minor and patch at most 99 and the
 alpha number at most 98. The alpha decision comes from the crate release label rule's `isAlphaVersion`, loaded from its
 source because the workflow runs before any dependency is installed. An alpha is below its version and above the version
 before it in the Android versionCode.

 @module
 */

import {
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { loadIsAlphaVersion, } from './music-player-release-alpha-version.ts';
import {
  MAXIMUM_ALPHA_NUMBER,
  macOsInfoPlistVersions,
  metainfoReleaseVersion,
  readProductVersionParts,
  versionCode,
  windowsNumericVersion,
} from './music-player-release-version-formats.ts';

export {
  macOsInfoPlistVersions,
  metainfoReleaseVersion,
  readProductVersionParts,
  versionCode,
  windowsNumericVersion,
} from './music-player-release-version-formats.ts';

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
 The weight a major version carries in the Android versionCode before the suffix is added.
 */
const VERSION_CODE_MAJOR_WEIGHT = 10_000;

/**
 The weight a minor version carries in the Android versionCode before the suffix is added.
 */
const VERSION_CODE_MINOR_WEIGHT = 100;

/**
 The largest minor version the versionCode's minor weight can hold.
 */
const MAX_MINOR_VERSION = (VERSION_CODE_MAJOR_WEIGHT / VERSION_CODE_MINOR_WEIGHT) - 1;

/**
 The largest patch version the versionCode's patch weight can hold.
 */
const MAX_PATCH_VERSION = VERSION_CODE_MINOR_WEIGHT - 1;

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
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 The shared crate release label rule that decides whether a version is an alpha.
 */
const isAlphaVersion = await loadIsAlphaVersion();

/**
 Says whether a version is an alpha, by the shape `MAJOR.MINOR.PATCH-alpha.N` and the shared crate release label rule.

 @param version - The version text to test

 @returns Whether the shared rule calls it an alpha

 @example
 ```ts
 const alpha = isAlphaProductVersion('0.2.1-alpha.1',); // true
 ```
 */
export function isAlphaProductVersion(version: string,): boolean {
  return (readProductVersionParts(version,)?.alphaNumber ?? null) !== null && isAlphaVersion(version,);
}

/**
 Whether a version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`, with the bounds the versionCode needs.

 @param version - The version text to test

 @returns Whether the product may publish under it

 @example
 ```ts
 const plain = isProductVersion('0.1.21',); // true
 ```
 */
function isProductVersion(version: string,): boolean {
  /**
   The version's numbers.
   */
  const parts = readProductVersionParts(version,);
  if (parts === undefined)
    return false;
  if ((parts.minor > MAX_MINOR_VERSION) || (parts.patch > MAX_PATCH_VERSION))
    return false;
  if (parts.alphaNumber === null)
    return true;
  // Whether the text is an alpha is the shared label rule's decision; a form that rule does not name is refused.
  if (!isAlphaProductVersion(version,))
    return false;
  return parts.alphaNumber <= MAXIMUM_ALPHA_NUMBER;
}

/**
 Whether a version has the numeric core an earlier version only has to have to compare.

 @param version - The version text to test

 @returns Whether it is three dot-separated runs of digits, optionally with an `-alpha.N` ending

 @example
 ```ts
 const earlier = isEarlierVersion('00.1.21',); // true
 ```
 */
function isEarlierVersion(version: string,): boolean {
  if (readProductVersionParts(version,) !== undefined)
    return true;
  /**
   The old version's dot-separated parts, which allow leading zeros.
   */
  const parts = version.split('.',);
  return (parts.length === 3) && parts.every(isDigits,);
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

 @param beforeTagExists - Whether the tag of the earlier version already stands in the repository

 @throws {@link StepExitError} With status 1 and the error line naming the input and the repair

 @example
 ```ts
 checkVersionRules({ after: '0.1.15', android: '0.1.15', before: '0.1.14', beforeTagExists: false, },);
 ```
 */
export function checkVersionRules(
  {
    after,
    android,
    before,
    beforeTagExists,
  }: {
    readonly after: string;
    readonly android: string;
    readonly before: string;
    readonly beforeTagExists: boolean;
  },
): void {
  if (!isProductVersion(after,)) {
    say(
      `::error::Version '${after}' in ${DESKTOP_MANIFEST} must be MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N with minor and patch at most 99 and N at most 98.`,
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
    && (versionCode(before,) >= code)) {
    /**
     The earlier and later versions' numbers.
     */
    const beforeParts = readProductVersionParts(before,);
    /**
     The later version's numbers.
     */
    const afterParts = readProductVersionParts(after,);
    /**
     Whether the change is the one allowed decrease: a plain version with no tag to an alpha of that same version.
     */
    const firstAlphaOfUntaggedVersion = (beforeParts !== undefined) && (afterParts !== undefined)
      && (beforeParts.alphaNumber === null) && (afterParts.alphaNumber !== null)
      && (beforeParts.major === afterParts.major) && (beforeParts.minor === afterParts.minor)
      && (beforeParts.patch === afterParts.patch) && (!beforeTagExists);
    if (!firstAlphaOfUntaggedVersion) {
      say(
        `::error::Version went from '${before}' to '${after}'; it must increase, or the Android versionCode would not.`,
      );
      throw new StepExitError(1,);
    }
  }
}

//endregion Constants and pure rules
