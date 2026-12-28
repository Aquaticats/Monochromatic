/**
 Renews each measured-time list's JSON text from the newest runs' measurements.

 @module
 */

import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';
import {
  measurementsOfLog,
  stoppedMeasurementsOfLog,
} from './ci-push-checks-measured-times-log.ts';
import RENEWAL from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 How many leading path parts name a package folder, as in `package/a/core`.
 */
const PACKAGE_FOLDER_PARTS = 3;

/**
 How much a stopped task counts past its limit, so it is strictly longer than the limit on every GitHub machine.
 */
const STOPPED_TASK_EXTRA_MILLISECONDS = 1;

/**
 One list file's path and renewed text.
 */
export type MeasuredTimeFile = {
  readonly path: string;
  readonly text: string;
};

/**
 One configured list's name and path.
 */
export type MeasuredTimeList = {
  readonly name: string;
  readonly path: string;
};

/**
 The middle and the spread of some measurements.

 @param measurements - the times of one item

 @returns the middle measurement and the largest minus the smallest

 @internal
 */
function middleAndSpreadOf(measurements: readonly number[],): {
  readonly median: number;
  readonly spread: number
} {
  if (measurements.length === 0) throw new Error('no measurements to renew from',);
  /**
   The measurements from smallest to largest.
   */
  const sorted = [...measurements,].toSorted(function ascending(
    left: number,
    right: number,
  ): number {
    return left - right;
  },);
  /**
   The index of the middle measurement.
   */
  const middle = Math.floor(sorted.length / 2,);
  /**
   The largest minus the smallest.
   */
  const spread = (sorted.at(-1,) ?? 0) - (sorted[0] ?? 0);
  if ((sorted.length % 2) === 1) return {
    median: sorted[middle] ?? 0,
    spread,
  };
  return {
    median: Math.round((((sorted[middle - 1] ?? 0) + (sorted[middle] ?? 0)) / 2),),
    spread,
  };
}

/**
 Narrows an unknown value to a JSON object.

 @param value - the value to narrow

 @returns whether the value is a JSON object

 @internal
 */
export function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Each list's measurements across runs, by item.

 @param logs - the text of the newest finished runs' job logs

 @returns the measurements by list name and item

 @internal
 */
export function measurementsByListOf({ logs, }: { readonly logs: readonly string[]; },): ReadonlyMap<string, ReadonlyMap<string, readonly number[]>> {
  /**
   The measurements by list name and item.
   */
  const series = new Map<string, Map<string, readonly number[]>>();
  for (const log of logs) {
    for (const [list, items,] of measurementsOfLog({ text: log, },)) {
      /**
       The items of this list.
       */
      const listSeries = series.get(list,) ?? new Map<string, readonly number[]>();
      for (const [item, milliseconds,] of items) {
        listSeries.set(
          item,
          [
            ...(listSeries.get(item,) ?? []).slice(
              0,
              RENEWAL.measurementsKept - 1,
            ),
            milliseconds,
          ],
        );
      }
      series.set(
        list,
        listSeries,
      );
    }
  }
  return series;
}

/**
 The table of one list's current JSON text, by flat item key.

 @param name - the list's name

 @param text - the list file's JSON text

 @returns the current table

 @internal
 */
function currentTableOf({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string
},): Map<string, number> {
  /**
   The parsed JSON file.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) throw new Error(`measured-time list ${name} is not a JSON object`,);
  /**
   The flat table of item times.
   */
  const table = new Map<string, number>();
  for (const [folder, value,] of Object.entries(parsed,)) {
    if (name !== MEASURED_TIME_LISTS.packageTestFiles) {
      if ((typeof value) === 'number') table.set(
        folder,
        value,
      );
      continue;
    }
    if (!isRecord(value,)) continue;
    for (const [file, milliseconds,] of Object.entries(value,)) {
      if ((typeof milliseconds) === 'number') table.set(
        `${folder}/${file}`,
        milliseconds,
      );
    }
  }
  return table;
}

/**
 Renews one list's table from its measurements and the current tree.

 @param name - the list's name

 @param text - the list file's current JSON text

 @param measurements - each item's times in the newest runs

 @param stopped - each item's task limit when a newest run stopped its task at that limit

 @param pathExists - whether a package or file path still exists in the tree

 @returns the renewed table and whether it differs from the current one

 @internal
 */
