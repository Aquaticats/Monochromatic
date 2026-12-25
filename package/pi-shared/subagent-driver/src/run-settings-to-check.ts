/**
 The settings and shapes one start command hands to the one check of a run's values, and the option names they are written as.

 @module
 */

/**
 Every setting a start command hands to the one check.
 */
export type RunSettingKey =
  | 'name'
    | 'branch'
    | 'base'
    | 'promptFile'
    | 'briefFile'
    | 'stateFolder'
    | 'batchFile'
    | 'cpuPercent'
    | 'memory'
    | 'taskCount'
    | 'wallSeconds'
    | 'runNumber'
    | 'session'
    | 'sessionOf'
    | 'provider'
    | 'model'
    | 'turnCap'
    | 'idleSeconds'
    | 'lastStretchSeconds'
    | 'reportReserveSeconds'
    | 'runsFolder'
    | 'checkoutFolder'
    | 'scratchFolder'
    | 'retryCap'
    | 'retryBaseSeconds'
    | 'startPauseSeconds'
    | 'deadlineSeconds'
    | 'periodSeconds'
    | 'runFolder'
    | 'workingFolder';

/**
 The settings whose normalized value is text.
 */
export type TextSettingKey =
  | 'name'
    | 'branch'
    | 'base'
    | 'promptFile'
    | 'briefFile'
    | 'stateFolder'
    | 'batchFile'
    | 'memory'
    | 'session'
    | 'sessionOf'
    | 'provider'
    | 'model'
    | 'runsFolder'
    | 'checkoutFolder'
    | 'scratchFolder'
    | 'runFolder'
    | 'workingFolder';

/**
 The settings whose normalized value is a number.
 */
export type NumberSettingKey = Exclude<RunSettingKey, TextSettingKey>;

/**
 The normalized type of one setting.
 */
export type SettingValue<K extends RunSettingKey> = K extends TextSettingKey ? string : number;

/**
 A numeric setting's text as written and its parsed number.
 */
export type NumberTextRead = {
  readonly text: string;
  readonly parsed: number;
};

/**
 The values one command hands to the check, before any of them is checked.
 */
export type RunSettingsToCheck = {
  readonly name?: unknown;
  readonly branch?: unknown;
  readonly base?: unknown;
  readonly promptFile?: unknown;
  readonly briefFile?: unknown;
  readonly stateFolder?: unknown;
  readonly batchFile?: unknown;
  readonly cpuPercent?: unknown;
  readonly memory?: unknown;
  readonly taskCount?: unknown;
  readonly wallSeconds?: unknown;
  readonly runNumber?: unknown;
  readonly session?: unknown;
  readonly sessionOf?: unknown;
  readonly provider?: unknown;
  readonly model?: unknown;
  readonly turnCap?: unknown;
  readonly idleSeconds?: unknown;
  readonly lastStretchSeconds?: unknown;
  readonly reportReserveSeconds?: unknown;
  readonly runsFolder?: unknown;
  readonly checkoutFolder?: unknown;
  readonly scratchFolder?: unknown;
  readonly retryCap?: unknown;
  readonly retryBaseSeconds?: unknown;
  readonly startPauseSeconds?: unknown;
  readonly deadlineSeconds?: unknown;
  readonly periodSeconds?: unknown;
  readonly runFolder?: unknown;
  readonly workingFolder?: unknown;
  readonly noEnforceTaskTimeLimit?: unknown;
};

/**
 The checked values, with every setting the caller handed in normalized and the others left absent.
 */
export type CheckedRunSettings = {
  readonly name?: string;
  readonly branch?: string;
  readonly base?: string;
  readonly promptFile?: string;
  readonly briefFile?: string;
  readonly stateFolder?: string;
  readonly batchFile?: string;
  readonly cpuPercent?: number;
  readonly memory?: string;
  readonly taskCount?: number;
  readonly wallSeconds?: number;
  readonly runNumber?: number;
  readonly session?: string;
  readonly sessionOf?: string;
  readonly provider?: string;
  readonly model?: string;
  readonly turnCap?: number;
  readonly idleSeconds?: number;
  readonly lastStretchSeconds?: number;
  readonly reportReserveSeconds?: number;
  readonly runsFolder?: string;
  readonly checkoutFolder?: string;
  readonly scratchFolder?: string;
  readonly retryCap?: number;
  readonly retryBaseSeconds?: number;
  readonly startPauseSeconds?: number;
  readonly deadlineSeconds?: number;
  readonly periodSeconds?: number;
  readonly runFolder?: string;
  readonly workingFolder?: string;
};

/**
 The same checked values while the one check fills them in.
 */
export type MutableChecked = {
  name?: string;
  branch?: string;
  base?: string;
  promptFile?: string;
  briefFile?: string;
  stateFolder?: string;
  batchFile?: string;
  cpuPercent?: number;
  memory?: string;
  taskCount?: number;
  wallSeconds?: number;
  runNumber?: number;
  session?: string;
  sessionOf?: string;
  provider?: string;
  model?: string;
  turnCap?: number;
  idleSeconds?: number;
  lastStretchSeconds?: number;
  reportReserveSeconds?: number;
  runsFolder?: string;
  checkoutFolder?: string;
  scratchFolder?: string;
  retryCap?: number;
  retryBaseSeconds?: number;
  startPauseSeconds?: number;
  deadlineSeconds?: number;
  periodSeconds?: number;
  runFolder?: string;
  workingFolder?: string;
};

