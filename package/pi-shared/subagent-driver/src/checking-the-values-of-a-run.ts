/**
 The one check of the values one Pi run is started with: every command that starts a run hands its values here, so a setting is
 accepted or refused with the same words wherever it is met.

 The checks cover task time limit and its exception, processor share and its minimum, sizes, task counts, run numbers, turn caps,
 idle windows, retry bounds, deadlines, run names, branch and base names, provider and model names, folders, and resumed run
 folders. A command keeps only what it alone decides; the default table and the option list stay in `run-settings-of-one-run.ts`.

 @module
 */

import {
  isAbsolute,
} from 'node:path';
import {
  absoluteFolderProblemIn,
} from './absolute-folder-of-a-run.ts';
import {
  MILLISECONDS_PER_SECOND,
} from './driver-constants.ts';
import {
  cpuPercentIsTooSmall,
  cpuPercentTooSmallOf,
} from './minimum-cpu-percent-of-a-run.ts';
import {
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
} from './run-settings-of-one-run.ts';
import {
  runFolderOfAnOptionValue,
} from './run-folder-of-an-option-value.ts';
import {
  ABSENT,
  DEFAULT_OPTION_NAMES,
  type CheckedRunSettings,
  type MutableChecked,
  type NumberRead,
  type NumberSettingKey,
  type NumberTextRead,
  type RequiredChecked,
  type RunSettingKey,
  type RunSettingsCheckRequest,
  type TextRead,
  type TextSettingKey,
} from './run-settings-to-check.ts';
import {
  aboveTheTaskTimeLimitRefusalOf,
  isAboveTheTaskTimeLimit,
} from './the-time-limit-of-one-task.ts';

/**
 Checks every value a start command hands in and returns them normalized.

 @param request - the values, the command's error and the differences it makes on purpose

 @returns the checked values, with the required ones present

 @throws the error the caller builds, on the first value it refuses

 @example
 ```ts
 const checked = checkRunSettings({ values: { name: 'a', branch: 'feat/a', wallSeconds: '3600', }, required: ['name', 'branch', 'wallSeconds'], errorOf: Error, },);
 ```
 */
export function checkRunSettings<const Required extends readonly RunSettingKey[]>(
  request: RunSettingsCheckRequest<Required> & { readonly required: Required },
): CheckedRunSettings & RequiredChecked<Required>;
export function checkRunSettings(
  request: RunSettingsCheckRequest,
): CheckedRunSettings;
/**
 Checks every value a start command hands in and returns them normalized.

 @param values - the values to check

 @param errorOf - builds the error the calling command answers a refused value with

 @param usage - the calling command's usage line, appended to a refusal when present

 @param required - the settings the command requires

 @param optionNames - option names a command spells differently, keyed by setting

 @param wallRule - the wall clock's rule: seconds, a positive number, or only the task time limit

 @param taskLimit - how the task time limit is checked and named

 @param wholeNumbers - settings this command requires to be whole numbers

 @returns the checked values, with the required ones present

 @throws the error the caller builds, on the first value it refuses

 @example
 ```ts
 const checked = checkRunSettings({ values: { name: 'a', branch: 'feat/a', wallSeconds: '3600', }, required: ['name', 'branch', 'wallSeconds'], errorOf: Error, },);
 ```
 */
