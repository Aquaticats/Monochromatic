/**
 The committed TypeScript scenario shape, its validation and its step labels.

 A scenario is a plain object exported as the default export of a `.ts` file.
 Node strips its type-only imports when the recorder loads it, so the file may
 import the `Scenario` type from this package's `/ts` subpath and nothing else.
 */

import { ScenarioError, } from './errors.ts';
import {
  ABSENT,
  optionalNonNegativeInteger,
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './scenario-fields.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

/**
 Default terminal width of a recording, the size the accepted design measured
 (`doc/planning/terminal-recordings-in-every-cli-readme.md`, "What was
 measured": 100 columns by 30 rows).
 */
export const DEFAULT_COLUMNS = 100;

/**
 Default terminal height of a recording, from the same measurement.
 */
export const DEFAULT_ROWS = 30;

/**
 Default deadline for one scenario step.

 Measured against the sample recording: once the container is running, the
 slowest step (the first shell prompt) completed under a second
 (`package/terminal-recording/recorder/README.md` records the measurement), so
 30 seconds leaves room for a slow CI runner while ending an absent prompt
 with a clear error.
 */
export const DEFAULT_STEP_TIMEOUT_MS = 30_000;

/**
 Default pause between typed characters, in milliseconds.

 40 ms per character is about 25 characters a second, slow enough for a
 reader to follow a command as it is typed while a 30-character command still
 takes under two seconds. This is a viewing pace only: `waitFor` steps still
 decide when output is ready.
 */
export const DEFAULT_TYPE_CHARACTER_INTERVAL_MS = 40;

/**
 Default pause before `type` presses Enter, in milliseconds.

 About six default character intervals, so a reader sees the finished
 command before the shell runs it.
 */
export const DEFAULT_TYPE_ENTER_PAUSE_MS = 240;

/**
 Default pause after expected output appears, in milliseconds.

 One second lets a reader take in a short command's output before the next
 step types or changes anything.
 */
export const DEFAULT_READING_PAUSE_MS = 1_000;

/**
 Default pause before the recording ends, in milliseconds.

 Twice the reading pause, so the last screen lingers long enough to read
 before the program exits or the player stops.
 */
export const DEFAULT_END_PAUSE_MS = 2_000;

/**
 Named keys a scenario may send that have no printable text.

 `Control-C` is the interrupt key required by the `node-pty` vet, and `Enter`
 and `Control-D` end a shell or submit input. Arrow keys let a scenario pick
 a suggestion or history entry.
 */
export const SCENARIO_KEYS = [
  'Enter',
  'Tab',
  'Backspace',
  'Escape',
  'Up',
  'Down',
  'Left',
  'Right',
  'Control-C',
  'Control-D',
] as const;

/**
 One named key a scenario can press.
 */
export type ScenarioKey = (typeof SCENARIO_KEYS)[number];

/**
 Waits until the recorded terminal emits expected text.

 @example
 ```ts
 const step: WaitForStep = { kind: 'waitFor', text: 'recorder@recording:~$ ' };
 ```
 */
export type WaitForStep = {
  readonly kind: 'waitFor';
  readonly text: string;
  readonly label?: string;
  readonly timeoutMs?: number;
  readonly readingPauseMs?: number;
};

/**
 Types text into the recorded terminal, optionally pressing Enter after it.

 @example
 ```ts
 const step: TypeStep = { kind: 'type', text: 'exit' };
 ```
 */
export type TypeStep = {
  readonly kind: 'type';
  readonly text: string;
  readonly enter?: boolean;
  readonly label?: string;
  readonly characterIntervalMs?: number;
  readonly enterPauseMs?: number;
};

/**
 Presses a named key a given number of times.

 @example
 ```ts
 const step: KeyStep = { kind: 'key', key: 'Control-C' };
 ```
 */
export type KeyStep = {
  readonly kind: 'key';
  readonly key: ScenarioKey;
  readonly repeat?: number;
  readonly label?: string;
};

/**
 Waits for the recorded program to exit and checks its exit status.

 @example
 ```ts
 const step: WaitForExitStep = { kind: 'waitForExit', code: 0 };
 ```
 */
export type WaitForExitStep = {
  readonly kind: 'waitForExit';
  readonly code?: number;
  readonly label?: string;
  readonly timeoutMs?: number;
  readonly endPauseMs?: number;
};

/**
 One step of a recording scenario.
 */
export type ScenarioStep =
  | WaitForStep
    | TypeStep
    | KeyStep
    | WaitForExitStep;

/**
 A committed terminal recording scenario.
 */
export type Scenario = {
  readonly name: string;
  readonly title: string;
  readonly columns?: number;
  readonly rows?: number;
  readonly characterIntervalMs?: number;
  readonly enterPauseMs?: number;
  readonly readingPauseMs?: number;
  readonly endPauseMs?: number;
  readonly steps: readonly ScenarioStep[];
};

/**
 Bytes each named key sends to the terminal.
 */
const KEY_BYTES: Readonly<Record<ScenarioKey, string>> = {
  Enter: '\r',
  Tab: '\t',
  Backspace: '\u007F',
  Escape: '\u001B',
  Up: '\u001B[A',
  Down: '\u001B[B',
  Left: '\u001B[D',
  Right: '\u001B[C',
  'Control-C': '\u0003',
  'Control-D': '\u0004',
};

/**
 Whether a value is one of the named keys a scenario may press.

 @param value - unknown key value

 @returns whether the value is a {@link ScenarioKey}
 */
function isScenarioKey(value: unknown,): value is ScenarioKey {
  return ((typeof value) === 'string')
    && SCENARIO_KEYS.some(function matches(candidate,): boolean {
      return candidate === value;
    },);
}

/**
 Validates one scenario step and returns a normalized copy.

 @param value - unknown step value from the scenario module
 
 @param index - zero-based step position

 @returns a checked step object

 @throws ScenarioError when the step is malformed
 */
function validateStep({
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
    return {
      kind: 'waitFor',
      text,
      ...labelField,
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
      ...readingPauseMs === ABSENT ? {} : { readingPauseMs, },
    };
  }
  if (kind === 'type') {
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
    `${where}: unknown kind "${kind}"; expected waitFor, type, key or waitForExit`,
  );
}

/**
 Validates a scenario object and returns a normalized copy.

 The final step must be `waitForExit`, so the recorder always stops writing
 keys and waits for the exit event before it accepts the cast (the
 `node-pty` vet condition for open issue #987).

 @param value - unknown value exported by a scenario module

 @returns the validated scenario

 @throws ScenarioError when a field or step is malformed

 @example
 ```ts
 const scenario = validateScenario({ name: 'demo', title: 'Demo', steps: [{ kind: 'waitForExit' }] });
 ```
 */
export function validateScenario(value: unknown,): Scenario {
  if (!isUnknownRecord(value,))
    throw new ScenarioError('scenario must export an object as its default export',);
  /**
   Scenario name stored in error messages.
   */
  const name = requiredString({
    record: value,
    field: 'name',
    where: 'scenario',
  },);
  /**
   Recording title stored in the cast header.
   */
  const title = requiredString({
    record: value,
    field: 'title',
    where: 'scenario',
  },);
  /**
   Optional recording width in columns.
   */
  const columns = optionalPositiveInteger({
    record: value,
    field: 'columns',
    where: 'scenario',
  },);
  /**
   Optional recording height in rows.
   */
  const rows = optionalPositiveInteger({
    record: value,
    field: 'rows',
    where: 'scenario',
  },);
  /**
   Optional default pause between typed characters.
   */
  const characterIntervalMs = optionalNonNegativeInteger({
    record: value,
    field: 'characterIntervalMs',
    where: 'scenario',
  },);
  /**
   Optional default pause before pressing Enter.
   */
  const enterPauseMs = optionalNonNegativeInteger({
    record: value,
    field: 'enterPauseMs',
    where: 'scenario',
  },);
  /**
   Optional default pause after expected output appears.
   */
  const readingPauseMs = optionalNonNegativeInteger({
    record: value,
    field: 'readingPauseMs',
    where: 'scenario',
  },);
  /**
   Optional default pause before the recording ends.
   */
  const endPauseMs = optionalNonNegativeInteger({
    record: value,
    field: 'endPauseMs',
    where: 'scenario',
  },);
  /**
   Raw steps field from the scenario object.
   */
  const { steps: stepsValue, } = value;
  if (!Array.isArray(stepsValue))
    throw new ScenarioError('scenario: "steps" must be an array',);
  if (stepsValue.length === 0)
    throw new ScenarioError('scenario: "steps" must hold at least one step',);
  /**
   Checked steps in scenario order.
   */
  const steps = stepsValue.map(function validateOne(
    step,
    index,
  ): ScenarioStep {
    return validateStep({
      value: step,
      index,
    },);
  },);
  /**
   Last checked step, which must be the exit wait.
   */
  const last = steps.at(-1,);
  if (last?.kind !== 'waitForExit') {
    throw new ScenarioError(
      'scenario: the final step must be waitForExit, so writing stops before the program exits',
    );
  }
  return {
    name,
    title,
    ...columns === ABSENT ? {} : { columns, },
    ...rows === ABSENT ? {} : { rows, },
    ...characterIntervalMs === ABSENT ? {} : { characterIntervalMs, },
    ...enterPauseMs === ABSENT ? {} : { enterPauseMs, },
    ...readingPauseMs === ABSENT ? {} : { readingPauseMs, },
    ...endPauseMs === ABSENT ? {} : { endPauseMs, },
    steps,
  };
}

/**
 Terminal columns a scenario records at.

 @param scenario - validated scenario

 @returns the scenario's columns, or {@link DEFAULT_COLUMNS}

 @example
 ```ts
 const columns = scenarioColumns(validateScenario(raw));
 ```
 */
export function scenarioColumns(scenario: Scenario,): number {
  return scenario.columns ?? DEFAULT_COLUMNS;
}

/**
 Terminal rows a scenario records at.

 @param scenario - validated scenario

 @returns the scenario's rows, or {@link DEFAULT_ROWS}

 @example
 ```ts
 const rows = scenarioRows(validateScenario(raw));
 ```
 */
export function scenarioRows(scenario: Scenario,): number {
  return scenario.rows ?? DEFAULT_ROWS;
}

/**
 Short description of one step for errors.

 @param step - one scenario step
 
 @param index - zero-based step position

 @returns text naming the step number, kind, label and expected text

 @example
 ```ts
 describeScenarioStep({ step: { kind: 'waitFor', text: 'READY' }, index: 0 });
 // 'step 1 (waitFor "READY")'
 ```
 */
export function describeScenarioStep({
  step,
  index,
}: {
  readonly step: ScenarioStep;
  readonly index: number;
},): string {
  /**
   Optional label suffix for the description.
   */
  const label = step.label === undefined ? '' : `: ${step.label}`;
  /**
   Kind-specific detail suffix for the description.
   */
  const detail = step.kind === 'waitFor'
    ? ` "${step.text}"`
    : step.kind === 'type'
      ? ` "${step.text}"`
      : step.kind === 'key'
        ? ` ${step.key}`
        : step.code === undefined
          ? ''
          : ` code ${String(step.code,)}`;
  return `step ${String(index + 1,)} (${step.kind}${detail}${label})`;
}

/**
 Bytes sent for a named key.

 @param key - named key from a scenario

 @returns the byte sequence to write to the terminal

 @example
 ```ts
 const interrupt = keyBytesOf('Control-C');
 ```
 */
export function keyBytesOf(key: ScenarioKey,): string {
  return KEY_BYTES[key];
}
