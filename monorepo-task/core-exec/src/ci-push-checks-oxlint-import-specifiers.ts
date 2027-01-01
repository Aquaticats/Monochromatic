/**
 The TypeScript import-specifier scanner the Oxlint build-needs check reads package sources with.

 It skips comments, strings and template literals, and reads only the string literal after a `from`, an `import` or a dynamic
 `import(`. It is a linear character scan rather than a parser, so the push-checks quick job can run it before any
 dependency is installed.

 @module
 */

//region Reading TypeScript import specifiers

/**
 The token after which a `/` starts a regular expression literal rather than division, so a quote inside a pattern is
 not read as a string delimiter.
 */
const REGEX_PREDECESSOR_TOKENS: ReadonlySet<string> = new Set([
  '',
  '(',
  '[',
  '{',
  ',',
  ';',
  ':',
  '=',
  '!',
  '?',
  '&',
  '|',
  '+',
  '-',
  '*',
  '%',
  '^',
  '~',
  '<',
  '>',
  'return',
  'case',
  'throw',
  'typeof',
  'void',
  'delete',
  'in',
  'of',
  'new',
  '=>',
]);

/**
 Whether a character can start or continue a JavaScript identifier.

 @param character - the character to test

 @returns true when the character can start or continue an identifier
 */
function isIdentifierCharacter({ character, }: { readonly character: string; },): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 What one character scan found, used to track the token before `from`, `import` or `import(`.
 */
type ScanState = {
  /**
   The last significant token: an identifier word or a punctuation character.
   */
  lastToken: string;
  /**
   The significant token before {@link lastToken}, which tells `import(` from a call named import.
   */
  tokenBeforeLast: string;
  /**
   Whether the scanner is inside a template literal rather than code.
   */
  inTemplate: boolean;
  /**
   The brace depths at which a template `${` expression returns to its template literal.
   */
  readonly templateReturnDepths: number[];
  /**
   Nesting depth of `{}` currently open in code.
   */
  braceDepth: number;
  /**
   What the scan has collected.
   */
  readonly specifiers: string[];
};

/**
 Records one significant token, shifting the previous ones.
 */
function noteToken({
  state,
  token,
}: {
  readonly state: ScanState;
  readonly token: string
},): void {
  state.tokenBeforeLast = state.lastToken;
  state.lastToken = token;
}

/**
 Records a string literal when the tokens before it make it an import specifier.
 */
function noteString({
  state,
  text,
}: {
  readonly state: ScanState;
  readonly text: string;
},): void {
  if ((state.lastToken === 'from')
    || (state.lastToken === 'import')
    || ((state.lastToken === '(') && (state.tokenBeforeLast === 'import'))) {
    state.specifiers
      .push(text,);
  }
  noteToken({
    state,
    token: '<string>',
  },);
}

/**
 The string or template literal text from a quote, advancing the cursor past its closing quote.

 @param text - the whole file text
 
 @param start - index of the opening quote
 
 @param quote - the quote character or a backtick

 @returns the literal text and the index after the closing quote
 */
function literalTextAt({
  text,
  start,
  quote,
}: {
  readonly text: string;
  readonly start: number;
  readonly quote: string;
},): {
  readonly value: string;
  readonly next: number
} {
  /**
   Characters collected before any escape, raw because specifiers carry no escapes worth decoding.
   */
  const pieces: string[] = [];
  for (let index = start + 1; index < text.length; index += 1) {
    /**
     The character at the cursor.
     */
    const character = text[index] ?? '';
    if (character === '\\') {
      pieces.push(text[index + 1] ?? '',);
      index += 1;
      continue;
    }
    if (character === quote) {
      return {
        value: pieces.join('',),
        next: index + 1,
      };
    }
    pieces.push(character,);
  }
  return {
    value: pieces.join('',),
    next: text.length,
  };
}

/**
 Skips a regular expression literal, returning the index after its closing slash.

 @param text - the whole file text
 
 @param start - index of the opening slash

 @returns the index after the closing slash and its flags
 */
function regexEndAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number
},): number {
  /**
   The scan's cursor and whether it is inside a character class, where `/` does not close the pattern.
   */
  const scan = {
    inClass: false,
    index: start + 1,
  };
  while (scan.index < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[scan.index] ?? '';
    if (character === '\\') {
      scan.index += 2;
      continue;
    }
    if (character === '[') {
      scan.inClass = true;
      scan.index += 1;
      continue;
    }
    if (character === ']') {
      scan.inClass = false;
      scan.index += 1;
      continue;
    }
    if ((character === '/') && (!scan.inClass)) return scan.index + 1;
    if ((character === '\n') && (!scan.inClass)) return scan.index;
    scan.index += 1;
  }
  return text.length;
}

