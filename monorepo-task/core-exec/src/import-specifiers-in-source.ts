/**
 Reads the module specifiers a TypeScript or JavaScript source text imports or re-exports.

 The scan skips comments and template literals, and reads only the string that follows an
 import or export statement's `from`, a side-effect `import`, a dynamic `import()` or a
 `require()` call, so prose or fixture text that names a package is never an import site.

 @module
 */

import {
  tokenizeSource,
} from './import-specifier-tokenizer.ts';

//region Constants

/**
 Upper bound on tokens one import statement is walked forward from its keyword, so an
 unterminated statement cannot scan the rest of the file.
 */
const MAX_SPECIFIER_SCAN_TOKENS = 300;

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
     Token after that one.
     */
    const afterNext = tokens[index + 2];
    /**
     Whether the statement imports or re-exports types only. In `import type, { a, } from` the word is the name of a default
     import.
     */
    const typeOnly = (next?.kind === 'identifier')
      && (next.text === 'type')
      && (afterNext?.text !== ',');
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
              // Nothing stands between `type` and `from` in `import type from './a.ts'`, where it is a name as well.
              typeOnly: typeOnly && (cursor > (index + 2)),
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
