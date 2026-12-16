/**
 Reads the module specifiers and string values of a TypeScript source file without a regex or a parser.

 Comments and string bodies are not read as code: a fixture that writes `import ... from '...'` as text is not a module
 import. A specifier is recorded only when a specifier keyword is the last token before its string, so the scan follows
 real imports and dynamic `import()` calls, not prose.

 @module
 */

//region Constants and types

/**
 Words that introduce a module specifier.
 */
const SPECIFIER_KEYWORDS = new Set(['import', 'from', 'require',]);

/**
 Characters that open and close a quoted string.
 */
const QUOTES = new Set(['\'', '"',]);

/**
 One quoted token read from a source file.
 */
export type ParsedSource = {
  /** Module specifiers the file names. */
  readonly specifiers: readonly string[];
  /** Every string value the file holds. */
  readonly strings: readonly string[];
};

//endregion

//region Reading characters

/**
 Whether a character continues an identifier.

 @param character - one character of source

 @returns true for a letter, digit, underscore or dollar

 @example
 ```ts
 isIdentifierPart('a'); // true
 ```
 */
function isIdentifierPart(character: string,): boolean {
  return (character >= 'a' && character <= 'z')
    || (character >= 'A' && character <= 'Z')
    || (character >= '0' && character <= '9')
    || character === '_'
    || character === '$';
}

/**
 Whether a character is whitespace this scan steps over.

 @param character - one character of source

 @returns true for a space, tab, carriage return or newline

 @example
 ```ts
 isWhitespace('\n'); // true
 ```
 */
function isWhitespace(character: string,): boolean {
  return character === ' ' || character === '\t' || character === '\n' || character === '\r';
}

/**
 Reads the quoted string that opens at an index.

 @param options - the source text and the opening quote's index

 @returns the string value and the index after the closing quote

 @example
 ```ts
 readString({ text: "'a'", openIndex: 0 }); // { value: 'a', next: 3 }
 ```
 */
function readString({
  text,
  openIndex,
}: {
  readonly text: string;
  readonly openIndex: number;
},): { readonly value: string; readonly next: number } {
  const quote = text[openIndex] ?? '';
  let value = '';
  let index = openIndex + 1;
  while ((index < text.length) && (text[index] !== quote)) {
    if (text[index] === '\\') {
      value += text[index + 1] ?? '';
      index += 2;
      continue;
    }
    value += text[index] ?? '';
    index += 1;
  }
  return { value, next: index + 1, };
}

/**
 Reads a template literal's static text, noting whether it interpolates a value.

 @param options - the source text and the opening backtick's index

 @returns the template's text, whether it interpolates, and the index after the closing backtick

 @example
 ```ts
 readTemplate({ text: '`x`', openIndex: 0 });
 ```
 */
function readTemplate({
  text,
  openIndex,
}: {
  readonly text: string;
  readonly openIndex: number;
},): { readonly value: string; readonly interpolates: boolean; readonly next: number } {
  let value = '';
  let interpolates = false;
  let index = openIndex + 1;
  while ((index < text.length) && (text[index] !== '`')) {
    if (text[index] === '\\') {
      value += text[index + 1] ?? '';
      index += 2;
      continue;
    }
    if ((text[index] === '$') && (text[index + 1] === '{')) {
      interpolates = true;
      index += 2;
      continue;
    }
    value += text[index] ?? '';
    index += 1;
  }
  return { value, interpolates, next: index + 1, };
}

//endregion

//region Reading a source file

/**
 The module specifiers and string values in one source file.

 @param text - the source text

 @returns every module specifier and every string value

 @example
 ```ts
 tokenise("import { a } from '../dist/index.mjs'").specifiers;
 ```
 */
export function tokenise(text: string,): ParsedSource {
  const specifiers: string[] = [];
  const strings: string[] = [];
  let lastKeyword: string | undefined;
  let afterDot = false;
  let index = 0;
  while (index < text.length) {
    const character = text[index] ?? '';
    if (isWhitespace(character,)) {
      index += 1;
      continue;
    }
    if ((character === '/') && (text[index + 1] === '/')) {
      while ((index < text.length) && (text[index] !== '\n')) index += 1;
      continue;
    }
    if ((character === '/') && (text[index + 1] === '*')) {
      const close = text.indexOf('*/', index + 2,);
      index = close === -1 ? text.length : close + 2;
      continue;
    }
    if (QUOTES.has(character,)) {
      const read = readString({ text, openIndex: index, },);
      strings.push(read.value,);
      if ((lastKeyword !== undefined) && (!afterDot)) specifiers.push(read.value,);
      index = read.next;
      lastKeyword = undefined;
      afterDot = false;
      continue;
    }
    if (character === '`') {
      const read = readTemplate({ text, openIndex: index, },);
      strings.push(read.value,);
      if ((lastKeyword !== undefined) && (!afterDot) && (!read.interpolates)) specifiers.push(read.value,);
      index = read.next;
      lastKeyword = undefined;
      afterDot = false;
      continue;
    }
    if (isIdentifierPart(character,)) {
      let word = '';
      while ((index < text.length) && isIdentifierPart(text[index] ?? '',)) {
        word += text[index] ?? '';
        index += 1;
      }
      lastKeyword = (!afterDot && SPECIFIER_KEYWORDS.has(word,)) ? word : undefined;
      afterDot = false;
      continue;
    }
    if (character === '.') {
      afterDot = true;
      lastKeyword = undefined;
      index += 1;
      continue;
    }
    if (character === '(') {
      // A dynamic import or require keeps its keyword across the parenthesis.
      index += 1;
      afterDot = false;
      continue;
    }
    lastKeyword = undefined;
    afterDot = false;
    index += 1;
  }
  return { specifiers: [...new Set(specifiers,),], strings: [...new Set(strings,),], };
}

//endregion
