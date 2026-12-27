/**
 Recognizes the characters PowerShell 7 reads as single or double quotes.

 PowerShell 7.7.1 reads U+2018, U+2019, U+201A and U+201B like an apostrophe,
 and U+201C, U+201D and U+201E like a double quote,
 both to open and close a quoted string and around here-string bodies.
 Both quote classes also accept any two quote characters of one class as an escaped quote.

 @module
 */

//region Constants

/**
 Characters PowerShell reads as a single quote, ASCII and typographic alike.
 */
const SINGLE_QUOTE_CHARACTERS: ReadonlySet<string> = new Set([
  '\'',
  '\u2018',
  '\u2019',
  '\u201A',
  '\u201B',
]);

/**
 Characters PowerShell reads as a double quote, ASCII and typographic alike.
 */
const DOUBLE_QUOTE_CHARACTERS: ReadonlySet<string> = new Set([
  '"',
  '\u201C',
  '\u201D',
  '\u201E',
]);

//endregion Constants

//region Reads

/**
 Reports whether one character opens or closes a single-quoted PowerShell string.

 @param character - character to inspect

 @returns whether PowerShell reads the character as a single quote

 @example
 ```ts
 isPowerShellSingleQuote('\u2018'); // true
 isPowerShellSingleQuote('"'); // false
 ```
 */
function isPowerShellSingleQuote(character: string,): boolean {
  return SINGLE_QUOTE_CHARACTERS.has(character,);
}

/**
 Reports whether one character opens or closes a double-quoted PowerShell string.

 @param character - character to inspect

 @returns whether PowerShell reads the character as a double quote

 @example
 ```ts
 isPowerShellDoubleQuote('\u201D'); // true
 isPowerShellDoubleQuote('\''); // false
 ```
 */
function isPowerShellDoubleQuote(character: string,): boolean {
  return DOUBLE_QUOTE_CHARACTERS.has(character,);
}

/**
 Reports whether one character is a single or double quote in PowerShell.

 @param character - character to inspect

 @returns whether PowerShell reads the character as either quote

 @example
 ```ts
 isPowerShellQuote('\u201E'); // true
 isPowerShellQuote('$'); // false
 ```
 */
function isPowerShellQuote(character: string,): boolean {
  return isPowerShellSingleQuote(character,)
    || isPowerShellDoubleQuote(character,);
}

/**
 Reports whether one character continues a doubled quote inside a quoted string.

 @param quote - quote character that opened the string

 @param next - character following another quote inside the string

 @returns whether the two characters escape a literal copy of the next one

 @example
 ```ts
 continuesPowerShellQuote({ quote: '\u2018', next: '\u2019' }); // true
 ```
 */
function continuesPowerShellQuote({
  quote,
  next,
}: {
  readonly quote: string;
  readonly next: string;
},): boolean {
  if (isPowerShellSingleQuote(quote,))
    return isPowerShellSingleQuote(next,);
  if (isPowerShellDoubleQuote(quote,))
    return isPowerShellDoubleQuote(next,);
  return false;
}

//endregion Reads

export {
  continuesPowerShellQuote,
  isPowerShellDoubleQuote,
  isPowerShellQuote,
  isPowerShellSingleQuote,
};
