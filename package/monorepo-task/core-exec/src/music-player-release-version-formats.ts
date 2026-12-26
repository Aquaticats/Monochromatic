/**
 The numeric and text forms a Music Player version takes in the files and formats that cannot carry `-alpha.N` as written.

 One version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`. Android's versionCode keeps the suffix `99` for the
 version itself and `N` for an alpha, so an alpha of a version is below that version and the next patch is above both.
 Windows's file version uses the same suffix; macOS's and Flatpak's version fields live with the desktop scripts that write them.

 @module
 */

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
 How many dot-separated numbers a version has before its suffix: major, minor and patch.
 */
export const VERSION_CORE_PART_COUNT = 3;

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

//region Reading a version

/**
 The numbers of a product version, and its alpha number when it is an alpha.
 */
export type ProductVersionParts = {
  /**
   Whether the text had a product version shape.
   */
  readonly matches: true;
  /**
   Major version number.
   */
  readonly major: number;
  /**
   Minor version number.
   */
  readonly minor: number;
  /**
   Patch version number.
   */
  readonly patch: number;
  /**
   Alpha number, absent for a plain version.
   */
  readonly alphaNumber?: number;
};

/**
 What reading a version text found: its numbers, or no match.
 */
export type ProductVersionRead = ProductVersionParts | { readonly matches: false; };

/**
 Whether text is a plain decimal number without a leading zero.

 @param text - The text to test

 @returns Whether it is digits with no leading zero unless it is `0`

 @example
 ```ts
 const plain = isPlainDecimalText('12',); // true
 ```
 */
function isPlainDecimalText(text: string,): boolean {
  if (text === '')
    return false;
  if ((text.length > 1) && text.startsWith('0',))
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Reads the numbers of a product version written as `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`.

 This reads the shape only; whether a version is an alpha is the shared crate release label rule's decision.

 @param version - The version text

 @returns The four numbers, or undefined when the text has another shape

 @example
 ```ts
 const parts = readProductVersionParts('0.2.1-alpha.1',);
 ```
 */
export function readProductVersionParts(version: string,): ProductVersionRead {
  /**
   The hyphens in the text; a product version has none or one followed by `alpha.N`.
   */
  const hyphen = version.indexOf('-',);
  /**
   The version before any prerelease.
   */
  const core = hyphen === (-1) ? version : version.slice(
    0,
    hyphen,
  );
  /**
   The dot-separated core numbers.
   */
  const coreParts = core.split('.',);
  if ((coreParts.length !== VERSION_CORE_PART_COUNT) || (!coreParts.every(isPlainDecimalText,)))
    return { matches: false, };
  /**
   The major, minor and patch texts.
   */
  const [majorText, minorText, patchText,] = coreParts;
  if ((majorText === undefined)
    || (minorText === undefined)
    || (patchText === undefined))
    return { matches: false, };
  if (hyphen === (-1)) {
    return {
      matches: true,
      major: Number(majorText,),
      minor: Number(minorText,),
      patch: Number(patchText,),
    };
  }
  /**
   The prerelease text after the hyphen.
   */
  const prerelease = version.slice(hyphen + 1,);
  if (!prerelease.startsWith('alpha.',))
    return { matches: false, };
  /**
   The alpha number text.
   */
  const alphaText = prerelease.slice('alpha.'.length,);
  if (!isPlainDecimalText(alphaText,))
    return { matches: false, };
  return {
    matches: true,
    major: Number(majorText,),
    minor: Number(minorText,),
    patch: Number(patchText,),
    alphaNumber: Number(alphaText,),
  };
}

//endregion Reading a version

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
