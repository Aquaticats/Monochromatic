/**
 Decimal digits.
 */
export const decimalDigits = '0123456789';

/**
 Ascii letters and decimal digits.
 */
export const alphanumericCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';

/**
 Ascii letters and the underscore.
 */
export const wordStartCharacters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_';

/**
 Build the set of allowed characters, keeping each Unicode code point whole so membership never matches a lone UTF-16 surrogate.

 @param allowed - characters that may appear in the text

 @returns exact set of allowed code points
 */
function allowedCharacterSet(allowed: string): ReadonlySet<string> {
  return new Set(allowed,);
}

/**
 Check that a text is non-empty and every character of it is one of the allowed characters, in one linear scan.

 @param text - value under test
 
 @param allowed - characters it may use
 
 @returns true when the text is non-empty and uses only allowed characters
 
 @example
 ```ts
 usesOnly({ text: '12G', allowed: '0123456789G' });
 ```
 */
export function usesOnly({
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
  const allowedCharacters = allowedCharacterSet(allowed,);
  for (const character of text) {
    if (!allowedCharacters.has(character))
      return false;
  }
  return true;
}

/**
 Check that a text starts with one of the first characters and continues with the rest characters, in one linear scan.

 @param text - value under test
 
 @param first - characters its first character may be
 
 @param rest - characters the others may be
 
 @returns true when the text is non-empty and fits both sets
 
 @example
 ```ts
 startsThenUses({ text: 'a-b', first: 'ab', rest: 'ab-' });
 ```
 */
export function startsThenUses({
  text,
  first,
  rest,
}: {
  readonly text: string;
  readonly first: string;
  readonly rest: string;
}): boolean {
  /**
   Code points of the text, kept whole so an astral first character is one entry.
   */
  const [firstCharacter, ...restCharacters] = Array.from(text,);
  /**
   Exact code points allowed in the first position.
   */
  const firstAllowedCharacters = allowedCharacterSet(first,);
  /**
   Whether the first code point exists and belongs to the first set.
   */
  const startsWithAllowedCharacter = (firstCharacter !== undefined)
    && firstAllowedCharacters.has(firstCharacter);
  if (!startsWithAllowedCharacter)
    return false;
  if (restCharacters.length === 0)
    return true;
  return usesOnly({
    text: restCharacters.join('',),
    allowed: rest,
  },);
}

/**
 Replace every character outside the allowed characters with a hyphen, in one linear pass.

 @param text - value to sanitize
 
 @param allowed - characters kept as they are
 
 @returns the text with the same number of characters, each kept or replaced
 
 @example
 ```ts
 hyphenateOutside({ text: 'a b', allowed: 'ab' });
 ```
 */
export function hyphenateOutside({
  text,
  allowed,
}: {
  readonly text: string;
  readonly allowed: string;
}): string {
  /**
   Exact allowed code points for membership.
   */
  const allowedCharacters = allowedCharacterSet(allowed,);
  return Array.from(
    text,
    function keepOrHyphenate(character) {
      return allowedCharacters.has(character) ? character : '-';
    },
  )
    .join('');
}

/**
 Check for a positive whole number written without a sign, leading zero or fraction, short enough to be exact.

 @param text - value under test
 
 @param maximumDigits - longest accepted text
 
 @returns true for `1`, `30`; false for `0`, `007`, `1.5`, the empty text and texts over the limit
 
 @example
 ```ts
 isPositiveWholeNumber({ text: '900', maximumDigits: 10 });
 ```
 */
export function isPositiveWholeNumber({
  text,
  maximumDigits,
}: {
  readonly text: string;
  readonly maximumDigits: number;
}): boolean {
  return usesOnly({
    text,
    allowed: decimalDigits
  })
    && (!text.startsWith('0'))
    && (text.length <= maximumDigits);
}
