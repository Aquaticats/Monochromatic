/**
 Session lines a scenario declares belong to a known defect that comes and
 goes, carrying the defect's issue number and how often the line may appear.
 */

import {
  lineMatchText,
} from './comparison-line-text.ts';
import { ScenarioError, } from './errors.ts';
import {
  unorderedLinesFieldOf,
} from './scenario-unordered-lines.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Sentinel returned when a scenario declares no known-defect lines.

 @example
 ```ts
 const lines = validateKnownDefectLines(undefined);
 if (lines !== NO_KNOWN_DEFECT_LINES) { lines.length; }
 ```
 */
export const NO_KNOWN_DEFECT_LINES: unique symbol = Symbol(
  'the scenario declared no known-defect lines',
);

/**
 One session line that belongs to a known defect that comes and goes.

 @example
 ```ts
 const line = {
   issue: 7184,
   maxOccurrences: 1,
   text: "logger internal error: file sink batch append failed: EACCES: permission denied, open '/home/recorder/.local/state/monochromatic/log/<log-file>'",
 };
 ```
 */
export type ScenarioDefectLine = {
  readonly issue: number;
  readonly text: string;
  readonly maxOccurrences: number;
  readonly embedded?: boolean;
};

/**
 Checks a scenario's optional `knownDefectLines` declaration.

 @param value - raw `knownDefectLines` field from a scenario object

 @returns checked defect lines, or {@link NO_KNOWN_DEFECT_LINES} when absent

 @throws ScenarioError when the field is not an array, an entry lacks an issue
   number, line text or count, or a line is repeated

 @example
 ```ts
 const lines = validateKnownDefectLines([{ issue: 7184, maxOccurrences: 1, text: 'logger internal error' }]);
 ```
 */
export function validateKnownDefectLines(
  value: unknown,
): readonly ScenarioDefectLine[] | typeof NO_KNOWN_DEFECT_LINES {
  if (value === undefined)
    return NO_KNOWN_DEFECT_LINES;
  if (!Array.isArray(value,)) {
    throw new ScenarioError('scenario: "knownDefectLines" must be an array',);
  }
  /**
   Checked defect lines in declaration order.
   */
  const checked: ScenarioDefectLine[] = [];
  /**
   Normalized line texts already declared, so one line names one issue.
   */
  const seen = new Set<string>();
  for (let index = 0; index < value.length; index += 1) {
    /**
     Raw declaration at this position.
     */
    const entry: unknown = value[index];
    /**
     Position description used in validation errors.
     */
    const where = `scenario: "knownDefectLines" entry ${String(index + 1,)}`;
    if (!isUnknownRecord(entry,)) {
      throw new ScenarioError(`${where} must be an object`,);
    }
    /**
     Defect issue number from the declaration.
     */
    const { issue, } = entry;
    if (((typeof issue) !== 'number')
      || (!Number.isSafeInteger(issue,))
      || (issue <= 0)) {
      throw new ScenarioError(`${where}: "issue" must be a positive integer`,);
    }
    /**
     Line text from the declaration.
     */
    const { text, } = entry;
    if (((typeof text) !== 'string') || (text.length === 0)) {
      throw new ScenarioError(`${where}: "text" must be a non-empty string`,);
    }
    if (text.includes('\n',) || text.includes('\r',)) {
      throw new ScenarioError(
        `${where}: "text" must be a single line without line breaks`,
      );
    }
    /**
     Count from the declaration.
     */
    const { maxOccurrences, } = entry;
    if (((typeof maxOccurrences) !== 'number')
      || (!Number.isSafeInteger(maxOccurrences,))
      || (maxOccurrences <= 0)) {
      throw new ScenarioError(
        `${where}: "maxOccurrences" must be a positive integer`,
      );
    }
    /**
     Optional flag marking a defect line that may land inside another writer's line.
     */
    const { embedded, } = entry;
    if ((embedded !== undefined) && ((typeof embedded) !== 'boolean')) {
      throw new ScenarioError(`${where}: "embedded" must be a boolean`,);
    }
    /**
     Normalized line text used to detect a repeated declaration.
     */
    const normalized = lineMatchText(text,);
    if (seen.has(normalized,)) {
      throw new ScenarioError(
        `scenario: "knownDefectLines" repeats ${JSON.stringify(text,)}`,
      );
    }
    seen.add(normalized,);
    checked.push({
      issue,
      text,
      maxOccurrences,
      ...embedded === true ? { embedded: true, } : {},
    },);
  }
  return checked;
}

