/**
 Removing JavaScript comments from generated module text before scanning its
 imports.

 A bundled module keeps the TSDoc examples of the files it inlined, and those
 examples spell import statements without being one. Stripping comments keeps
 the scan on real module syntax.
 */

//region Comment stripping

/**
 Whether a character is one of the three JavaScript quote characters.

 @param character - character under inspection

 @returns whether a string body starts at this character

 @example
 ```ts
 isQuoteCharacter('"'); // true
 ```
 */
function isQuoteCharacter(character: string,): boolean {
  return (character === '"')
    || (character === '\'')
    || (character === '`');
}

/**
 Replaces comments by spaces while keeping strings and line breaks, so import
 scanning ignores documented examples and keeps report line numbers stable.

 @param text - generated module text

 @returns text whose comments hold spaces and whose newlines are unchanged

 @example
 ```ts
 const code = stripModuleComments('// import "x";\nexport const a = 1;');
 ```
 */
export function stripModuleComments(text: string,): string {
  /**
   Scanner state: code, a comment, or a quoted string body.
   */
  let state: 'code' | 'line' | 'block' | 'quote' = 'code';
  /**
   Quote character that closes the current string.
   */
  let quote = '';
  /**
   Text accumulated with comments removed.
   */
  let result = '';
  /**
   Position of the character being read.
   */
  let index = 0;
  while (index < text.length) {
    /**
     Current character.
     */
    const character = text[index] ?? '';
    /**
     Following character, absent at the end of the text.
     */
    const next = text[index + 1] ?? '';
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
    if (state === 'quote') {
      if (character === '\\') {
        result += character;
        result += next;
        index += 2;
        continue;
      }
      if (character === quote)
        state = 'code';
      result += character;
      index += 1;
      continue;
    }
    /**
     Whether the next two characters are an opening comment delimiter.
     */
    const isCommentStart = (character === '/')
      && ((next === '/') || (next === '*'));
    if (isCommentStart) {
      state = next === '/' ? 'line' : 'block';
      result += '  ';
      index += 2;
      continue;
    }
    if (isQuoteCharacter(character,)) {
      state = 'quote';
      quote = character;
    }
    result += character;
    index += 1;
  }
  return result;
}

//endregion Comment stripping
