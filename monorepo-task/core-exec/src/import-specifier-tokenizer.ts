/**
 Tokenizes JavaScript or TypeScript source text for the module-specifier scan,
 skipping comments, template contents and regular expression literals.

 @module
 */

//region Constants

/**
 Lowest UTF-16 code unit of an ASCII uppercase letter.
 */
const LOWEST_UPPERCASE_CODE = 65;

/**
 Highest UTF-16 code unit of an ASCII uppercase letter.
 */
const HIGHEST_UPPERCASE_CODE = 90;

/**
 Lowest UTF-16 code unit of an ASCII lowercase letter.
 */
const LOWEST_LOWERCASE_CODE = 97;

/**
 Highest UTF-16 code unit of an ASCII lowercase letter.
 */
const HIGHEST_LOWERCASE_CODE = 122;

/**
 UTF-16 code unit of an underscore, which may start or continue an identifier.
 */
const UNDERSCORE_CODE = 95;

/**
 UTF-16 code unit of a dollar sign, which may start or continue an identifier.
 */
const DOLLAR_SIGN_CODE = 36;

/**
 Lowest UTF-16 code unit of an ASCII digit.
 */
const LOWEST_DIGIT_CODE = 48;

/**
 Highest UTF-16 code unit of an ASCII digit.
 */
const HIGHEST_DIGIT_CODE = 57;

//endregion

//region Tokenizing

/**
 One lexical token that can carry or delimit a module specifier.
 */
export type SourceToken = {
  /**
   Token class.
   */
  readonly kind: 'identifier' | 'regex' | 'string' | 'punctuation' | 'template';
  /**
   Identifier name, string value, punctuation character, or a template literal's text as written.
   */
  readonly text: string;
  /**
   First line of the token, one-based.
   */
  readonly line: number;
};

/**
 Whether a UTF-16 code unit can start an identifier.

 @param code - code unit of the source text

 @returns whether the code unit starts an identifier

 @example
 ```ts
 isIdentifierStart(LOWEST_UPPERCASE_CODE); // true
 ```
 */
function isIdentifierStart(code: number,): boolean {
  return ((code >= LOWEST_UPPERCASE_CODE) && (code <= HIGHEST_UPPERCASE_CODE))
    || ((code >= LOWEST_LOWERCASE_CODE) && (code <= HIGHEST_LOWERCASE_CODE))
    || (code === UNDERSCORE_CODE)
    || (code === DOLLAR_SIGN_CODE);
}

/**
 Whether a UTF-16 code unit can continue an identifier.

 @param code - code unit of the source text

 @returns whether the code unit continues an identifier

 @example
 ```ts
 isIdentifierPart(LOWEST_DIGIT_CODE); // true
 ```
 */
function isIdentifierPart(code: number,): boolean {
  return isIdentifierStart(code,)
    || ((code >= LOWEST_DIGIT_CODE) && (code <= HIGHEST_DIGIT_CODE));
}

/**
 Whether a slash after the given token can start a regular expression literal rather than a division.

 @param previous - token directly before the slash, absent at the start of the source

 @returns true when the slash can start a regular expression literal

 @example
 ```ts
 slashStartsRegexLiteral(undefined); // true
 ```
 */
function slashStartsRegexLiteral(previous?: SourceToken,): boolean {
  if (previous === undefined) return true;
  if (previous.kind === 'identifier') {
    return [
      'return',
      'throw',
      'case',
      'delete',
      'void',
      'typeof',
      'instanceof',
      'in',
      'of',
      'new',
      'do',
      'else',
      'yield',
      'await',
    ].includes(previous.text,);
  }
  if (previous.kind !== 'punctuation') return false;
  return ![
    ')',
    ']',
    '}',
  ].includes(previous.text,);
}

/**
 Split a source text into the tokens this scan reads, skipping comments, regex literals and template contents.

 @param sourceText - whole source text

 @returns tokens in source order

 @example
 ```ts
 tokenizeSource({ sourceText: 'x' });
 ```
 */
