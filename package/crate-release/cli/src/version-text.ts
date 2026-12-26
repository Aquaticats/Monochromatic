/**
 Decimal digits.
 */
export const decimalDigits = '0123456789';

/**
 Check that a text is non-empty and every character of it is one of the allowed characters, in one linear scan.

 Kept in this package without a workspace import so the release workflows can load the version label rule by its source
 path before any dependency is installed.

 @param text - value under test

 @param allowed - characters it may use

 @returns true when the text is non-empty and uses only allowed characters

 @example
 ```ts
 usesOnlyCharacters({ text: '12', allowed: decimalDigits }); // true
 ```
 */
export function usesOnlyCharacters({
  text,
  allowed,
}: {
  readonly text: string;
  readonly allowed: string;
}): boolean {
  if (text.length === 0)
    return false;
  /**
   Exact allowed code points for membership.
   */
  const allowedCharacters = new Set(allowed,);
  for (const character of text) {
    if (!allowedCharacters.has(character))
      return false;
  }
  return true;
}
