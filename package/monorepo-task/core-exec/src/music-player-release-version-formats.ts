/**
 The numeric and text forms a Music Player version takes in the files and formats that cannot carry `-alpha.N` as written.

 One version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`, read by `product-version.ts`, which the
 single-package release decision also uses. This module holds the numeric fields Android and Windows accept.
 Android's versionCode keeps the suffix `99` for the version itself and `N` for an alpha, so an alpha of a
 version is below that version and the next patch is above both. Windows's file version uses the same suffix;
 macOS's and Flatpak's version fields live with the desktop scripts that write them.

 @module
 */

import {
  type ProductVersionParts,
  readProductVersionParts,
  VERSION_CORE_PART_COUNT,
} from './product-version.ts';

//region Constants

/**
 The suffix a plain version takes in a numeric version field, which leaves 0 through 98 for alphas.
 */
export const STABLE_VERSION_SUFFIX: number = 99;

/**
 The largest alpha number a version may carry, below {@link STABLE_VERSION_SUFFIX}.
 */
export const MAXIMUM_ALPHA_NUMBER: number = STABLE_VERSION_SUFFIX - 1;

/**
 The weight of one patch version before the alpha suffix is added.
 */
const VERSION_CODE_PATCH_WEIGHT = 1;

/**
 The weight of one minor version in the version code before the suffix is added.
 */
const VERSION_CODE_MINOR_WEIGHT = 100;

/**
 The weight of one major version in the version code before the suffix is added.
 */
const VERSION_CODE_MAJOR_WEIGHT = 10_000;

/**
 The factor the Android versionCode multiplies today's number by for the alpha and version suffix.
 */
const VERSION_CODE_SUFFIX_WEIGHT = 100;

//endregion Constants


//region The version in each format

/**
 The number an alpha or a plain version takes after its own number in a numeric version field.

 @param parts - The version's numbers

 @returns The alpha number, or {@link STABLE_VERSION_SUFFIX} for a plain version

 @example
 ```ts
 const suffix = versionSuffix(readProductVersionParts('0.2.1',)!); // 99
 ```
 */
export function versionSuffix(parts: ProductVersionParts,): number {
  return parts.alphaNumber ?? STABLE_VERSION_SUFFIX;
}

/**
 Android's versionCode: today's `MAJOR.MINOR.PATCH` number times 100, plus the alpha number or 99.

 @param version - The version text

 @returns The versionCode number

 @throws {@link Error} When the text is not a product version shape

 @example
 ```ts
 const code = versionCode('0.2.1-alpha.1',); // 20101
 ```
 */
export function versionCode(version: string,): number {
  /**
   The version's numbers.
   */
  const parts = readProductVersionParts(version,);
  if (!parts.matches) {
    /**
     An earlier version's three dot-separated numbers, which may carry leading zeros.
     */
    const older = version.split('.',)
      .map(Number,);
    if ((older.length !== VERSION_CORE_PART_COUNT) || older.some(function isNotNumber(value: number,): boolean {
      return !Number.isFinite(value,);
    },))
      throw new Error(`Version '${version}' is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N`,);
    /**
     The plain number of that earlier version.
     */
    const olderPlain = ((older[0] ?? 0) * VERSION_CODE_MAJOR_WEIGHT)
      + ((older[1] ?? 0) * VERSION_CODE_MINOR_WEIGHT)
      + ((older[2] ?? 0) * VERSION_CODE_PATCH_WEIGHT);
    return (olderPlain * VERSION_CODE_SUFFIX_WEIGHT) + STABLE_VERSION_SUFFIX;
  }
  /**
   The number today's rule gives the plain version.
   */
  const plain = (parts.major * VERSION_CODE_MAJOR_WEIGHT)
    + (parts.minor * VERSION_CODE_MINOR_WEIGHT)
    + (parts.patch * VERSION_CODE_PATCH_WEIGHT);
  return (plain * VERSION_CODE_SUFFIX_WEIGHT) + versionSuffix(parts,);
}

/**
 The numeric file version Windows VERSIONINFO and Inno Setup accept: `MAJOR.MINOR.PATCH.SUFFIX`, four 16-bit numbers.

 @param version - The version text

 @returns The four-part numeric version

 @throws {@link Error} When the text is not a product version shape

 @example
 ```ts
 const numeric = windowsNumericVersion('0.2.1-alpha.1',); // '0.2.1.1'
 ```
 */
export function windowsNumericVersion(version: string,): string {
  /**
   The version's numbers.
   */
  const parts = readProductVersionParts(version,);
  if (!parts.matches)
    throw new Error(`Version '${version}' is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N`,);
  return `${String(parts.major,)}.${String(parts.minor,)}.${String(parts.patch,)}.${String(versionSuffix(parts,),)}`;
}

//endregion The version in each format
