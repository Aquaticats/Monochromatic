/**
 Comparing two masked session texts with embedded known-defect declarations
 removed and scenario-declared unordered or known-defect lines handled.
 */

import {
  compareEmbeddedDefectLines,
} from './compare-embedded-defect-lines.ts';
import {
  compareSessionLinesWithDeclaredLines,
} from './compare-declared-session-lines.ts';
import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import {
  firstDifference,
  NO_DIFFERENCE,
} from './compare-first-difference.ts';
import {
  hasDeclaredSessionLines,
  type ScenarioDefectLine,
} from './scenario-defect-lines.ts';

/**
 Session comparison result after declared line rules.
 */
export type SessionTextComparison = {
  readonly differences: readonly CastDifference[];
  readonly absentDefectLines: readonly DefectLineAbsence[];
};

/**
 Compares two masked session texts using embedded known-defect declarations,
 unordered lines and line-based known-defect declarations.

 @param leftText - masked left session text

 @param rightText - masked right session text

 @param unorderedLines - scenario-declared lines that may reorder

 @param knownDefectLines - scenario-declared known-defect lines

 @returns session differences and known-defect occurrences absent on the right

 @example
 ```ts
 const result = compareSessionTexts({ leftText: 'a\n', rightText: 'a\n' });
 expect(result.differences).toEqual([]);
 ```
 */
export function compareSessionTexts({
  leftText,
  rightText,
  unorderedLines,
  knownDefectLines,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
},): SessionTextComparison {
  /**
   Known-defect declarations whose text can land inside another writer's line.
   */
  const embeddedDefectLines = knownDefectLines?.filter(function isEmbedded(line,): boolean {
    return line.embedded === true;
  },);
  /**
   Known-defect declarations that stay on their own session lines.
   */
  const orderedKnownDefectLines = knownDefectLines?.filter(function isOrdered(line,): boolean {
    return line.embedded !== true;
  },);
  /**
   Session texts after embedded known-defect text and its line breaks are removed.
   */
  const embeddedComparison = compareEmbeddedDefectLines({
    leftText,
    rightText,
    knownDefectLines: embeddedDefectLines ?? [],
  },);
  /**
   Differences found while handling embedded known-defect text.
   */
  const embeddedDifferences = embeddedComparison.differences;
  if (embeddedDifferences.length > 0) {
    return {
      differences: embeddedDifferences,
      absentDefectLines: [],
    };
  }
  /**
   Declared line rules for the remaining session lines, if any.
   */
  const hasDeclarations = hasDeclaredSessionLines({
    ...unorderedLines === undefined ? {} : { unorderedLines, },
    ...orderedKnownDefectLines === undefined
      ? {}
      : { knownDefectLines: orderedKnownDefectLines, },
  },);
  if (!hasDeclarations) {
    /**
     First differing remaining session line, when the sessions differ.
     */
    const difference = firstDifference({
      leftText: embeddedComparison.leftText,
      rightText: embeddedComparison.rightText,
      region: 'session',
    },);
    return {
      differences: difference === NO_DIFFERENCE ? [] : [difference,],
      absentDefectLines: embeddedComparison.absentDefectLines,
    };
  }
  /**
   Comparison using the scenario's declared line rules.
   */
  const declaredComparison = compareSessionLinesWithDeclaredLines({
    leftText: embeddedComparison.leftText,
    rightText: embeddedComparison.rightText,
    ...unorderedLines === undefined ? {} : { unorderedLines, },
    ...orderedKnownDefectLines === undefined
      ? {}
      : { knownDefectLines: orderedKnownDefectLines, },
  },);
  return {
    differences: declaredComparison.differences,
    absentDefectLines: [
      ...embeddedComparison.absentDefectLines,
      ...declaredComparison.absentDefectLines,
    ],
  };
}
