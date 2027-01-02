import { ShellArgumentError } from './error.ts';

/**
 Single quote character, the only character POSIX shells cannot hold inside single quotes.
 */
const singleQuote = "'";

/**
 Spelling of one single quote inside a single-quoted word: close the quote, add an escaped quote, reopen the quote.
 */
const escapedSingleQuote = String.raw`'\''`;

/**
 Shells this package quotes a command-line argument for.
 */
export type ShellName = 'bash' | 'fish' | 'pwsh' | 'zsh';

/**
 Single-quote characters that end a PowerShell single-quoted text:
 the ASCII apostrophe and the four Unicode single quotation marks that PowerShell 7 also reads as one.
 */
const POWERSHELL_SINGLE_QUOTES: ReadonlySet<string> = new Set([
  singleQuote,
  '\u2018',
  '\u2019',
  '\u201A',
  '\u201B',
],);

/**
 Spelling of one backslash inside fish single quotes.
 */
const fishBackslashEscape = String.raw`\\`;

/**
 Spelling of one single quote inside fish single quotes.
 */
const fishSingleQuoteEscape = String.raw`\'`;

/**
 Throw when a value holds a NUL character, which no process argument can hold.

 @param value - text that ends up as one shell argument

 @throws ShellArgumentError when the value holds a NUL character
 */
function refuseNul(value: string): void {
  if (value.includes('\0'))
    throw new ShellArgumentError('A shell argument cannot contain a NUL character.');
}

/**
 Encode a value as one POSIX shell word that expands to exactly the value.

 Single quotes keep every character literal, including spaces, `$`, `;`, backticks, backslashes and newlines;
 each single quote in the value is spelled `'\''`.

 @param value - text that ends up as one shell argument
 
 @returns the quoted word, safe to place anywhere a shell word may stand
 
 @throws ShellArgumentError when the value holds a NUL character, which no shell argument can hold

 @example
 ```ts
 shellQuote("it's");
 ```
 */
export function shellQuote(value: string): string {
  refuseNul(value,);
  return `${singleQuote}${value.replaceAll(
    singleQuote,
    escapedSingleQuote
  )}${singleQuote}`;
}

/**
 Encode a value as one PowerShell 7 single-quoted word that expands to exactly the value.

 In PowerShell 7 the curly single quotation marks U+2018 to U+201B end the text as `'` does,
 so all five are doubled to stand for themselves;
 every other character, a line break included, stays literal.

 @param value - text that ends up as one shell argument

 @returns the quoted word for PowerShell 7

 @throws ShellArgumentError when the value holds a NUL character, which no shell argument can hold

 @example
 ```ts
 powerShellQuote("it's");
 ```
 */
export function powerShellQuote(value: string): string {
  refuseNul(value,);
  /**
   The value with each PowerShell single-quote character doubled.
   */
  const escaped = Array.from(
    value,
    function doubleSingleQuote(character,): string {
      return POWERSHELL_SINGLE_QUOTES.has(character,) ? character + character : character;
    },
  )
    .join('',);
  return `${singleQuote}${escaped}${singleQuote}`;
}

/**
 Encode a value as one fish single-quoted word that expands to exactly the value.

 Fish single quotes read only two escapes, `\\` for a backslash and `\'` for a single quote,
 so both characters are written with a backslash before them;
 every other character, a line break included, stays literal.

 @param value - text that ends up as one fish argument

 @returns the quoted word for fish

 @throws ShellArgumentError when the value holds a NUL character, which no fish argument can hold
 */
function fishQuotedWord(value: string): string {
  refuseNul(value,);
  /**
   The value with fish's two single-quote escapes written out.
   */
  const escaped = Array.from(
    value,
    function escapeFishCharacter(character,): string {
      if (character === '\\')
        return fishBackslashEscape;
      if (character === singleQuote)
        return fishSingleQuoteEscape;
      return character;
    },
  )
    .join('',);
  return `${singleQuote}${escaped}${singleQuote}`;
}

/**
 Encode a value as one shell word for one of the four shells this repository supports,
 expanding back to exactly the value in that shell.

 Bash and zsh take the POSIX single-quoted word,
 fish escapes its backslash and single quote inside single quotes,
 and PowerShell 7 doubles every single-quote character inside single quotes.

 @param value - text that ends up as one shell argument

 @param shell - shell that reads the quoted word

 @returns the quoted word for that shell

 @throws ShellArgumentError when the value holds a NUL character, which no shell argument can hold

 @example
 ```ts
 shellQuoteForShell({ value: "it's", shell: 'pwsh' });
 ```
 */
export function shellQuoteForShell(
  {
    value,
    shell,
  }: {
    readonly value: string;
    readonly shell: ShellName;
  },
): string {
  if (shell === 'pwsh')
    return powerShellQuote(value,);
  if (shell === 'fish')
    return fishQuotedWord(value,);
  return shellQuote(value,);
}
