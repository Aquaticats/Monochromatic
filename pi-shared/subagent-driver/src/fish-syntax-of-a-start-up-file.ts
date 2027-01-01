/**
 The quoting and escapes of a fish start-up file, read by a reader that gives the value fish exports or refuses the word.

 Fish's double quotes keep a backslash before most characters, unquoted words decode the escapes fish names, and a single quote
 escapes only its quote and the backslash. A value this reader gives is checked against real fish by the tests.

 @module
 */

import type { WrittenValue, } from './shell-assignments-of-a-start-up-file.ts';
import {
  hasOnlyHexDigits,
  isUnicodeScalar,
} from './escaped-character-of-hex-digits.ts';

//region Constants

/**
 What a line ending in a backslash is, said plainly.
 */
const CONTINUATION_SAID = 'the line ends with a backslash, which continues it on the next line';

/**
 The words that end a fish token or start another command when they stand outside quotes.
 */
const FISH_OPERATORS: ReadonlySet<string> = new Set([
  ';',
  '&',
  '|',
  '<',
  '>',
],);

/**
 The simple escape letters fish decodes in an unquoted word.
 */
const FISH_SIMPLE_ESCAPES: ReadonlyMap<string, string> = new Map([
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
 The number of hexadecimal digits after each escape letter that names a character.
 */
const FISH_HEX_DIGITS = 2;

/**
 The number of hexadecimal digits after `\u`.
 */
const FISH_U_DIGITS = 4;

/**
 The number of hexadecimal digits after `\U`.
 */
const FISH_UPPER_U_DIGITS = 8;

/**
 The largest number of octal digits one escape reads.
 */
const FISH_OCTAL_DIGITS = 3;

/**
 The bytes a control-character escape masks off the letter after `\c`.
 */
const FISH_CONTROL_MASK = 0x1F;

/**
 The characters a control-character escape takes: the backslash, the c and its letter.
 */
const FISH_CONTROL_ESCAPE_LENGTH = 3;

//endregion Constants

//region Reading one word

/**
 Says whether a text has the shape of a fish variable name.

 @param name - the text

 @returns whether it begins with a letter or underscore and holds only letters, digits and underscores

 @example
 ```ts
 const simple = isSimpleVariableName({ name: 'EXAMPLE_TOKEN', },); // true
 ```
 */
export function isSimpleVariableName({ name, }: { readonly name: string },): boolean {
  /**
   The first character.
   */
  const [first = '',] = name;
  if (!(((first >= 'A') && (first <= 'Z')) || ((first >= 'a') && (first <= 'z'))
    || (first === '_'))) {
    return false;
  }
  for (const character of name.slice(1,)) {
    if (!(((character >= 'A') && (character <= 'Z')) || ((character >= 'a') && (character <= 'z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '_'))) {
      return false;
    }
  }
  return true;
}

/**
 A fish escape sequence read from a backslash, which stands as one or more characters and where the word continues.

 @param written - the word being read

 @param at - the index of the backslash

 @returns the characters, the next index, or why this reader refuses it

 @example
 ```ts
 const escape = fishEscapeAt({ written: 'a\\nb', at: 1, },);
 ```
 */
export function fishEscapeAt({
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
   The character after the backslash.
   */
  const escaped = written[at + 1];
  if (escaped === undefined) {
    return { refused: CONTINUATION_SAID, };
  }
  /**
   What one of fish's letter escapes stands for.
   */
  const simple = FISH_SIMPLE_ESCAPES.get(escaped,);
  if (simple !== undefined) {
    return {
      characters: simple,
      next: at + 2,
    };
  }
  /**
   The fixed number of hexadecimal digits a `\x`, `\u` or `\U` escape reads.
   */
  const digits = (escaped === 'x') || (escaped === 'X')
    ? FISH_HEX_DIGITS
    : (escaped === 'u') ? FISH_U_DIGITS : (escaped === 'U') ? FISH_UPPER_U_DIGITS : 0;
  if (digits > 0) {
    /**
     The digits that follow the escape letter.
     */
    const hex = written.slice(
      at + 2,
      at + 2
        + digits,
    );
    if ((hex.length !== digits) || (!hasOnlyHexDigits({ text: hex, },))) {
      return { refused: `the ${escaped} escape has no ${String(digits,)} hexadecimal digits after it`, };
    }
    /**
     The character those digits stand for.
     */
    const codePoint = Number.parseInt(
      hex,
      16,
    );
    if (!isUnicodeScalar({ codePoint, },)) {
      return { refused: `the ${escaped} escape names no character`, };
    }
    return {
      characters: String.fromCodePoint(codePoint,),
      next: at + 2
        + digits,
    };
  }
  if (escaped === 'c') {
    /**
     The letter whose control character `\c` names.
     */
    const control = written[at + 2];
    if (control === undefined) {
      return { refused: 'the c escape has no letter after it', };
    }
    return {
      characters: String.fromCodePoint((control.toUpperCase()
        .codePointAt(0,)
        ?? 0) & FISH_CONTROL_MASK,),
      next: at + FISH_CONTROL_ESCAPE_LENGTH,
    };
  }
  if ((escaped >= '0') && (escaped <= '7')) {
    /**
     The octal digits that begin at the escaped character.
     */
    const octal: string[] = [];
    for (let place = at + 1; (place < written.length) && (octal.length < FISH_OCTAL_DIGITS); place += 1) {
      /**
       The character at that place.
       */
      const digit = written[place] ?? '';
      if ((digit < '0') || (digit > '7')) {
        break;
      }
      octal.push(digit,);
    }
    return {
      characters: String.fromCodePoint(Number.parseInt(
        octal.join('',),
        8,
      ),),
      next: at + 1
        + octal.length,
    };
  }
  // A backslash before any other character makes that character literal.
  return {
    characters: escaped,
    next: at + 2,
  };
}

/**
 Reads a fish word as fish does, refusing a word this reader cannot read exactly.

 @param written - the word as the file writes it

 @returns the value fish exports, that fish computes it, or why this reader refuses it

 @example
 ```ts
 const read = writtenFishValue({ written: '"a value"', },);
 ```
 */
export function writtenFishValue({ written, }: { readonly written: string },): WrittenValue {
  if (written === '') {
    return { value: '', };
  }
  /**
   The opening character and the rest of the word after it.
   */
  const [first = '',] = written;
  if ((first === '\'') || (first === '"')) {
    /**
     The characters the value holds.
     */
    const characters: string[] = [];
    for (let index = 1; index < written.length; index += 1) {
      /**
       The character being read.
       */
      const character = written[index] ?? '';
      if (first === '\'') {
        if (character === '\\') {
          /**
           The character the backslash escapes.
           */
          const escaped = written[index + 1];
          if (escaped === undefined) {
            return { notUnderstood: 'the quoted value does not close', };
          }
          if ((escaped === '\'') || (escaped === '\\')) {
            characters.push(escaped,);
            index += 1;
            continue;
          }
          characters.push(character,);
          continue;
        }
        if (character === first) {
          return (index === (written.length - 1))
            ? { value: characters.join('',), }
            : { notUnderstood: 'the line joins a quoted word to another part', };
        }
        characters.push(character,);
        continue;
      }
      if (character === '\\') {
        /**
         The character the backslash escapes.
         */
        const escaped = written[index + 1];
        if (escaped === undefined) {
          return { notUnderstood: 'the quoted value does not close', };
        }
        if ((escaped === '"') || (escaped === '\\')
          || (escaped === '$')) {
          characters.push(escaped,);
          index += 1;
          continue;
        }
        // A backslash before any other character stays part of the value in fish double quotes.
        characters.push(character,);
        continue;
      }
      if (character === first) {
        return (index === (written.length - 1))
          ? { value: characters.join('',), }
          : { notUnderstood: 'the line joins a quoted word to another part', };
      }
      if (character === '$') {
        return { computed: true, };
      }
      characters.push(character,);
    }
    return { notUnderstood: 'the quoted value does not close', };
  }
  /**
   The characters of an unquoted value.
   */
  const characters: string[] = [];
  for (let index = 0; index < written.length; index += 1) {
    /**
     The character being read.
     */
    const character = written[index] ?? '';
    if ((character === '\'') || (character === '"')) {
      return { notUnderstood: 'the line joins a quoted word to another part', };
    }
    if ((character === '$') || (character === '(')) {
      return { computed: true, };
    }
    if (FISH_OPERATORS.has(character,)) {
      return { notUnderstood: `the line holds ${character} after its value`, };
    }
    if (character === ')') {
      return { notUnderstood: 'the value holds a closing parenthesis with no opening one', };
    }
    if (character !== '\\') {
      characters.push(character,);
      continue;
    }
    /**
     The escape sequence that begins at this backslash.
     */
    const escape = fishEscapeAt({
      written,
      at: index,
    },);
    if ('refused' in escape) {
      return { notUnderstood: escape.refused, };
    }
    characters.push(escape.characters,);
    index = escape.next - 1;
  }
  return { value: characters.join('',), };
}

//endregion Reading one word
