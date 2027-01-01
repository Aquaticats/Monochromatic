/**
 Expectation model and per-line indentation assignment for the indentation utility.

 @module
 */

import {
  at,
} from './range.ts';
import {
  anchorLineIndexOf,
  isCloseBracketToken,
  isSuffixKeywordToken,
} from './indent-routes.ts';
import type {
  ExpectationNode,
  ExpectationToken,
  IndentNodeRecord,
} from './indent-tree.ts';

//region Expectation model
// Public result shapes for the per-line indentation model.

/**
 Which branch of the indentation model assigned an expectation.
 */
export type IndentExpectationRoute = 'ancestor' | 'closer' | 'suffix-keyword' | 'unmatched';

/**
 The indentation model's assignment for one checked line.
 */
export type LineIndentExpectation = {
  /**
   Zero-based line index, matching `SourceCode` line numbering minus one.
   */
  readonly lineIndex: number;
  /**
   Offset where the line begins.
   */
  readonly lineStart: number;
  /**
   Offset where the line's leading whitespace ends.
   */
  readonly contentStart: number;
  /**
   Leading-whitespace width found on the line.
   */
  readonly actualWidth: number;
  /**
   Leading-whitespace width the model assigns, built on earlier lines' model
   widths so one autofix pass reaches the fixed point.
   */
  readonly expectedWidth: number;
  /**
   Model branch that produced {@link LineIndentExpectation.expectedWidth}.
   */
  readonly route: IndentExpectationRoute;
};

/**
 Parameters for {@link computeIndentExpectations}.
 */
export type ComputeIndentExpectationsParams = {
  readonly sourceText: string;
  readonly root: ExpectationNode;
  readonly tokens: readonly ExpectationToken[];
  readonly visitorKeys: Readonly<Record<string, readonly string[]>>;
};
//endregion Expectation model

//region Bracket frames
// Open-bracket stack shared by the line loop; closers read the pre-line state.

/**
 One open bracket with the line its closer returns to.
 */
export type BracketFrame = {
  /**
   Close bracket text that pops this frame.
   */
  readonly closeValue: string;
  /**
   Line index whose leading width the closer restores.
   */
  readonly baseLine: number;
};

/**
 Parameters for {@link closeBaseLineOf}.
 */
export type CloseBaseLineOfParams = {
  readonly openFrames: readonly BracketFrame[];
  readonly closeValue: string;
};

/**
 Finds the base line a line-leading closer aligns with.
 
 The search takes the innermost open frame whose close text matches, so a
 closer follows its own bracket even while outer frames stay open.
 
 @param openFrames - bracket frames still open before the checked line
 
 @param closeValue - close bracket text the checked line starts with
 
 @returns base line index, or `-1` when no open frame matches the closer
 
 @example
 ```ts
 closeBaseLineOf({ openFrames, closeValue: '}' }); // opener's base line
 ```
 */
export function closeBaseLineOf({
  openFrames,
  closeValue,
}: CloseBaseLineOfParams,): number {
  for (
    let frameIndex = openFrames.length - 1;
    frameIndex >= 0;
    frameIndex -= 1
  ) {
    /**
     Frame at the probed index; the walk starts at the innermost open frame.
     */
    const frame = at({
      arr: openFrames,
      index: frameIndex,
    },);
    if (frame.closeValue === closeValue)
      return frame.baseLine;
  }
  return -1;
}
//endregion Bracket frames

//region Line model
// Per-line route resolution over the record, token, and line tables.

/**
 Parameters for {@link assignLineExpectation}.
 */
export type AssignLineExpectationParams = {
  readonly token: ExpectationToken;
  readonly width: number;
  readonly lineIndex: number;
  readonly lineStarts: readonly number[];
  readonly records: readonly IndentNodeRecord[];
  readonly ownerRecordIndexes: readonly number[];
  readonly firstTokenIndex: number;
  readonly resolvedWidths: readonly number[];
  readonly openFrames: readonly BracketFrame[];
};

/**
 Expected width for one checked line together with the route that produced it.
 */
export type LineIndentAssignment = {
  /**
   Leading-whitespace width the model assigns.
   */
  readonly expectedWidth: number;
  /**
   Model branch behind {@link LineIndentAssignment.expectedWidth}.
   */
  readonly route: IndentExpectationRoute;
};

/**
 Resolves the model route for a line-leading token and its expected width.
 
 Closers restore their bracket's base line, with no matching bracket keeping
 the line's width since no base exists. Suffix keywords align with their
 statement line. Every other token anchors at the nearest earlier-line AST
 ancestor's line plus two columns, or zero columns at source root.
 
 @param token - line-leading token whose route is being resolved
 
 @param width - leading-whitespace width the line currently carries
 
 @param lineIndex - zero-based index of the checked line
 
 @param lineStarts - ascending offset where each source line begins
 
 @param records - pre-order AST records the anchors are searched in
 
 @param ownerRecordIndexes - owning record index per token, `-1` when none
 
 @param firstTokenIndex - index in `tokens` of the line's leading token
 
 @param resolvedWidths - model widths already settled for earlier lines
 
 @param openFrames - bracket frames still open before this line's tokens
 
 @returns expected width and route for the line
 
 @example
 ```ts
 const assignment = assignLineExpectation({ ...params, token, width: 4 });
 ```
 */
export function assignLineExpectation({
  token,
  width,
  lineIndex,
  lineStarts,
  records,
  ownerRecordIndexes,
  firstTokenIndex,
  resolvedWidths,
  openFrames,
}: AssignLineExpectationParams,): LineIndentAssignment {
  if (isCloseBracketToken(token,)) {
    /**
     Base line this closer restores, or `-1` when no open frame matches it.
     */
    const baseLine = closeBaseLineOf({
      openFrames,
      closeValue: token.value,
    },);
    if (baseLine === (-1)) {
      return {
        expectedWidth: width,
        route: 'unmatched',
      };
    }
    return {
      expectedWidth: at({
        arr: resolvedWidths,
        index: baseLine,
      },),
      route: 'closer',
    };
  }
  /**
   Record owning the line-leading token, `-1` when no record contains it.
   */
  const ownerRecordIndex = at({
    arr: ownerRecordIndexes,
    index: firstTokenIndex,
  },);
  /**
   Node kind of the owning record; empty when the token has no owner, so
   suffix keywords never match a record-less token.
   */
  const ownerType = (ownerRecordIndex >= 0)
    ? at({
      arr: records,
      index: ownerRecordIndex,
    },)
      .node
      .type
    : '';
  /**
   Anchor line for the token, or `-1` for content rooted at the source top.
   */
  const anchorLine = anchorLineIndexOf({
    records,
    recordIndex: ownerRecordIndex,
    lineIndex,
    lineStarts,
  },);
  /**
   Model width of the anchor line; source-rooted content anchors at zero.
   */
  const anchorWidth = (anchorLine === (-1))
    ? 0
    : at({
      arr: resolvedWidths,
      index: anchorLine,
    },);
  if (isSuffixKeywordToken({
    token,
    ownerType,
  },)) {
    return {
      expectedWidth: anchorWidth,
      route: 'suffix-keyword',
    };
  }
  return {
    expectedWidth: (anchorLine === (-1))
      ? 0
      : anchorWidth + 2,
    route: 'ancestor',
  };
}

//endregion Line model
