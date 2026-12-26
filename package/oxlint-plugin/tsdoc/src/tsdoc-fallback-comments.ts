/**
 Indexed fallback lookup for TSDoc comments attached across export boundaries.

 `getCommentsBefore` misses comments placed before an `export` keyword when the
 visitor receives the inner declaration. Finding the nearest TSDoc end line by
 scanning every comment again for each declaration would make a file of
 documented exports take time proportional to its square. One pass per source
 file indexes the first TSDoc comment ending on each line instead.

 @module
 */

import type {
  Comment,
  SourceCode,
} from '@oxlint/plugins';
import { isTsdocBlock, } from '@monochromatic-dev/oxlint-plugin-shared/ts';

//region Absence marker
// Shared with comment lookup so absence has one sentinel across the package.

/**
 Absence marker meaning "node has no TSDoc comment"; never a real comment
 or parse result.
 
 Shared by {@link findTsdocComment} and {@link parseTsdocForNode} because the
 parse-absence is derived directly from the find-absence (the parser only
 runs once a comment exists); both narrow with `=== NO_TSDOC`. Optionality
 discipline bans `T | undefined` returns, so these functions return
 `T | typeof NO_TSDOC` instead.
 
 @example
 ```ts
 const found = findTsdocComment({ node, context, });
 if (found === NO_TSDOC)
   return;
 ```
 */
export const NO_TSDOC: unique symbol = Symbol('node has no TSDoc comment',);

//endregion Absence marker

//region End-line index
// One comment table per source file, keyed by its stable SourceCode object.

/**
 First TSDoc comment ending on each line, per source file.
 */
const TSDOC_COMMENT_BY_END_LINE = new WeakMap<SourceCode, ReadonlyMap<number, Comment>>();

/**
 Builds or returns the end-line index for one source file.

 @param sourceCode - source file whose comments are indexed

 @returns map from 1-indexed end line to the first TSDoc comment ending there
 */
function tsdocIndexFor(sourceCode: SourceCode,): ReadonlyMap<number, Comment> {
  /**
   Index built for this file before.
   */
  const cached = TSDOC_COMMENT_BY_END_LINE.get(sourceCode,);
  if (cached !== undefined)
    return cached;
  /**
   Index of this file, filled from its comments once.
   */
  const byEndLine = new Map<number, Comment>();
  for (const candidate of sourceCode.getAllComments()) {
    if (!isTsdocBlock(candidate,))
      continue;
    /**
     Line the comment ends on.
     */
    const endLine = candidate.loc
      .end
      .line;
    if (!byEndLine.has(endLine,))
      byEndLine.set(
        endLine,
        candidate,
      );
  }
  TSDOC_COMMENT_BY_END_LINE.set(
    sourceCode,
    byEndLine,
  );
  return byEndLine;
}

/**
 Finds the TSDoc comment whose end line immediately precedes a declaration
 line, in constant time after the file's comment table is indexed once.

 @param sourceCode - source file the declaration stands in

 @param nodeStartLine - line the declaration starts on

 @returns closest preceding TSDoc comment, or {@link NO_TSDOC} when none exists

 @example
 ```ts
 const comment = findFallbackTsdocComment({ sourceCode, nodeStartLine: 5 });
 ```
 */
export function findFallbackTsdocComment({
  sourceCode,
  nodeStartLine,
}: {
  readonly sourceCode: SourceCode;
  readonly nodeStartLine: number;
},): Comment | typeof NO_TSDOC {
  /**
   Comment that ends on the line before the declaration.
   */
  const comment = tsdocIndexFor(sourceCode,)
    .get(nodeStartLine - 1,);
  return comment ?? NO_TSDOC;
}

//endregion End-line index
