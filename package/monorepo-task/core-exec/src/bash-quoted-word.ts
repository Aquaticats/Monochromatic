/**
 Quoting a word the way `printf %q` of `bash` does, for the line a dry run prints: the command it would have run, which a
 person can read and paste.

 Imports nothing, so it runs wherever a step program does.

 @module
 */

/**
 Characters `bash` puts a backslash before wherever they stand.
 */
const ALWAYS_ESCAPED = new Set([
  ' ',
  '!',
  '"',
  '$',
  '&',
  '\'',
  '(',
  ')',
  '*',
  ',',
  ';',
  '<',
  '>',
  '?',
  '[',
  '\\',
  ']',
  '^',
  '`',
  '{',
  '|',
  '}',
],);

/**
 Characters `bash` puts a backslash before only at the start of a word, where it would read them as a home folder or a
 comment.
 */
const ESCAPED_AT_START = new Set([
  '#',
  '~',
],);

/**
 The word `printf %q` prints for a text without control characters.

 @param word - Text to quote

 @returns The quoted word, `''` for an empty text

 @throws {@link Error} When the text holds a control character, which `bash` quotes in another form that no argument of a
 release command can need

 @example
 ```ts
 bashQuotedWord('Music Player 0.1.0',); // 'Music\\ Player\\ 0.1.0'
 ```
 */
export function bashQuotedWord(word: string,): string {
  if (word === '')
    return '\'\'';
  /**
   One piece per character.
   */
  const pieces: string[] = [];
  for (const character of word) {
    if ((character < ' ') || (character === '\u007F'))
      throw new Error(`The argument ${JSON.stringify(word,)} holds a control character, which this quoting does not write. No release argument may hold one; check the value that reached the step.`,);
    pieces.push(
      (ALWAYS_ESCAPED.has(character,) || ((pieces.length === 0) && ESCAPED_AT_START.has(character,)))
        ? `\\${character}`
        : character,
    );
  }
  return pieces.join('',);
}
