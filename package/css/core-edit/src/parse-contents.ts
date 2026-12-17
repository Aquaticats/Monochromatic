import {
  isTokenAtKeyword,
  isTokenCloseCurly,
  isTokenEOF,
  isTokenOpenCurly,
  isTokenSemicolon,
  type TokenCloseCurly,
} from '@csstools/css-tokenizer';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import { CssParseError, } from './errors.ts';
import type {
  CssAtRule,
  CssBlock,
  CssNode,
  CssRule,
} from './node.ts';
import { classifyRun, } from './parse-classify.ts';
import {
  type CSSToken,
  isClosingToken,
  isOpeningToken,
  isTriviaToken,
  tokenData,
} from './token.ts';

//region Nesting bound

/**
 Maximum block nesting depth the recursive consumers descend into.

 CSS Syntax Module Level 3 section 5.5.8 says "Consume a simple block
 from input and return the result." for an opening token, and section
 5.5.9 says "Consume a component value from input and append the result
 to block's value." for anything else, making the two algorithms mutually
 recursive with no nesting bound. This parser mirrors that recursion in
 JavaScript call frames (consumeContents -> consumeAtRule -> consumeBlock),
 so the bound protects the call stack. On 2026-12-16 in Node 26.15.0 on
 its default main-thread stack, the at-rule nesting probe accepted 2,047
 repeated levels and threw RangeError at 2,048; the rule-block probe
 accepted 4,172 nested blocks and threw RangeError at 4,173. This cap of
 512 is one quarter of the 2,048 at-rule failure point and matches
 `MAX_DEPTH` in `@monochromatic-dev/jsonc-edit`.
 */
export const MAX_DEPTH = 512;

//endregion Nesting bound

//region Step results

/**
 One consumed node plus the index where consumption stopped.
 */
type ConsumedNode<NodeKind extends CssNode,> = {
  readonly node: NodeKind;
  readonly nextIndex: number;
};

/**
 Contents of a stylesheet or block plus where consumption stopped; the
 closing token is present exactly when consuming inside a block.
 */
export type ConsumedContents = {
  readonly children: readonly CssNode[];
  readonly nextIndex: number;
  readonly closeToken?: TokenCloseCurly;
};

//endregion Step results

//region Block consumer

/**
 Consumes a braced block starting at its `{` token by delegating the interior
 to {@link consumeContents} in block mode.
 
 @param tokens - Full token array of the document.
 
 @param openIndex - Index of the block's `{` token.
 
 @param depth - Block nesting level this block sits at (1 for a top-level block).
 
 @returns Block node and the index after its `}`.
 
 @throws CssParseError when the block is nested past {@link MAX_DEPTH} or never closes.
 */
function consumeBlock({
  tokens,
  openIndex,
  depth,
}: {
  readonly tokens: readonly CSSToken[];
  readonly openIndex: number;
  readonly depth: number;
},): {
  readonly block: CssBlock;
  readonly nextIndex: number;
} {
  /**
   Opening `{` token of the block.
   */
  const openToken = tokens[openIndex];
  if ((openToken === undefined) || (!isTokenOpenCurly(openToken,)))
    throw new CssParseError({
      message: 'block consumer called off an opening curly token',
      offset: openToken === undefined ? 0 : openToken[2],
    },);

  if (depth > MAX_DEPTH)
    throw new CssParseError({
      message: 'nesting too deep',
      offset: openToken[2],
    },);

  /**
   Structured interior of the block.
   */
  const contents = consumeContents({
    tokens,
    start: openIndex + 1,
    insideBlock: true,
    depth,
  },);

  return {
    block: {
      kind: 'block',
      openToken,
      children: contents.children,
      closeToken: nonNullishOrThrow(contents.closeToken,),
    },
    nextIndex: contents.nextIndex,
  };
}

//endregion Block consumer

//region At-rule consumer

/**
 Consumes an at-rule starting at its at-keyword token: prelude tokens up to a
 depth-zero `;` (statement form), `{` (block form via {@link consumeBlock}),
 or an enclosing block's `}` / end of input (statement form without a
 terminator).
 
 @param tokens - Full token array of the document.
 
 @param start - Index of the at-keyword token.
 
 @param blockDepth - Block nesting level the at-rule sits at.
 
 @returns At-rule node and the index where consumption stopped.
 
 @throws CssParseError on unbalanced closing tokens inside the prelude or a block past {@link MAX_DEPTH}.
 */
