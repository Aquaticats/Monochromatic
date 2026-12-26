/**
 Applying one list's measurements to its data file, returning only a file whose text changed.
 */

import {
  jsonValuesOf,
  nestedJsonValuesOf,
  renewedJsonValuesText,
  renewedNestedJsonText,
} from './ci-push-checks-measured-times-json-files.ts';
import {
  renewedTsRecordText,
  tsRecordValuesOf,
} from './ci-push-checks-measured-times-ts-files.ts';
import { renewedTsScalarText, tsScalarValueOf, } from './ci-push-checks-measured-times-ts-scalar.ts';
import {
  ANDROID_APP_TIMES_PATH,
  type MeasuredTimeChange,
  type RenewedMeasuredTimeFile,
} from './ci-push-checks-measured-times-change.ts';
import { renewedMeasurementOf, } from './ci-push-checks-measured-times-measurements.ts';
import type {
  NestedSeries,
  SeriesByKey,
} from './ci-push-checks-measured-times-series.ts';
import { LINTER_KOTLIN_TASK, } from './ci-push-checks-linter-kotlin-logic.ts';

/**
 Applies a re-measurement to one key of a flat table.

 @param request - the list path, key, committed values, renewed values and measurements

 @returns the change when the key moved, or nothing

 @example
 ```ts
 applyFlatChange({ path, key: 'a', current: new Map(), updated: new Map(), measurements: [1] });
 ```
 */
export function applyFlatChange({
  path,
  key,
  current,
  updated,
  measurements,
}: {
  readonly path: string;
  readonly key: string;
  readonly current: ReadonlyMap<string, number>;
  readonly updated: Map<string, number>;
  readonly measurements: readonly number[];
}): MeasuredTimeChange | undefined {
  /**
   The committed value.
   */
  const oldMilliseconds = current.get(key,);
  /**
   The renewed value.
   */
  const renewed = renewedMeasurementOf({
    ...(oldMilliseconds === undefined ? {} : { currentMilliseconds: oldMilliseconds, }),
    measurements,
  },);
  if ((renewed === undefined) || (!renewed.changed)) return undefined;
  updated.set(
    key,
    renewed.value,
  );
  return {
    path,
    key,
    ...(oldMilliseconds === undefined ? {} : { oldMilliseconds, }),
    newMilliseconds: renewed.value,
    measurements,
    spreadMilliseconds: renewed.spreadMilliseconds,
  };
}

/**
 Applies one series to every key of a JSON table file.

 @param request - the list path, text and series

 @returns the renewed file, or nothing when no number moved

 @example
 ```ts
 renewJsonTable({ path, text: '{}', series: new Map() });
 ```
 */
export function renewJsonTable({
  path,
  text,
  series,
}: {
  readonly path: string;
  readonly text: string;
  readonly series: SeriesByKey;
}): RenewedMeasuredTimeFile | undefined {
  /**
   The committed values.
   */
  const current = jsonValuesOf(text,);
  /**
   The values with moves applied.
   */
  const updated = new Map(current,);
  /**
   Each number that moved.
   */
  const changes: MeasuredTimeChange[] = [];
  for (const [key, measurements,] of series) {
    /**
     The change for this key.
     */
    const change = applyFlatChange({
      path,
      key,
      current,
      updated,
      measurements,
    },);
    if (change !== undefined) changes.push(change,);
  }
  if (changes.length === 0) return undefined;
  return {
    path,
    oldText: text,
    newText: renewedJsonValuesText(updated,),
    changes,
  };
}

/**
 Applies one nested series to every file of a nested JSON table file.

 @param request - the list path, text and nested series

 @returns the renewed file, or nothing when no number moved

 @example
 ```ts
 renewNestedJsonTable({ path, text: '{}', series: new Map() });
 ```
 */
export function renewNestedJsonTable({
  path,
  text,
  series,
}: {
  readonly path: string;
  readonly text: string;
  readonly series: NestedSeries;
}): RenewedMeasuredTimeFile | undefined {
  /**
   The committed values.
   */
  const current = nestedJsonValuesOf(text,);
  /**
   The values with moves applied.
   */
  const updated = new Map<string, Map<string, number>>();
  for (const [folder, files,] of current) updated.set(
    folder,
    new Map(files,),
  );
  /**
   Each number that moved.
   */
  const changes: MeasuredTimeChange[] = [];
  for (const [folder, files,] of series) {
    /**
     This folder's current file times.
     */
    const currentFiles = current.get(folder,)
      ?? new Map<string, number>();
    /**
     This folder's renewed file times.
     */
    let updatedFiles = updated.get(folder,);
    if (updatedFiles === undefined) {
      updatedFiles = new Map();
      updated.set(
        folder,
        updatedFiles,
      );
    }
    for (const [file, measurements,] of files) {
      /**
       The committed number.
       */
      const oldMilliseconds = currentFiles.get(file,);
      /**
       The renewed value.
       */
      const renewed = renewedMeasurementOf({
        ...(oldMilliseconds === undefined ? {} : { currentMilliseconds: oldMilliseconds, }),
        measurements,
      },);
      if ((renewed === undefined) || (!renewed.changed)) continue;
      updatedFiles.set(
        file,
        renewed.value,
      );
      changes.push({
        path,
        key: folder,
        file,
        ...(oldMilliseconds === undefined ? {} : { oldMilliseconds, }),
        newMilliseconds: renewed.value,
        measurements,
        spreadMilliseconds: renewed.spreadMilliseconds,
      },);
    }
  }
  if (changes.length === 0) return undefined;
  return {
    path,
    oldText: text,
    newText: renewedNestedJsonText(updated,),
    changes,
  };
}

