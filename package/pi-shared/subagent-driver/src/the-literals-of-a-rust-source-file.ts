/**
 The ends of the string, raw string and char literals of a Rust source file, so a comment marker written inside one is read as
 text and never opens a comment of the walk that masks comments.

 @module
 */

//region Vocabulary

/**
 The quote that opens and closes a Rust string.
 */
const QUOTE = '"';

/**
 The apostrophe that opens a char literal or names a lifetime.
 */
const APOSTROPHE = '\'';

/**
 The backslash that opens an escape inside a Rust literal.
 */
const BACKSLASH = '\\';

/**
 The letter that turns a string into a raw string.
 */
const RUST_RAW_STRING_MARK = 'r';

/**
 The letters that may precede a raw string's `r` for a byte, C or raw byte string.
 */
const RUST_STRING_PREFIXES = 'bc';

/**
 The mark that wraps a raw string's quote and decides its closing sequence.
 */
const RUST_RAW_STRING_MARK_CHARACTER = '#';

/**
 What a `\u{...}` escape writes between the backslash and its digits.
 */
const UNICODE_ESCAPE_OPENING = 'u{';

/**
 The character that closes the braces of a `\u{...}` escape.
 */
const UNICODE_ESCAPE_CLOSING = '}';

/**
 The width of a backslash and the one character it escapes.
 */
const ESCAPED_CHARACTER_WIDTH = BACKSLASH.length + 1;

/**
 The index of a char literal's single character, counted from the apostrophe that opens it.
 */
const CHAR_LITERAL_CHARACTER = APOSTROPHE.length;

/**
 The index of a char literal's closing apostrophe, counted from the apostrophe that opens it.
 */
const CHAR_LITERAL_CLOSING = CHAR_LITERAL_CHARACTER + APOSTROPHE.length;

/**
 The width of a char literal that holds one character, past the apostrophe that opens it.
 */
const CHAR_LITERAL_WIDTH = CHAR_LITERAL_CLOSING + APOSTROPHE.length;

//endregion Vocabulary

//region Literal ends

/**
 Index just past the escape that opens with a backslash at an index.

 @param characters - the file's characters

 @param index - the backslash's index

 @param to - the end of the range to read


 @returns the index past the escaped character, or past the braces of a `\u{...}` escape


 @example
 ```ts
 const end = rustEscapeEnd({ characters, index: 20, to: characters.length });
 ```
 */
function rustEscapeEnd({
  characters,
  index,
  to,
}: {
  readonly characters: readonly string[];
  readonly index: number;
  readonly to: number;
},): number {
  /**
   Index of the first character of the escape's body, past the backslash.
   */
  const body = index + BACKSLASH.length;
  /**
   Index of the first digit of a `\u{...}` escape, past its opening.
   */
  const digits = body + UNICODE_ESCAPE_OPENING.length;
  if (characters.slice(
    body,
    digits,
  )
    .join('',)
    === UNICODE_ESCAPE_OPENING) {
    for (let scan = digits; scan < to; scan += 1) {
      if (characters[scan] === UNICODE_ESCAPE_CLOSING)
        return scan + 1;
    }
    return to;
  }
  return Math.min(
    index + ESCAPED_CHARACTER_WIDTH,
    to,
  );
}

/**
 Index just past the Rust char literal that opens at an apostrophe, when one opens there.

 An apostrophe also names a lifetime (`&'a str`), which is code: only one whose single character or escape is followed by another
 apostrophe opens a literal.

 @param characters - the file's characters

 @param index - the apostrophe's index

 @param to - the end of the range to read


 @returns the index past the literal, and nothing when the apostrophe names a lifetime


 @example
 ```ts
 const { end } = rustCharLiteralEnd({ characters, index: 12, to: characters.length });
 ```
 */
function rustCharLiteralEnd({
  characters,
  index,
  to,
}: {
  readonly characters: readonly string[];
  readonly index: number;
  readonly to: number;
},): { readonly end?: number; } {
  if (characters[index + CHAR_LITERAL_CHARACTER] === BACKSLASH) {
    /**
     Index past the escape the literal holds.
     */
    const escapeEnd = rustEscapeEnd({
      characters,
      index: index + CHAR_LITERAL_CHARACTER,
      to,
    },);
    if (characters[escapeEnd] === APOSTROPHE)
      return { end: escapeEnd + APOSTROPHE.length, };
    return {};
  }
  if ((characters[index + CHAR_LITERAL_CLOSING] === APOSTROPHE)
    && (characters[index + CHAR_LITERAL_CHARACTER] !== APOSTROPHE))
    return { end: index + CHAR_LITERAL_WIDTH, };
  return {};
}

/**
 Index just past the Rust string or char literal that opens at an index, when one opens there.

 A raw string is `r"..."`, `r#"..."#`, `r##"..."##` or more, with `b` or `c` before the `r` for a byte or C string: its text
 holds no escape, so the marks around the closing quote are what end it, and a `"` inside it closes nothing.

 @param characters - the file's characters

 @param index - the index to read

 @param to - the end of the range to read


 @returns the index past the literal, and nothing when the character opens no literal


 @example
 ```ts
 const { end } = rustLiteralEnd({ characters, index: 4, to: characters.length });
 ```
 */
export function rustLiteralEnd({
  characters,
  index,
  to,
}: {
  readonly characters: readonly string[];
  readonly index: number;
  readonly to: number;
},): { readonly end?: number; } {
  if (characters[index] === QUOTE) {
    /**
     Index past the closing quote of the string.
     */
    let end = index + QUOTE.length;
    while (end < to) {
      if (characters[end] === BACKSLASH) {
        end = Math.min(
          end + ESCAPED_CHARACTER_WIDTH,
          to,
        );
        continue;
      }
      if (characters[end] === QUOTE)
        return { end: end + QUOTE.length, };
      end += 1;
    }
    return { end: to, };
  }
  if (characters[index] === APOSTROPHE)
    return rustCharLiteralEnd({
      characters,
      index,
      to,
    },);
  /**
   Index of the `r` that opens a raw string, past a byte or C string's prefix when one is there.
   */
  const mark = RUST_STRING_PREFIXES.includes(characters[index] ?? '',)
    ? index + 1
    : index;
  if (characters[mark] !== RUST_RAW_STRING_MARK)
    return {};
  /**
   Index of the first mark or quote past the raw string's `r`.
   */
  const markEnd = mark + RUST_RAW_STRING_MARK.length;
  /**
   How many marks wrap the raw string's quote.
   */
  const marks = characters.slice(markEnd,)
    .findIndex(function isNotAMark(character,) {
      return character !== RUST_RAW_STRING_MARK_CHARACTER;
    },);
  if (marks === (-1))
    return {};
  /**
   Index of the quote, past every mark before it.
   */
  const quote = markEnd + marks;
  if (characters[quote] !== QUOTE)
    return {};
  for (let end = quote + QUOTE.length; end < to; end += 1) {
    if (characters[end] !== QUOTE)
      continue;
    /**
     Whether as many marks follow this quote as opened the string.
     */
    let closes = true;
    /**
     Index just past the quote that would close the string.
     */
    const quoteEnd = end + QUOTE.length;
    for (let read = 0; read < marks; read += 1) {
      if (characters[quoteEnd + read] !== RUST_RAW_STRING_MARK_CHARACTER) {
        closes = false;
        break;
      }
    }
    if (closes)
      return { end: quoteEnd + marks, };
  }
  return { end: to, };
}

//endregion Literal ends
