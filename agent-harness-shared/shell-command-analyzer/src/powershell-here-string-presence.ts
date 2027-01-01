/**
 Reports whether PowerShell script text holds a here-string.

 The PowerShell lexer reads the whole text, so a here-string inside a comment or an
 ordinary string is not mistaken for one, and an opening line the lexer leaves unclosed
 still counts as a here-string the script now holds.

 @module
 */

import { isPowerShellQuote, } from './powershell-quote-characters.ts';
import {
  readPowerShellTokens,
} from './powershell-tokens.ts';

//region Constants

/**
 Character that starts a PowerShell here-string before its quote.
 */
const HERE_STRING_MARKER = '@';

/**
 Unicode name of the reason the lexer gives for an unclosed here-string.
 */
const UNTERMINATED_HERE_STRING_REASON = 'an unterminated here-string';

//endregion Constants

//region Reads

/**
 Reports whether PowerShell script text holds a here-string.

 @param text - whole text of a PowerShell script or module

 @returns whether an unquoted, uncommented here-string opens in the text

 @example
 ```ts
 holdsPowerShellHereString("$x = @'\nbody\n'@\n"); // true
 holdsPowerShellHereString("Write-Output '@'\n"); // false
 ```
 */
function holdsPowerShellHereString(text: string,): boolean {
  /**
   Lexer result for the whole text.
   */
  const read = readPowerShellTokens({ source: text, },);
  if (!read.ok)
    return read.reason === UNTERMINATED_HERE_STRING_REASON;
  return read.tokens
    .some(function isHereStringToken(token,): boolean {
      if (token.kind !== 'word')
        return false;
      /**
       Source spelling of the word token.
       */
      const { source } = token;
      if (!source.startsWith(HERE_STRING_MARKER,))
        return false;
      return isPowerShellQuote(source.charAt(1,),);
    },);
}

//endregion Reads

export { holdsPowerShellHereString, };
