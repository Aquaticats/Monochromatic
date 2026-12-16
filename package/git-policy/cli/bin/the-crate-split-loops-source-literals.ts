/**
 The string, raw string and character literals one Rust source file writes, read so the walk of the file can step over
 them: a path written inside a literal is no use of the crate.

 A raw string is closed only by the same number of number signs it was opened with, and a quote that begins a lifetime
 rather than a character literal is one character of the file. So the reader is one place at a time and never a pattern
 that could backtrack (`AGENTS.md`, rule `RG2`).

 @module
 */

import {
  codeAt,
  isBlank,
} from './the-crate-split-loops-source-characters.ts';

/**
 The code point of a double quote, which opens and closes a string.
 */
const DOUBLE_QUOTE = 34;

/**
 The code point of a single quote, which opens a character literal or a lifetime.
 */
const SINGLE_QUOTE = 39;

/**
 The code point of a reverse solidus, which escapes the character after it.
 */
const REVERSE_SOLIDUS = 92;

/**
 The code point of a number sign, which a raw string's delimiters count.
 */
const NUMBER_SIGN = 35;

/**
 The code point of a lowercase r, which opens a raw string.
 */
const LOWERCASE_R = 114;

/**
 The code point of a lowercase b, which prefixes a byte string or a byte character.
 */
const LOWERCASE_B = 98;

/**
 How many characters one character literal occupies, its quotes included: a quote, one character and a quote.
 */
const CHARACTER_LITERAL_LENGTH = 3;

/**
 The place after one quoted literal, whose quotes are escaped by a reverse solidus.

 @param text - the text being read

 @param at - the place of the opening quote

 @returns the place after the closing quote, or the text's length when it is never closed

 @example
 ```ts
 const after = afterQuoted({ text: 'let s = "a\\"b";', at: 8 });
 ```
 */
export function afterQuoted({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  return (function pastTheQuote(): number {
    /**
     The code point of the quote that opened the literal.
     */
    const quote = codeAt({
      text,
      at,
    },);
    /**
     Where the reader stands.
     */
    const cursor = { at: at + 1, };
    while (cursor.at < text.length) {
      /**
       The code point at this place.
       */
      const code = codeAt({
        text,
        at: cursor.at,
      },);
      if (code === REVERSE_SOLIDUS) {
        cursor.at += 2;
        continue;
      }
      cursor.at += 1;
      if (code === quote)
        return cursor.at;
    }
    return text.length;
  })();
}

/**
 The place after one raw string, whose quotes are closed only by the same number of number signs.

 @param text - the text being read

 @param at - the place of the `r` that opens it

 @returns the place after its closing delimiter, and nothing when the `r` starts no raw string

 @example
 ```ts
 const after = afterRawString({ text: 'let s = r#"a "b"#;', at: 8 });
 ```
 */
export function afterRawString({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly after?: number } {
  return (function afterRaw(): { readonly after?: number } {
    /**
     Where the reader stands, just after the `r`.
     */
    const cursor = { at: at + 1, };
    /**
     How many number signs the string's delimiters carry.
     */
    const hashes = { counted: 0, };
    while (codeAt({
      text,
      at: cursor.at,
    },) === NUMBER_SIGN) {
      hashes.counted += 1;
      cursor.at += 1;
    }
    if (codeAt({
      text,
      at: cursor.at,
    },) !== DOUBLE_QUOTE)
      return {};
    cursor.at += 1;
    while (cursor.at < text.length) {
      if (codeAt({
        text,
        at: cursor.at,
      },) !== DOUBLE_QUOTE) {
        cursor.at += 1;
        continue;
      }
      /**
       Whether the number signs after this quote close the string.
       */
      let closing = true;
      for (let counted = 0; counted < hashes.counted; counted += 1) {
        if (codeAt({
          text,
          at: (cursor.at + 1) + counted,
        },) !== NUMBER_SIGN)
          closing = false;
      }
      if (closing)
        return { after: (cursor.at + 1) + hashes.counted, };
      cursor.at += 1;
    }
    return { after: text.length, };
  })();
}

/**
 The place after one character literal, or after a lifetime's quote.

 A quote followed by a reverse solidus opens a character literal, and a quote whose second character closes it opens one
 too; every other quote begins a lifetime, which is one character of the file and no literal.

 @param text - the text being read

 @param at - the place of the quote

 @returns the place after what the quote begins

 @example
 ```ts
 const after = afterQuote({ text: "let c = 'x'; let r: &'a str;", at: 8 });
 ```
 */
export function afterQuote({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (codeAt({
    text,
    at: at + 1,
  },) === REVERSE_SOLIDUS)
    return afterQuoted({
      text,
      at,
    },);
  /**
   The place after a character literal's closing quote.
   */
  const closing = at + CHARACTER_LITERAL_LENGTH;
  if (codeAt({
    text,
    at: at + 2,
  },) === SINGLE_QUOTE)
    return closing;
  return at + 1;
}

/**
 The place after a string, raw string or character literal that begins at one place.

 @param text - the text being read

 @param at - the place of the literal's first character

 @returns the place after the literal, and nothing when no literal begins there

 @example
 ```ts
 const after = afterLiteral({ text: 'let s = b"a";', at: 8 });
 ```
 */
export function afterLiteral({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly after?: number } {
  /**
   The code point at this place.
   */
  const code = codeAt({
    text,
    at,
  },);
  if (code === DOUBLE_QUOTE)
    return { after: afterQuoted({
      text,
      at,
    },), };
  if (code === SINGLE_QUOTE)
    return { after: afterQuote({
      text,
      at,
    },), };
  if (code === LOWERCASE_R)
    return afterRawString({
      text,
      at,
    },);
  if (code !== LOWERCASE_B)
    return {};
  /**
   The code point just after the `b`.
   */
  const next = codeAt({
    text,
    at: at + 1,
  },);
  if (next === DOUBLE_QUOTE)
    return { after: afterQuoted({
      text,
      at: at + 1,
    },), };
  if (next === SINGLE_QUOTE)
    return { after: afterQuote({
      text,
      at: at + 1,
    },), };
  if (next === LOWERCASE_R)
    return afterRawString({
      text,
      at: at + 1,
    },);
  return {};
}
