/**
 Reads the numbers of a product version written as `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`.

 Shared by the Music Player's release rules, which turn a version into the numeric fields Android and Windows
 accept, and by the release decision of one Cargo package, which only reads the shape. This reads the shape
 only; whether a version is an alpha that may be released is the caller's rule.

 Imports nothing, so a step program can import it on the runner's own Node before any workspace dependency is
 installed.

 @module
 */

//region Constants

/**
 How many dot-separated numbers a version has before its suffix: major, minor and patch.
 */
export const VERSION_CORE_PART_COUNT = 3;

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
