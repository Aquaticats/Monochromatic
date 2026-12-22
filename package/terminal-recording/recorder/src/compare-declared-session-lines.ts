/**
 Comparing masked session texts with declared unordered lines and known
 defect lines whose presence comes and goes, keeping every other line ordered.
 */

import {
  lineMatchText,
  lineWithoutLeadingControl,
} from './comparison-line-text.ts';
import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import type {
  ScenarioDefectLine,
} from './scenario-defect-lines.ts';
import {
  defectGapDifference,
  type DefectStat,
} from './compare-defect-gap.ts';
import {
  compareEveryScenarioKnownDefects,
  EVERY_SCENARIO_KNOWN_DEFECT_LINES,
  normalizedEveryScenarioDefects,
  type EveryScenarioDefectLine,
} from './every-scenario-known-defect-lines.ts';
import {
  differenceFromSurplus,
  entriesByKey,
  gapDifference,
  keyedLinesOf,
  NO_DIFFERENCE,
  sideOfLines,
  surplusOccurrences,
  type KeyedLine,
} from './session-line-classification.ts';

/**
 Result of comparing session lines with declared line rules.

 @example
 ```ts
 const result = compareSessionLinesWithDeclaredLines({ leftText, rightText });
 ```
 */
export type DeclaredSessionComparison = {
  readonly differences: readonly CastDifference[];
  readonly absentDefectLines: readonly DefectLineAbsence[];
};

/**
 Compares two masked session texts while allowing declared unordered lines in
 any order and known-defect lines to be present or absent up to their declared
 count inside each gap between undeclared lines.

 @param leftText - masked left session text

 @param rightText - masked right session text

 @param unorderedLines - scenario-declared line texts that may reorder

 @param knownDefectLines - scenario-declared known-defect lines

 @param everyScenarioKnownDefectLines - known-defect lines that hold for
   every scenario

 @returns session differences and the known-defect lines absent in the right side

 @example
 ```ts
 const result = compareSessionLinesWithDeclaredLines({
   leftText: 'notice\nwarning\n',
   rightText: 'warning\nnotice\n',
   unorderedLines: ['notice', 'warning'],
 });
 ```
 */
