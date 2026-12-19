/**
 Reads the module specifiers a TypeScript or JavaScript source text imports or re-exports.

 The scan skips comments and template literals, and reads only the string that follows an
 import or export statement's `from`, a side-effect `import`, a dynamic `import()` or a
 `require()` call, so prose or fixture text that names a package is never an import site.

 @module
 */

//region Constants

/**
 Upper bound on tokens one import statement is walked forward from its keyword, so an
 unterminated statement cannot scan the rest of the file.
 */
const MAX_SPECIFIER_SCAN_TOKENS = 300;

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
type SourceToken = {
  /**
   Token class.
   */
  readonly kind: 'identifier' | 'regex' | 'string' | 'punctuation' | 'template';
  /**
   Identifier name, string value, or punctuation character.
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
function slashStartsRegexLiteral(previous: SourceToken | undefined,): boolean {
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
  return ![')', ']', '}',].includes(previous.text,);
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
function tokenizeSource({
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
        text: '',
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

//region Specifiers

/**
 One module specifier a source text imports or re-exports.
 */
export type SourceImport = {
  /**
   Module specifier as written.
   */
  readonly specifier: string;
  /**
   One-based line of the specifier string.
   */
  readonly line: number;
  /**
   Whether the statement imports types only.
   */
  readonly typeOnly: boolean;
};

/**
 Read the module specifiers one source text imports or re-exports.

 @param sourceText - whole source text of a module

 @returns specifiers in source order

 @example
 ```ts
 importedSpecifiers({ sourceText: "import { x } from '@scope/pkg/ts';" });
 // [{ specifier: '@scope/pkg/ts', line: 1, typeOnly: false }]
 ```
 */
export function importedSpecifiers({
  sourceText,
}: {
  readonly sourceText: string;
},): readonly SourceImport[] {
  /**
   Tokens of the source text the scan walks.
   */
  const tokens = tokenizeSource({ sourceText, },);
  /**
   Specifiers read so far, in source order.
   */
  const specifiers: SourceImport[] = [];
  for (let index = 0; index < tokens.length; index += 1) {
    /**
     Current token under the scan.
     */
    const token = tokens[index];
    if ((token === undefined) || (token.kind !== 'identifier'))
      continue;
    /**
     Token directly after the keyword.
     */
    const next = tokens[index + 1];
    /**
     Token directly before the keyword.
     */
    const previous = tokens[index - 1];
    if (token.text === 'require') {
      if ((previous?.kind === 'punctuation') && (previous.text === '.'))
        continue;
      if ((next?.kind === 'punctuation') && (next.text === '(')) {
        /**
         First argument of the call.
         */
        const argument = tokens[index + 2];
        if (argument?.kind === 'string') {
          specifiers.push({
            specifier: argument.text,
            line: argument.line,
            typeOnly: false,
          },);
        }
      }
      continue;
    }
    if ((token.text !== 'import') && (token.text !== 'export'))
      continue;
    if (token.text === 'import') {
      if ((next?.kind === 'punctuation') && (next.text === '.'))
        continue;
      if ((next?.kind === 'punctuation') && (next.text === '(')) {
        /**
         First argument of the call.
         */
        const argument = tokens[index + 2];
        if (argument?.kind === 'string') {
          specifiers.push({
            specifier: argument.text,
            line: argument.line,
            typeOnly: false,
          },);
        }
        continue;
      }
      if (next?.kind === 'string') {
        specifiers.push({
          specifier: next.text,
          line: next.line,
          typeOnly: false,
        },);
        continue;
      }
    }
    /**
     Whether the statement imports or re-exports types only.
     */
    const typeOnly = (next?.kind === 'identifier') && (next.text === 'type');
    /**
     Offset of the token the forward scan is reading.
     */
    let cursor = index + 1;
    /**
     Brace and bracket nesting depth inside the statement.
     */
    let depth = 0;
    while ((cursor < tokens.length) && (cursor < (index + MAX_SPECIFIER_SCAN_TOKENS))) {
      /**
       Token the forward scan is reading.
       */
      const candidate = tokens[cursor];
      if (candidate === undefined)
        break;
      if (candidate.kind === 'punctuation') {
        if ((candidate.text === '{') || (candidate.text === '(')
          || (candidate.text === '['))
          depth += 1;
        else if ((candidate.text === '}') || (candidate.text === ')')
          || (candidate.text === ']')) {
          depth -= 1;
          if (depth < 0)
            break;
        }
        else if ((depth === 0) && ((candidate.text === ';') || (candidate.text === '=')))
          break;
      }
      else if ((depth === 0) && (candidate.kind === 'identifier')) {
        if (candidate.text === 'from') {
          /**
           String token after `from`, when the statement has one.
           */
          const target = tokens[cursor + 1];
          if (target?.kind === 'string') {
            specifiers.push({
              specifier: target.text,
              line: target.line,
              typeOnly,
            },);
          }
          break;
        }
        if ((candidate.text === 'import') || (candidate.text === 'export'))
          break;
      }
      cursor += 1;
    }
  }
  return specifiers;
}

/**
 Reduce an import specifier to the package that provides it.

 Relative paths, absolute paths, `node:` builtins and `#` private imports name no package,
 so they answer without a `packageName`. A subpath import belongs to the package before it.

 @param specifier - import specifier as written in source

 @returns holder whose `packageName` member is present when the specifier names a package

 @example
 ```ts
 packageNameOfSpecifier({ specifier: '@scope/pkg/ts' }); // { packageName: '@scope/pkg' }
 ```
 */
export function packageNameOfSpecifier({
  specifier,
}: {
  readonly specifier: string;
},): { readonly packageName?: string } {
  if (
    (specifier === '')
      || specifier.startsWith('.',)
      || specifier.startsWith('/',)
      || specifier.startsWith('node:',)
      || specifier.startsWith('#',)
  )
    return {};
  /**
   Slash-separated segments of the specifier.
   */
  const segments = specifier.split('/',);
  if (specifier.startsWith('@',)) {
    /**
     Package scope segment, starting with `@`.
     */
    const [scope, name,] = segments;
    if ((scope === undefined) || (name === undefined)
      || (name === ''))
      return {};
    return { packageName: `${scope}/${name}`, };
  }
  /**
   First segment of an unscoped specifier.
   */
  const [first,] = segments;
  return ((first === undefined) || (first === ''))
    ? {}
    : { packageName: first, };
}

/**
 The DefinitelyTyped package name that supplies a bare package's type declarations.

 @param packageName - bare package name an import names

 @returns the matching `@types/` package name

 @example
 ```ts
 atTypesNameOfPackage({ packageName: 'hast' }); // '@types/hast'
 ```
 */
export function atTypesNameOfPackage({
  packageName,
}: {
  readonly packageName: string;
},): string {
  if (packageName.startsWith('@',)) {
    /**
     Partial path after `@`, with scoped separators flattened for `@types/`.
     */
    const flattened = packageName.slice(1,)
      .split('/',)
      .join('__',);
    return `@types/${flattened}`;
  }
  return `@types/${packageName}`;
}

//endregion
