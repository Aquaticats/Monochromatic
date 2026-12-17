/**
 Parses mise's unknown JSON answers into task entries and usage summaries.

 @module
 */

import type {
  ListedMiseTask,
  ListedRunStep,
  UsageArgument,
  UsageFlag,
  UsageSpecSummary,
} from './task-inventory-mise-types.ts';

/**
 Marks a task whose info had no usage spec.
 */
export const NO_USAGE_SPEC: unique symbol = Symbol('task info has no usage spec');

/**
 Marks a JSON list entry that is not a task.
 */
const NO_LISTED_TASK: unique symbol = Symbol('JSON list entry is not a task');

/**
 Whether one unknown JSON value is a non-array object.

 @param value - parsed JSON value

 @returns whether the value can be read as a record

 @example
 ```ts
 isRecord({}); // true
 ```
 */
export function isRecord(value: unknown): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads an array of strings from one record field, answering an empty list otherwise.

 @param record - object holding the field
 
 @param key - field name

 @returns string entries

 @example
 ```ts
 stringsAt({ record: { a: ['x'] }, key: 'a' }); // ['x']
 ```
 */
export function stringsAt({
  record,
  key,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly key: string;
}): readonly string[] {
  /**
   The value value.
   */
  const value = record[key];
  if (!Array.isArray(value,))
    return [];
  return value.filter(function stringOnly(item): item is string {
    return (typeof item) === 'string';
  },);
}

/**
 Reads one mise run step from an unknown JSON value.

 @param value - parsed run entry

 @returns the string step or the task-list object
 */
function runStepOf({ value, }: { readonly value: unknown; },): ListedRunStep {
  if ((typeof value) === 'string')
    return value;
  if (isRecord(value,))
    return { tasks: stringsAt({
      record: value,
      key: 'tasks',
    },), };
  return '';
}

/**
 Reads one listed task from an unknown JSON entry.

 @param value - parsed list entry

 @returns listed task with defaults, or nothing for a malformed entry
 */
function listedTaskOf({ value, }: { readonly value: unknown; },): ListedMiseTask | typeof NO_LISTED_TASK {
  if ((!isRecord(value,)) || ((typeof value.name) !== 'string'))
    return NO_LISTED_TASK;
  /**
   The run raw value.
   */
  const runRaw = value.run;
  /**
   The run value.
   */
  const run = Array.isArray(runRaw,) ? runRaw.map(function step(entry) {
    return runStepOf({ value: entry, },);
  },) : [];
  /**
   The anonymous value.
   */
  const {shell} = value;
  return {
    name: value.name,
    aliases: stringsAt({
      record: value,
      key: 'aliases',
    },),
    description: (typeof value.description) === 'string' ? value.description : '',
    source: (typeof value.source) === 'string' ? value.source : '',
    depends: stringsAt({
      record: value,
      key: 'depends',
    },),
    depends_post: stringsAt({
      record: value,
      key: 'depends_post',
    },),
    wait_for: stringsAt({
      record: value,
      key: 'wait_for',
    },),
    env: stringsAt({
      record: value,
      key: 'env',
    },),
    dir: (typeof value.dir) === 'string' ? value.dir : '',
    hide: value.hide === true,
    ...((typeof shell) === 'string' ? { shell, } : {}),
    usage: (typeof value.usage) === 'string' ? value.usage : '',
    run,
    rawFields: Object.keys(value,),
  };
}

/**
 Turns one parsed `mise tasks ls --json` array into listed tasks.

 @param parsed - parsed JSON value

 @returns listed tasks

 @throws Error when the JSON value is not an array

 @example
 ```ts
 listedTasksOf({ parsed: [] }); // []
 ```
 */
export function listedTasksOf({ parsed, }: { readonly parsed: unknown; },): readonly ListedMiseTask[] {
  if (!Array.isArray(parsed,))
    throw new Error('task-inventory: mise tasks ls --json did not answer an array',);
  /**
   The listed value.
   */
  const listed: ListedMiseTask[] = [];
  for (const entry of parsed) {
    /**
     The task value.
     */
    const task = listedTaskOf({ value: entry, },);
    if (task !== NO_LISTED_TASK)
      listed.push(task,);
  }
  return listed;
}

/**
 Reads one info object's usage spec into a small summary.

 @param info - `mise tasks info --json` object

 @returns summary or {@link NO_USAGE_SPEC}

 @example
 ```ts
 usageSpecOf({ info: {} }); // NO_USAGE_SPEC
 ```
 */
export function usageSpecOf({
  info,
}: {
  readonly info: Readonly<Record<string, unknown>>;
}): UsageSpecSummary | typeof NO_USAGE_SPEC {
  /**
   The spec value.
   */
  const spec = info.usage_spec;
  if (!isRecord(spec,))
    return NO_USAGE_SPEC;
  /**
   The anonymous value.
   */
  const {cmd} = spec;
  /**
   The cmd record value.
   */
  const cmdRecord = isRecord(cmd,) ? cmd : {};
  /**
   The raw args value.
   */
  const rawArgs = Array.isArray(cmdRecord.args,) ? cmdRecord.args : [];
  /**
   The raw flags value.
   */
  const rawFlags = Array.isArray(cmdRecord.flags,) ? cmdRecord.flags : [];
  /**
   The args value.
   */
  const args: UsageArgument[] = [];
  for (const raw of rawArgs) {
    if (!isRecord(raw,))
      continue;
    args.push({
      name: (typeof raw.name) === 'string' ? raw.name : '',
      usage: (typeof raw.usage) === 'string' ? raw.usage : '',
      help: (typeof raw.help) === 'string' ? raw.help : '',
      required: raw.required === true,
      variable: raw.var === true,
    },);
  }
  /**
   The flags value.
   */
  const flags: UsageFlag[] = [];
  for (const raw of rawFlags) {
    if (!isRecord(raw,))
      continue;
    flags.push({
      name: (typeof raw.name) === 'string' ? raw.name : '',
      usage: (typeof raw.usage) === 'string' ? raw.usage : '',
      help: (typeof raw.help) === 'string' ? raw.help : '',
      short: stringsAt({
        record: raw,
        key: 'short',
      },),
      long: stringsAt({
        record: raw,
        key: 'long',
      },),
    },);
  }
  /**
   The raw subcommands value.
   */
  const rawSubcommands = cmdRecord.subcommands;
  /**
   The subcommands value.
   */
  const subcommands = isRecord(rawSubcommands,) ? Object.keys(rawSubcommands,)
    .toSorted() : [];
  return {
    usage: (typeof cmdRecord.usage) === 'string' ? cmdRecord.usage : '',
    args,
    flags,
    subcommands,
  };
}
