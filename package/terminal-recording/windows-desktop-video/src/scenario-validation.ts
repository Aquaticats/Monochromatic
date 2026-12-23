/**
 Scenario parsing and validation.
 */

import {
  ScenarioError,
} from './errors.ts';
import {
  isNamedKey,
  NAMED_KEYS,
} from './keys.ts';
import type {
  Scenario,
  ScenarioPushFile,
  ScenarioStep,
} from './scenario.ts';

/**
 Sentinel for an optional field that is absent.
 */
const ABSENT: unique symbol = Symbol('scenario field was absent',);

/**
 One unknown object read from a scenario file.
 */
type UnknownRecord = Readonly<Record<string, unknown>>;

/**
 Whether a value is a plain object record.

 @param value - unknown value to check

 @returns whether the value is a non-null object that is not an array


 @example
 ```ts
 isRecord({});
 ```
  */
export function isRecord(value: unknown,): value is UnknownRecord {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Checks a required non-empty string field.

 @param field - field name

 @param record - object holding the field

 @param where - description used in the error

 @returns checked string

 @throws ScenarioError when the field is not a non-empty string
 */
function requiredString({
  field,
  record,
  where,
}: {
  readonly field: string;
  readonly record: UnknownRecord;
  readonly where: string;
},): string {
  /**
   Raw field value before validation.
   */
  const value = record[field];
  if ((typeof value) !== 'string') {
    throw new ScenarioError(`${where}: "${field}" must be a string`,);
  }
  if (value.trim()
    .length
    === 0) {
    throw new ScenarioError(`${where}: "${field}" must not be empty`,);
  }
  return value;
}

/**
 Checks an optional whole-number field with a lower bound.

 @param field - field name

 @param minimum - smallest allowed value

 @param record - object holding the field

 @param where - description used in the error

 @returns checked number, or {@link ABSENT}

 @throws ScenarioError when the field is not a whole number in range
 */
function optionalWholeNumber({
  field,
  minimum,
  record,
  where,
}: {
  readonly field: string;
  readonly minimum: number;
  readonly record: UnknownRecord;
  readonly where: string;
},): number | typeof ABSENT {
  /**
   Raw field value before validation.
   */
  const value = record[field];
  if (value === undefined)
    return ABSENT;
  if ((typeof value) !== 'number') {
    throw new ScenarioError(`${where}: "${field}" must be a number`,);
  }
  if ((!Number.isSafeInteger(value,)) || (value < minimum)) {
    throw new ScenarioError(
      `${where}: "${field}" must be a whole number of at least ${String(minimum,)}`,
    );
  }
  return value;
}

/**
 Checks one push-file declaration.

 @param value - raw declaration

 @param where - description used in the error

 @returns checked declaration

 @throws ScenarioError when the declaration is malformed
 */
function parsePushFile({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): ScenarioPushFile {
  if (!isRecord(value,)) {
    throw new ScenarioError(`${where}: must be an object`,);
  }
  return {
    guestPath: requiredString({
      field: 'guestPath',
      record: value,
      where,
    },),
    hostPath: requiredString({
      field: 'hostPath',
      record: value,
      where,
    },),
  };
}

/**
 Checks one step object.

 @param index - zero-based step position

 @param value - raw step

 @returns checked step

 @throws ScenarioError when the step is malformed
 */
function parseStep({
  index,
  value,
}: {
  readonly index: number;
  readonly value: unknown;
},): ScenarioStep {
  /**
   Description of the step used in errors.
   */
  const where = `step ${String(index + 1,)}`;
  if (!isRecord(value,)) {
    throw new ScenarioError(`${where}: must be an object`,);
  }
  /**
   Step kind whose fields are checked.
   */
  const { kind, } = value;
  if ((typeof kind) !== 'string') {
    throw new ScenarioError(`${where}: "kind" must be a string`,);
  }
  if (kind === 'type') {
    /**
     Text the type step sends.
     */
    const {text} = value;
    if ((typeof text) !== 'string') {
      throw new ScenarioError(`${where}: "text" must be a string`,);
    }
    /**
     Whether the type step presses Enter.
     */
    const { enter, } = value;
    if ((enter !== undefined) && ((typeof enter) !== 'boolean')) {
      throw new ScenarioError(`${where}: "enter" must be a boolean`,);
    }
    return {
      kind,
      text,
      ...enter === undefined ? {} : { enter, },
    };
  }
  if (kind === 'key') {
    /**
     Named key the step presses.
     */
    const { key, } = value;
    if (!isNamedKey(key,)) {
      throw new ScenarioError(
        `${where}: "key" must be one of ${Object.keys(NAMED_KEYS,)
          .join(', ',)}`,
      );
    }
    /**
     Optional repeat count.
     */
    const repeat = optionalWholeNumber({
      field: 'repeat',
      minimum: 1,
      record: value,
      where,
    },);
    return {
      kind,
      key,
      ...repeat === ABSENT ? {} : { repeat, },
    };
  }
  if (kind === 'wait') {
    /**
     Milliseconds the wait step delays.
     */
    const {ms} = value;
    if ((typeof ms) !== 'number') {
      throw new ScenarioError(`${where}: "ms" must be a number`,);
    }
    if ((!Number.isSafeInteger(ms,)) || (ms < 0)) {
      throw new ScenarioError(`${where}: "ms" must be a non-negative whole number`,);
    }
    return {
      kind,
      ms,
    };
  }
  if (kind === 'waitUntilCommand') {
    /**
     Guest command the step polls.
     */
    const command = requiredString({
      field: 'command',
      record: value,
      where,
    },);
    /**
     Optional expected substring of the command's standard output.
     */
    const { contains, } = value;
    if ((contains !== undefined) && ((typeof contains) !== 'string')) {
      throw new ScenarioError(`${where}: "contains" must be a string`,);
    }
    /**
     Optional wait deadline.
     */
    const timeoutMs = optionalWholeNumber({
      field: 'timeoutMs',
      minimum: 1,
      record: value,
      where,
    },);
    return {
      kind,
      command,
      ...contains === undefined ? {} : { contains, },
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
    };
  }
  if (kind === 'waitUntilScreenStable') {
    /**
     Optional time the screen must stay unchanged.
     */
    const stableMs = optionalWholeNumber({
      field: 'stableMs',
      minimum: 1,
      record: value,
      where,
    },);
    /**
     Optional wait deadline.
     */
    const timeoutMs = optionalWholeNumber({
      field: 'timeoutMs',
      minimum: 1,
      record: value,
      where,
    },);
    return {
      kind,
      ...stableMs === ABSENT ? {} : { stableMs, },
      ...timeoutMs === ABSENT ? {} : { timeoutMs, },
    };
  }
  throw new ScenarioError(
    `${where}: unknown kind "${kind}"; expected type, key, wait, waitUntilCommand or waitUntilScreenStable`,
  );
}

/**
 Validates one scenario object and returns a normalized copy.

 @param value - value exported by a scenario module

 @returns checked scenario

 @throws ScenarioError when the scenario is malformed or lists no sentence


 @example
 ```ts
 const scenario = validateScenario({ name: 'demo' });
 ```
  */
export function validateScenario(value: unknown,): Scenario {
  if (!isRecord(value,)) {
    throw new ScenarioError('scenario must export an object as its default export',);
  }
  /**
   Scenario name.
   */
  const name = requiredString({
    field: 'name',
    record: value,
    where: 'scenario',
  },);
  /**
   Repository-relative or absolute source folder.
   */
  const sourceFolder = requiredString({
    field: 'sourceFolder',
    record: value,
    where: 'scenario',
  },);
  /**
   Raw sentence list before validation.
   */
  const rawSentences = value.sentences;
  if (!Array.isArray(rawSentences,)) {
    throw new ScenarioError('scenario: "sentences" must be an array',);
  }
  if (rawSentences.length === 0) {
    throw new ScenarioError('scenario: "sentences" must list at least one sentence',);
  }
  /**
   Checked sentences that must stand in the source folder.
   */
  const sentences = rawSentences.map(function sentence(
    item,
    index,
  ): string {
    if (((typeof item) !== 'string') || (item.trim()
      .length
      === 0)) {
      throw new ScenarioError(
        `scenario: sentence ${String(index + 1,)} must be a non-empty string`,
      );
    }
    return item;
  },);
  /**
   Optional typing interval.
   */
  const typeIntervalMs = optionalWholeNumber({
    field: 'typeIntervalMs',
    minimum: 0,
    record: value,
    where: 'scenario',
  },);
  /**
   Raw push-file list before validation.
   */
  const rawPushFiles = value.pushFiles;
  if ((rawPushFiles !== undefined) && (!Array.isArray(rawPushFiles,))) {
    throw new ScenarioError('scenario: "pushFiles" must be an array',);
  }
  /**
   Checked push-file declarations.
   */
  const pushFiles = rawPushFiles?.map(function pushFile(
    item,
    index,
  ): ScenarioPushFile {
    return parsePushFile({
      value: item,
      where: `scenario pushFiles ${String(index + 1,)}`,
    },);
  },);
  /**
   Raw preparation command list before validation.
   */
  const rawCommands = value.commands;
  if ((rawCommands !== undefined) && (!Array.isArray(rawCommands,))) {
    throw new ScenarioError('scenario: "commands" must be an array',);
  }
  /**
   Checked preparation commands.
   */
  const commands = rawCommands?.map(function command(
    item,
    index,
  ): string {
    if ((typeof item) !== 'string') {
      throw new ScenarioError(
        `scenario: command ${String(index + 1,)} must be a string`,
      );
    }
    return item;
  },);
  /**
   Raw step list before validation.
   */
  const rawSteps = value.steps;
  if (!Array.isArray(rawSteps,)) {
    throw new ScenarioError('scenario: "steps" must be an array',);
  }
  if (rawSteps.length === 0) {
    throw new ScenarioError('scenario: "steps" must hold at least one step',);
  }
  /**
   Checked scenario steps.
   */
  const steps = rawSteps.map(function step(
    item,
    index,
  ): ScenarioStep {
    return parseStep({
      index,
      value: item,
    },);
  },);
  return {
    name,
    sentences,
    sourceFolder,
    ...typeIntervalMs === ABSENT ? {} : { typeIntervalMs, },
    ...pushFiles === undefined ? {} : { pushFiles, },
    ...commands === undefined ? {} : { commands, },
    steps,
  };
}
