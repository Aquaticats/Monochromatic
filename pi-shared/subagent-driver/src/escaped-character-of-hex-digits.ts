/**
 The hexadecimal digits and Unicode bounds that a shell's escape sequence shares.

 Fish's `\x`, `\u` and `\U` escapes and PowerShell's backtick-u escape each read a fixed number of hexadecimal digits and name
 one character of Unicode. This module holds the digit question and the code point bounds once, so both readers refuse the same
 values.

 @module
 */

//region Constants

/**
 The largest Unicode code point a character escape may name.
 */
export const MAXIMUM_UNICODE_CODE_POINT = 0x10_FF_FF;

/**
 The first code point of the UTF-16 surrogate range, which names no character.
 */
export const SURROGATE_CODE_POINT_START = 0xD8_00;

/**
 The last code point of the UTF-16 surrogate range, which names no character.
 */
export const SURROGATE_CODE_POINT_END = 0xDF_FF;

//endregion Constants

/**
 Says whether a character is one of the hexadecimal digits.

 @param character - the character

 @returns whether it is a hexadecimal digit

 @example
 ```ts
 const hex = isHexDigit({ character: 'A', },); // true
 ```
 */
export function isHexDigit({ character, }: { readonly character: string },): boolean {
  return ((character >= '0') && (character <= '9'))
    || ((character >= 'a') && (character <= 'f'))
    || ((character >= 'A') && (character <= 'F'));
}

/**
 Says whether every character of a text is a hexadecimal digit.

 @param text - the text

 @returns whether it holds only hexadecimal digits

 @example
 ```ts
 const allHex = hasOnlyHexDigits({ text: '00E9', },); // true
 ```
 */
export function hasOnlyHexDigits({ text, }: { readonly text: string },): boolean {
  for (const character of text) {
    if (!isHexDigit({ character, },)) {
      return false;
    }
  }
  return true;
}

/**
 Says whether a code point names a character outside the surrogate range.

 @param codePoint - the code point a hexadecimal escape read

 @returns whether it is a Unicode character escape may name

 @example
 ```ts
 const valid = isUnicodeScalar({ codePoint: 0xE9, },); // true
 ```
 */
export function isUnicodeScalar({ codePoint, }: { readonly codePoint: number },): boolean {
  return (codePoint <= MAXIMUM_UNICODE_CODE_POINT)
    && (!((codePoint >= SURROGATE_CODE_POINT_START) && (codePoint <= SURROGATE_CODE_POINT_END)));
}
