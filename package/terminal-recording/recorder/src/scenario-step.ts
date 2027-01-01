/**
 Validating one scenario step into its normalized checked shape.
 */

import { ScenarioError, } from './errors.ts';
import type {
  ScenarioStep,
} from './scenario.ts';
import {
  ABSENT,
  optionalNonNegativeInteger,
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './scenario-fields.ts';
import {
  isScenarioKey,
  SCENARIO_KEYS,
} from './scenario-keys.ts';
import {
  validateWriteFileStep,
} from './scenario-sample-files.ts';
import {
  validateShellTexts,
} from './scenario-shell-texts.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 Validates one scenario step and returns a normalized copy.

 @param value - unknown step value from the scenario module

 @param index - zero-based step position

 @returns a checked step object

 @throws ScenarioError when the step is malformed

 @example
 ```ts
 const step = validateStep({ value: { kind: 'waitForExit' }, index: 0 });
 ```
 */
export function validateStep({
  value,
  index,
}: {
  readonly value: unknown;
  readonly index: number;
},): ScenarioStep {
  /**
   Step description used in validation errors.
   */
  const where = `step ${String(index + 1,)}`;
  if (!isUnknownRecord(value,))
    throw new ScenarioError(`${where}: must be an object`,);
  /**
   Kind field naming which step shape applies.
   */
  const { kind, } = value;
  if ((typeof kind) !== 'string')
    throw new ScenarioError(`${where}: "kind" must be a string`,);
  /**
   Optional label attached to the step.
   */
  const label = optionalString({
    record: value,
    field: 'label',
    where,
  },);
  /**
   Label fields to spread onto the checked step.
   */
  const labelField = label === ABSENT ? {} : { label, };
  if (kind === 'waitFor') {
    /**
     Expected output text from the step.
     */
    const text = requiredString({
      record: value,
      field: 'text',
      where,
    },);
    /**
     Optional wait deadline in milliseconds.
     */
    const timeoutMs = optionalPositiveInteger({
      record: value,
      field: 'timeoutMs',
      where,
    },);
    /**
     Optional pause after the expected output appears.
     */
    const readingPauseMs = optionalNonNegativeInteger({
      record: value,
      field: 'readingPauseMs',
      where,
    },);
    /**
     Texts for shells that print something else.
     */
    const inShell = validateShellTexts({
      value: value.inShell,
      where,
    },);
    return {
      kind: 'waitFor',
      text,
      ...inShell === ABSENT ? {} : { inShell, },
      ...labelField,
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
      ...readingPauseMs === ABSENT ? {} : { readingPauseMs, },
    };
  }
  if (kind === 'waitForPrompt') {
    /**
     Optional wait deadline in milliseconds.
     */
    const timeoutMs = optionalPositiveInteger({
      record: value,
      field: 'timeoutMs',
      where,
    },);
    /**
     Optional pause after the prompt appears.
     */
    const readingPauseMs = optionalNonNegativeInteger({
      record: value,
      field: 'readingPauseMs',
      where,
    },);
    return {
      kind: 'waitForPrompt',
      ...labelField,
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
      ...readingPauseMs === ABSENT ? {} : { readingPauseMs, },
    };
  }
  if (kind === 'type') {
    /**
     Texts for shells whose command reads differently.
     */
    const inShell = validateShellTexts({
      value: value.inShell,
      where,
    },);
    /**
     Text the step types into the terminal.
     */
    const text = requiredString({
      record: value,
      field: 'text',
      where,
    },);
    /**
     Whether the step presses Enter after the text.
     */
    const { enter, } = value;
    if ((enter !== undefined) && ((typeof enter) !== 'boolean'))
      throw new ScenarioError(`${where}: "enter" must be a boolean`,);
    /**
     Optional pause between typed characters.
     */
    const characterIntervalMs = optionalNonNegativeInteger({
      record: value,
      field: 'characterIntervalMs',
      where,
    },);
    /**
     Optional pause before pressing Enter.
     */
    const enterPauseMs = optionalNonNegativeInteger({
      record: value,
      field: 'enterPauseMs',
      where,
    },);
    return {
      kind: 'type',
      text,
      ...inShell === ABSENT ? {} : { inShell, },
      ...labelField,
      ...enter === undefined ? {} : { enter, },
      ...characterIntervalMs === ABSENT ? {} : { characterIntervalMs, },
      ...enterPauseMs === ABSENT ? {} : { enterPauseMs, },
    };
  }
  if (kind === 'key') {
    /**
     Named key the step presses.
     */
    const { key, } = value;
    if (!isScenarioKey(key,)) {
      throw new ScenarioError(
        `${where}: "key" must be one of ${SCENARIO_KEYS.join(', ',)}`,
      );
    }
    /**
     Optional number of key presses.
     */
    const repeat = optionalPositiveInteger({
      record: value,
      field: 'repeat',
      where,
    },);
    return {
      kind: 'key',
      key,
      ...labelField,
      ...repeat === ABSENT ? {} : { repeat, },
    };
  }
  if (kind === 'writeFile') {
    return validateWriteFileStep({
      value,
      where,
      ...label === ABSENT ? {} : { label, },
    },);
  }
  if (kind === 'waitForExit') {
    /**
     Optional expected exit code.
     */
    const code = optionalNonNegativeInteger({
      record: value,
      field: 'code',
      where,
    },);
    /**
     Optional exit wait deadline in milliseconds.
     */
    const timeoutMs = optionalPositiveInteger({
      record: value,
      field: 'timeoutMs',
      where,
    },);
    /**
     Optional pause before the recording ends.
     */
    const endPauseMs = optionalNonNegativeInteger({
      record: value,
      field: 'endPauseMs',
      where,
    },);
    return {
      kind: 'waitForExit',
      ...labelField,
      ...code === ABSENT ? {} : { code, },
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
      ...endPauseMs === ABSENT ? {} : { endPauseMs, },
    };
  }
  throw new ScenarioError(
    `${where}: unknown kind "${kind}"; expected waitFor, waitForPrompt, type, key, writeFile or waitForExit`,
  );
}
