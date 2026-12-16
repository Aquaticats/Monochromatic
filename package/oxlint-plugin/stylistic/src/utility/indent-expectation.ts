import {
  at,
} from './range.ts';
import {
  inTemplateFlagsOf,
  lineTableOf,
} from './indent-lines.ts';
import {
  bracketBaseLineIndexOf,
  closeValueOfOpenBracket,
  isCloseBracketToken,
  isOpenBracketToken,
} from './indent-routes.ts';
import {
  collectIndentNodeRecords,
  collectTemplateSpans,
  tokenOwnerRecordIndexes,
} from './indent-tree.ts';
import {
  assignLineExpectation,
  type BracketFrame,
  type ComputeIndentExpectationsParams,
  type LineIndentExpectation,
} from './indent-expectation-assignment.ts';

export {
  assignLineExpectation,
  type AssignLineExpectationParams,
  type BracketFrame,
  closeBaseLineOf,
  type CloseBaseLineOfParams,
  type ComputeIndentExpectationsParams,
  type IndentExpectationRoute,
  type LineIndentAssignment,
  type LineIndentExpectation,
} from './indent-expectation-assignment.ts';

//region Compute expectations

/**
 Computes the indentation model's expected leading width for every checked
 line of a file.
 
 Blank lines, comment-led lines (no token at the line's content start), and
 template-literal interior lines stay exempt. Checked lines take one of four
 routes: a closer's bracket base, a suffix keyword's statement line, the
 nearest earlier-line AST ancestor's line plus two columns, or source root at
 zero columns. Expected widths build on earlier lines' expected widths, so one
 autofix pass moves the whole file to the model's fixed point.
 
 @param sourceText - full file text the line table is built from
 
 @param root - AST root whose records the routes search
 
 @param tokens - every token of the file, in source order
 
 @param visitorKeys - visitor-key map naming each node kind's child properties
 
 @returns one entry per checked line, in line order
 
 @example
 ```ts
 const expectations = computeIndentExpectations({
   sourceText,
   root,
   tokens,
   visitorKeys,
 });
 ```
 */
export function computeIndentExpectations({
  sourceText,
  root,
  tokens,
  visitorKeys,
}: ComputeIndentExpectationsParams,): readonly LineIndentExpectation[] {
  /**
   Pre-order AST records; every route walks this table instead of the tree.
   */
  const records = collectIndentNodeRecords({
    root,
    visitorKeys,
  },);
  /**
   Source spans of template literals, whose interior lines stay exempt.
   */
  const templateSpans = collectTemplateSpans(records,);
  /**
   Owning record index per token, with declaration body wrappers collapsed.
   */
  const ownerRecordIndexes = tokenOwnerRecordIndexes({
    records,
    tokens,
  },);
  /**
   Per-line leading-whitespace facts, aligned by line index.
   */
  const {
    lineStarts,
    widths,
    contentStarts,
    blank,
  } = lineTableOf(sourceText,);
  /**
   Per-line flags marking lines whose content starts inside a template.
   */
  const templateLines = inTemplateFlagsOf({
    templateSpans,
    contentStarts,
  },);
  /**
   Expectation per checked line, appended in line order.
   */
  const expectations: LineIndentExpectation[] = [];
  /**
   Model width resolved per earlier line; checked lines contribute their
   expected width, so later anchors cascade within one pass.
   */
  const resolvedWidths: number[] = [];
  /**
   Open bracket frames before the line's tokens run; closers read these and
   the bracket-effect pass below extends them.
   */
  const openFrames: BracketFrame[] = [];
  /**
   First token index not yet assigned to a line; the loop advances it past
   every token starting on the line it just placed.
   */
  let lineTokenStart = 0;
  for (
    let lineIndex = 0;
    lineIndex < lineStarts.length;
    lineIndex += 1
  ) {
    /**
     Offset where this line begins.
     */
    const lineStart = at({
      arr: lineStarts,
      index: lineIndex,
    },);
    /**
     Offset where this line ends: the next line's start, or the file length
     for the last line.
     */
    const lineEnd = ((lineIndex + 1) < lineStarts.length)
      ? at({
        arr: lineStarts,
        index: lineIndex + 1,
      },)
      : sourceText.length;
    /**
     Token range starting on this line: `[lineTokenStart, lineTokenEnd)`.
     */
    let lineTokenEnd = lineTokenStart;
    while (
      (lineTokenEnd < tokens.length)
        && (at({
          arr: tokens,
          index: lineTokenEnd,
        },)
          .start
          < lineEnd)
    ) {
      lineTokenEnd += 1;
    }
    /**
     Leading-whitespace width found on this line.
     */
    const width = at({
      arr: widths,
      index: lineIndex,
    },);
    /**
     Offset where this line's content begins, past its leading whitespace.
     */
    const contentStart = at({
      arr: contentStarts,
      index: lineIndex,
    },);
    /**
     Whether this line's first token starts exactly at its content offset;
     comment-led lines fail this and stay exempt.
     */
    const lineStartsToken = (lineTokenStart < lineTokenEnd)
      && (at({
        arr: tokens,
        index: lineTokenStart,
      },)
        .start
        === contentStart);
    if (
      at({
        arr: blank,
        index: lineIndex,
      },)
        || (!lineStartsToken)
        || at({
          arr: templateLines,
          index: lineIndex,
        },)
    ) {
      resolvedWidths.push(width,);
    } else {
      /**
       Line-leading token this line's expectation is resolved for.
       */
      const token = at({
        arr: tokens,
        index: lineTokenStart,
      },);
      /**
       Model width for this line and the branch that produced it.
       */
      const assignment = assignLineExpectation({
        token,
        width,
        lineIndex,
        lineStarts,
        records,
        ownerRecordIndexes,
        firstTokenIndex: lineTokenStart,
        resolvedWidths,
        openFrames,
      },);
      resolvedWidths.push(assignment.expectedWidth,);
      expectations.push({
        lineIndex,
        lineStart,
        contentStart,
        actualWidth: width,
        expectedWidth: assignment.expectedWidth,
        route: assignment.route,
      },);
    }
    for (
      let tokenIndex = lineTokenStart;
      tokenIndex < lineTokenEnd;
      tokenIndex += 1
    ) {
      /**
       Token whose bracket effect extends or unwinds the open-frame stack.
       */
      const token = at({
        arr: tokens,
        index: tokenIndex,
      },);
      if (isOpenBracketToken(token,)) {
        openFrames.push({
          closeValue: closeValueOfOpenBracket(token.value,),
          baseLine: bracketBaseLineIndexOf({
            sourceText,
            records,
            ownerRecordIndex: at({
              arr: ownerRecordIndexes,
              index: tokenIndex,
            },),
            openValue: token.value,
            openOffset: token.start,
            openLine: lineIndex,
            lineStarts,
          },),
        },);
        continue;
      }
      if (isCloseBracketToken(token,)) {
        for (
          let frameIndex = openFrames.length - 1;
          frameIndex >= 0;
          frameIndex -= 1
        ) {
          if (at({
            arr: openFrames,
            index: frameIndex,
          },)
            .closeValue
            === token.value) {
            openFrames.length = frameIndex;
            break;
          }
        }
      }
    }
    lineTokenStart = lineTokenEnd;
  }
  return expectations;
}
//endregion Compute expectations
