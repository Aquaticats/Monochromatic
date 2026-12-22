/**
 Builds the comparable session text of a cast and formats differing lines
 for cast comparison reports.
 */

import {
  exitStatusOf,
  outputTextOf,
  type Cast,
} from './cast.ts';
import type {
  CastDifference,
} from './comparison-difference.ts';
import {
  applyMasks,
  type TextMask,
} from './masks.ts';

/**
 Sentinel returned by the difference finder when both texts match.

 Its description names what the value stands for so a stray log line still
 reads clearly.
 */
export const NO_DIFFERENCE: unique symbol = Symbol(
  'both texts have the same line',
);

/**
 Builds the whole session's comparable text: masked output followed by the
 recorded exit status.

 @param cast - parsed cast

 @param masks - masks to apply

 @returns comparable session text

 @example
 ```ts
 const text = comparableSession({ cast, masks: [] });
 ```
 */
export function comparableSession({
  cast,
  masks,
}: {
  readonly cast: Cast;
  readonly masks: readonly TextMask[];
},): string {
  /**
   Masked output of the whole recorded session.
   */
  const output = applyMasks({
    text: outputTextOf(cast,),
    masks,
  },);
  return `${output}\n[exit ${exitStatusOf(cast,)}]\n`;
}

/**
 Finds the first differing line between two texts.

 @param leftText - first text

 @param rightText - second text

 @param region - region name reported with the difference

 @returns the first difference, or {@link NO_DIFFERENCE} when both texts match

 @example
 ```ts
 const difference = firstDifference({ leftText: 'a', rightText: 'b', region: 'session' });
 ```
 */
export function firstDifference({
  leftText,
  rightText,
  region,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly region: 'header' | 'session';
},): CastDifference | typeof NO_DIFFERENCE {
  /**
   Lines of the first text.
   */
  const leftLines = leftText.split('\n',);
  /**
   Lines of the second text.
   */
  const rightLines = rightText.split('\n',);
  /**
   Number of lines to compare, the longer text's line count.
   */
  const lineCount = Math.max(
    leftLines.length,
    rightLines.length,
  );
  for (let index = 0; index < lineCount; index += 1) {
    /**
     Line of the first text at this position.
     */
    const leftLine = leftLines[index] ?? '';
    /**
     Line of the second text at this position.
     */
    const rightLine = rightLines[index] ?? '';
    if (leftLine !== rightLine) {
      return {
        region,
        line: index + 1,
        left: leftLine,
        right: rightLine,
      };
    }
  }
  return NO_DIFFERENCE;
}

/**
 Formats one difference for the report.

 @param difference - differing line

 @returns a human-readable block naming the region and line

 @example
 ```ts
 const block = formatDifference({ region: 'session', line: 1, left: 'a', right: 'b' });
 ```
 */
export function formatDifference(difference: CastDifference,): string {
  return [
    `${difference.region} line ${String(difference.line,)} differs:`,
    `  left:  ${JSON.stringify(difference.left,)}`,
    `  right: ${JSON.stringify(difference.right,)}`,
  ].join('\n',);
}
