/**
 The Rust source paths a crate reads by `#[path = "..."]`, `include!`, `include_str!` and `include_bytes!`, ignoring
 comments and strings that merely write such a call as text.
 */

import { stripSourceComments, } from './source-text-without-comments.ts';

/**
 Parse a Rust string literal that opens at an index.

 @param text - the source text

 @param at - index of the opening quote or of the `r`/prefix of a raw string

 @returns the string value and the index after it, or nothing when no string opens here
 */
function rustStringLiteralAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly value: string; readonly end: number; } | undefined {
  /**
   Where a raw string's `r` begins, after an optional byte or C prefix.
   */
  let mark = at;
  if ((text[mark] === 'b') || (text[mark] === 'c'))
    mark += 1;
  /**
   Whether the literal is raw.
   */
  const raw = text[mark] === 'r';
  if (raw) {
    mark += 1;
    /**
     Number of `#` marks that wrap the raw string.
     */
    let hashes = 0;
    while (text[mark] === '#') {
      hashes += 1;
      mark += 1;
    }
    if (text[mark] !== '"') return undefined;
    mark += 1;
    /**
     Closing sequence of a raw string.
     */
    const closing = `"${'#'.repeat(hashes,)}`;
    /**
     Index of the closing quote.
     */
    const closeAt = text.indexOf(closing, mark,);
    if (closeAt === (-1))
      return { value: text.slice(mark,), end: text.length, };
    return {
      value: text.slice(mark, closeAt,),
      end: closeAt + closing.length,
    };
  }
  if (text[mark] !== '"') return undefined;
  mark += 1;
  /**
   Value collected so far.
   */
  let value = '';
  while (mark < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[mark];
    if (character === '"')
      return { value, end: mark + 1, };
    if (character === '\\') {
      /**
       Escaped character, kept as itself for the path forms in use here.
       */
      const escaped = text[mark + 1];
      if (escaped !== undefined) value += escaped;
      mark += 2;
      continue;
    }
    value += character ?? '';
    mark += 1;
  }
  return { value, end: text.length, };
}

/**
 Skip a Rust char literal or lifetime that opens with an apostrophe.

 @param text - the source text

 @param at - index of the apostrophe

 @returns the index after the char literal, or after the apostrophe for a lifetime
 */
function rustApostropheEnd({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (text[at + 1] === '\\')
    return Math.min(at + 4, text.length,);
  if ((text[at + 1] !== undefined) && (text[at + 2] === '\''))
    return at + 3;
  return at + 1;
}

/**
 Skip a raw-string literal that opens at an index, if one does.

 @param text - the source text

 @param at - index to test

 @returns the index after the literal, or the same index when none opens
 */
function rustRawStringEnd({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Where the possible `r` sits after an optional byte/C prefix.
   */
  const mark = ((text[at] === 'b') || (text[at] === 'c'))
    ? at + 1
    : at;
  if (text[mark] !== 'r') return at;
  /**
   Number of hashes between `r` and the quote.
   */
  let hashes = 0;
  while (text[mark + 1 + hashes] === '#') hashes += 1;
  if (text[mark + 1 + hashes] !== '"') return at;
  /**
   Index just after the opening quote.
   */
  const afterOpen = mark + 2 + hashes;
  /**
   Closing sequence of the raw string.
   */
  const closing = `"${'#'.repeat(hashes,)}`;
  /**
   Index of the closing quote.
   */
  const closeAt = text.indexOf(closing, afterOpen,);
  return closeAt === (-1)
    ? text.length
    : closeAt + closing.length;
}

/**
 Read one identifier word starting at an index.

 @param text - the source text

 @param at - index of the first word character

 @returns the word and the index after it
 */
function wordAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly word: string; readonly end: number; } {
  /**
   Index after the word.
   */
  let end = at;
  while (end < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[end] ?? '';
    /**
     Whether it continues an identifier.
     */
    const wordCharacter = ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '_');
    if (!wordCharacter) break;
    end += 1;
  }
  return {
    word: text.slice(at, end,),
    end,
  };
}

