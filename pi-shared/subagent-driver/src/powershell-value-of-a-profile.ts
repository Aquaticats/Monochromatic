/**
 One value a PowerShell 7 profile assigns to an environment variable, read by a reader that gives the value PowerShell assigns
 or refuses the line.

 PowerShell writes an environment variable as `$env:NAME = '...'`, with a single-quoted or double-quoted string. Single quotes
 are literal except a doubled single quote. Double quotes expand variables and subexpressions and take the character after a
 backtick as an escape. A value that is not one plain string, or a double-quoted string holding a variable, is a line this
 reader refuses.

 @module
 */

import {
  hasOnlyHexDigits,
  isUnicodeScalar,
} from './escaped-character-of-hex-digits.ts';
import type { WrittenValue, } from './shell-assignments-of-a-start-up-file.ts';

//region Constants

/**
 The character PowerShell takes as an escape inside a double-quoted string.
 */
const BACKTICK = '\u0060';

/**
 What an assignment line's tail is when this reader cannot read it exactly.
 */
const TAIL_SAID = 'the line holds something after its quoted value';

/**
 The simple backtick escapes a double-quoted string takes.
 */
const PWSH_SIMPLE_ESCAPES: ReadonlyMap<string, string> = new Map([
  [
    'a',
    '\u0007',
  ],
  [
    'b',
    '\b',
  ],
  [
    'e',
    '\u001B',
  ],
  [
    'f',
    '\f',
  ],
  [
    'n',
    '\n',
  ],
  [
    'r',
    '\r',
  ],
  [
    't',
    '\t',
  ],
  [
    'v',
    '\v',
  ],
]);

/**
 The largest number of hexadecimal digits PowerShell's backtick-u escape takes between braces.
 */
const PWSH_BRACE_HEX_DIGITS = 6;

/**
 The distance from a backtick to the first character between its braces.
 */
const PWSH_BRACE_START_DISTANCE = 3;

//endregion Constants

/**
 Takes the leading spaces off a text, which a value never begins with.

 @param text - the text

 @returns the text from its first character that is not a space or a tab
 */
function trimmedAtTheStart({ text, }: { readonly text: string },): string {
  /**
   The place the leading spaces end, in a holder so the loop names its own state.
   */
  const place: { start: number } = { start: 0, };
  while ((place.start < text.length) && ((text[place.start] === ' ') || (text[place.start] === '\t'))) {
    place.start += 1;
  }
  return text.slice(place.start,);
}

/**
 Says whether a text has nothing after it but spaces or a comment.

 @param text - what follows the value

 @returns whether the line ends there
 */
function onlySpacesOrAComment({ text, }: { readonly text: string },): boolean {
  /**
   The text without its leading spaces.
   */
  const rest = trimmedAtTheStart({ text, },);
  return rest.startsWith('#',) || (rest.trim() === '');
}

/**
 Reads a single-quoted PowerShell value, where a doubled single quote is the only escape.

 @param written - the text after the equals sign

 @returns the value, or why this reader refuses the line
 */
function singleQuotedPwshValue({ written, }: { readonly written: string },): WrittenValue {
  /**
   The characters of the value.
   */
  const characters: string[] = [];
  for (let index = 1; index < written.length; index += 1) {
    /**
     The character being read.
     */
    const character = written[index] ?? '';
    if (character !== '\'') {
      characters.push(character,);
      continue;
    }
    if (written[index + 1] === '\'') {
      characters.push('\'',);
      index += 1;
      continue;
    }
    return onlySpacesOrAComment({ text: written.slice(index + 1,), },)
      ? { value: characters.join('',), }
      : { notUnderstood: TAIL_SAID, };
  }
  return { notUnderstood: 'the quoted value does not close', };
}

/**
 Reads one backtick escape inside a PowerShell double-quoted string.

 @param written - the string being read

 @param at - the index of the backtick

 @returns the characters, the next index, or why this reader refuses the line
 */
