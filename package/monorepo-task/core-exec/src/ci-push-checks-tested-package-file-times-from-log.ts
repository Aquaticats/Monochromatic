#!/usr/bin/env node

/**
 Renews the measured file times table from one `package-tests` job log without a person choosing numbers: it reads the
 `unit test file passed: <name> after <N> s` and `unit test file failed: <name> after <N> s` lines of the log, writes
 their times over the committed table, and prints the JSON the data file holds.

 Run at the checkout root, with the log as its one argument, and write the printed JSON to
 `package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json`:

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times-from-log.ts job.log > package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json
 ```
 */

import { readFile, } from 'node:fs/promises';

import {
  fileTimesFromJobLog,
  renewedFileTimesOf,
  TESTED_PACKAGE_FILE_MILLISECONDS,
} from './ci-push-checks-tested-package-file-times.data.ts';

/**
 The table as the JSON file holds it: folders in path order, files in path order.

 @param table - the renewed table

 @returns the JSON text

 @example
 ```ts
 fileTimesJsonOf(new Map());
 ```
 */
export function fileTimesJsonOf(table: ReadonlyMap<string, ReadonlyMap<string, number>>,): string {
  /**
   Each folder's object, sorted by folder and file path.
   */
  const record: Record<string, Record<string, number>> = {};
  for (const folder of [...table.keys(),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    /**
     This folder's files as sorted object entries.
     */
    const files = table.get(folder,);
    if (files === undefined) continue;
    /**
     The folder's file times.
     */
    const sorted: Record<string, number> = {};
    for (const file of [...files.keys(),].toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },)) {
      /**
       The file's time.
       */
      const time = files.get(file,);
      if (time !== undefined) sorted[file] = time;
    }
    record[folder] = sorted;
  }
  return `${JSON.stringify(
    record,
    null,
    2,
  )}\n`;
}

/**
 Renews the table from one log's text and gives its JSON.

 @param logText - the job log's text

 @returns the JSON the data file holds

 @example
 ```ts
 renewedFileTimesJsonOf('::group::package/a/core (1 of 1)\n');
 ```
 */
export function renewedFileTimesJsonOf(logText: string,): string {
  return fileTimesJsonOf(renewedFileTimesOf({
    previous: TESTED_PACKAGE_FILE_MILLISECONDS,
    times: fileTimesFromJobLog({ text: logText, },),
  },),);
}

/**
 The program's entry: reads the log file named on the command line and prints its renewed table.

 @throws When no log path is given
 */
async function main(): Promise<void> {
  /**
   The log path named on the command line.
   */
  const [path,] = process.argv
    .slice(2,);
  if (path === undefined) throw new Error('name one package-tests job log file',);
  process.stdout
    .write(renewedFileTimesJsonOf(await readFile(
      path,
      'utf8',
    ),),);
}

if (import.meta.main) await main();
