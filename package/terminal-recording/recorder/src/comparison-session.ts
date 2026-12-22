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
