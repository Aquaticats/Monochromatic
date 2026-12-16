/**
 Strips comments from JSONC text while preserving string literals.
 
 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

/**
 Strips single-line (`//`) and multi-line (`/* *\/`) comments from a JSONC string,
 preserving string literals that contain comment-like sequences.
 An unterminated multi-line comment consumes the rest of the input.
 
 @param text - JSONC source text
 
 @returns JSON-parseable string with comments removed
 
 @example
 ```ts
 stripJsoncComments('{ "a": 1 // comment\n}'); // '{ "a": 1 \n}'
 ```
 */
export function stripJsoncComments(text: string,): string {
  /**
   Result accumulator built character-by-character.
   */
  const result: string[] = [];
  /**
   Current position in the source text.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- parser cursor advances by 1 or 2 depending on which side-effecting branch fires
  let i = 0;
  /**
   Whether we are currently inside a double-quoted string.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- string-mode flag toggled across multiple branches of the parser state machine
  let inString = false;

  while (i < text
    .length) {
    /**
     Character at the current position.
     */
    const ch = nonNullishOrThrow(text[i],);

    if (inString) {
      if (ch === '\\') {
        /**
         Escaped character pair.
         */
        const next = nonNullishOrThrow(text[i + 1],);
        result.push(
          ch,
          next,
        );
        i += 2;
      }
      else {
        if (ch === '"')
          inString = false;
        result.push(ch,);
        i += 1;
      }
    }
    else if (ch === '"') {
      inString = true;
      result.push(ch,);
      i += 1;
    }
    else if ((ch === '/') && (text[i + 1]
      === '/')) {
      while ((i < text
        .length) && (text[i]
          !== '\n'))
        i += 1;
    }
    else if ((ch === '/')
      && (text[i + 1]
        === '*')) {
      i += 2;
      while ((i < text
        .length) && (!((text[i]
          === '*') && (text[i + 1]
            === '/'))))
        i += 1;
      if (i < text
        .length)
        i += 2;
    }
    else {
      result.push(ch,);
      i += 1;
    }
  }

  return result.join('',);
}
