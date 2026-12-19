/**
 Comparing a post's text for word changes while keeping code block whitespace.
 
 Outside fenced code blocks, runs of white space and line breaks collapse to a
 single space, so moving words between lines or margins changes nothing. Inside
 a fenced code block every character is kept, because indentation and spacing
 are content there; only the carriage return of a CRLF line ending is dropped,
 so LF and CRLF line endings compare the same.

 @module
 */

import {
  isClosingFence,
  NO_FENCE,
  openingFenceOf,
  type FenceOpening,
} from './git-dates-code-fence.ts';

/**
 Carriage return stripped before fence recognition so CRLF files match LF ones.
 */
const CARRIAGE_RETURN = '\r';

/**
 Sentinel for being outside a fenced code block.
 */
const OUTSIDE_FENCE: unique symbol = Symbol('outside a fenced code block',);

/**
 Reports whether one character is white space.
 
 @param character - single character to test

 @returns `true` when the character is white space
 */
function isWhitespaceCharacter(character: string,): boolean {
  /**
   Character with surrounding white space removed.
   */
  const trimmed = character.trim();
  /**
   Whether anything non-whitespace remained.
   */
  const result = trimmed.length === 0;
  return result;
}

/**
 Collapses one piece of prose by turning every run of white space into a single
 space and trimming its ends.
 
 @param text - prose text to collapse

 @returns collapsed text without leading or trailing white space
 */
function collapseProse(text: string,): string {
  /**
   Pieces of non-whitespace text joined by single spaces.
   */
  const words: string[] = [];
  /**
   Current word characters accumulated until the next white space.
   */
  let current = '';
  for (const character of text) {
    if (isWhitespaceCharacter(character,)) {
      if (current.length > 0) {
        words.push(current,);
        current = '';
      }
      continue;
    }
    current += character;
  }
  if (current.length > 0)
    words.push(current,);
  /**
   Collapsed prose joined by single spaces.
   */
  const result = words.join(' ',);
  return result;
}

/**
 Collapses each white-space run outside fenced code blocks to one space and
 keeps every character inside them, apart from the carriage return of a CRLF
 line ending.

 @param text - post source text to normalise

 @returns text whose only remaining differences are words and code content

 @example
 ```ts
 wordsOutsideCodeBlocks('one\ntwo\n\n```ts\n  x\n```\n');
 ```
 */
export function wordsOutsideCodeBlocks(text: string,): string {
  /**
   Lines split on LF; a trailing CR of a CRLF ending is dropped below so line
   endings compare the same inside and outside code blocks.
   */
  const lines = text.split('\n',);
  /**
   Normalised output pieces assembled in source order.
   */
  const output: string[] = [];
  /**
   Prose lines waiting to be collapsed together.
   */
  let prose = '';
  /**
   Active fenced code block, or {@link OUTSIDE_FENCE}.
   */
  let fence: FenceOpening | typeof OUTSIDE_FENCE = OUTSIDE_FENCE;

  for (const rawLine of lines) {
    /**
     Line without its trailing CR, used for fence recognition.
     */
    const line = rawLine.endsWith(CARRIAGE_RETURN,)
      ? rawLine.slice(
        0,
        -1,
      )
      : rawLine;

    if (fence === OUTSIDE_FENCE) {
      /**
       Opening fence on this prose line, if any.
       */
      const opening = openingFenceOf(line,);
      if (opening !== NO_FENCE) {
        if (prose.length > 0) {
          output.push(
            collapseProse(prose,),
            '\n',
          );
          prose = '';
        }
        output.push(
          collapseProse(line,),
          '\n',
        );
        fence = opening;
        continue;
      }
      prose += `${line}\n`;
      continue;
    }

    if (isClosingFence({
      line,
      fenceChar: fence.char,
      fenceLength: fence.length,
    },)) {
      output.push(
        collapseProse(line,),
        '\n',
      );
      fence = OUTSIDE_FENCE;
      continue;
    }
    output.push(
      line,
      '\n',
    );
  }

  if (prose.length > 0)
    output.push(collapseProse(prose,),);
  /**
   Normalised text joined from all output pieces.
   */
  const result = output.join('',);
  return result;
}

/**
 Reports whether two versions of a post differ in words rather than only in
 white space outside code blocks.

 @param before - earlier post text

 @param after - later post text

 @returns `true` when a word or a code block character changed

 @example
 ```ts
 textChangedWords({ before: 'one\ntwo\n', after: 'one two\n' }); // false
 ```
 */
export function textChangedWords(
  {
    before,
    after,
  }: {
    readonly before: string;
    readonly after: string;
  },
): boolean {
  return wordsOutsideCodeBlocks(before,)
    !== wordsOutsideCodeBlocks(after,);
}
