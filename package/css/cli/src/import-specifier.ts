/**
 Reads the target and trailing conditions of an import prelude and resolves the target to a file.

 @module
 */

import {
  dirname,
  isAbsolute,
  resolve,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  type CSSToken,
  type CssAtRule,
  isClosingToken,
  isTokenString,
  isTokenURL,
  isTriviaToken,
  rawTextOfTokens,
  tokenData,
} from '@monochromatic-dev/css-core-edit/ts';
import {
  existsSync,
} from './fs.ts';
import { resolvePackage, } from './package-resolver.ts';
import { isPackageSpecifier, } from './specifier.ts';

//region Specifier extraction

/**
 What an `\@import` prelude names: the file to inline and the conditions the
 inlined rules must stay under.
 */
type ImportPrelude = {
  /**
   Unescaped, unquoted target text.
   */
  readonly specifier: string;
  /**
   Text after the target: a media query list, `layer(...)`, `supports(...)`,
   or nothing at all.
   */
  readonly conditionText: string;
};

/**
 Index of the prelude token naming the imported file: the first string token
 (covers `'x.css'` and `url("x.css")`) or URL token (covers unquoted
 `url(x.css)`), so trailing conditions never corrupt the specifier.
 
 @param preludeTokens - Token slice between the at-keyword and the `;`.
 
 @returns Index of the target token, or -1 when the prelude names none.
 */
function importTargetIndex(preludeTokens: readonly CSSToken[],): number {
  return preludeTokens.findIndex(function isImportTarget(token,) {
    return isTokenString(token,) || isTokenURL(token,);
  },);
}

/**
 Unquoted text an import target token carries.
 
 @param token - Token at {@link importTargetIndex}.
 
 @returns Unescaped, unquoted specifier text.
 
 @throws When the token is neither a string nor a url() token.
 */
function importTargetText(token: CSSToken,): string {
  if (isTokenString(token,) || isTokenURL(token,))
    return tokenData(token,)
      .value;
  throw new Error(`@import target must be a string or url() token: '${token[1]}'`,);
}

/**
 Tokens a prelude carries from a start index, or none when the index is the
 -1 a failed search reports.
 
 @param tokens - Token slice to cut.
 
 @param startIndex - Index the kept slice begins at.
 
 @returns Tokens from the start index to the end, empty for -1.
 */
function tokensAfterIndex({
  tokens,
  startIndex,
}: {
  readonly tokens: readonly CSSToken[];
  readonly startIndex: number;
},): readonly CSSToken[] {
  if (startIndex === (-1))
    return [];
  return tokens.slice(startIndex,);
}

/**
 Reads the target and the trailing conditions of an `\@import` prelude.
 Conditions are everything after the target and after the parenthesis that
 closes a `url("x.css")` form; `layer(base)`, `supports(...)`, and a media
 query list all sit in that trailing text.
 
 @param node - Import at-rule.
 
 @returns Target text plus the condition text trailing it.
 
 @throws When the prelude carries no string or url() target.

 @example
 ```ts
 importPrelude(node);
 ```
 */
export function importPrelude(node: CssAtRule,): ImportPrelude {
  /**
   Index of the token naming the imported file.
   */
  const targetIndex = importTargetIndex(node.preludeTokens,);
  if (targetIndex === (-1)) {
    throw new Error(
      `@import needs a string or url() target: '@import ${
        rawTextOfTokens({ tokens: node.preludeTokens, },)
          .trim()
      }'`,
    );
  }

  /**
   Target token itself; the index above guarantees its presence.
   */
  const targetToken = node.preludeTokens[targetIndex];
  if (targetToken === undefined)
    throw new Error(`@import target token missing at index ${targetIndex}`,);

  /**
   First token after the target that carries meaning: trivia and the closing
   parenthesis of the target's own `url()` form are skipped.
   */
  const conditionStart = node.preludeTokens
    .findIndex(function startsCondition(
      token,
      index,
    ) {
      return (index > targetIndex)
        && (!isTriviaToken(token,))
        && (!isClosingToken(token,));
    },);

  /**
   Tokens carrying the trailing conditions, empty when the import has none.
   */
  const conditionTokens = tokensAfterIndex({
    tokens: node.preludeTokens,
    startIndex: conditionStart,
  },);

  return {
    specifier: importTargetText(targetToken,),
    conditionText: rawTextOfTokens({ tokens: conditionTokens, },)
      .trim(),
  };
}

//endregion Specifier extraction

//region Import resolution

/**
 Resolves a CSS \@import specifier to an absolute file path, falling back to
 {@link resolvePackage} for package specifiers.
 
 @param specifier - Bare import specifier (quotes/url() already stripped)
 
 @param fromFile - Absolute path of the importing file
 
 @returns Absolute path to the resolved CSS file
 
 @throws When the specifier cannot be resolved
 
 @example
 ```ts
 resolveSpecifier({
   specifier: './tokens.css',
   fromFile: '/project/src/main.css',
 }); // → '/project/src/tokens.css'
 ```
 */
export function resolveSpecifier({
  specifier,
  fromFile,
}: {
  readonly specifier: string;
  readonly fromFile: string;
},): string {
  /**
   Directory containing the importing file
   */
  const fromDir = dirname(fromFile,);

  // Absolute path (rare but possible)
  if (isAbsolute(specifier,)) {
    if (existsSync(specifier,))
      return specifier;
    throw new Error(`CSS @import absolute path not found: '${specifier}'`,);
  }

  // Explicit relative path
  if (specifier.startsWith('.',)) {
    /**
     Resolved absolute path from relative specifier
     */
    const resolved = resolve(
      [
        fromDir,
        specifier,
      ],
    );
    if (existsSync(resolved,))
      return resolved;
    throw new Error(
      `CSS @import relative path not found: '${specifier}' from '${fromFile}'`,
    );
  }

  // Every remaining specifier could be a URL relative to the importing
  // stylesheet or a package reference. CSS resolves `@import 'sub/theme.css'`
  // against the importer, so the relative candidate is probed for all of
  // them, not only for specifiers without a slash.
  /**
   The specifier read as a path relative to the importing file.
   */
  const asRelative = resolve(
    [
      fromDir,
      specifier,
    ],
  );
  if (existsSync(asRelative,))
    return asRelative;

  // No such file beside the importer: a package specifier names one inside
  // a node_modules directory.
  if (isPackageSpecifier(specifier,)) {
    return resolvePackage({
      specifier,
      fromDir,
    },);
  }

  // Neither a relative file nor a package reference: the specifier is
  // outside every form this resolver knows, so refuse it rather than guess.
  throw new Error(`CSS @import specifier not found: '${specifier}' from '${fromFile}'`,);
}

//endregion Import resolution
