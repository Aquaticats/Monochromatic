/**
 The tokens of a Rust source the package test kinds check reads: identifiers, strings and punctuation.

 A linear character scan. Line comments, nested block comments, character literals and lifetimes give no token, so nothing
 read from the tokens can be satisfied by a comment.

 @module
 */

/**
 One token.
 */
export type RustToken = {
  /**
   Token class.
   */
  readonly kind: 'identifier' | 'string' | 'punctuation';
  /**
   Identifier name, string value, or punctuation character.
   */
  readonly text: string;
  /**
   Where the token starts in the source, so a reader can name its line.
   */
  readonly at: number;
};

/**
 The units from a character literal's opening quote to where its closing quote can first stand when it holds an escape:
 the quote, the backslash and the escaped character.
 */
const SHORTEST_ESCAPED_LITERAL = 3;

/**
 The highest code point UTF-16 writes in one unit.
 */
const LAST_SINGLE_UNIT_CODE = 0xFF_FF;

/**
 Whether a character continues an identifier.

 @param character - one character

 @returns true for a letter, a digit or an underscore

 @example
 ```ts
 isWordCharacter('a'); // true
 ```
 */
function isWordCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

/**
 Where a block comment ends, counting the comments nested in it.

 @param text - the source

 @param at - where the comment opens

 @returns the index after the comment

 @example
 ```ts
 blockCommentEndAt({ text: '/*\/**\/*\/x', at: 0 });
 ```
 */
function blockCommentEndAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   How many comments are open, and the cursor.
   */
  const state = {
    depth: 0,
    at,
  };
  while (state.at < text.length) {
    if (text.startsWith(
      '/*',
      state.at,
    )) {
      state.depth += 1;
      state.at += 2;
    }
    else if (text.startsWith(
      '*/',
      state.at,
    )) {
      state.depth -= 1;
      state.at += 2;
      if (state.depth === 0) return state.at;
    }
    else state.at += 1;
  }
  return text.length;
}

/**
 The string literal that opens at a quote, plain or raw.

 @param text - the source

 @param at - where the quote is

 @param hashes - how many `#` a raw string is closed with, or -1 for a plain string with escapes

 @returns the value and the index after the literal

 @example
 ```ts
 rustStringAt({ text: '"a"', at: 0, hashes: -1 }); // { value: 'a', end: 3 }
 ```
 */
function rustStringAt({
  text,
  at,
  hashes,
}: {
  readonly text: string;
  readonly at: number;
  readonly hashes: number;
},): {
  readonly value: string;
  readonly end: number;
} {
  if (hashes >= 0) {
    /**
     What closes a raw string.
     */
    const closing = `"${'#'.repeat(hashes,)}`;
    /**
     Where it closes.
     */
    const closeAt = text.indexOf(
      closing,
      at + 1,
    );
    return {
      value: text.slice(
        at + 1,
        closeAt === (-1) ? text.length : closeAt,
      ),
      end: closeAt === (-1) ? text.length : closeAt + closing.length,
    };
  }
  /**
   The value's pieces and the cursor.
   */
  const state = {
    pieces: [] as string[],
    at: at + 1,
  };
  while ((state.at < text.length) && (text.charAt(state.at,) !== '"')) {
    if (text.charAt(state.at,) === '\\') state.at += 1;
    state.pieces
      .push(text.charAt(state.at,),);
    state.at += 1;
  }
  return {
    value: state.pieces
      .join('',),
    end: state.at + 1,
  };
}

/**
 Where a character literal ends, or one past the quote when the quote opens a lifetime.

 @param text - the source

 @param at - where the quote is

 @returns the index after what the quote opens

 @example
 ```ts
 quoteEndAt({ text: "'a'", at: 0 }); // 3
 ```
 */
function quoteEndAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (text.charAt(at + 1,) === '\\') {
    /**
     The closing quote after the escape.
     */
    const closeAt = text.indexOf(
      '\'',
      at + SHORTEST_ESCAPED_LITERAL,
    );
    return closeAt === (-1) ? text.length : closeAt + 1;
  }
  /**
   How many UTF-16 units the character takes.
   */
  const units = (text.codePointAt(at + 1,) ?? 0) > LAST_SINGLE_UNIT_CODE ? 2 : 1;
  return text.charAt(at + 1
    + units,) === '\'' ? at + units
      + 2 : at + 1;
}

/**
 The tokens of a Rust source in order.

 @param sourceText - the source

 @returns the tokens

 @example
 ```ts
 rustTokensOf({ sourceText: 'mod a; // mod b;' });
 ```
 */
export function rustTokensOf({ sourceText, }: { readonly sourceText: string; },): readonly RustToken[] {
  /**
   The tokens and the cursor.
   */
  const state = {
    tokens: [] as RustToken[],
    at: 0,
  };
  while (state.at < sourceText.length) {
    /**
     Character under the cursor.
     */
    const character = sourceText.charAt(state.at,);
    if (sourceText.startsWith(
      '//',
      state.at,
    )) {
      /**
       Where the line ends.
       */
      const lineEnd = sourceText.indexOf(
        '\n',
        state.at,
      );
      state.at = lineEnd === (-1) ? sourceText.length : lineEnd;
    }
    else if (sourceText.startsWith(
      '/*',
      state.at,
    )) state.at = blockCommentEndAt({
      text: sourceText,
      at: state.at,
    },);
    else if (character === '"') {
      /**
       The plain string.
       */
      const literal = rustStringAt({
        text: sourceText,
        at: state.at,
        hashes: -1,
      },);
      state.tokens
        .push({
          kind: 'string',
          text: literal.value,
          at: state.at,
        },);
      state.at = literal.end;
    }
    else if (character === '\'') state.at = quoteEndAt({
      text: sourceText,
      at: state.at,
    },);
    else if (isWordCharacter(character,)) {
      /**
       Cursor at the end of the word.
       */
      const word = { end: state.at, };
      while (isWordCharacter(sourceText.charAt(word.end,),)) word.end += 1;
      /**
       The word.
       */
      const name = sourceText.slice(
        state.at,
        word.end,
      );
      /**
       The `#` marks between a raw prefix and its quote.
       */
      const raw = { end: word.end, };
      while (sourceText.charAt(raw.end,) === '#') raw.end += 1;
      if (((name === 'r') || (name === 'br')
        || (name === 'cr')) && (sourceText.charAt(raw.end,) === '"')) {
        /**
         The raw string.
         */
        const literal = rustStringAt({
          text: sourceText,
          at: raw.end,
          hashes: raw.end - word.end,
        },);
        state.tokens
          .push({
            kind: 'string',
            text: literal.value,
            at: state.at,
          },);
        state.at = literal.end;
      }
      else {
        state.tokens
          .push({
            kind: 'identifier',
            text: name,
            at: state.at,
          },);
        state.at = word.end;
      }
    }
    else {
      if (character.trim() !== '') state.tokens
        .push({
          kind: 'punctuation',
          text: character,
          at: state.at,
        },);
      state.at += 1;
    }
  }
  return state.tokens;
}
