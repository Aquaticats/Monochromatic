/**
 Reads whether one fish word's source spelling computes part of its value at run time.

 Fish expands variables with `$`, command substitutions with `(...)` outside quotes
 and `$(...)` inside double quotes, while single quotes are literal and a backslash
 protects the next character. A word carrying any of those is refused as a deletion target.

 @module
 */

import {
  BACKSLASH,
  DOLLAR_SIGN,
  DOUBLE_QUOTE,
  PARENTHESIS,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Readers

/**
 Reports whether one fish word's source spelling computes part of its value at run time.

 @param sourceText - word as written, including its quotes and escapes

 @returns whether fish would compute part of this word at run time

 @example
 ```ts
 fishWordCarriesExpansion('"$d"'); // true
 fishWordCarriesExpansion("'$d'"); // false
 fishWordCarriesExpansion('(pwd)/x'); // true
 ```
 */
function fishWordCarriesExpansion(sourceText: string,): boolean {
  return (function readsFishWord(): boolean {
    /**
     Quote region the scan is inside.
     */
    let quote = '';
    for (let index = 0; index < sourceText.length; index += 1) {
      /**
       Character at the inspected offset.
       */
      const character = sourceText.charAt(index,);
      /**
       Character after it, or empty text at the end.
       */
      const next = sourceText.charAt(index + 1,);
      if (quote === SINGLE_QUOTE) {
        if ((character === BACKSLASH)
          && ((next === SINGLE_QUOTE) || (next === BACKSLASH))) {
          index += 1;
          continue;
        }
        if (character === SINGLE_QUOTE)
          quote = '';
        continue;
      }
      if (character === BACKSLASH) {
        index += 1;
        continue;
      }
      if (quote === DOUBLE_QUOTE) {
        if (character === DOUBLE_QUOTE) {
          quote = '';
          continue;
        }
        if ((character === DOLLAR_SIGN) && (next === PARENTHESIS))
          return true;
        if ((character === DOLLAR_SIGN) && (next.length > 0)
          && (next !== DOUBLE_QUOTE))
          return true;
        continue;
      }
      if (character === SINGLE_QUOTE) {
        quote = SINGLE_QUOTE;
        continue;
      }
      if (character === DOUBLE_QUOTE) {
        quote = DOUBLE_QUOTE;
        continue;
      }
      if (character === PARENTHESIS)
        return true;
      if ((character === DOLLAR_SIGN) && (next.length > 0))
        return true;
    }
    return false;
  })();
}

//endregion Readers

export { fishWordCarriesExpansion, };