export function compareSessionLinesWithDeclaredLines({
  leftText,
  rightText,
  unorderedLines = [],
  knownDefectLines = [],
  everyScenarioKnownDefectLines = EVERY_SCENARIO_KNOWN_DEFECT_LINES,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
  readonly everyScenarioKnownDefectLines?: readonly EveryScenarioDefectLine[];
},): DeclaredSessionComparison {
  /**
   Normalized unordered line texts.
   */
  const unorderedTexts = new Set(unorderedLines.map(function normalize(line,): string {
    return lineMatchText(line,);
  },),);
  /**
   Defect declarations with their normalized text.
   */
  const defectDeclarations = knownDefectLines.map(function normalizeDeclaration(declaration,): {
    readonly declaration: ScenarioDefectLine;
    readonly normalized: string;
  } {
    return {
      declaration,
      normalized: lineMatchText(declaration.text,),
    };
  },);
  /**
   Normalized defect line texts.
   */
  const defectTexts = new Set(defectDeclarations.map(function normalizedOf(entry,): string {
    return entry.normalized;
  },),);
  /**
   Every-scenario declarations the scenario did not declare itself.
   */
  const everyScenario = normalizedEveryScenarioDefects({
    declarations: everyScenarioKnownDefectLines,
    excludedTexts: new Set([
      ...unorderedTexts,
      ...defectTexts,
    ],),
  },);
  /**
   Left session lines in order.
   */
  const leftLines = leftText.split('\n',);
  /**
   Right session lines in order.
   */
  const rightLines = rightText.split('\n',);
  /**
   Keyed left session lines.
   */
  const leftKeyed = keyedLinesOf({
    lines: leftLines,
    unorderedTexts,
    defectTexts,
    globalDefectTexts: everyScenario.normalizedSet,
  },);
  /**
   Keyed right session lines.
   */
  const rightKeyed = keyedLinesOf({
    lines: rightLines,
    unorderedTexts,
    defectTexts,
    globalDefectTexts: everyScenario.normalizedSet,
  },);
  /**
   Every-scenario defect count comparison result.
   */
  const everyScenarioComparison = compareEveryScenarioKnownDefects({
    declarations: everyScenario.declarations,
    leftKeyed,
    rightKeyed,
  },);
  if (everyScenarioComparison.difference !== undefined) {
    return {
      differences: [everyScenarioComparison.difference,],
      absentDefectLines: [],
    };
  }
  /**
   Left defect occurrences grouped by normalized text.
   */
  const leftDefects = entriesByKey(leftKeyed.filter(function isDefect(line,): boolean {
    return line.kind === 'defect';
  },),);
  /**
   Right defect occurrences grouped by normalized text.
   */
  const rightDefects = entriesByKey(rightKeyed.filter(function isDefect(line,): boolean {
    return line.kind === 'defect';
  },),);
  /**
   Declarations with both side counts and occurrences.
   */
  const defectStats: readonly DefectStat[] = defectDeclarations.map(function statOf({
    declaration,
    normalized,
  },): DefectStat {
    return {
      declaration,
      normalized,
      leftMatches: leftDefects.get(normalized,) ?? [],
      rightMatches: rightDefects.get(normalized,) ?? [],
    };
  },);
  /**
   Defect occurrences beyond each declaration's allowed count on each side.
   */
  const extraLeft: KeyedLine[] = [];
  /**
   Right defect occurrences beyond each declaration's allowed count.
   */
  const extraRight: KeyedLine[] = [];
  for (const stat of defectStats) {
    /**
     Declaration and both sides' occurrences for this defect line.
     */
    const {
      declaration,
      leftMatches,
      rightMatches,
    } = stat;
    /**
     Left occurrences beyond the allowed count.
     */
    const extraLeftLines = leftMatches.slice(declaration.maxOccurrences,);
    /**
     Right occurrences beyond the allowed count.
     */
    const extraRightLines = rightMatches.slice(declaration.maxOccurrences,);
    extraLeft.push(...extraLeftLines,);
    extraRight.push(...extraRightLines,);
  }
  /**
   First declaration exceeding its allowed occurrence count.
   */
  const extraDifference = differenceFromSurplus({
    left: extraLeft.toSorted(function byLeftIndex(
      one,
      two,
    ): number {
      return one.index - two.index;
    },),
    right: extraRight.toSorted(function byRightIndex(
      one,
      two,
    ): number {
      return one.index - two.index;
    },),
  },);
  if (extraDifference !== NO_DIFFERENCE) {
    return {
      differences: [extraDifference,],
      absentDefectLines: [],
    };
  }
  /**
   Left non-defect lines for exact count checks.
   */
  const leftExact = leftKeyed.filter(function notDefect(line,): boolean {
    return (line.kind !== 'defect') && (line.kind !== 'global');
  },);
  /**
   Right non-defect lines for exact count checks.
   */
  const rightExact = rightKeyed.filter(function notDefect(line,): boolean {
    return (line.kind !== 'defect') && (line.kind !== 'global');
  },);
  /**
   Exact count difference for anchors and unordered lines.
   */
  const exactDifference = differenceFromSurplus(surplusOccurrences({
    left: leftExact,
    right: rightExact,
  },),);
  if (exactDifference !== NO_DIFFERENCE) {
    return {
      differences: [exactDifference,],
      absentDefectLines: [],
    };
  }
  /**
   Left session split into anchors and declared gaps.
   */
  const leftSide = sideOfLines({
    lines: leftLines,
    unorderedTexts,
    defectTexts,
    globalDefectTexts: everyScenario.normalizedSet,
  },);
  /**
   Right session split into anchors and declared gaps.
   */
  const rightSide = sideOfLines({
    lines: rightLines,
    unorderedTexts,
    defectTexts,
    globalDefectTexts: everyScenario.normalizedSet,
  },);
  /**
   Left anchor lines.
   */
  const leftAnchors = leftSide.anchors;
  /**
   Right anchor lines.
   */
  const rightAnchors = rightSide.anchors;
  /**
   Number of anchor positions to walk, the longer anchor list's count.
   */
  const anchorCount = Math.max(
    leftAnchors.length,
    rightAnchors.length,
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
     Unordered count difference inside this gap, when present.
     */
    const unorderedDiff = gapDifference({
      left: leftGap.filter(function isUnordered(line,): boolean {
        return line.kind === 'unordered';
      },),
      right: rightGap.filter(function isUnordered(line,): boolean {
        return line.kind === 'unordered';
      },),
    },);
    if (unorderedDiff !== NO_DIFFERENCE) {
      return {
        differences: [unorderedDiff,],
        absentDefectLines: [],
      };
    }
    for (const stat of defectStats) {
      /**
       Defect distribution difference inside this gap, when present.
       */
      const defectDiff = defectGapDifference({
        stat,
        leftGap,
        rightGap,
      },);
      if (defectDiff !== NO_DIFFERENCE) {
        return {
          differences: [defectDiff,],
          absentDefectLines: [],
        };
      }
    }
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
      return {
        differences: [{
          region: 'session',
          line: rightAnchor.index + 1,
          left: '',
          right: rightAnchor.text,
        },],
        absentDefectLines: [],
      };
    }
    if (rightAnchor === undefined) {
      return {
        differences: [{
          region: 'session',
          line: leftAnchor.index + 1,
          left: leftAnchor.text,
          right: '',
        },],
        absentDefectLines: [],
      };
    }
    if (lineWithoutLeadingControl(leftAnchor.text,)
      !== lineWithoutLeadingControl(rightAnchor.text,)) {
      return {
        differences: [{
          region: 'session',
          line: leftAnchor.index + 1,
          left: leftAnchor.text,
          right: rightAnchor.text,
        },],
        absentDefectLines: [],
      };
    }
  }
  /**
   Declared defect lines present fewer times on the right side.
   */
  const absentDefectLines = defectStats
    .filter(function fewerOnRight(stat,): boolean {
      /**
       Occurrences on both sides for this declaration.
       */
      const {
        leftMatches,
        rightMatches,
      } = stat;
      return leftMatches.length > rightMatches.length;
    },)
    .map(function absenceOf(stat,): DefectLineAbsence {
      /**
       Declaration and occurrences on both sides for this absence.
       */
      const {
        declaration,
        leftMatches,
        rightMatches,
      } = stat;
      /**
       Number of occurrences present on the left and right.
       */
      const leftCount = leftMatches.length;
      /**
       Number of occurrences present on the right.
       */
      const rightCount = rightMatches.length;
      return {
        issue: declaration.issue,
        text: declaration.text,
        maxOccurrences: declaration.maxOccurrences,
        presentInLeft: leftCount,
        presentInRight: rightCount,
        absentOccurrences: leftCount - rightCount,
      };
    },);
  return {
    differences: [],
    absentDefectLines: [
      ...absentDefectLines,
      ...everyScenarioComparison.absentDefectLines,
    ],
  };
}
