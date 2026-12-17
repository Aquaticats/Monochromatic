/**
 Types of the task entries and usage specs mise prints.

 @module
 */

/**
 One task entry exactly as `mise tasks ls --json` prints it.
 */
export type ListedMiseTask = {
  readonly name: string;
  readonly aliases: readonly string[];
  readonly description: string;
  readonly source: string;
  readonly depends: readonly string[];
  readonly depends_post: readonly string[];
  readonly wait_for: readonly string[];
  readonly env: readonly string[];
  readonly dir: string;
  readonly hide: boolean;
  readonly shell?: string;
  readonly usage: string;
  readonly run: readonly ListedRunStep[];
  readonly rawFields: readonly string[];
};

/**
 One run step as mise's JSON spells it.
 */
export type ListedRunStep = string | {
  readonly tasks: readonly string[];
};

/**
 What `mise tasks info --json` adds to and omits from one `ls` entry.
 */
export type MiseInfoDifference = {
  readonly task: string;
  readonly added: readonly string[];
  readonly removed: readonly string[];
  readonly usageSpecPresent: boolean;
};

/**
 One parsed usage argument from `usage_spec.cmd.args`.
 */
export type UsageArgument = {
  readonly name: string;
  readonly usage: string;
  readonly help: string;
  readonly required: boolean;
  readonly variable: boolean;
};

/**
 One parsed usage flag from `usage_spec.cmd.flags`.
 */
export type UsageFlag = {
  readonly name: string;
  readonly usage: string;
  readonly help: string;
  readonly short: readonly string[];
  readonly long: readonly string[];
};

/**
 What `mise tasks info` parsed out of one usage string.
 */
export type UsageSpecSummary = {
  readonly usage: string;
  readonly args: readonly UsageArgument[];
  readonly flags: readonly UsageFlag[];
  readonly subcommands: readonly string[];
};

/**
 The listing from both mise commands and what `info` adds.
 */
export type MiseReading = {
  readonly visible: readonly ListedMiseTask[];
  readonly hidden: readonly ListedMiseTask[];
  readonly infoChecked: readonly MiseInfoDifference[];
  readonly usageSpecs: ReadonlyMap<string, UsageSpecSummary>;
  readonly infoError?: string;
};