export function tokenizeSource({
  sourceText,
}: {
  readonly sourceText: string;
},): readonly SourceToken[] {
  /**
   Tokens read so far, in source order.
   */
  const tokens: SourceToken[] = [];
  /**
   Current offset and line of the scan.
   */
  const state = {
    index: 0,
    line: 1,
  };
  while (state.index < sourceText.length) {
    /**
     Current character under the cursor.
     */
    const character = sourceText.charAt(state.index,);
    if (character === '\n') {
      state.line += 1;
      state.index += 1;
      continue;
    }
    if ((character === ' ') || (character === '\t')
      || (character === '\r')) {
      state.index += 1;
      continue;
    }
    /**
     Character directly after the current one.
     */
    const following = sourceText.charAt(state.index + 1,);
    if ((character === '/') && (following === '/')) {
      while ((state.index < sourceText.length) && (sourceText.charAt(state.index,) !== '\n'))
        state.index += 1;
      continue;
    }
    if ((character === '/') && (following === '*')) {
      state.index += 2;
      while (
        (state.index < sourceText.length)
          && (!((sourceText.charAt(state.index,) === '*') && (sourceText.charAt(state.index + 1,) === '/')))
      ) {
        if (sourceText.charAt(state.index,) === '\n')
          state.line += 1;
        state.index += 1;
      }
      state.index += 2;
      continue;
    }
    if ((character === '\'') || (character === '"')) {
      /**
       Quote character that closes this string.
       */
      const quote = character;
      /**
       Cursor walking the string body.
       */
      let cursor = state.index + 1;
      /**
       Unescaped string value read so far.
       */
      let value = '';
      while ((cursor < sourceText.length) && (sourceText.charAt(cursor,) !== quote)) {
        /**
         Character under the string cursor.
         */
        const current = sourceText.charAt(cursor,);
        if (current === '\\') {
          value += sourceText.charAt(cursor + 1,);
          cursor += 2;
          continue;
        }
        if (current === '\n')
          state.line += 1;
        value += current;
        cursor += 1;
      }
      tokens.push({
        kind: 'string',
        text: value,
        line: state.line,
      },);
      state.index = cursor + 1;
      continue;
    }
    if (character === '`') {
      /**
       Line the template literal starts on.
       */
      const tokenLine = state.line;
      /**
       Cursor walking the template body.
       */
      let cursor = state.index + 1;
      while ((cursor < sourceText.length) && (sourceText.charAt(cursor,) !== '`')) {
        /**
         Character under the template cursor.
         */
        const current = sourceText.charAt(cursor,);
        if (current === '\\') {
          cursor += 2;
          continue;
        }
        if (current === '\n')
          state.line += 1;
        cursor += 1;
      }
      tokens.push({
        kind: 'template',
        text: sourceText.slice(
          state.index + 1,
          cursor,
        ),
        line: tokenLine,
      },);
      state.index = cursor + 1;
      continue;
    }
    if ((character === '/')
      && slashStartsRegexLiteral(tokens.at((-1),),)) {
      /**
       Line the candidate regular expression literal starts on.
       */
      const tokenLine = state.line;
      /**
       Cursor walking the regular expression body.
       */
      let cursor = state.index + 1;
      /**
       Whether the cursor stands inside a character class, where a slash does not end the literal.
       */
      let inCharacterClass = false;
      /**
       Whether a closing slash was found.
       */
      let closed = false;
      while (cursor < sourceText.length) {
        /**
         Character under the regular expression cursor.
         */
        const current = sourceText.charAt(cursor,);
        if (current === '\\') {
          cursor += 2;
          continue;
        }
        if (current === '\n') break;
        if (current === '[') {
          inCharacterClass = true;
          cursor += 1;
          continue;
        }
        if (current === ']') {
          inCharacterClass = false;
          cursor += 1;
          continue;
        }
        if ((current === '/') && (!inCharacterClass)) {
          cursor += 1;
          closed = true;
          break;
        }
        cursor += 1;
      }
      if (closed) {
        while ((cursor < sourceText.length)
          && isIdentifierPart(sourceText.codePointAt(cursor,) ?? 0,)) cursor += 1;
        tokens.push({
          kind: 'regex',
          text: sourceText.slice(
            state.index,
            cursor,
          ),
          line: tokenLine,
        },);
        state.index = cursor;
        continue;
      }
    }
    /**
     UTF-16 code unit of the current character.
     */
    const code = sourceText.codePointAt(state.index,) ?? 0;
    if (isIdentifierStart(code,)) {
      /**
       Cursor at the end of the identifier run.
       */
      let cursor = state.index;
      while ((cursor < sourceText.length) && isIdentifierPart(sourceText.codePointAt(cursor,) ?? 0,))
        cursor += 1;
      tokens.push({
        kind: 'identifier',
        text: sourceText.slice(
          state.index,
          cursor,
        ),
        line: state.line,
      },);
      state.index = cursor;
      continue;
    }
    tokens.push({
      kind: 'punctuation',
      text: character,
      line: state.line,
    },);
    state.index += 1;
  }
  return tokens;
}

//endregion