/**
 Applies one series to every key of a TypeScript numeric object file.

 @param request - the list path, text, table name and series

 @returns the renewed file, or nothing when no number moved

 @example
 ```ts
 renewTsTable({ path, text, tableName: 'A', series: new Map() });
 ```
 */
export function renewTsTable({
  path,
  text,
  tableName,
  series,
}: {
  readonly path: string;
  readonly text: string;
  readonly tableName: string;
  readonly series: SeriesByKey;
}): RenewedMeasuredTimeFile | undefined {
  /**
   The committed values.
   */
  const current = tsRecordValuesOf({
    text,
    tableName,
  },);
  /**
   The values with moves applied.
   */
  const updated = new Map(current,);
  /**
   Each number that moved.
   */
  const changes: MeasuredTimeChange[] = [];
  for (const [key, measurements,] of series) {
    /**
     The change for this key.
     */
    const change = applyFlatChange({
      path,
      key,
      current,
      updated,
      measurements,
    },);
    if (change !== undefined) changes.push(change,);
  }
  if (changes.length === 0) return undefined;
  return {
    path,
    oldText: text,
    newText: renewedTsRecordText({
      text,
      tableName,
      values: updated,
    },),
    changes,
  };
}

/**
 Renews the Android app's object table and its separate Kotlin linter number in one file.

 @param request - the file text and both lists' measurements

 @returns the renewed file, or nothing when no number moved

 @example
 ```ts
 renewAndroidFile({ text, tableSeries: new Map(), linterSeries: new Map() });
 ```
 */
export function renewAndroidFile({
  text,
  tableSeries,
  linterSeries,
}: {
  readonly text: string;
  readonly tableSeries: SeriesByKey;
  readonly linterSeries: SeriesByKey;
}): RenewedMeasuredTimeFile | undefined {
  /**
   The renewed table file, if the table moved.
   */
  const table = renewTsTable({
    path: ANDROID_APP_TIMES_PATH,
    text,
    tableName: 'ANDROID_APP_MILLISECONDS',
    series: tableSeries,
  },);
  /**
   The committed linter test time.
   */
  const currentLinter = tsScalarValueOf({
    text,
    name: 'ANDROID_APP_LINTER_KOTLIN_MILLISECONDS',
  },);
  /**
   The linter test's measurements.
   */
  const linterMeasurements = linterSeries.get(LINTER_KOTLIN_TASK,)
    ?? [];
  /**
   The renewed linter test time.
   */
  const renewedLinter = renewedMeasurementOf({
    currentMilliseconds: currentLinter,
    measurements: linterMeasurements,
  },);
  /**
   Whether the linter time moved.
   */
  const linterChanged = (renewedLinter !== undefined) && renewedLinter.changed;
  if ((table === undefined) && (!linterChanged)) return undefined;
  /**
   The text after the table edit, then the scalar edit.
   */
  let newText = table?.newText ?? text;
  if (linterChanged && (renewedLinter !== undefined)) newText = renewedTsScalarText({
    text: newText,
    name: 'ANDROID_APP_LINTER_KOTLIN_MILLISECONDS',
    value: renewedLinter.value,
  },);
  /**
   Each number that moved.
   */
  const changes: MeasuredTimeChange[] = [
    ...(table?.changes ?? []),
    ...(linterChanged && (renewedLinter !== undefined) ? [{
      path: ANDROID_APP_TIMES_PATH,
      key: LINTER_KOTLIN_TASK,
      oldMilliseconds: currentLinter,
      newMilliseconds: renewedLinter.value,
      measurements: linterMeasurements,
      spreadMilliseconds: renewedLinter.spreadMilliseconds,
    },] : []),
  ];
  return {
    path: ANDROID_APP_TIMES_PATH,
    oldText: text,
    newText,
    changes,
  };
}