function pwshEscapeAt({
  written,
  at,
}: {
  readonly written: string;
  readonly at: number
},):
  | {
    readonly characters: string;
    readonly next: number
  }
    | { readonly refused: string } {
  /**
   The character after the backtick.
   */
  const escaped = written[at + 1];
  if (escaped === undefined) {
    return { refused: 'the quoted value does not close', };
  }
  if ((escaped === 'u') && (written[at + 2] === '{')) {
    /**
     The place of the closing brace.
     */
    const end = written.indexOf(
      '}',
      at + PWSH_BRACE_START_DISTANCE,
    );
    if (end === (-1)) {
      return { refused: `the ${BACKTICK}u escape does not close its brace`, };
    }
    /**
     The digits between the braces.
     */
    const hex = written.slice(
      at + PWSH_BRACE_START_DISTANCE,
      end,
    );
    if ((hex === '') || (hex.length > PWSH_BRACE_HEX_DIGITS)
      || (!hasOnlyHexDigits({ text: hex, },))) {
      return { refused: `the ${BACKTICK}u escape has no hexadecimal digits between braces`, };
    }
    /**
     The code point those digits name.
     */
    const codePoint = Number.parseInt(
      hex,
      16,
    );
    if (!isUnicodeScalar({ codePoint, },)) {
      return { refused: `the ${BACKTICK}u escape names no character`, };
    }
    return {
      characters: String.fromCodePoint(codePoint,),
      next: end + 1,
    };
  }
  /**
   What a simple escape letter stands for.
   */
  const simple = PWSH_SIMPLE_ESCAPES.get(escaped,);
  if (simple !== undefined) {
    return {
      characters: simple,
      next: at + 2,
    };
  }
  if (escaped === '0') {
    return {
      characters: '\0',
      next: at + 2,
    };
  }
  if ((escaped === '"') || (escaped === BACKTICK)
    || (escaped === '$')) {
    return {
      characters: escaped,
      next: at + 2,
    };
  }
  return {
    characters: escaped,
    next: at + 2,
  };
}

/**
 Reads a double-quoted PowerShell value.

 @param written - the text after the equals sign

 @returns the value, that PowerShell computes it, or why this reader refuses it
 */
function doubleQuotedPwshValue({ written, }: { readonly written: string },): WrittenValue {
  /**
   The characters of the value.
   */
  const characters: string[] = [];
  for (let index = 1; index < written.length; index += 1) {
    /**
     The character being read.
     */
    const character = written[index] ?? '';
    if (character === BACKTICK) {
      /**
       The escape sequence beginning at that backtick.
       */
      const escape = pwshEscapeAt({
        written,
        at: index,
      },);
      if ('refused' in escape) {
        return { notUnderstood: escape.refused, };
      }
      characters.push(escape.characters,);
      index = escape.next - 1;
      continue;
    }
    if (character === '$') {
      return { computed: true, };
    }
    if (character === '"') {
      if (written[index + 1] === '"') {
        characters.push('"',);
        index += 1;
        continue;
      }
      return onlySpacesOrAComment({ text: written.slice(index + 1,), },)
        ? { value: characters.join('',), }
        : { notUnderstood: TAIL_SAID, };
    }
    characters.push(character,);
  }
  return { notUnderstood: 'the quoted value does not close', };
}

/**
 Reads an assignment's value as PowerShell writes it in a profile.

 @param written - the text after the equals sign

 @returns the value, that PowerShell computes it, or why this reader refuses it

 @example
 ```ts
 const read = writtenPwshValue({ written: "'a value'", },);
 ```
 */
export function writtenPwshValue({ written, }: { readonly written: string },): WrittenValue {
  /**
   The value as written, without its leading spaces.
   */
  const value = trimmedAtTheStart({ text: written, },);
  if (value.startsWith('\'',)) {
    return singleQuotedPwshValue({ written: value, },);
  }
  if (value.startsWith('"',)) {
    return doubleQuotedPwshValue({ written: value, },);
  }
  if (onlySpacesOrAComment({ text: value, },)) {
    return { value: '', };
  }
  return {
    notUnderstood: 'the value is not one quoted string; PowerShell reads it as a command, a variable or an expression',
  };
}
