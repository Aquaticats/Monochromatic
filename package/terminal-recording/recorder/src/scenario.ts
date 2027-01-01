/**
 The committed TypeScript scenario shape, its validation and its step labels.

 A scenario is a plain object exported as the default export of a `.ts` file.
 Node strips its type-only imports when the recorder loads it, so the file may
 import the `Scenario` type from this package's `/ts` subpath and nothing else.
 */

import {
  containerFieldOf,
  type ContainerRequirements,
} from './container-requirements.ts';
import { ScenarioError, } from './errors.ts';
import type {
  ScenarioKey,
} from './scenario-keys.ts';
import {
  ABSENT,
  optionalNonNegativeInteger,
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './scenario-fields.ts';
import {
  declaredSessionLineFieldsOf,
  type ScenarioDefectLine,
} from './scenario-defect-lines.ts';
import {
  isRecordedShellName,
  RECORDED_SHELL_NAMES,
  type RecordedShellName,
} from './recorded-shell.ts';
import {
  NO_SAMPLE_FILES,
  validateSampleFiles,
} from './scenario-sample-files.ts';
import type { ShellTexts, } from './scenario-shell-texts.ts';
import {
  validateStep,
} from './scenario-step.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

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
 Waits until the recorded terminal emits expected text. `inShell` holds the
 text for a shell that prints something else.

 @example
 ```ts
 const step: WaitForStep = { kind: 'waitFor', text: 'Demo help text' };
 ```
 */
export type WaitForStep = {
  readonly kind: 'waitFor';
  readonly text: string;
  readonly inShell?: ShellTexts;
  readonly label?: string;
  readonly timeoutMs?: number;
  readonly readingPauseMs?: number;
};

/**
 Waits until the shell shows its prompt after the last Enter.

 @example
 ```ts
 const step: WaitForPromptStep = { kind: 'waitForPrompt' };
 ```
 */
export type WaitForPromptStep = {
  readonly kind: 'waitForPrompt';
  readonly label?: string;
  readonly timeoutMs?: number;
  readonly readingPauseMs?: number;
};

/**
 Types text into the recorded terminal, optionally pressing Enter after it.
 `inShell` holds the text for a shell whose command reads differently.

 @example
 ```ts
 const step: TypeStep = {
   kind: 'type',
   text: 'echo $?',
   inShell: { fish: 'echo $status', pwsh: 'echo $LASTEXITCODE' },
 };
 ```
 */
export type TypeStep = {
  readonly kind: 'type';
  readonly text: string;
  readonly inShell?: ShellTexts;
  readonly enter?: boolean;
  readonly label?: string;
  readonly characterIntervalMs?: number;
  readonly enterPauseMs?: number;
};

/**
 A sample file a scenario places in the invented home folder before the
 recording starts.

 `content` carries text inside the scenario; `from` names a text file beside
 the scenario module. A path must stay inside the invented home folder.
 `modifiedAt` is an ISO 8601 date time for the file and its parent folder.
 */
export type ScenarioSampleFile = {
  readonly path: string;
  readonly content?: string;
  readonly from?: string;
  readonly modifiedAt?: string;
};

/**
 Changes a sample file from outside the recorded terminal while a program
 runs, printing a caption line so the viewer can follow the outside action.
 */
export type WriteFileStep = {
  readonly kind: 'writeFile';
  readonly path: string;
  readonly content: string;
  readonly caption?: string;
  readonly label?: string;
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
    | WaitForPromptStep
    | TypeStep
    | KeyStep
    | WriteFileStep
    | WaitForExitStep;

/**
 A committed terminal recording scenario.
 */
export type Scenario = {
  readonly name: string;
  readonly title: string;
  readonly shell?: RecordedShellName;
  readonly columns?: number;
  readonly rows?: number;
  readonly characterIntervalMs?: number;
  readonly enterPauseMs?: number;
  readonly readingPauseMs?: number;
  readonly endPauseMs?: number;
  readonly sampleFiles?: readonly ScenarioSampleFile[];
  readonly container?: ContainerRequirements;
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
  readonly steps: readonly ScenarioStep[];
};

/**
 Checks a scenario's raw shell choice and returns its shell name or absence.

 @param value - raw `shell` field value from a scenario object

 @returns checked shell name, or {@link ABSENT} when the field is absent

 @throws ScenarioError when the value names no supported shell

 @example
 ```ts
 const shell = checkedShellChoice(optionalString({ record, field: 'shell', where: 'scenario' }));
 ```
 */
function checkedShellChoice(
  value: string | typeof ABSENT,
): RecordedShellName | typeof ABSENT {
  if (value === ABSENT)
    return ABSENT;
  if (!isRecordedShellName(value,)) {
    throw new ScenarioError(
      `scenario: "shell" must be one of ${RECORDED_SHELL_NAMES.join(', ',)}`,
    );
  }
  return value;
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
   Raw shell choice, absent when the scenario is recorded in every shell.
   */
  const shellField = optionalString({
    record: value,
    field: 'shell',
    where: 'scenario',
  },);
  /**
   Checked shell choice, or the absence sentinel for every shell.
   */
  const shell = checkedShellChoice(shellField,);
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
   Checked sample files in declaration order, or absence sentinel.
   */
  const sampleFiles = validateSampleFiles(value.sampleFiles,);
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
    ...shell === ABSENT ? {} : { shell, },
    ...columns === ABSENT ? {} : { columns, },
    ...rows === ABSENT ? {} : { rows, },
    ...characterIntervalMs === ABSENT ? {} : { characterIntervalMs, },
    ...enterPauseMs === ABSENT ? {} : { enterPauseMs, },
    ...readingPauseMs === ABSENT ? {} : { readingPauseMs, },
    ...endPauseMs === ABSENT ? {} : { endPauseMs, },
    ...sampleFiles === NO_SAMPLE_FILES ? {} : { sampleFiles, },
    ...containerFieldOf(value.container,),
    ...declaredSessionLineFieldsOf({
      unorderedLines: value.unorderedLines,
      knownDefectLines: value.knownDefectLines,
    },),
    steps,
  };
}
