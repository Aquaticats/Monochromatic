/**
 Splitting session lines into undeclared anchors and declared unordered or
 known-defect line gaps, and reporting surplus lines.
 */

import {
  lineMatchText,
  lineWithoutLeadingControl,
} from './comparison-line-text.ts';
import type {
  CastDifference,
} from './comparison-difference.ts';

/**
 Sentinel returned when a comparison step finds no difference.
 */
export const NO_DIFFERENCE: unique symbol = Symbol(
  'both sides agree after declared lines are handled',
);

/**
 One session line with its original line index.
 */
export type IndexedLine = {
  readonly index: number;
  readonly text: string;
};

/**
 What kind of line one keyed session line represents.
 */
export type LineKind = 'unordered' | 'defect' | 'global' | 'anchor';

/**
 One session line carrying its comparison key and declaration kind.
 */
export type KeyedLine = IndexedLine & {
  readonly key: string;
  readonly kind: LineKind;
};

/**
 A session split into undeclared anchor lines and declared line gaps
 between them.
 */
export type SessionSide = {
  readonly anchors: readonly IndexedLine[];
  readonly gaps: readonly (readonly KeyedLine[])[];
};

/**
 Maps one session line to its declaration kind and comparison key.

 @param text - line text

 @param index - line index in the session

 @param unorderedTexts - normalized declared unordered line texts

 @param defectTexts - normalized declared known-defect line texts

 @param globalDefectTexts - normalized every-scenario known-defect line texts

 @returns keyed line

 @example
 ```ts
 const line = keyedLineOf({ text: 'a', index: 0, unorderedTexts: new Set(['a']), defectTexts: new Set() });
 ```
 */
export function keyedLineOf({
  text,
  index,
  unorderedTexts,
  defectTexts,
  globalDefectTexts,
}: {
  readonly text: string;
  readonly index: number;
  readonly unorderedTexts: ReadonlySet<string>;
  readonly defectTexts: ReadonlySet<string>;
  readonly globalDefectTexts?: ReadonlySet<string>;
},): KeyedLine {
  /**
   Normalized line text used to recognize declared lines.
   */
  const matchText = lineMatchText(text,);
  if ((globalDefectTexts !== undefined) && globalDefectTexts.has(matchText,)) {
    return {
      index,
      key: matchText,
      kind: 'global',
      text,
    };
  }
  if (unorderedTexts.has(matchText,)) {
    return {
      index,
      key: matchText,
      kind: 'unordered',
      text,
    };
  }
  if (defectTexts.has(matchText,)) {
    return {
      index,
      key: matchText,
      kind: 'defect',
      text,
    };
  }
  return {
    index,
    key: `line:${lineWithoutLeadingControl(text,)}`,
    kind: 'anchor',
    text,
  };
}

/**
 Splits one session side into undeclared anchors and declared gaps.

 @param lines - session lines in order

 @param unorderedTexts - normalized declared unordered line texts

 @param defectTexts - normalized declared known-defect line texts

 @param globalDefectTexts - normalized every-scenario known-defect line texts

 @returns anchors and the gaps of declared lines between them

 @example
 ```ts
 const side = sideOfLines({ lines: ['a', 'b'], unorderedTexts: new Set(['a']), defectTexts: new Set() });
 ```
 */
export function sideOfLines({
  lines,
  unorderedTexts,
  defectTexts,
  globalDefectTexts,
}: {
  readonly lines: readonly string[];
  readonly unorderedTexts: ReadonlySet<string>;
  readonly defectTexts: ReadonlySet<string>;
  readonly globalDefectTexts?: ReadonlySet<string>;
},): SessionSide {
  /**
   Accumulated anchors and gaps, kept in one mutable object to avoid a
   function-root `let`.
   */
  const collected: {
    readonly anchors: IndexedLine[];
    readonly gaps: KeyedLine[][];
    currentGap: KeyedLine[];
  } = {
    anchors: [],
    gaps: [],
    currentGap: [],
  };
  collected.gaps
    .push(collected.currentGap,);
  for (let index = 0; index < lines.length; index += 1) {
    /**
     Session line at this index.
     */
    const text = lines[index] ?? '';
    /**
     Keyed classification of this line.
     */
    const keyed = keyedLineOf({
      text,
      index,
      unorderedTexts,
      defectTexts,
      ...globalDefectTexts === undefined ? {} : { globalDefectTexts, },
    },);
    if (keyed.kind === 'global')
      continue;
    if (keyed.kind === 'anchor') {
      collected.anchors
        .push({
          index,
          text,
        },);
      collected.currentGap = [];
      collected.gaps
        .push(collected.currentGap,);
    }
    else {
      collected.currentGap
        .push(keyed,);
    }
  }
  return {
    anchors: collected.anchors,
    gaps: collected.gaps,
  };
}

/**
 Groups keyed lines by their comparison key.

 @param entries - lines to group

 @returns entries per key, in encounter order

 @example
 ```ts
 const grouped = entriesByKey([{ index: 0, key: 'k', kind: 'unordered', text: 'line' }]);
 ```
 */
export function entriesByKey(entries: readonly KeyedLine[],): Map<string, KeyedLine[]> {
  /**
   Map from key to occurrences in encounter order.
   */
  const grouped = new Map<string, KeyedLine[]>();
  for (const entry of entries) {
    /**
     Existing occurrences for this key, when present.
     */
    const existing = grouped.get(entry.key,);
    if (existing === undefined)
      grouped.set(
        entry.key,
        [entry,],
      );
    else
      existing.push(entry,);
  }
  return grouped;
}