/**
 Skip spaces and newlines.

 @param text - the source text

 @param at - index to start from

 @returns index of the next non-space character
 */
function afterSpaces({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Current index.
   */
  let index = at;
  while ((text[index] === ' ') || (text[index] === '\t')
    || (text[index] === '\n') || (text[index] === '\r'))
    index += 1;
  return index;
}

/**
 Every `#[path = "..."]`, `include!`, `include_str!` and `include_bytes!` string in a Rust source.

 @param sourceText - the Rust source text

 @returns the string values, in source order
 */
export function rustPathSpecifiersOf(sourceText: string,): readonly string[] {
  /**
   The source with comments blanked.
   */
  const text = stripSourceComments({
    text: sourceText,
    language: 'rust',
  },);
  /**
   Specifiers found so far.
   */
  const specifiers: string[] = [];
  for (let index = 0; index < text.length;) {
    /**
     The character at the cursor.
     */
    const character = text[index] ?? '';
    if (character === '/') {
      index += 1;
      continue;
    }
    /**
     Index after a raw string that opens here, when one does.
     */
    const rawEnd = rustRawStringEnd({
      text,
      at: index,
    },);
    if (rawEnd !== index) {
      index = rawEnd;
      continue;
    }
    if (character === '"') {
      /**
       The string literal, skipped whole so macros written inside it are not read.
       */
      const literal = rustStringLiteralAt({
        text,
        at: index,
      },);
      index = literal?.end ?? (index + 1);
      continue;
    }
    if (character === '\'') {
      index = rustApostropheEnd({
        text,
        at: index,
      },);
      continue;
    }
    if (character === '#') {
      /**
       Index after `#[`, when the attribute opens here.
       */
      const bracketAt = afterSpaces({
        text,
        at: index + 1,
      },);
      if (text[bracketAt] === '[') {
        /**
         Index of the attribute name.
         */
        const nameAt = afterSpaces({
          text,
          at: bracketAt + 1,
        },);
        /**
         The attribute name.
         */
        const { word, end: nameEnd, } = wordAt({
          text,
          at: nameAt,
        },);
        if (word === 'path') {
          /**
           Index of `=`.
           */
          const equalsAt = afterSpaces({
            text,
            at: nameEnd,
          },);
          if (text[equalsAt] === '=') {
            /**
             Index of the string literal.
             */
            const valueAt = afterSpaces({
              text,
              at: equalsAt + 1,
            },);
            /**
             The path literal.
             */
            const literal = rustStringLiteralAt({
              text,
              at: valueAt,
            },);
            if (literal !== undefined) {
              specifiers.push(literal.value,);
              index = literal.end;
              continue;
            }
          }
        }
      }
      index += 1;
      continue;
    }
    if (((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || (character === '_')) {
      /**
       The identifier at the cursor.
       */
      const { word, end, } = wordAt({
        text,
        at: index,
      },);
      if ((word === 'include') || (word === 'include_str') || (word === 'include_bytes')) {
        /**
         Index of `!`.
         */
        const bangAt = afterSpaces({
          text,
          at: end,
        },);
        if (text[bangAt] === '!') {
          /**
           Index of `(`.
           */
          const parenAt = afterSpaces({
            text,
            at: bangAt + 1,
          },);
          if (text[parenAt] === '(') {
            /**
             Index of the string argument.
             */
            const valueAt = afterSpaces({
              text,
              at: parenAt + 1,
            },);
            /**
             The included path literal.
             */
            const literal = rustStringLiteralAt({
              text,
              at: valueAt,
            },);
            if (literal !== undefined) {
              specifiers.push(literal.value,);
              index = literal.end;
              continue;
            }
          }
        }
      }
      index = end;
      continue;
    }
    index += 1;
  }
  return specifiers;
}