export function checkRunSettings({
  values,
  errorOf,
  usage,
  required,
  optionNames = {},
  wallRule = 'seconds',
  taskLimit = {},
  wholeNumbers,
}: RunSettingsCheckRequest,): CheckedRunSettings {
  /**
   The checked values filled in so far.
   */
  const checked: MutableChecked = {};

  /**
   Reads one setting's option name, or the default spelling for its shared option.

   @param key - the setting's key in this table

   @returns the option name, without its leading dashes

   @example
   ```ts
   const option = nameOf('wallSeconds');
   ```
   */
  function nameOf(key: RunSettingKey,): string {
    return optionNames[key] ?? DEFAULT_OPTION_NAMES[key];
  }

  /**
   Throws the command's refusal with its usage line.

   @param message - the refusal sentence

   @throws the error the calling command builds

   @example
   ```ts
   fail('--name is required.');
   ```
   */
  function fail(message: string,): never {
    throw errorOf((usage === undefined) ? message : `${message}\nUsage: ${usage}`,);
  }

  /**
   Requires a missing setting when the command requires it.

   @param key - the setting's key

   @example
   ```ts
   requireWhenMissing('name');
   ```
   */
  function requireWhenMissing(key: RunSettingKey,): void {
    if (required?.includes(key,) === true) {
      fail(`--${nameOf(key,)} is required.`,);
    }
  }

  /**
   Reads a text setting, checked that it is there and not empty.

   @param key - the setting's key

   @returns the text, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const name = readText('name');
   ```
   */
  function readText(key: TextSettingKey,): TextRead {
    /**
     The raw value the caller handed in.
     */
    const value = values[key];
    if (value === undefined) {
      requireWhenMissing(key,);
      return ABSENT;
    }
    if (((typeof value) !== 'string') || (value === '')) {
      fail(`--${nameOf(key,)} is required.`,);
    }
    checked[key] = value;
    return value;
  }

  /**
   Reads a numeric setting's text and its parsed number.

   @param key - the setting's key

   @returns the text as written and its number, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const read = readNumberText('wallSeconds');
   ```
   */
  function readNumberText(key: NumberSettingKey,): NumberTextRead | typeof ABSENT {
    /**
     The raw value the caller handed in.
     */
    const value = values[key];
    if (value === undefined) {
      requireWhenMissing(key,);
      return ABSENT;
    }
    if ((typeof value) === 'string') {
      if (value === '') {
        fail(`--${nameOf(key,)} is required.`,);
      }
      return {
        text: value,
        parsed: Number(value,),
      };
    }
    if ((typeof value) === 'number') {
      return {
        text: String(value,),
        parsed: value,
      };
    }
    return fail(`--${nameOf(key,)} is required.`,);
  }

  /**
   Reads a positive count or percentage, whole when the command says so.

   @param key - the setting's key

   @returns the number, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const tasks = readPositiveNumber('taskCount');
   ```
   */
  function readPositiveNumber(key: NumberSettingKey,): NumberRead {
    /**
     The setting's text as written and its parsed number.
     */
    const read = readNumberText(key,);
    if ((typeof read) !== 'object') {
      return ABSENT;
    }
    /**
     The number as written.
     */
    const {
      text,
      parsed,
    } = read;
    if ((!Number.isFinite(parsed,)) || (parsed <= 0)) {
      fail(`--${nameOf(key,)} must be a number above zero; it was "${text}".`,);
    }
    if ((wholeNumbers?.includes(key,) === true) && (!Number.isInteger(parsed,))) {
      fail(`--${nameOf(key,)} must be a whole number above zero; it was "${String(parsed,)}".`,);
    }
    checked[key] = parsed;
    return parsed;
  }

  /**
   Reads a positive duration in seconds, whose milliseconds and deadline stay finite when that rule applies.

   @param key - the setting's key

   @param checkFinite - whether the milliseconds and deadline must stay finite

   @returns the seconds, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const seconds = readSeconds({ key: 'wallSeconds', checkFinite: true });
   ```
   */
  function readSeconds({
    key,
    checkFinite,
  }: {
    readonly key: NumberSettingKey;
    readonly checkFinite: boolean;
  },): NumberRead {
    /**
     The setting's text as written and its parsed number.
     */
    const read = readNumberText(key,);
    if ((typeof read) !== 'object') {
      return ABSENT;
    }
    /**
     The number as written.
     */
    const {
      text,
      parsed,
    } = read;
    if ((!Number.isFinite(parsed,)) || (parsed <= 0)) {
      fail(`--${nameOf(key,)} must be a number above zero; it was "${text}".`,);
    }
    if (checkFinite) {
      /**
       The duration in milliseconds a deadline is computed from.
       */
      const milliseconds = parsed * MILLISECONDS_PER_SECOND;
      if ((!Number.isFinite(milliseconds,)) || (!Number.isFinite(Date.now() + milliseconds,))) {
        fail(`--${nameOf(key,)} must be a number of seconds whose milliseconds stay finite; it was "${String(parsed,)}".`,);
      }
    }
    checked[key] = parsed;
    return parsed;
  }

  /**
   Reads the idle window, which may be zero.

   @param key - the setting's key

   @returns the seconds, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const idle = readIdleSeconds('idleSeconds');
   ```
   */
  function readIdleSeconds(key: NumberSettingKey,): NumberRead {
    /**
     The setting's text as written and its parsed number.
     */
    const read = readNumberText(key,);
    if ((typeof read) !== 'object') {
      return ABSENT;
    }
    /**
     The number as written.
     */
    const {
      text,
      parsed,
    } = read;
    if ((((typeof values[key]) === 'string') && (text.trim() === '')) || Number.isNaN(parsed,)) {
      fail(`--${nameOf(key,)} must be a number of seconds; it was "${text}".`,);
    }
    if (parsed < 0) {
      fail(`--${nameOf(key,)} must be zero or more seconds; it was "${text}".`,);
    }
    if (!Number.isFinite(parsed * MILLISECONDS_PER_SECOND,)) {
      fail(`--${nameOf(key,)} must be a number of seconds whose milliseconds stay finite; it was "${text}".`,);
    }
    checked[key] = parsed;
    return parsed;
  }

  /**
   Reads the retry bound, which is zero or more attempts.

   @param key - the setting's key

   @returns the attempts, or {@link ABSENT} when the caller left it out

   @example
   ```ts
   const retryCap = readRetryCap('retryCap');
   ```
   */
  function readRetryCap(key: NumberSettingKey,): NumberRead {
    /**
     The setting's text as written and its parsed number.
     */
    const read = readNumberText(key,);
    if ((typeof read) !== 'object') {
      return ABSENT;
    }
    /**
     The number as written.
     */
    const {
      text,
      parsed,
    } = read;
    if ((!Number.isSafeInteger(parsed,)) || (parsed < 0)) {
      fail(`--${nameOf(key,)} must be a whole number of attempts, zero or more; it was "${text}".`,);
    }
    checked[key] = parsed;
    return parsed;
  }

  //region Text settings: names, folders and the resume folder

  for (const key of required ?? []) {
    if ((values[key] === undefined) || (values[key] === '')) {
      fail(`--${nameOf(key,)} is required.`,);
    }
  }
  readText('name',);
  readText('branch',);
  readText('base',);
  readText('promptFile',);
  readText('briefFile',);
  readText('stateFolder',);
  readText('batchFile',);
  readText('memory',);
  readText('session',);
  readText('provider',);
  readText('model',);
  readText('runFolder',);
  readText('workingFolder',);
  /**
   The runs folder the caller named, or {@link ABSENT}.
   */
  const runsFolder = readText('runsFolder',);
  /**
   The checkout folder the caller named, or {@link ABSENT}.
   */
  const checkoutFolder = readText('checkoutFolder',);
  /**
   The scratch folder the caller named, or {@link ABSENT}.
   */
  const scratchFolder = readText('scratchFolder',);
  if ((typeof runsFolder) === 'string') {
    /**
     What stops the runs folder from being named in a unit's path properties.
     */
    const problem = absoluteFolderProblemIn({
      folder: runsFolder,
      what: 'runs folder',
    },);
    if (problem.problem !== undefined) {
      fail(problem.problem,);
    }
  }
  if ((typeof checkoutFolder) === 'string') {
    /**
     What stops the checkout folder from being named in a unit's path properties.
     */
    const problem = absoluteFolderProblemIn({
      folder: checkoutFolder,
      what: 'checkout folder',
    },);
    if (problem.problem !== undefined) {
      fail(problem.problem,);
    }
  }
  if (((typeof scratchFolder) === 'string') && (!isAbsolute(scratchFolder,))) {
    fail(`--${nameOf('scratchFolder',)} must be an absolute path, because the run writes there whatever folder it starts in; it was "${scratchFolder}".`,);
  }
  if (values.sessionOf !== undefined) {
    /**
     The resumed run folder's value as the caller wrote it.
     */
    const {
      sessionOf,
    } = values;
    if ((typeof sessionOf) !== 'string') {
      fail(`--${nameOf('sessionOf',)} is required.`,);
    }
    if ((typeof runsFolder) !== 'string') {
      fail(`--${nameOf('runsFolder',)} is required.`,);
    }
    checked.sessionOf = runFolderOfAnOptionValue({
      value: sessionOf,
      option: `--${nameOf('sessionOf',)}=`,
      runsFolder,
      ...((checked.name !== undefined) ? { runName: checked.name, } : {}),
      errorOf,
    },);
  }

  //endregion

  //region Counts, percentages and seconds

  /**
   The processor share the caller named, or {@link ABSENT}.
   */
  const {
    cpuPercent,
  } = {
    cpuPercent: readPositiveNumber('cpuPercent',),
  };
  if (((typeof cpuPercent) === 'number') && cpuPercentIsTooSmall({ value: cpuPercent, },)) {
    fail(cpuPercentTooSmallOf({ value: cpuPercent, },),);
  }
  readPositiveNumber('taskCount',);
  /**
   The wall clock in seconds, or {@link ABSENT}.
   */
  const wallValue = (wallRule === 'limit-only')
    ? ((values.wallSeconds === undefined)
      ? ABSENT
      : readSeconds({
        key: 'wallSeconds',
        checkFinite: true,
      },))
    : readSeconds({
      key: 'wallSeconds',
      checkFinite: wallRule === 'seconds',
    },);
  if ((typeof wallValue) === 'number') {
    /**
     Whether the task time limit is enforced.
     */
    const enforce = taskLimit.enforce ?? true;
    /**
     Whether the run asks for longer than its task allows and has no exception.
     */
    const aboveLimit = enforce && isAboveTheTaskTimeLimit(wallValue,);
    if (aboveLimit && (values.noEnforceTaskTimeLimit !== true)) {
      /**
       The option's name without its leading dashes.
       */
      const option = nameOf('wallSeconds',);
      fail(aboveTheTaskTimeLimitRefusalOf({
        wallSeconds: wallValue,
        limit: (taskLimit.limitOf?.(
          wallValue,
          option,
        ))
          ?? `--${option}=${String(wallValue,)}`,
        exception: taskLimit.exception ?? TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
      },),);
    }
    if (wallRule !== 'limit-only') {
      checked.wallSeconds = wallValue;
    }
  }
  readPositiveNumber('runNumber',);
  readPositiveNumber('turnCap',);
  readIdleSeconds('idleSeconds',);
  readSeconds({
    key: 'lastStretchSeconds',
    checkFinite: true,
  },);
  readSeconds({
    key: 'reportReserveSeconds',
    checkFinite: true,
  },);
  readRetryCap('retryCap',);
  for (const key of [
    'retryBaseSeconds',
    'startPauseSeconds',
    'deadlineSeconds',
    'periodSeconds',
  ] as const) {
    readSeconds({
      key,
      checkFinite: true,
    },);
  }

  //endregion

  return checked;
}