/**
 Collects occurrences whose count exceeds the other side's count for each key.

 @param left - left side entries

 @param right - right side entries

 @returns sorted surplus occurrences for both sides

 @example
 ```ts
 const surplus = surplusOccurrences({ left: [], right: [] });
 ```
 */
export function surplusOccurrences({
  left,
  right,
}: {
  readonly left: readonly KeyedLine[];
  readonly right: readonly KeyedLine[];
},): {
  readonly left: readonly KeyedLine[];
  readonly right: readonly KeyedLine[];
} {
  /**
   Left entries grouped by key.
   */
  const leftByKey = entriesByKey(left,);
  /**
   Right entries grouped by key.
   */
  const rightByKey = entriesByKey(right,);
  /**
   Surplus left occurrences.
   */
  const leftSurplus: KeyedLine[] = [];
  for (const [key, entries,] of leftByKey) {
    /**
     Right entries with this key, when present.
     */
    const rightEntries = rightByKey.get(key,);
    /**
     Number of occurrences on the right for this key.
     */
    const rightCount = rightEntries === undefined ? 0 : rightEntries.length;
    if (entries.length > rightCount)
      leftSurplus.push(...entries.slice(rightCount,),);
  }
  /**
   Surplus right occurrences.
   */
  const rightSurplus: KeyedLine[] = [];
  for (const [key, entries,] of rightByKey) {
    /**
     Left entries with this key, when present.
     */
    const leftEntries = leftByKey.get(key,);
    /**
     Number of occurrences on the left for this key.
     */
    const leftCount = leftEntries === undefined ? 0 : leftEntries.length;
    if (entries.length > leftCount)
      rightSurplus.push(...entries.slice(leftCount,),);
  }
  leftSurplus.sort(function byLeftIndex(
    one,
    two,
  ): number {
    return one.index - two.index;
  },);
  rightSurplus.sort(function byRightIndex(
    one,
    two,
  ): number {
    return one.index - two.index;
  },);
  return {
    left: leftSurplus,
    right: rightSurplus,
  };
}

/**
 Builds the difference naming the first surplus line on each side.

 @param left - surplus left lines sorted by index

 @param right - surplus right lines sorted by index

 @returns one session difference, or the no-difference sentinel

 @example
 ```ts
 const difference = differenceFromSurplus({ left: [], right: [] });
 ```
 */
export function differenceFromSurplus({
  left,
  right,
}: {
  readonly left: readonly KeyedLine[];
  readonly right: readonly KeyedLine[];
},): CastDifference | typeof NO_DIFFERENCE {
  /**
   First surplus left line, when present.
   */
  const [leftEntry,] = left;
  /**
   First surplus right line, when present.
   */
  const [rightEntry,] = right;
  if ((leftEntry === undefined) && (rightEntry === undefined))
    return NO_DIFFERENCE;
  if ((leftEntry !== undefined) && (rightEntry !== undefined)) {
    return {
      region: 'session',
      line: Math.min(
        leftEntry.index,
        rightEntry.index,
      ) + 1,
      left: leftEntry.text,
      right: rightEntry.text,
    };
  }
  if (leftEntry !== undefined) {
    return {
      region: 'session',
      line: leftEntry.index + 1,
      left: leftEntry.text,
      right: '',
    };
  }
  if (rightEntry !== undefined) {
    return {
      region: 'session',
      line: rightEntry.index + 1,
      left: '',
      right: rightEntry.text,
    };
  }
  throw new Error('surplus difference lost both line entries',);
}

/**
 Finds a count difference inside one gap between anchors.

 @param left - lines in the left gap

 @param right - lines in the right gap

 @returns one session difference, or the no-difference sentinel

 @example
 ```ts
 const difference = gapDifference({ left: [], right: [] });
 ```
 */
export function gapDifference({
  left,
  right,
}: {
  readonly left: readonly KeyedLine[];
  readonly right: readonly KeyedLine[];
},): CastDifference | typeof NO_DIFFERENCE {
  if ((left.length === 0) && (right.length === 0))
    return NO_DIFFERENCE;
  /**
   Surplus occurrences in this gap.
   */
  const surplus = surplusOccurrences({
    left,
    right,
  },);
  return differenceFromSurplus(surplus,);
}

/**
 Builds keyed session lines for whole-session count checks.

 @param lines - session lines in order

 @param unorderedTexts - normalized declared unordered line texts

 @param defectTexts - normalized declared known-defect line texts

 @param globalDefectTexts - normalized every-scenario known-defect line texts

 @returns keyed lines in their original order

 @example
 ```ts
 const keyed = keyedLinesOf({ lines: ['line'], unorderedTexts: new Set(), defectTexts: new Set() });
 ```
 */
export function keyedLinesOf({
  lines,
  unorderedTexts,
  defectTexts,
  globalDefectTexts,
}: {
  readonly lines: readonly string[];
  readonly unorderedTexts: ReadonlySet<string>;
  readonly defectTexts: ReadonlySet<string>;
  readonly globalDefectTexts?: ReadonlySet<string>;
},): readonly KeyedLine[] {
  return lines.map(function keyLine(
    text,
    index,
  ): KeyedLine {
    return keyedLineOf({
      text,
      index,
      unorderedTexts,
      defectTexts,
      ...globalDefectTexts === undefined ? {} : { globalDefectTexts, },
    },);
  },);
}
