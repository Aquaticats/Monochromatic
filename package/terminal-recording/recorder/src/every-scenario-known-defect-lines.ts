/**
 Known-defect session lines the recorder handles for every scenario.

 Each entry names an open issue and the exact session line after comparison
 masks. The recorder ignores the line's presence and position, allows one
 occurrence when the committed cast has none and otherwise allows as many as
 the committed cast, reports any occurrence beyond that, and still compares
 every other line normally. Entries are removed once their issue is closed.
 */

import {
  lineMatchText,
} from './comparison-line-text.ts';
import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import {
  entriesByKey,
  type KeyedLine,
} from './session-line-classification.ts';

/**
 One known-defect line that holds for every scenario.

 @example
 ```ts
 const line = { issue: 7174, text: 'logger file sink: ...' };
 ```
 */
export type EveryScenarioDefectLine = {
  readonly issue: number;
  readonly text: string;
};

/**
 Known-defect lines the recorder handles for every scenario.

 The logger fallback notice of issue 7174 is written asynchronously by
 `package/logger/core/src/error-format.ts`, so it can appear before or after
 the first program line and can carry the terminal's bracketed-paste sequence
 when it comes first; remove this entry once issue 7174 is closed.
 */
export const EVERY_SCENARIO_KNOWN_DEFECT_LINES:
  readonly EveryScenarioDefectLine[] = [
    {
      issue: 7_174,
      text: 'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"',
    },
  ];

/**
 One every-scenario declaration with its normalized line text.

 @example
 ```ts
 const entry = { declaration: EVERY_SCENARIO_KNOWN_DEFECT_LINES[0], normalized };
 ```
 */
export type NormalizedEveryScenarioDefect = {
  readonly declaration: EveryScenarioDefectLine;
  readonly normalized: string;
};

/**
 Normalizes every-scenario declarations, skipping lines a scenario declared
 itself so its stricter rule keeps applying.

 @param declarations - every-scenario declarations

 @param excludedTexts - normalized texts the scenario already declared

 @returns normalized declarations and their normalized text set

 @example
 ```ts
 const entries = normalizedEveryScenarioDefects({
   declarations: EVERY_SCENARIO_KNOWN_DEFECT_LINES,
   excludedTexts: new Set(),
 });
 ```
 */
export function normalizedEveryScenarioDefects({
  declarations,
  excludedTexts,
}: {
  readonly declarations: readonly EveryScenarioDefectLine[];
  readonly excludedTexts: ReadonlySet<string>;
},): {
  readonly declarations: readonly NormalizedEveryScenarioDefect[];
  readonly normalizedSet: ReadonlySet<string>;
} {
  /**
   Declarations whose line the scenario did not declare itself.
   */
  const kept: NormalizedEveryScenarioDefect[] = [];
  for (const declaration of declarations) {
    /**
     Normalized line text of this declaration.
     */
    const normalized = lineMatchText(declaration.text,);
    if (!excludedTexts.has(normalized,))
      kept.push({
        declaration,
        normalized,
      },);
  }
  return {
    declarations: kept,
    normalizedSet: new Set(kept.map(function normalizedOf(entry,): string {
      return entry.normalized;
    },),),
  };
}

/**
 Reports whether either session text contains one of the every-scenario lines.

 @param texts - masked session texts to search

 @param declarations - every-scenario declarations

 @returns whether at least one line matches

 @example
 ```ts
 const present = textContainsEveryScenarioKnownDefectLine({
   texts: ['program output\n'],
   declarations: EVERY_SCENARIO_KNOWN_DEFECT_LINES,
 });
 ```
 */
export function textContainsEveryScenarioKnownDefectLine({
  texts,
  declarations = EVERY_SCENARIO_KNOWN_DEFECT_LINES,
}: {
  readonly texts: readonly string[];
  readonly declarations?: readonly EveryScenarioDefectLine[];
},): boolean {
  /**
   Normalized texts of the declarations.
   */
  const normalized = new Set(declarations.map(function textOf(declaration,): string {
    return lineMatchText(declaration.text,);
  },),);
  for (const text of texts) {
    for (const line of text.split('\n',)) {
      if (normalized.has(lineMatchText(line,),))
        return true;
    }
  }
  return false;
}

/**
 Compares every-scenario defect line counts, reporting an extra occurrence on
 the right and listing occurrences missing from the right.

 @param declarations - normalized every-scenario declarations

 @param leftKeyed - left session lines classified with global defect lines

 @param rightKeyed - right session lines classified with global defect lines

 @returns first extra occurrence difference, when present, and absent lines

 @example
 ```ts
 const result = compareEveryScenarioKnownDefects({ declarations, leftKeyed, rightKeyed });
 ```
 */
export function compareEveryScenarioKnownDefects({
  declarations,
  leftKeyed,
  rightKeyed,
}: {
  readonly declarations: readonly NormalizedEveryScenarioDefect[];
  readonly leftKeyed: readonly KeyedLine[];
  readonly rightKeyed: readonly KeyedLine[];
},): {
  readonly difference?: CastDifference;
  readonly absentDefectLines: readonly DefectLineAbsence[];
} {
  /**
   Left occurrences grouped by normalized text.
   */
  const leftByKey = entriesByKey(leftKeyed.filter(function isGlobal(line,): boolean {
    return line.kind === 'global';
  },),);
  /**
   Right occurrences grouped by normalized text.
   */
  const rightByKey = entriesByKey(rightKeyed.filter(function isGlobal(line,): boolean {
    return line.kind === 'global';
  },),);
  /**
   Lines absent from the right side.
   */
  const absentDefectLines: DefectLineAbsence[] = [];
  for (const entry of declarations) {
    /**
     Declaration and normalized text of this entry.
     */
    const {
      declaration,
      normalized,
    } = entry;
    /**
     Occurrences in the committed left cast.
     */
    const leftMatches = leftByKey.get(normalized,) ?? [];
    /**
     Occurrences in the replayed right cast.
     */
    const rightMatches = rightByKey.get(normalized,) ?? [];
    /**
     Most occurrences the committed cast could have: one when it had none,
     otherwise its own occurrence count.
     */
    const maxOccurrences = Math.max(
      1,
      leftMatches.length,
    );
    if (rightMatches.length > maxOccurrences) {
      /**
       First occurrence beyond the allowed count.
       */
      const extra = rightMatches[maxOccurrences];
      return {
        difference: {
          region: 'session',
          line: (extra?.index ?? 0) + 1,
          left: '',
          right: extra?.text ?? '',
        },
        absentDefectLines: [],
      };
    }
    if (leftMatches.length > rightMatches.length) {
      absentDefectLines.push({
        issue: declaration.issue,
        text: declaration.text,
        maxOccurrences,
        presentInLeft: leftMatches.length,
        presentInRight: rightMatches.length,
        absentOccurrences: leftMatches.length - rightMatches.length,
      },);
    }
  }
  return { absentDefectLines, };
}
