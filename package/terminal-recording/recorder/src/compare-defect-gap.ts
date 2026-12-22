/**
 Reports the first difference in one known-defect line's distribution inside
 a gap between undeclared session lines.
 */

import type {
  CastDifference,
} from './comparison-difference.ts';
import type {
  ScenarioDefectLine,
} from './scenario-defect-lines.ts';
import {
  NO_DIFFERENCE,
  type KeyedLine,
} from './session-line-classification.ts';

/**
 One known-defect declaration with its normalized text and both side counts.

 @example
 ```ts
 const stat = { declaration, normalized, leftMatches, rightMatches };
 ```
 */
export type DefectStat = {
  readonly declaration: ScenarioDefectLine;
  readonly normalized: string;
  readonly leftMatches: readonly KeyedLine[];
  readonly rightMatches: readonly KeyedLine[];
};

/**
 Collects the first violation of one defect line's gap distribution.

 @param stat - declaration and occurrences on both sides

 @param leftGap - declared lines in the left gap

 @param rightGap - declared lines in the right gap

 @returns one session difference, or the no-difference sentinel

 @example
 ```ts
 const difference = defectGapDifference({ stat, leftGap: [], rightGap: [] });
 ```
 */
export function defectGapDifference({
  stat,
  leftGap,
  rightGap,
}: {
  readonly stat: DefectStat;
  readonly leftGap: readonly KeyedLine[];
  readonly rightGap: readonly KeyedLine[];
},): CastDifference | typeof NO_DIFFERENCE {
  /**
   Left occurrences of this defect line inside this gap.
   */
  const leftGapMatches = leftGap
    .filter(function isThisDefect(line,): boolean {
      return (line.kind === 'defect') && (line.key === stat.normalized);
    },);
  /**
   Right occurrences of this defect line inside this gap.
   */
  const rightGapMatches = rightGap
    .filter(function isThisDefect(line,): boolean {
      return (line.kind === 'defect') && (line.key === stat.normalized);
    },);
  /**
   Whether the right side has more occurrences in this gap.
   */
  const rightExtra = rightGapMatches.length > leftGapMatches.length;
  /**
   Whether the left side has more occurrences in this gap.
   */
  const leftExtra = leftGapMatches.length > rightGapMatches.length;
  /**
   Occurrences of this defect line on both sides of the whole session.
   */
  const {
    leftMatches,
    rightMatches,
  } = stat;
  /**
   Left occurrences of this defect line in the whole session.
   */
  const leftTotal = leftMatches.length;
  /**
   Right occurrences of this defect line in the whole session.
   */
  const rightTotal = rightMatches.length;
  if ((leftTotal >= rightTotal) && rightExtra) {
    /**
     First extra right occurrence in this gap.
     */
    const extra = rightGapMatches[leftGapMatches.length];
    return {
      region: 'session',
      line: (extra?.index ?? 0) + 1,
      left: '',
      right: extra?.text ?? '',
    };
  }
  if ((rightTotal > leftTotal) && leftExtra) {
    /**
     First extra left occurrence in this gap.
     */
    const extra = leftGapMatches[rightGapMatches.length];
    return {
      region: 'session',
      line: (extra?.index ?? 0) + 1,
      left: extra?.text ?? '',
      right: '',
    };
  }
  if ((leftTotal === rightTotal) && (leftExtra || rightExtra)) {
    if (leftExtra) {
      /**
       First extra left occurrence in this gap.
       */
      const extra = leftGapMatches[rightGapMatches.length];
      return {
        region: 'session',
        line: (extra?.index ?? 0) + 1,
        left: extra?.text ?? '',
        right: '',
      };
    }
    /**
     First extra right occurrence in this gap.
     */
    const extra = rightGapMatches[leftGapMatches.length];
    return {
      region: 'session',
      line: (extra?.index ?? 0) + 1,
      left: '',
      right: extra?.text ?? '',
    };
  }
  return NO_DIFFERENCE;
}