async function renewedTableOf({
  name,
  text,
  measurements,
  stopped,
  pathExists,
}: {
  readonly name: string;
  readonly text: string;
  readonly measurements: ReadonlyMap<string, readonly number[]>;
  readonly stopped: ReadonlyMap<string, number>;
  readonly pathExists: (path: string) => Promise<boolean>;
},): Promise<{
  readonly table: Map<string, number>;
  readonly changed: boolean
}> {
  /**
   The table the file currently holds.
   */
  const before = currentTableOf({
    name,
    text,
  },);
  /**
   The renewed table.
   */
  const after = new Map<string, number>();
  /* oxlint-disable eslint/no-await-in-loop -- one item path is checked at a time. */
  for (const key of new Set([
    ...before.keys(),
    ...measurements.keys(),
    ...stopped.keys(),
  ],)) {
    if (!(await pathExists(key,))) continue;
    /**
     The task limit that stopped this item, when a newest run stopped it.
     */
    const stoppedLimit = stopped.get(key,);
    if (stoppedLimit !== undefined) {
      after.set(
        key,
        stoppedLimit + STOPPED_TASK_EXTRA_MILLISECONDS,
      );
      continue;
    }
    /**
     The item's times in the newest runs.
     */
    const times = measurements.get(key,);
    /**
     The time the list holds before this renewal.
     */
    const listed = before.get(key,);
    if (times === undefined) {
      if (listed !== undefined) after.set(
        key,
        listed,
      );
      continue;
    }
    /**
     The item's middle measurement and spread.
     */
    const {
      median,
      spread,
    } = middleAndSpreadOf(times,);
    after.set(
      key,
      ((listed === undefined) || (Math.abs(median - listed) > spread)) ? median : listed,
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   Whether any item changed.
   */
  const changed = (after.size !== before.size)
    || [...before,].some(function differs([key, value,]: readonly [
      string,
      number
    ],): boolean {
      return after.get(key,) !== value;
    },);
  return {
    table: after,
    changed,
  };
}

/**
 The JSON text of one renewed list.

 @param name - the list's name

 @param table - the renewed table by flat item key

 @returns the list file's text

 @internal
 */
function listTextOf({
  name,
  table,
}: {
  readonly name: string;
  readonly table: ReadonlyMap<string, number>
},): string {
  /**
   The keys in sorted order.
   */
  const sortedKeys = [...table.keys(),].toSorted(function ascending(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (name !== MEASURED_TIME_LISTS.packageTestFiles) {
    return `${JSON.stringify(
      Object.fromEntries(sortedKeys.map(function entryOf(key: string,): readonly [
        string,
        number
      ] {
        return [
          key,
          table.get(key,) ?? 0,
        ];
      },),),
      null,
      2,
    )}\n`;
  }
  /**
   The file times by package folder.
   */
  const folders = new Map<string, Map<string, number>>();
  for (const key of sortedKeys) {
    /**
     The package folder.
     */
    const folder = key.split('/')
      .slice(
      0,
      PACKAGE_FOLDER_PARTS,
      )
      .join('/');
    /**
     The file path inside it.
     */
    const file = key.split('/')
      .slice(PACKAGE_FOLDER_PARTS,)
      .join('/');
    /**
     The files gathered for this folder.
     */
    const files = folders.get(folder,) ?? new Map<string, number>();
    files.set(
      file,
      table.get(key,) ?? 0,
    );
    folders.set(
      folder,
      files,
    );
  }
  return `${JSON.stringify(
    Object.fromEntries([...folders,].map(function entryOf([folder, files,]: readonly [
      string,
      Map<string, number>
    ],): readonly [
      string,
      Record<string, number>
    ] {
      return [
        folder,
        Object.fromEntries(files,),
      ];
    },),),
    null,
    2,
  )}\n`;
}

/**
 Renews every list's JSON text from the measurements of the newest finished runs.

 @param logs - the text of the newest finished runs' job logs

 @param pathExists - whether a package or file path still exists in the tree

 @param readText - reads one list file's current text

 @returns each list file whose text changed

 @internal
 */
export async function renewedMeasuredTimeFiles({
  logs,
  pathExists,
  readText,
}: {
  readonly logs: readonly string[];
  readonly pathExists: (path: string) => Promise<boolean>;
  readonly readText: (path: string) => Promise<string>;
},): Promise<readonly MeasuredTimeFile[]> {
  /**
   The measurements by list name and item.
   */
  const measurements = measurementsByListOf({ logs, },);
  /**
   The tasks whose newest GitHub observation is a stop at their limit, by list name and item.
   */
  const stopped = new Map<string, Map<string, number>>();
  /**
   The list and item pairs already observed in an earlier log, newest first.
   */
  const observed = new Set<string>();
  for (const log of logs) {
    for (const [list, items,] of stoppedMeasurementsOfLog({ text: log, },)) {
      /**
       The stopped items of this list so far.
       */
      const stoppedItems = stopped.get(list,) ?? new Map<string, number>();
      for (const [item, limit,] of items) {
        /**
         The key of this list and item.
         */
        const key = `${list}\n${item}`;
        if (observed.has(key,)) continue;
        observed.add(key,);
        stoppedItems.set(
          item,
          limit,
        );
      }
      stopped.set(
        list,
        stoppedItems,
      );
    }
    for (const [list, items,] of measurementsOfLog({ text: log, },)) {
      for (const item of items.keys()) {
        observed.add(`${list}\n${item}`,);
      }
    }
  }
  /**
   Each changed list file.
   */
  const files: MeasuredTimeFile[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one list file is read and renewed at a time. */
  for (const spec of Object.values(RENEWAL.lists,)) {
    /**
     The list file's current JSON text.
     */
    const text = await readText(spec.path,);
    /**
     The renewed table and whether it changed.
     */
    const {
      table,
      changed,
    } = await renewedTableOf({
      name: spec.name,
      text,
      measurements: measurements.get(spec.name,) ?? new Map<string, readonly number[]>(),
      stopped: stopped.get(spec.name,) ?? new Map<string, number>(),
      pathExists,
    },);
    if (changed) files.push({
      path: spec.path,
      text: listTextOf({
        name: spec.name,
        table,
      },),
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return files;
}
