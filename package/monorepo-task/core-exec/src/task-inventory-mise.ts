/**
 Runs the installed `mise` and reads the task listing and the fields `mise tasks info` adds.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isRecord,
  listedTasksOf,
  NO_USAGE_SPEC,
  usageSpecOf,
} from './task-inventory-mise-parse.ts';
import type {
  ListedMiseTask,
  MiseInfoDifference,
  MiseReading,
  UsageSpecSummary,
} from './task-inventory-mise-types.ts';

export type {
  ListedMiseTask,
  ListedRunStep,
  MiseInfoDifference,
  MiseReading,
  UsageArgument,
  UsageFlag,
  UsageSpecSummary,
} from './task-inventory-mise-types.ts';

/**
 Bound on one mise process, in milliseconds.
 */
const MISE_TIMEOUT_MS = 120_000;

/**
 Mebibytes in one mebibyte of byte multipliers.
 */
const KIBIBYTES_PER_MEBIBYTE = 1_024;

/**
 Largest listing buffer, in mebibytes.
 */
const MISE_MAX_BUFFER_MIB = 64;

/**
 Largest listing buffer, in bytes.
 */
const MISE_MAX_BUFFER = MISE_MAX_BUFFER_MIB * KIBIBYTES_PER_MEBIBYTE
  * KIBIBYTES_PER_MEBIBYTE;

/**
 Workers for the representative `info` reads.
 */
const INFO_WORKERS = 4;

/**
 Promisifies `execFile` with its declared callback contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promisified `execFile`.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Runs `mise tasks ls --all [--hidden] --json` in one directory.

 @param root - repository root where mise runs
 
 @param hidden - whether hidden tasks are included

 @returns parsed task entries
 */
async function listMiseTasks({
  root,
  hidden,
}: {
  readonly root: string;
  readonly hidden: boolean;
}): Promise<readonly ListedMiseTask[]> {
  /**
   The args value.
   */
  const args = [
    'tasks',
    'ls',
    '--all',
  ];
  if (hidden)
    args.push('--hidden',);
  args.push('--json',);
  /**
   The ended value.
   */
  const ended = await execFileAsync(
    'mise',
    args,
    {
      cwd: root,
      encoding: 'utf8',
      killSignal: 'SIGKILL',
      maxBuffer: MISE_MAX_BUFFER,
      timeout: MISE_TIMEOUT_MS,
    },
  );
  return listedTasksOf({ parsed: JSON.parse(ended.stdout,), },);
}

/**
 Reads one task's full `mise tasks info --json` entry.

 @param root - repository root
 
 @param name - full task name

 @returns the info object with its usage spec
 */
async function taskInfo({
  root,
  name,
}: {
  readonly root: string;
  readonly name: string;
}): Promise<Readonly<Record<string, unknown>>> {
  /**
   The ended value.
   */
  const ended = await execFileAsync(
    'mise',
    [
      'tasks',
      'info',
      '--json',
      name,
    ],
    {
      cwd: root,
      encoding: 'utf8',
      killSignal: 'SIGKILL',
      maxBuffer: MISE_MAX_BUFFER,
      timeout: MISE_TIMEOUT_MS,
    },
  );
  /**
   The parsed value.
   */
  const parsed: unknown = JSON.parse(ended.stdout,);
  return isRecord(parsed,) ? parsed : {};
}

/**
 Lists one representative task for each distinct non-empty `usage` string.

 @param tasks - hidden listing

 @returns representative task names
 */
function usageRepresentatives({ tasks, }: { readonly tasks: readonly ListedMiseTask[]; },): readonly string[] {
  /**
   The seen value.
   */
  const seen = new Set<string>();
  /**
   The names value.
   */
  const names: string[] = [];
  for (const task of tasks) {
    if ((task.usage === '') || seen.has(task.usage,))
      continue;
    seen.add(task.usage,);
    names.push(task.name,);
  }
  return names;
}

/**
 Checks one representative task with `mise tasks info` and records its field difference.

 @param root - repository root
 
 @param name - task name
 
 @param byName - listing entries by name
 
 @param checked - field differences collected
 
 @param usageSpecs - usage summaries by usage string
 
 @param failures - error messages collected
 */
