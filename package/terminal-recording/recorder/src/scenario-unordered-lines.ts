/**
 Session lines a scenario declares may appear in any order during replay
 comparison.
 */

import { ScenarioError, } from './errors.ts';

/**
 Sentinel returned when a scenario declares no unordered session lines.

 @example
 ```ts
 const lines = validateUnorderedLines(undefined);
 if (lines !== NO_UNORDERED_LINES) { lines.length; }
 ```
 */
export const NO_UNORDERED_LINES: unique symbol = Symbol(
  'the scenario declared no unordered session lines',
);

/**
 Checks a scenario's optional `unorderedLines` declaration.

 Each entry is one non-empty session line text without a line break; entries
 are checked after comparison masks, so a declared line that contains a masked
 value (such as a generated log file path) spells the masked form.

 @param value - raw `unorderedLines` field from a scenario object

 @returns checked line texts, or {@link NO_UNORDERED_LINES} when absent

 @throws ScenarioError when the field is not an array, holds a non-string, an
   empty string, a line break or a repeated line

 @example
 ```ts
 const lines = validateUnorderedLines(['logger file sink: fallback']);
 ```
 */
export function validateUnorderedLines(
  value: unknown,
): readonly string[] | typeof NO_UNORDERED_LINES {
  if (value === undefined)
    return NO_UNORDERED_LINES;
  if (!Array.isArray(value,)) {
    throw new ScenarioError('scenario: "unorderedLines" must be an array',);
  }
  /**
   Checked lines in declaration order.
   */
  const checked: string[] = [];
  /**
   Declared texts already seen, so a scenario names one line once.
   */
  const seen = new Set<string>();
  for (const entry of value as readonly unknown[]) {
    if (((typeof entry) !== 'string') || (entry.length === 0)) {
      throw new ScenarioError(
        'scenario: "unorderedLines" entries must be non-empty strings',
      );
    }
    if (entry.includes('\n',) || entry.includes('\r',)) {
      throw new ScenarioError(
        'scenario: "unorderedLines" entries must be single lines without line breaks',
      );
    }
    if (seen.has(entry,)) {
      throw new ScenarioError(
        `scenario: "unorderedLines" repeats ${JSON.stringify(entry,)}`,
      );
    }
    seen.add(entry,);
    checked.push(entry,);
  }
  return checked;
}

/**
 Builds the optional scenario field carrying validated unordered session lines.

 @param value - raw `unorderedLines` field from a scenario object

 @returns an object with `unorderedLines` when declared, or an empty object

 @throws ScenarioError when the field is malformed or repeats a line

 @example
 ```ts
 const field = unorderedLinesFieldOf(['logger file sink: fallback']);
 ```
 */
export function unorderedLinesFieldOf(value: unknown,): {
  readonly unorderedLines?: readonly string[];
} {
  /**
   Validated line texts or the absence sentinel.
   */
  const lines = validateUnorderedLines(value,);
  if (lines === NO_UNORDERED_LINES)
    return {};
  return { unorderedLines: lines, };
}
