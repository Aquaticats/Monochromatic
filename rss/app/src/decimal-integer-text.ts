/**
 Text check for environment numbers that must be written as a decimal integer,
 so `Number()` cannot turn an empty string, whitespace, a fractional value, or
 a hex literal into a number.
 */

/**
 Lowest character of an ASCII decimal digit.
 */
const LOWEST_DECIMAL_DIGIT = '0';

/**
 Highest character of an ASCII decimal digit.
 */
const HIGHEST_DECIMAL_DIGIT = '9';

/**
 Checks that a string is one or more ASCII decimal digits and nothing else.
 
 @param value - raw environment text to inspect
 
 @returns true when every character is an ASCII decimal digit and the text is non-empty
 
 @example
 ```ts
 isDecimalIntegerText('4112'); // true
 isDecimalIntegerText(''); // false
 ```
 */
export function isDecimalIntegerText(value: string,): boolean {
  if (value === '')
    return false;
  for (const character of value) {
    if ((character < LOWEST_DECIMAL_DIGIT)
      || (character > HIGHEST_DECIMAL_DIGIT))
      return false;
  }
  return true;
}
