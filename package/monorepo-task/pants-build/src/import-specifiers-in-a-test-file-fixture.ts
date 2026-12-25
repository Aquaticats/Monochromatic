/**
 Reads the module specifiers a test file's text imports, in one forward pass over the characters.

 The scan skips line comments, block comments, quoted strings and template literals, and reads the string after
 `import`, `import(`, or `from`. Reading with characters instead of a pattern keeps the cost one pass and names no
 regex at the call site.

 @module
 */

//region Helpers

/**
 One module specifier read from a source text, with the offset after its closing quote.
 */
type FoundSpecifier = {
  /**
   The module specifier as written.
   */
  readonly specifier: string;
  /**
   Offset directly after the closing quote.
   */
  readonly end: number;
};

/**
 Whether one character may start a JavaScript identifier.

 @param character - character to test, empty at the end of the text

 @returns whether the character starts an identifier

 @example
 ```ts
 isIdentifierStart('a',); // true
 ```
 */
function isIdentifierStart(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || (character === '_')
    || (character === '$');
}

/**
 Whether one character may continue a JavaScript identifier.

 @param character - character to test, empty at the end of the text

 @returns whether the character continues an identifier

 @example
 ```ts
 isIdentifierPart('7',); // true
 ```
 */
function isIdentifierPart(character: string,): boolean {
  return isIdentifierStart(character,)
    || ((character >= '0') && (character <= '9'));
}

/**
 Whether one character is a quote that may hold a module specifier or a string to skip.

 @param character - character to test

 @returns whether the character is a single quote, double quote or backtick

 @example
 ```ts
 isQuote('\'',); // true
 ```
 */
function isQuote(character: string,): boolean {
  return (character === '\'')
    || (character === '"')
    || (character === '`');
}

/**
 Whether one character is whitespace between a keyword and its specifier.

 @param character - character to test

 @returns whether the character is a space, tab, newline or carriage return

 @example
 ```ts
 isWhitespace('\n',); // true
 ```
 */
function isWhitespace(character: string,): boolean {
  return (character === ' ')
    || (character === '\t')
    || (character === '\n')
    || (character === '\r');
}

/**
 First offset at or after one position that is not whitespace.

 @param text - source text

 @param from - offset to start at

 @returns offset of the first non-whitespace character, or the text's length

 @example
 ```ts
 skipWhitespace({ text: '  x', from: 0 }); // 2
 ```
 */
function skipWhitespace({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   Offset the scan has reached.
   */
  let at = from;
  while ((at < text.length) && isWhitespace(text.charAt(at,),)) at += 1;
  return at;
}

/**
 Reads one quoted string starting at its opening quote, honouring backslash escapes.

 @param text - source text

 @param quoteAt - offset of the opening quote

 @returns the string and the offset after its closing quote, or none when the quote never closes

 @example
 ```ts
 readQuoted({ text: "'abc'", quoteAt: 0 }); // [{ specifier: 'abc', end: 5 }]
 ```
 */
function readQuoted({
  text,
  quoteAt,
}: {
  readonly text: string;
  readonly quoteAt: number;
},): readonly FoundSpecifier[] {
  /**
   Quote character that closes the string.
   */
  const quote = text.charAt(quoteAt,);
  /**
   Characters read from the string so far.
   */
  const characters: string[] = [];
  for (let at = quoteAt + 1; at < text.length; at += 1) {
    /**
     Character under the cursor.
     */
    const character = text.charAt(at,);
    if (character === '\\') {
      characters.push(text.charAt(at + 1,),);
      at += 1;
      continue;
    }
    if (character === quote) {
      return [{
        specifier: characters.join('',),
        end: at + 1,
      },];
    }
    characters.push(character,);
  }
  return [];
}

//endregion Helpers

//region Scanning

/**
 Reads the module specifiers a test file's text imports, in source order.

 The scan covers side-effect imports, dynamic `import()`, and the `from` of import and export statements, and ignores
 comments and string contents. Every offset moves forward once, so the cost stays one pass over the text.

 @param text - whole text of one test file

 @returns module specifiers in the order the scan meets them

 @example
 ```ts
 importedSpecifiersIn("import { probe, } from '../dist/final/node/index.mjs';\n");
 // ['../dist/final/node/index.mjs']
 ```
 */
export function importedSpecifiersIn(text: string,): readonly string[] {
  /**
   Specifiers read so far, in source order.
   */
  const specifiers: string[] = [];
  /**
   Offset the scan has reached.
   */
  let at = 0;
  while (at < text.length) {
    /**
     Character under the cursor.
     */
    const character = text.charAt(at,);
    /**
     Character directly after the cursor.
     */
    const following = text.charAt(at + 1,);
    if ((character === '/') && (following === '/')) {
      while ((at < text.length) && (text.charAt(at,) !== '\n')) at += 1;
      continue;
    }
    if ((character === '/') && (following === '*')) {
      at += 2;
      while ((at < text.length)
        && (!((text.charAt(at,) === '*') && (text.charAt(at + 1,) === '/')))) at += 1;
      at += 2;
      continue;
    }
    if (isQuote(character,)) {
      /**
       String that was skipped whole.
       */
      const [quoted,] = readQuoted({
        text,
        quoteAt: at,
      },);
      if (quoted === undefined) break;
      at = quoted.end;
      continue;
    }
    if (!isIdentifierStart(character,)) {
      at += 1;
      continue;
    }
    /**
     Offset directly after the identifier starting here.
     */
    let end = at + 1;
    while (isIdentifierPart(text.charAt(end,),)) end += 1;
    /**
     Identifier under the cursor.
     */
    const word = text.slice(
      at,
      end,
    );
    if ((word !== 'import') && (word !== 'from')) {
      at = end;
      continue;
    }
    /**
     Offset of the character after the keyword and its whitespace.
     */
    let cursor = skipWhitespace({
      text,
      from: end,
    },);
    if ((word === 'import') && (text.charAt(cursor,) === '(')) {
      cursor = skipWhitespace({
        text,
        from: cursor + 1,
      },);
    }
    if (!isQuote(text.charAt(cursor,),)) {
      at = end;
      continue;
    }
    /**
     Specifier that follows the keyword.
     */
    const [found,] = readQuoted({
      text,
      quoteAt: cursor,
    },);
    if (found === undefined) {
      at = end;
      continue;
    }
    specifiers.push(found.specifier,);
    at = found.end;
  }
  return specifiers;
}

//endregion Scanning