function consumeAtRule({
  tokens,
  start,
  blockDepth,
}: {
  readonly tokens: readonly CSSToken[];
  readonly start: number;
  readonly blockDepth: number;
},): ConsumedNode<CssAtRule> {
  /**
   At-keyword token opening the rule.
   */
  const atToken = tokens[start];
  if ((atToken === undefined) || (!isTokenAtKeyword(atToken,)))
    throw new CssParseError({
      message: 'at-rule consumer called off an at-keyword token',
      offset: atToken === undefined ? 0 : atToken[2],
    },);

  /**
   Parsed data of the at-keyword token, holding the unescaped name.
   */
  const atData = tokenData(atToken,);

  return (function scanAtRule(): ConsumedNode<CssAtRule> {
    /**
     Nesting depth relative to the prelude's own level.
     */
    let depth = 0;
    /**
     Scan cursor over prelude tokens.
     */
    let index = start + 1;

    while (index < tokens.length) {
    /**
     Token at the scan cursor.
     */
      const token = tokens[index];
      if ((token === undefined) || isTokenEOF(token,)
        || ((depth === 0) && isTokenCloseCurly(token,)))
        break;

      if (depth === 0) {
        if (isTokenSemicolon(token,)) {
          return {
            node: {
              kind: 'atRule',
              atToken,
              name: atData.value,
              preludeTokens: tokens.slice(
                start + 1,
                index,
              ),
              semicolonToken: token,
            },
            nextIndex: index + 1,
          };
        }
        if (isTokenOpenCurly(token,)) {
        /**
         Braced body of the at-rule.
         */
          const consumed = consumeBlock({
            tokens,
            openIndex: index,
            depth: blockDepth + 1,
          },);
          return {
            node: {
              kind: 'atRule',
              atToken,
              name: atData.value,
              preludeTokens: tokens.slice(
                start + 1,
                index,
              ),
              block: consumed.block,
            },
            nextIndex: consumed.nextIndex,
          };
        }
      }

    // Depth bookkeeping mirrors classifyRun: function/paren/square tokens
    // nest; their closers un-nest. Curly handling above only fires at depth 0.
      if (isOpeningToken(token,))
        depth += 1;
      else if (isClosingToken(token,)) {
        depth -= 1;
        if (depth < 0)
          throw new CssParseError({
            message: 'unbalanced closing token in at-rule prelude',
            offset: token[2],
          },);
      }
      index += 1;
    }
    return {
      node: {
        kind: 'atRule',
        atToken,
        name: atData.value,
        preludeTokens: tokens.slice(
          start + 1,
          index,
        ),
      },
      nextIndex: index,
    };
  })();
}

//endregion At-rule consumer

//region Contents consumer

/**
 Consumes stylesheet or block contents per the CSS Syntax section 5 unified
 model: trivia runs, at-rules, declarations, and qualified rules may all
 appear; {@link classifyRun} decides between the latter two.
 
 @param tokens - Full token array of the document.
 
 @param start - Index of the first content token.
 
 @param insideBlock - Whether a `}` legitimately ends these contents.
 
 @param depth - Block nesting level these contents sit at (0 at the stylesheet top level).
 
 @returns Children in source order, the stop index, and the closing token
 when inside a block.
 
 @throws CssParseError on a stray `}` at top level, a block past {@link MAX_DEPTH}, or an unclosed block.
 
 @example
 ```ts
 consumeContents({ tokens, start: 0, insideBlock: false, depth: 0 });
 // => { children: [...], nextIndex: 12 }
 ```
 */
export function consumeContents({
  tokens,
  start,
  insideBlock,
  depth,
}: {
  readonly tokens: readonly CSSToken[];
  readonly start: number;
  readonly insideBlock: boolean;
  readonly depth: number;
},): ConsumedContents {
  return (function scanContents(): ConsumedContents {
  /**
   Accumulated child nodes in source order.
   */
    const children: CssNode[] = [];
  /**
   Scan cursor over the token array.
   */
    let index = start;

    while (index < tokens.length) {
    /**
     Token at the scan cursor.
     */
      const token = tokens[index];

      if ((token === undefined) || isTokenEOF(token,))
        break;

      if (isTokenCloseCurly(token,)) {
        if (!insideBlock)
          throw new CssParseError({
            message: 'stray closing brace at top level',
            offset: token[2],
          },);
        return {
          children,
          nextIndex: index + 1,
          closeToken: token,
        };
      }

      if (isTriviaToken(token,)) {
      /**
       Exclusive end of the trivia run.
       */
        let runEnd = index + 1;
      /**
       Token at the trivia scan cursor, refreshed as the run advances.
       */
        let runToken = tokens[runEnd];
        while ((runToken !== undefined) && isTriviaToken(runToken,)) {
          runEnd += 1;
          runToken = tokens[runEnd];
        }
        children.push({
          kind: 'trivia',
          tokens: tokens.slice(
            index,
            runEnd,
          ),
        },);
        index = runEnd;
        continue;
      }

      if (isTokenAtKeyword(token,)) {
      /**
       Consumed at-rule step.
       */
        const consumed = consumeAtRule({
          tokens,
          start: index,
          blockDepth: depth,
        },);
        children.push(consumed.node,);
        index = consumed.nextIndex;
        continue;
      }

    /**
     Declaration-versus-rule decision for this run.
     */
      const classified = classifyRun({
        tokens,
        start: index,
      },);

      if (classified.outcome === 'declaration') {
        children.push({
          kind: 'declaration',
          tokens: tokens.slice(
            index,
            classified.endExclusive,
          ),
        },);
        index = classified.endExclusive;
        continue;
      }

    /**
     Consumed block of the qualified rule.
     */
      const consumed = consumeBlock({
        tokens,
        openIndex: classified.blockOpenIndex,
        depth: depth + 1,
      },);
    /**
     Qualified rule assembled from prelude slice and block.
     */
      const rule: CssRule = {
        kind: 'rule',
        preludeTokens: tokens.slice(
          index,
          classified.blockOpenIndex,
        ),
        block: consumed.block,
      };
      children.push(rule,);
      index = consumed.nextIndex;
    }
  /**
   EOF token at the terminal cursor, when tokenizer supplied one.
   */
    const terminalToken = tokens[index];
    if (insideBlock)
      throw new CssParseError({
        message: 'block reached end of input without its closing brace',
        offset: terminalToken === undefined ? 0 : terminalToken[2],
      },);
    return {
      children,
      nextIndex: index,
    };
  })();
}

//endregion Contents consumer
