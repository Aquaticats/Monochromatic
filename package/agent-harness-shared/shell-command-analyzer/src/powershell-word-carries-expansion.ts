/**
 Reads whether one PowerShell word's source spelling computes part of its value at run time.

 PowerShell expands variables and subexpressions with `$` outside single quotes,
 and parenthesized expressions compute a path too.
 A single-quoted string and a `@'...'@` here-string are literal,
 while an expandable double-quoted string and `@"..."@` here-string expand `$`.
 A backtick protects the next character.

 @module
 */

import {
  BACKTICK,
  DOLLAR_SIGN,
  DOUBLE_QUOTE,
  HERE_STRING_MARKER,
  PARENTHESIS,
  SINGLE_QUOTE,
} from './shell-script-syntax-characters.ts';

//region Readers

/**
 Checks one expandable region for an unescaped expansion start.

 @param text - region text after its opening quote

 @returns whether the region expands at run time

 @example
 ```ts
 powershellExpandableTextCarriesExpansion('hello $name');
 ```
 */
function powershellExpandableTextCarriesExpansion(text: string,): boolean {
  for (let index = 0; index < text.length; index += 1) {
    /**
     Character at the inspected offset.
     */
    const character = text.charAt(index,);
    if (character === BACKTICK) {
      index += 1;
      continue;
    }
    if (character === DOLLAR_SIGN)
      return true;
  }
  return false;
}

/**
 Reports whether one PowerShell word's source spelling computes part of its value at run time.

 @param sourceText - word as written, including its quotes and escapes

 @returns whether PowerShell would compute part of this word at run time

 @example
 ```ts
 powerShellWordCarriesExpansion('"$d"'); // true
 powerShellWordCarriesExpansion("'$d'"); // false
 powerShellWordCarriesExpansion('(Join-Path $a b)'); // true
 ```
 */
function powerShellWordCarriesExpansion(sourceText: string,): boolean {
  return (function readsPowerShellWord(): boolean {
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
      if ((quote === '') && (index === 0)
        && (character === HERE_STRING_MARKER)
        && ((next === SINGLE_QUOTE) || (next === DOUBLE_QUOTE))) {
        /**
         Offset just after the opening here-string line.
         */
        const newlineOffset = sourceText.indexOf(
          '\n',
          index + 2,
        );
        if (newlineOffset !== (-1)) {
          /**
           Offset where the closing line starts, or the end when none is found.
           */
          let closeStart = sourceText.length;
          for (let lineStart = newlineOffset + 1; lineStart < sourceText.length;) {
            if ((sourceText.charAt(lineStart,) === next)
              && (sourceText.charAt(lineStart + 1,) === HERE_STRING_MARKER)) {
              closeStart = lineStart;
              break;
            }
            /**
             Offset of the line break ending the inspected line, or -1 when none follows.
             */
            const lineEnd = sourceText.indexOf(
              '\n',
              lineStart,
            );
            if (lineEnd === (-1))
              break;
            lineStart = lineEnd + 1;
          }
          if (next === DOUBLE_QUOTE) {
            /**
             Here-string body without its closing line.
             */
            const body = sourceText.slice(
              newlineOffset + 1,
              closeStart,
            );
            if (powershellExpandableTextCarriesExpansion(body,))
              return true;
          }
          index = closeStart + 1;
          continue;
        }
      }
      if (quote === SINGLE_QUOTE) {
        if ((character === SINGLE_QUOTE) && (next === SINGLE_QUOTE)) {
          index += 1;
          continue;
        }
        if (character === SINGLE_QUOTE)
          quote = '';
        continue;
      }
      if (character === BACKTICK) {
        index += 1;
        continue;
      }
      if (quote === DOUBLE_QUOTE) {
        if (character === DOUBLE_QUOTE) {
          quote = '';
          continue;
        }
        if (character === DOLLAR_SIGN)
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
      if ((character === DOLLAR_SIGN) || (character === PARENTHESIS))
        return true;
    }
    return false;
  })();
}

//endregion Readers

export { powerShellWordCarriesExpansion, };