/**
 The checked values a caller asked the check to require.
 */
export type RequiredChecked<Required extends readonly RunSettingKey[]> = {
  readonly [K in Required[number]]: SettingValue<K>;
};

/**
 The option names a command spells differently from the shared option names.
 */
export type RunOptionNames = {
  readonly name?: string;
  readonly branch?: string;
  readonly base?: string;
  readonly promptFile?: string;
  readonly briefFile?: string;
  readonly stateFolder?: string;
  readonly batchFile?: string;
  readonly cpuPercent?: string;
  readonly memory?: string;
  readonly taskCount?: string;
  readonly wallSeconds?: string;
  readonly runNumber?: string;
  readonly session?: string;
  readonly sessionOf?: string;
  readonly provider?: string;
  readonly model?: string;
  readonly turnCap?: string;
  readonly idleSeconds?: string;
  readonly lastStretchSeconds?: string;
  readonly reportReserveSeconds?: string;
  readonly runsFolder?: string;
  readonly checkoutFolder?: string;
  readonly scratchFolder?: string;
  readonly retryCap?: string;
  readonly retryBaseSeconds?: string;
  readonly startPauseSeconds?: string;
  readonly deadlineSeconds?: string;
  readonly periodSeconds?: string;
  readonly runFolder?: string;
  readonly workingFolder?: string;
};

/**
 The words used for the task time limit and its exception.
 */
export type TaskLimitCheck = {
  /**
   Whether the task time limit is checked at all. The writers of a batch list leave it to the reader that starts the run.
   */
  readonly enforce?: boolean;

  /**
   Writes how a caller names the wall clock, such as `--wall=7200` or `"wall": 7200`.
   */
  readonly limitOf?: (
    wallSeconds: number,
    option: string,
  ) => string;

  /**
   Writes what lets this one run last longer than the limit.
   */
  readonly exception?: string;
};

/**
 One call to the check: the values, the calling command's error and usage, and the few differences a command makes on purpose.
 */
export type RunSettingsCheckRequest<Required extends readonly RunSettingKey[] = readonly RunSettingKey[]> = {
  /**
   The values to check.
   */
  readonly values: RunSettingsToCheck;

  /**
   Builds the error the calling command answers a refused value with.
   */
  readonly errorOf: (message: string,) => Error;

  /**
   The calling command's usage line, appended to a refusal when present.
   */
  readonly usage?: string;

  /**
   The settings the command requires.
   */
  readonly required?: Required;

  /**
   Option names a command spells differently, keyed by setting.
   */
  readonly optionNames?: RunOptionNames;

  /**
   The wall clock's rule: seconds with finite milliseconds, a positive number for a writer that starts nothing, or only the task
   time limit for a list reader that leaves the rest of the reading to the gate and the launcher.
   */
  readonly wallRule?: 'seconds' | 'positive-number' | 'limit-only';

  /**
   How the task time limit is checked and named.
   */
  readonly taskLimit?: TaskLimitCheck;

  /**
   Settings this command requires to be a whole number rather than any positive number.
   */
  readonly wholeNumbers?: readonly RunSettingKey[];
};

/**
 The option name each setting has on the commands that share the run options.
 */
export const DEFAULT_OPTION_NAMES: Readonly<Record<RunSettingKey, string>> = {
  name: 'name',
  branch: 'branch',
  base: 'base',
  promptFile: 'prompt',
  briefFile: 'brief',
  stateFolder: 'state-folder',
  batchFile: 'batch-file',
  cpuPercent: 'cpu-percent',
  memory: 'memory',
  taskCount: 'tasks',
  wallSeconds: 'wall',
  runNumber: 'run',
  session: 'session',
  sessionOf: 'session-of',
  provider: 'provider',
  model: 'model',
  turnCap: 'turn-cap',
  idleSeconds: 'idle-seconds',
  lastStretchSeconds: 'last-stretch-seconds',
  reportReserveSeconds: 'report-reserve-seconds',
  runsFolder: 'runs-folder',
  checkoutFolder: 'checkout-folder',
  scratchFolder: 'scratch-folder',
  retryCap: 'retry-cap',
  retryBaseSeconds: 'retry-base-seconds',
  startPauseSeconds: 'start-pause-seconds',
  deadlineSeconds: 'deadline-seconds',
  periodSeconds: 'period-seconds',
  runFolder: 'run-folder',
  workingFolder: 'working-folder',
};

/**
 The one value that stands for a setting the caller did not hand in at all.
 */
export const ABSENT: unique symbol = Symbol('a value the caller did not hand in at all',);

/**
 A text setting that was given, or {@link ABSENT}.
 */
export type TextRead = string | typeof ABSENT;

/**
 A numeric setting that was given, or {@link ABSENT}.
 */
export type NumberRead = number | typeof ABSENT;
