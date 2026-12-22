/**
 Comparing session lines when a scenario declares that some whole lines may
 appear in any order within the gaps between all other lines.

 Declared lines are matched after comparison masks and after dropping terminal
 control prefixes and trailing carriage returns. Their counts must still match
 on both sides, and every undeclared line keeps its order, so a missing, new,
 repeated, changed or moved line is never hidden.
 */

import {
  lineMatchText,
} from './comparison-line-text.ts';
import type {
  CastDifference,
} from './comparison-difference.ts';

/**
 Sentinel returned when a comparison step finds no difference.
 */
const NO_DIFFERENCE: unique symbol = Symbol(
  'both sides agree after declared lines are allowed in any order',
);

/**
 One session line with its original line index.
 */
type IndexedLine = {
  readonly index: number;
  readonly text: string;
};

/**
 One session line carrying its comparison key.
 */
type KeyedLine = IndexedLine & {
  readonly key: string;
};

/**
 A session split into undeclared anchor lines and the declared line gaps
 between them.
 */
type SessionSide = {
  readonly anchors: readonly IndexedLine[];
  readonly gaps: readonly (readonly KeyedLine[])[];
};

/**
 Splits one session side into undeclared anchors and declared gaps.

 @param lines - session lines in order

 @param declaredTexts - normalized declared line texts

 @returns anchors and the gaps of declared lines between them

 @example
 ```ts
 const side = sideOfLines({ lines: ['a', 'b'], declaredTexts: new Set(['a']) });
 ```
 */
function sideOfLines({
  lines,
  declaredTexts,
}: {
  readonly lines: readonly string[];
  readonly declaredTexts: ReadonlySet<string>;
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
     Normalized line text used to recognize declared lines.
     */
    const matchText = lineMatchText(text,);
    if (declaredTexts.has(matchText,)) {
      collected.currentGap
        .push({
          index,
          key: matchText,
          text,
        },);
    }
    else {
      collected.anchors
        .push({
          index,
          text,
        },);
      collected.currentGap = [];
      collected.gaps
        .push(collected.currentGap,);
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
 const grouped = entriesByKey([{ index: 0, key: 'k', text: 'line' }]);
 ```
 */
function entriesByKey(entries: readonly KeyedLine[],): Map<string, KeyedLine[]> {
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
function surplusOccurrences({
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
function differenceFromSurplus({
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
 Finds a declared-line count difference inside one gap between anchors.

 @param left - declared lines in the left gap

 @param right - declared lines in the right gap

 @returns one session difference, or the no-difference sentinel

 @example
 ```ts
 const difference = gapDifference({ left: [], right: [] });
 ```
 */
function gapDifference({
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

 @param declaredTexts - normalized declared line texts

 @returns keyed lines in their original order

 @example
 ```ts
 const keyed = keyedLinesOf({ lines: ['line'], declaredTexts: new Set() });
 ```
 */
function keyedLinesOf({
  lines,
  declaredTexts,
}: {
  readonly lines: readonly string[];
  readonly declaredTexts: ReadonlySet<string>;
},): readonly KeyedLine[] {
  return lines.map(function keyLine(
    text,
    index,
  ): KeyedLine {
    /**
     Normalized text of this line.
     */
    const matchText = lineMatchText(text,);
    return {
      index,
      key: declaredTexts.has(matchText,) ? `declared:${matchText}` : `line:${text}`,
      text,
    };
  },);
}

/**
 Compares two masked session texts while allowing declared whole lines in any
 order inside each gap between undeclared lines.

 @param leftText - masked left session text

 @param rightText - masked right session text

 @param unorderedLines - scenario-declared line texts that may reorder

 @returns zero or one session difference

 @example
 ```ts
 const differences = compareSessionLinesWithUnorderedLines({
   leftText: 'notice\nwarning\n',
   rightText: 'warning\nnotice\n',
   unorderedLines: ['notice', 'warning'],
 });
 ```
 */
export function compareSessionLinesWithUnorderedLines({
  leftText,
  rightText,
  unorderedLines,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly unorderedLines: readonly string[];
},): readonly CastDifference[] {
  /**
   Normalized declared line texts.
   */
  const declaredTexts = new Set(unorderedLines.map(function normalize(line,): string {
    return lineMatchText(line,);
  },),);
  /**
   Left session lines in order.
   */
  const leftLines = leftText.split('\n',);
  /**
   Right session lines in order.
   */
  const rightLines = rightText.split('\n',);
  /**
   Left session split into keyed lines, anchors and declared gaps.
   */
  const leftSide = sideOfLines({
    lines: leftLines,
    declaredTexts,
  },);
  /**
   Right session split into keyed lines, anchors and declared gaps.
   */
  const rightSide = sideOfLines({
    lines: rightLines,
    declaredTexts,
  },);
  /**
   Keyed left session lines.
   */
  const leftKeyed = keyedLinesOf({
    lines: leftLines,
    declaredTexts,
  },);
  /**
   Keyed right session lines.
   */
  const rightKeyed = keyedLinesOf({
    lines: rightLines,
    declaredTexts,
  },);
  /**
   Whole-session count difference, including missing, new, repeated and
   changed lines.
   */
  const countDifference = differenceFromSurplus(surplusOccurrences({
    left: leftKeyed,
    right: rightKeyed,
  },),);
  if (countDifference !== NO_DIFFERENCE)
    return [countDifference,];
  /**
   Left anchor lines.
   */
  const leftAnchors = leftSide.anchors;
  /**
   Right anchor lines.
   */
  const rightAnchors = rightSide.anchors;
  /**
   Left anchor count.
   */
  const leftAnchorCount = leftAnchors.length;
  /**
   Right anchor count.
   */
  const rightAnchorCount = rightAnchors.length;
  /**
   Number of anchor positions to walk, the longer anchor list's count.
   */
  const anchorCount = Math.max(
    leftAnchorCount,
    rightAnchorCount,
  );
  for (let position = 0; ; position += 1) {
    /**
     Declared lines in the left gap before the next anchor.
     */
    const leftGap = leftSide.gaps[position] ?? [];
    /**
     Declared lines in the right gap before the next anchor.
     */
    const rightGap = rightSide.gaps[position] ?? [];
    /**
     Difference inside this declared gap, when present.
     */
    const gapDiff = gapDifference({
      left: leftGap,
      right: rightGap,
    },);
    if (gapDiff !== NO_DIFFERENCE)
      return [gapDiff,];
    if (position === anchorCount)
      break;
    /**
     Left anchor at this position.
     */
    const leftAnchor = leftAnchors[position];
    /**
     Right anchor at this position.
     */
    const rightAnchor = rightAnchors[position];
    if (leftAnchor === undefined) {
      if (rightAnchor === undefined)
        throw new Error('anchor walk reached an absent anchor on both sides',);
      return [{
        region: 'session',
        line: rightAnchor.index + 1,
        left: '',
        right: rightAnchor.text,
      },];
    }
    if (rightAnchor === undefined) {
      return [{
        region: 'session',
        line: leftAnchor.index + 1,
        left: leftAnchor.text,
        right: '',
      },];
    }
    if (leftAnchor.text !== rightAnchor.text) {
      return [{
        region: 'session',
        line: leftAnchor.index + 1,
        left: leftAnchor.text,
        right: rightAnchor.text,
      },];
    }
  }
  return [];
}
