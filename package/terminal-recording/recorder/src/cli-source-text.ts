/**
 Text helpers for reading TypeScript source imports without mistaking
 documentation or string contents for module specifiers.
 */

//region Comment stripping

/**
 Strips line and block comments from TypeScript source while keeping strings and
 line breaks, so documentation examples are not read as imports.

 @param text - TypeScript module text

 @returns text with comments replaced by spaces and newlines kept

 @example
 ```ts
 const code = stripSourceComments('// import x from "y";\nexport const a = 1;');
 ```
 */
export function stripSourceComments(text: string,): string {
  /**
   Current scanner state: plain code, a line comment, a block comment, or one
   kind of quoted string.
   */
  let state: 'code' | 'line' | 'block' | 'single' | 'double' | 'template' = 'code';
  /**
   Text collected after dropping comments.
   */
  let result = '';
  /**
   Position of the character being inspected.
   */
  let index = 0;
  while (index < text.length) {
    /**
     Current character.
     */
    const character = text[index] ?? '';
    /**
     Character immediately after the current one.
     */
    const next = text[index + 1] ?? '';
    if (state === 'code') {
      if ((character === '/') && (next === '/')) {
        state = 'line';
        result += '  ';
        index += 2;
        continue;
      }
      if ((character === '/') && (next === '*')) {
        state = 'block';
        result += '  ';
        index += 2;
        continue;
      }
      if (character === '\'')
        state = 'single';
      else if (character === '"')
        state = 'double';
      else if (character === '`')
        state = 'template';
      result += character;
      index += 1;
      continue;
    }
    if (state === 'line') {
      if (character === '\n') {
        state = 'code';
        result += '\n';
      }
      else {
        result += ' ';
      }
      index += 1;
      continue;
    }
    if (state === 'block') {
      if ((character === '*') && (next === '/')) {
        state = 'code';
        result += '  ';
        index += 2;
        continue;
      }
      result += character === '\n' ? '\n' : ' ';
      index += 1;
      continue;
    }
    if (character === '\\') {
      result += character;
      /**
       Position of the escaped character after the backslash.
       */
      const escapedIndex = index + 1;
      /**
       Escaped character, absent at the end of the text.
       */
      const escaped = text[escapedIndex];
      if (escaped !== undefined)
        result += escaped;
      index += 2;
      continue;
    }
    if (((state === 'single') && (character === '\''))
      || ((state === 'double') && (character === '"'))
      || ((state === 'template') && (character === '`'))) {
      state = 'code';
    }
    result += character;
    index += 1;
  }
  return result;
}

//endregion Comment stripping