/**
 Builds the optional scenario field carrying validated known-defect lines.

 @param value - raw `knownDefectLines` field from a scenario object

 @returns an object with `knownDefectLines` when declared, or an empty object

 @throws ScenarioError when the field is malformed

 @example
 ```ts
 const field = knownDefectLinesFieldOf([{ issue: 7184, maxOccurrences: 1, text: 'logger internal error' }]);
 ```
 */
export function knownDefectLinesFieldOf(value: unknown,): {
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
} {
  /**
   Validated line declarations or the absence sentinel.
   */
  const lines = validateKnownDefectLines(value,);
  if (lines === NO_KNOWN_DEFECT_LINES)
    return {};
  return { knownDefectLines: lines, };
}

/**
 Rejects a line declared both as always present in any order and as a known
 defect line that comes and goes.

 @param unorderedLines - validated unordered line texts, when declared

 @param knownDefectLines - validated known-defect lines, when declared

 @throws ScenarioError when one normalized line text appears in both fields

 @example
 ```ts
 assertDefectLinesAreNotUnordered({ unorderedLines: ['a'], knownDefectLines: [] });
 ```
 */
export function assertDefectLinesAreNotUnordered({
  unorderedLines,
  knownDefectLines,
}: {
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
},): void {
  if ((unorderedLines === undefined) || (knownDefectLines === undefined))
    return;
  /**
   Normalized unordered line texts.
   */
  const unordered = new Set(unorderedLines.map(function normalize(line,): string {
    return lineMatchText(line,);
  },),);
  for (const declaration of knownDefectLines) {
    /**
     Normalized text of the defect line declaration.
     */
    const normalized = lineMatchText(declaration.text,);
    if (unordered.has(normalized,)) {
      throw new ScenarioError(
        `scenario: ${JSON.stringify(declaration.text,)} is declared in both "unorderedLines" and "knownDefectLines"`,
      );
    }
  }
}

/**
 Whether a comparison uses scenario-declared session-line rules.

 @param unorderedLines - scenario-declared lines that may appear in any order

 @param knownDefectLines - scenario-declared known-defect lines

 @returns whether either declaration is present and non-empty

 @example
 ```ts
 const declared = hasDeclaredSessionLines({ unorderedLines: ['a'], knownDefectLines: undefined });
 ```
 */
export function hasDeclaredSessionLines({
  unorderedLines,
  knownDefectLines,
}: {
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
},): boolean {
  if ((unorderedLines !== undefined) && (unorderedLines.length > 0))
    return true;
  if ((knownDefectLines !== undefined) && (knownDefectLines.length > 0))
    return true;
  return false;
}

/**
 Validates both declared session-line fields and refuses a line declared in
 both fields.

 @param unorderedLines - raw `unorderedLines` field from a scenario object

 @param knownDefectLines - raw `knownDefectLines` field from a scenario object

 @returns object spreading whichever declarations the scenario supplied

 @throws ScenarioError when either field or their overlap is malformed

 @example
 ```ts
 const fields = declaredSessionLineFieldsOf({ unorderedLines: ['a'], knownDefectLines: undefined });
 ```
 */
export function declaredSessionLineFieldsOf({
  unorderedLines,
  knownDefectLines,
}: {
  readonly unorderedLines: unknown;
  readonly knownDefectLines: unknown;
},): {
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
} {
  /**
   Validated unordered line field.
   */
  const unorderedField = unorderedLinesFieldOf(unorderedLines,);
  /**
   Validated known-defect line field.
   */
  const defectField = knownDefectLinesFieldOf(knownDefectLines,);
  assertDefectLinesAreNotUnordered({
    ...(unorderedField.unorderedLines === undefined
      ? {}
      : { unorderedLines: unorderedField.unorderedLines, }),
    ...(defectField.knownDefectLines === undefined
      ? {}
      : { knownDefectLines: defectField.knownDefectLines, }),
  },);
  return {
    ...unorderedField,
    ...defectField,
  };
}
