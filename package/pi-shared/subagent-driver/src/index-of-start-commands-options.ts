/**
 The library surface of the start commands' option lists and parsers: the shared option list, each command's own list, and the
 parsers that read them. Kept in a file of its own so the starting-run export list stays within the line budget.

 @module
 */

export {
  COUNTS_ONLY_OPTION,
  MODEL_OPTION,
  NAME_OPTION,
  POOL_GATE_ONLY_OPTION_SPECS,
  POOL_GATE_OPTION_SPECS,
  POOL_GATE_USAGE,
  PROVIDER_OPTION,
  type PoolGateOptions,
  PoolGateOptionsError,
  RUNS_FOLDER_OPTION,
  SESSION_OF_OPTION,
  WALL_OPTION,
  parsePoolGateOptions,
} from './parse-pool-gate-options.ts';
export {
  RETRY_START_OWN_OPTION_SPECS,
  RETRY_START_OPTION_SPECS,
  RETRY_START_USAGE,
  type RetryStartOptions,
  RetryStartOptionsError,
  parseRetryStartOptions,
} from './parse-retry-start-options.ts';
export {
  NO_WORKTREE_BRANCH,
  type WorktreeLauncherOptions,
  WORKTREE_LAUNCHER_OPTION_SPECS,
  WORKTREE_LAUNCHER_USAGE,
  WorktreeLauncherOptionsError,
  parseWorktreeLauncherOptions,
  worktreeFolderOf,
  writtenWordsIn,
} from './parse-worktree-launcher-options.ts';
export {
  DRIVER_OPTION_NAMES,
  LAUNCHER_OPTION_NAMES,
  type OptionWordKey,
  type OptionWordValues,
  RUN_DEFAULTS,
  SHARED_START_OPTION_SPECS,
  optionSpecsWithOptionsInsertedAfter,
  optionWordsOf,
  retryStartWordsOf,
  turnCapSizedAbove,
} from './run-settings-of-one-run.ts';
export {
  type CheckedRunSettings,
  type RunOptionNames,
  type RunSettingKey,
  type RunSettingsToCheck,
  type TaskLimitCheck,
} from './run-settings-to-check.ts';
export { checkRunSettings, } from './checking-the-values-of-a-run.ts';
