/**
 The Rust source paths a crate reads by `#[path = "..."]`, `include!`, `include_str!` and `include_bytes!`, ignoring
 comments and strings that merely write such a call as text.
 */

import { stripSourceComments, } from './source-text-without-comments.ts';

//region Constants

/**
 Width from an apostrophe to the end of a one-character Rust char literal.
 */
const ONE_CHARACTER_LITERAL_END = 3;

/**
 Width from an apostrophe to the end of a one-escape Rust char literal.
 */
const ESCAPED_CHARACTER_LITERAL_END = 4;

/**
 Macro names whose string argument names a file the source reads.
 */
const INCLUDE_MACROS: ReadonlySet<string> = new Set([
  'include',
  'include_str',
  'include_bytes',
]);

/**
 Text that says no Rust string literal opens at a position.
 */
const NO_STRING_LITERAL: unique symbol = Symbol('no Rust string literal opens here');

//endregion Constants

/**
 Parse a Rust string literal that opens at an index.

 @param text - the source text

 @param at - index of the opening quote or of the `r`/prefix of a raw string

 @returns the string value and the index after it, or {@link NO_STRING_LITERAL} when no string opens here
 */
function rustStringLiteralAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly value: string;
  readonly end: number;
} | typeof NO_STRING_LITERAL {
  /**
   Where the cursor and collected value stand while the literal is read.
   */
  const state = {
    mark: at,
    value: '',
  };
  if ((text[state.mark] === 'b') || (text[state.mark] === 'c'))
    state.mark += 1;
  /**
   Whether the literal is raw.
   */
  const raw = text[state.mark] === 'r';
  if (raw) {
    state.mark += 1;
    /**
     Number of `#` marks that wrap the raw string.
     */
    let hashes = 0;
    while (text[state.mark] === '#') {
      hashes += 1;
      state.mark += 1;
    }
    if (text[state.mark] !== '"') return NO_STRING_LITERAL;
    state.mark += 1;
    /**
     Closing sequence of a raw string.
     */
    const closing = `"${'#'.repeat(hashes,)}`;
    /**
     Index of the closing quote.
     */
    const closeAt = text.indexOf(
      closing,
      state.mark,
    );
    if (closeAt === (-1))
      return {
        value: text.slice(state.mark,),
        end: text.length,
      };
    return {
      value: text.slice(
        state.mark,
        closeAt,
      ),
      end: closeAt + closing.length,
    };
  }
  if (text[state.mark] !== '"') return NO_STRING_LITERAL;
  state.mark += 1;
  while (state.mark < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[state.mark];
    if (character === '"')
      return {
        value: state.value,
        end: state.mark + 1,
      };
    if (character === '\\') {
      /**
       Escaped character, kept as itself for the path forms in use here.
       */
      const escaped = text[state.mark + 1];
      if (escaped !== undefined) state.value += escaped;
      state.mark += 2;
      continue;
    }
    state.value += character ?? '';
    state.mark += 1;
  }
  return {
    value: state.value,
    end: text.length,
  };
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
    return Math.min(
      at + ESCAPED_CHARACTER_LITERAL_END,
      text.length,
    );
  if ((text[at + 1] !== undefined) && (text[at + 2] === '\''))
    return at + ONE_CHARACTER_LITERAL_END;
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
   Offset from `mark` to the first hash or quote after `r`.
   */
  const firstHashAt = mark + 1;
  /**
   Number of hashes between `r` and the quote.
   */
  const state = { hashes: 0, };
  while (text[firstHashAt + state.hashes] === '#')
    state.hashes += 1;
  /**
   Index of the quote that opens the raw string.
   */
  const quoteAt = firstHashAt + state.hashes;
  if (text[quoteAt] !== '"') return at;
  /**
   Index just after the opening quote.
   */
  const afterOpen = quoteAt + 1;
  /**
   Closing sequence of the raw string.
   */
  const closing = `"${'#'.repeat(state.hashes,)}`;
  /**
   Index of the closing quote.
   */
  const closeAt = text.indexOf(
    closing,
    afterOpen,
  );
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
},): {
  readonly word: string;
  readonly end: number;
} {
  /**
   Index after the word.
   */
  const state = { end: at, };
  while (state.end < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[state.end] ?? '';
    /**
     Whether it continues an identifier.
     */
    const wordCharacter = ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '_');
    if (!wordCharacter) break;
    state.end += 1;
  }
  return {
    word: text.slice(
      at,
      state.end,
    ),
    end: state.end,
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
  const state = { index: at, };
  while (state.index < text.length) {
    /**
     Character at the cursor.
     */
    const character = text[state.index] ?? '';
    if ((character !== ' ') && (character !== '\t')
      && (character !== '\n')
      && (character !== '\r'))
      break;
    state.index += 1;
  }
  return state.index;
}

/**
 Every `#[path = "..."]`, `include!`, `include_str!` and `include_bytes!` string in a Rust source.

 @param sourceText - the Rust source text

 @returns the string values, in source order

 @example
 ```ts
 const paths = rustPathSpecifiersOf('include_str!("../README.md");');
 ```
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
      index = ((typeof literal) === 'symbol')
        ? index + 1
        : literal.end;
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
         The attribute name and the index after it.
         */
        const {
          word,
          end: nameEnd,
        } = wordAt({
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
            if ((typeof literal) !== 'symbol') {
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
      const {
        word,
        end,
      } = wordAt({
        text,
        at: index,
      },);
      if (INCLUDE_MACROS.has(word,)) {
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
            if ((typeof literal) !== 'symbol') {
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
