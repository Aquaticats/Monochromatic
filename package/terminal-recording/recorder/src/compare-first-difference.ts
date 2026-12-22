/**
 Finding the first differing line between two comparable texts.
 */

import type {
  CastDifference,
} from './comparison-difference.ts';

/**
 Sentinel returned by the difference finder when both texts match.

 Its description names what the value stands for so a stray log line still
 reads clearly.
 */
export const NO_DIFFERENCE: unique symbol = Symbol(
  'both texts have the same line',
);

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