async function checkOneTask({
  root,
  name,
  byName,
  checked,
  usageSpecs,
  failures,
}: {
  readonly root: string;
  readonly name: string;
  readonly byName: ReadonlyMap<string, ListedMiseTask>;
  readonly checked: MiseInfoDifference[];
  readonly usageSpecs: Map<string, UsageSpecSummary>;
  readonly failures: string[];
}): Promise<void> {
  try {
    /**
     The info value.
     */
    const info = await taskInfo({
      root,
      name,
    },);
    /**
     The listed value.
     */
    const listed = byName.get(name,);
    /**
     The spec value.
     */
    const spec = usageSpecOf({ info, },);
    if ((spec !== NO_USAGE_SPEC) && (listed !== undefined)
      && (listed.usage !== ''))
      usageSpecs.set(
        listed.usage,
        spec,
      );
    /**
     The listed keys value.
     */
    const listedKeys = new Set(listed === undefined ? [] : listed.rawFields,);
    /**
     The info keys value.
     */
    const infoKeys = new Set(Object.keys(info,),);
    checked.push({
      task: name,
      added: [...infoKeys,].filter(function notListed(key) { return !listedKeys.has(key,); },)
        .toSorted(),
      removed: [...listedKeys,].filter(function notInfo(key) { return !infoKeys.has(key,); },)
        .toSorted(),
      usageSpecPresent: info.usage_spec !== undefined,
    },);
  }
  catch (error) {
    failures.push(`${name}: ${caughtValueText(error,)}`,);
  }
}

/**
 Reads the hidden listing and probes what `info` adds for one task of each usage shape.

 @param root - repository root
 
 @param withInfo - whether the representative info reads run

 @returns both listings and the info field differences

 @example
 ```ts
 await readMiseTasks({ root: '/repo', withInfo: true });
 ```
 */
export async function readMiseTasks({
  root,
  withInfo,
}: {
  readonly root: string;
  readonly withInfo: boolean;
}): Promise<MiseReading> {
  /**
   The anonymous value.
   */
  const [visible, hidden,] = await Promise.all([
    listMiseTasks({
      root,
      hidden: false,
    },),
    listMiseTasks({
      root,
      hidden: true,
    },),
  ],);
  if (!withInfo)
    return {
      visible,
      hidden,
      infoChecked: [],
      usageSpecs: new Map(),
    };
  /**
   The by name value.
   */
  const byName = new Map(hidden.map(function entryOf(task) {
    return [
      task.name,
      task,
    ] as const; },),);
  /**
   The names value.
   */
  const names = usageRepresentatives({ tasks: hidden, },);
  /**
   The checked value.
   */
  const checked: MiseInfoDifference[] = [];
  /**
   The usage specs value.
   */
  const usageSpecs = new Map<string, UsageSpecSummary>();
  /**
   The failures value.
   */
  const failures: string[] = [];
  /**
   The state value.
   */
  const state = { next: 0, };
  /**
   The value value.
   */
  async function checkWorker(): Promise<void> {
    while (state.next < names.length) {
      /**
       The name value.
       */
      const name = names[state.next];
      state.next += 1;
      if (name !== undefined) {
        /* oxlint-disable-next-line eslint/no-await-in-loop -- each worker handles one task at a time and recurs after its own info read, keeping at most INFO_WORKERS mise processes. */
        await checkOneTask({
          root,
          name,
          byName,
          checked,
          usageSpecs,
          failures,
        },);
      }
    }
  }
  /**
   The worker count value.
   */
  const workerCount = Math.min(
    INFO_WORKERS,
    names.length,
  );
  /**
   The workers value.
   */
  const workers: Promise<void>[] = [];
  for (let index = 0; index < workerCount; index += 1)
    workers.push(checkWorker(),);
  await Promise.all(workers,);
  if (failures.length > 0)
    return {
      visible,
      hidden,
      infoChecked: checked,
      usageSpecs,
      infoError: failures.join('; ',),
    };
  return {
    visible,
    hidden,
    infoChecked: checked.toSorted(function byTask(
      left,
      right
    ) { return left.task
      .localeCompare(right.task,); },),
    usageSpecs,
  };
}