/**
 Reads every import specifier of one TypeScript source, skipping comments, strings and template literals.

 @param text - one TypeScript file's text

 @returns each specifier the file imports, in source order

 @example
 ```ts
 importSpecifiersOf({ text: `import { a } from './a.ts';\n` }); // ['./a.ts']
 ```
 */
export function importSpecifiersOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The scanner's mutable state.
   */
  const state: ScanState = {
    lastToken: '',
    tokenBeforeLast: '',
    inTemplate: false,
    templateReturnDepths: [],
    braceDepth: 0,
    specifiers: [],
  };
  /**
   Cursor over the file text.
   */
  const cursor = {
    at: 0,
  };
  while (cursor.at < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[cursor.at] ?? '';
    if (state.inTemplate) {
      if (character === '\\') {
        cursor.at += 2;
        continue;
      }
      if (character === '`') {
        state.inTemplate = false;
        cursor.at += 1;
        continue;
      }
      if ((character === '$') && (text[cursor.at + 1] === '{')) {
        state.templateReturnDepths
          .push(state.braceDepth,);
        state.braceDepth += 1;
        state.inTemplate = false;
        cursor.at += 2;
        continue;
      }
      cursor.at += 1;
      continue;
    }
    if (isIdentifierCharacter({
      character,
    },)) {
      /**
       The whole identifier word starting at the cursor.
       */
      let end = cursor.at + 1;
      while ((end < text.length) && isIdentifierCharacter({ character: text[end] ?? '', },)) end += 1;
      noteToken({
        state,
        token: text.slice(
          cursor.at,
          end,
        ),
      },);
      cursor.at = end;
      continue;
    }
    if ((character === '/') && (text[cursor.at + 1] === '/')) {
      /**
       End of the line comment, or of the file.
       */
      const lineEnd = text.indexOf(
        '\n',
        cursor.at + 2,
      );
      cursor.at = lineEnd === (-1) ? text.length : lineEnd + 1;
      continue;
    }
    if ((character === '/') && (text[cursor.at + 1] === '*')) {
      /**
       End of the block comment, or of the file.
       */
      const blockEnd = text.indexOf(
        '*/',
        cursor.at + 2,
      );
      cursor.at = blockEnd === (-1) ? text.length : blockEnd + 2;
      continue;
    }
    if ((character === '\'')
      || (character === '"'))
      {
      /**
       The literal read from this quote and the cursor after its closing quote.
       */
      const literal = literalTextAt({
        text,
        start: cursor.at,
        quote: character,
      },);
      noteString({
        state,
        text: literal.value,
      },);
      cursor.at = literal.next;
      continue;
    }
    if (character === '`') {
      state.inTemplate = true;
      cursor.at += 1;
      continue;
    }
    if ((character === '/')
      && REGEX_PREDECESSOR_TOKENS.has(state.lastToken,))
      {
      cursor.at = regexEndAt({
        text,
        start: cursor.at,
      },);
      noteToken({
        state,
        token: '<regex>',
      },);
      continue;
    }
    if (character === '{') {
      state.braceDepth += 1;
      noteToken({
        state,
        token: '{',
      },);
      cursor.at += 1;
      continue;
    }
    if (character === '}') {
      state.braceDepth -= 1;
      noteToken({
        state,
        token: '}',
      },);
      if (state.templateReturnDepths
        .at(-1,)
        === state.braceDepth) {
        state.templateReturnDepths
          .pop();
        state.inTemplate = true;
      }
      cursor.at += 1;
      continue;
    }
    if ((character === '=') && (text[cursor.at + 1] === '>')) {
      noteToken({
        state,
        token: '=>',
      },);
      cursor.at += 2;
      continue;
    }
    if ((character === ' ')
      || (character === '\t')
      || (character === '\n')
      || (character === '\r'))
      {
      cursor.at += 1;
      continue;
    }
    noteToken({
      state,
      token: character,
    },);
    cursor.at += 1;
  }
  return state.specifiers;
}

//endregion Reading TypeScript import specifiers
