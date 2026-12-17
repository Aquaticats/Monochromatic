/**
 Numeric pieces shared by parsing IPv4 and IPv6 addresses.

 @module
 */

/**
 Address family number of IPv4.
 */
export const IPV4_FAMILY = 4;

/**
 Address family number of IPv6.
 */
export const IPV6_FAMILY = 6;

/**
 Either address family number.
 */
export type IpFamily = typeof IPV4_FAMILY | typeof IPV6_FAMILY;

/**
 Bytes in an IPv4 address.
 */
export const IPV4_BYTES = 4;

/**
 Bytes in an IPv6 address.
 */
export const IPV6_BYTES = 16;

/**
 Number of values one byte can hold.
 */
export const BYTE_VALUES = 256;

/**
 Highest value of one IPv4 octet.
 */
export const MAX_OCTET = 255;

/**
 Highest value of one IPv6 group.
 */
export const MAX_GROUP_VALUE = 65_535;

/**
 Groups in an IPv6 address.
 */
export const IPV6_GROUPS = 8;

/**
 Most hexadecimal digits in one IPv6 group.
 */
export const MAX_GROUP_DIGITS = 4;

/**
 Bits in one byte.
 */
export const BITS_PER_BYTE = 8;

/**
 Largest IPv4 prefix length.
 */
export const MAX_IPV4_PREFIX = 32;

/**
 Largest IPv6 prefix length.
 */
export const MAX_IPV6_PREFIX = 128;

/**
 First byte of the all-zero prefix of an IPv4-mapped IPv6 address.
 */
export const MAPPED_PREFIX_ZEROES = 10;

/**
 Byte holding `0xff` in an IPv4-mapped IPv6 address.
 */
export const OCTET_FF = 255;

/**
 Number of bytes in an IPv4-mapped address.
 */
export const IPV4_MAPPED_BYTES = 4;

/**
 Index of an address's second byte.
 */
export const SECOND_BYTE = 1;

/**
 Index of an address's third byte.
 */
export const THIRD_BYTE = 2;

/**
 Index of an address's fourth byte.
 */
export const FOURTH_BYTE = 3;

/**
 Base of decimal numbers.
 */
export const DECIMAL_BASE = 10;

/**
 Base of hexadecimal digits.
 */
export const HEX_BASE = 16;

/**
 Code point of digit `'0'`.
 */
const DIGIT_ZERO = 48;

/**
 Code point of digit `'9'`.
 */
const DIGIT_NINE = 57;

/**
 Code point of lowercase `'a'`.
 */
const LETTER_A = 97;

/**
 Code point of lowercase `'f'`.
 */
const LETTER_F = 102;

/**
 Code point of uppercase `'A'`.
 */
const LETTER_UPPER_A = 65;

/**
 Code point of uppercase `'F'`.
 */
const LETTER_UPPER_F = 70;

/**
 Hex letter offset from decimal `10`.
 */
const HEX_LETTER_OFFSET = 10;

/**
 Value returned for invalid input.
 */
export const INVALID = -1;

/**
 Reports whether a code point is a decimal digit.

 @param code - Character code.

 @returns Whether it is `0` to `9`.

 @example
 ```ts
 isDigit({ code: 48 }); // true
 ```
 */
function isDigit({ code, }: { readonly code: number; },): boolean {
  return (code >= DIGIT_ZERO) && (code <= DIGIT_NINE);
}

/**
 Value of one hexadecimal character.

 @param code - Character code.

 @returns Digit value, or negative one for another character.

 @example
 ```ts
 hexValue({ code: 97 }); // 10
 ```
 */
function hexValue({ code, }: { readonly code: number; },): number {
  if ((code >= DIGIT_ZERO) && (code <= DIGIT_NINE))
    return code - DIGIT_ZERO;
  if ((code >= LETTER_A) && (code <= LETTER_F))
    return (code - LETTER_A) + HEX_LETTER_OFFSET;
  if ((code >= LETTER_UPPER_A) && (code <= LETTER_UPPER_F))
    return (code - LETTER_UPPER_A) + HEX_LETTER_OFFSET;
  return INVALID;
}

/**
 Parses a decimal number with no sign and no leading zero.

 @param text - Decimal text.

 @returns Number value, or negative one when the text is not canonical decimal digits.

 @example
 ```ts
 parseUnsignedDecimal({ text: '255' }); // 255
 ```
 */
export function parseUnsignedDecimal({ text, }: { readonly text: string; },): number {
  if (text === '')
    return INVALID;
  if ((text.length > 1) && text.startsWith('0',))
    return INVALID;
  /**
   Accumulated value.
   */
  const value = { current: 0, };
  for (const character of text) {
    /**
     Code point of the character.
     */
    const code = character.codePointAt(0,) ?? 0;
    if (!isDigit({ code, },))
      return INVALID;
    value.current = (value.current * DECIMAL_BASE) + (code - DIGIT_ZERO);
  }
  return value.current;
}

/**
 Parses one hexadecimal group of one to four digits.

 @param text - Group text.

 @returns Group value, or negative one when invalid.

 @example
 ```ts
 parseIpv6Group({ text: 'db8' }); // 3512
 ```
 */
export function parseIpv6Group({ text, }: { readonly text: string; },): number {
  if ((text === '') || (text.length > MAX_GROUP_DIGITS))
    return INVALID;
  /**
   Accumulated group value.
   */
  const value = { current: 0, };
  for (const character of text) {
    /**
     Hex digit value of the character.
     */
    const digit = hexValue({ code: character.codePointAt(0,) ?? 0, },);
    if (digit === INVALID)
      return INVALID;
    value.current = (value.current * HEX_BASE) + digit;
  }
  return value.current;
}
