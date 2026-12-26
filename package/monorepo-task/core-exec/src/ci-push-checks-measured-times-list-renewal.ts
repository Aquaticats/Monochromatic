/**
 Renews each measured-time list's JSON text from the newest runs' measurements.

 @module
 */

import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';
import { measurementsOfLog, } from './ci-push-checks-measured-times-log.ts';
import RENEWAL from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 One list file's path and renewed text.
 */
export type MeasuredTimeFile = {
  readonly path: string;
  readonly text: string;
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
  /**
   The sorted measurements, the middle one and the largest minus the smallest.
   */
  const state: {
    readonly sorted: readonly number[];
    upper: number;
    lower: number;
    spread: number;
  } = {
    sorted: [...measurements,].toSorted(function ascending(
      left: number,
      right: number,
    ): number {
      return left - right;
    },),
    upper: -1,
    lower: -1,
    spread: 0,
  };
  state.upper = state.sorted[Math.floor(state.sorted
    .length
    / 2,)] ?? (-1);
  if (state.upper < 0) throw new Error('no measurements have no middle or spread',);
  state.spread = (state.sorted
    .at(-1,)
    ?? 0) - (state.sorted[0] ?? 0);
  if ((state.sorted
    .length
    % 2) === 1) return {
      median: state.upper,
      spread: state.spread,
    };
  state.lower = state.sorted[(state.sorted
    .length
    / 2) - 1] ?? (-1);
  if (state.lower < 0) throw new Error('the lower middle of an even list is absent',);
  return {
    median: Math.round((state.lower + state.upper) / 2,),
    spread: state.spread,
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
   Each list's measurements across runs, newest first.
   */
  const series = new Map<string, Map<string, number[]>>();
  /**
   Each changed list file.
   */
  const files: MeasuredTimeFile[] = [];
  for (const log of logs) {
    for (const [list, items,] of measurementsOfLog({ text: log, },)) {
      for (const [item, milliseconds,] of items) {
        series.set(
          list,
          (series.get(list,) ?? new Map<string, number[]>()).set(
            item,
            [
              ...(series.get(list,)
                ?.get(item,)
                ?? []).slice(
                0,
                RENEWAL.measurementsKept - 1,
                ),
              milliseconds,
            ],
          ),
        );
      }
    }
  }
  /* oxlint-disable eslint/no-await-in-loop -- one list and one item path are read at a time. */
  for (const [name, path,] of Object.entries(RENEWAL.listPaths,)) {
    /**
     The work state for this list.
     */
    const state: {
      readonly table: Map<string, number>;
      readonly renewed: Map<string, number>;
      readonly folders: Record<string, Record<string, number>>;
      changed: boolean;
    } = {
      table: new Map(),
      renewed: new Map(),
      folders: {},
      changed: false,
    };
    /**
     The parsed JSON file.
     */
    const parsed: unknown = JSON.parse(await readText(path,),);
    if (!isRecord(parsed,)) throw new Error(`measured-time list ${path} is not a JSON object`,);
    for (const [folder, value,] of Object.entries(parsed,)) {
      if (name !== MEASURED_TIME_LISTS.packageTestFiles) {
        if ((typeof value) === 'number') state.table
          .set(
          folder,
          value,
          );
        continue;
      }
      if (!isRecord(value,)) continue;
      for (const [file, milliseconds,] of Object.entries(value,)) {
        if ((typeof milliseconds) === 'number') state.table
          .set(
          `${folder}/${file}`,
          milliseconds,
          );
      }
    }
    for (const key of new Set([
      ...state.table
        .keys(),
      ...(series.get(name,) ?? new Map<string, number[]>()).keys(),
    ],)) {
      if (!(await pathExists(key,))) {
        if (state.table
          .has(key,)) state.changed = true;
        continue;
      }
      if (!(series.get(name,)
        ?.has(key,)
        ?? false)) {
        if (state.table
          .has(key,)) state.renewed
            .set(
            key,
            state.table
              .get(key,)
              ?? 0,
            );
        if (state.renewed
          .get(key,)
          !== state.table
            .get(key,)) state.changed = true;
        continue;
      }
      /**
       The item's middle measurement and spread.
       */
      const {
        median,
        spread,
      } = middleAndSpreadOf(series.get(name,)
        ?.get(key,)
        ?? [],);
      state.renewed
        .set(
        key,
        ((!state.table
          .has(key,)) || (Math.abs(median - (state.table
            .get(key,)
            ?? 0)) > spread)) ? median : (state.table
              .get(key,)
              ?? 0),
        );
      if (state.renewed
        .get(key,)
        !== state.table
          .get(key,)) state.changed = true;
    }
    if (!state.changed) continue;
    /**
     The renewed keys in sorted order.
     */
    const sortedKeys = [...state.renewed
      .keys(),].toSorted(function ascending(
        left: string,
        right: string,
      ): number {
        return left.localeCompare(right,);
      },);
    if (name === MEASURED_TIME_LISTS.packageTestFiles) {
      for (const key of sortedKeys) {
        /**
         The package folder and the file path inside it.
         */
        const folder = key.split('/')
          .slice(
          0,
          RENEWAL.packageFolderParts,
          )
          .join('/');
        /**
         The file path inside its package folder.
         */
        const file = key.split('/')
          .slice(RENEWAL.packageFolderParts,)
          .join('/');
        /**
         The file times already gathered for this folder.
         */
        const entries = state.folders[folder] ?? {};
        entries[file] = state.renewed
          .get(key,)
          ?? 0;
        state.folders[folder] = entries;
      }
      files.push({
        path,
        text: `${JSON.stringify(
          state.folders,
          null,
          2,
        )}\n`,
      },);
      continue;
    }
    files.push({
      path,
      text: `${JSON.stringify(
        Object.fromEntries(sortedKeys.map(function entryOf(key: string,): readonly [
          string,
          number
        ] {
          return [
            key,
            state.renewed
              .get(key,)
              ?? 0,
          ];
        },),),
        null,
        2,
      )}\n`,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return files;
}
