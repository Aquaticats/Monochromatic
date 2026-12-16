/**
 Scans every active package's mise task table for a package that runs unit tests against its own build without a build
 dependency.

 A package's unit test files are its `*.unit.test.ts` files; the task that runs them is its own `test:unit` when it
 declares one, and otherwise its own `test` task. A package with no build task is skipped: it ships no build product,
 so its tests may read its source and need no build.

 @module
 */

import { existsSync, } from 'node:fs';
import { glob, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  readerFilesOf,
  REPOSITORY_ROOT,
} from './package-build-output-readers-fixture.ts';
import { manifestFacts, } from './package-manifest-shipping-targets-fixture.ts';

//region Constants and types

/**
 Task whose scheduling the guard owns.
 */
const UNIT_TEST_TASK = 'test:unit';

/**
 The task a package without `test:unit` runs its per-category unit files from.
 */
const TEST_TASK = 'test';

/**
 Segments that name a build task, so `build`, `build:js:node` and another package's `:build` all count.
 */
const BUILD_TASK_SEGMENTS = ['build',] as const;

/**
 One package task table and its lines.
 */
type TaskTable = {
  /** The table header, trimmed. */
  readonly header: string;
  /** The lines under the header, up to the next table. */
  readonly body: readonly string[];
};

/**
 What the scan found for one package.
 */
export type PackageScan = {
  /** Repository-relative package folder. */
  readonly path: string;
  /** Unit test files whose import graph reaches the package's own build output. */
  readonly readerFiles: readonly string[];
  /** Whether the package declares any build task. */
  readonly hasBuildTask: boolean;
  /** The task that runs its unit files, when the package declares one. */
  readonly unitTask: string | undefined;
  /** The names that task's `depends` entry names. */
  readonly dependencies: readonly string[];
};

//endregion

//region Reading task tables

/**
 The sections of one `mise.toml`, each header with the lines under it.

 @param text - the file's text

 @returns every section in file order

 @example
 ```ts
 taskTablesOf('[tasks.build]\nrun = "x"\n');
 ```
 */
function taskTablesOf(text: string,): readonly TaskTable[] {
  const tables: TaskTable[] = [];
  let header: string | undefined;
  let body: string[] = [];
  for (const line of text.split('\n',)) {
    const trimmed = line.trim();
    const opensTable = trimmed.startsWith('[',) && trimmed.endsWith(']',);
    if (opensTable) {
      if (header !== undefined) tables.push({ header, body, },);
      header = trimmed;
      body = [];
      continue;
    }
    if (header !== undefined) body.push(line,);
  }
  if (header !== undefined) tables.push({ header, body, },);
  return tables;
}

/**
 The quoted names a `depends` entry names in a task table.

 @param body - the task table's lines

 @returns the dependency names, empty when the table declares none

 @example
 ```ts
 dependencyNamesOf(['depends = ["build"]']);
 ```
 */
function dependencyNamesOf(body: readonly string[],): readonly string[] {
  const names: string[] = [];
  let reading = false;
  for (const line of body) {
    const trimmed = line.trim();
    if (!reading && trimmed.startsWith('depends',)) reading = true;
    if (!reading) continue;
    const parts = trimmed.split('"',);
    for (let index = 1; index < parts.length; index += 2) {
      const name = parts[index];
      if (name !== undefined) names.push(name,);
    }
    if (trimmed.includes(']',)) break;
  }
  return names;
}

/**
 The task table with one of its accepted headers.

 @param options - the file's task tables and the accepted header spellings

 @returns the matching table, or undefined

 @example
 ```ts
 tableWithHeader({ tables, headers: ['[tasks.test]'] });
 ```
 */
function tableWithHeader({
  tables,
  headers,
}: {
  readonly tables: readonly TaskTable[];
  readonly headers: readonly string[];
},): TaskTable | undefined {
  return tables.find(function hasHeader(table,) {
    return headers.includes(table.header,);
  },);
}

/**
 Whether a package declares any build task.

 @param tables - the file's task tables

 @returns true for a `build` or `build:*` task table

 @example
 ```ts
 declaresBuildTask(taskTablesOf(text));
 ```
 */
function declaresBuildTask(tables: readonly TaskTable[],): boolean {
  return tables.some(function isBuildHeader(table,) {
    if (table.header === '[tasks.build]') return true;
    return table.header.startsWith('[tasks."build:',) || table.header.startsWith('[tasks.build:',);
  },);
}

/**
 Whether a dependency name reaches a build task.

 @param name - one dependency task name

 @returns true when a `:`-separated segment is `build`

 @example
 ```ts
 namesBuildTask('//package/a/b:build:js:node'); // true
 ```
 */
export function namesBuildTask(name: string,): boolean {
  return name.split(':',).some(function isBuildSegment(segment,) {
    return BUILD_TASK_SEGMENTS.includes(segment,);
  },);
}

//endregion

//region Scanning the repository

/**
 One unit task's table and name, for a package that declares either.

 @param tables - the file's task tables

 @returns the header options and selected task table

 @example
 ```ts
 const unitTask = unitTaskOf(tables);
 ```
 */
function unitTaskOf(tables: readonly TaskTable[],): {
  readonly unitTask: string | undefined;
  readonly table: TaskTable | undefined;
} {
  const unitTable = tableWithHeader({ tables, headers: ['[tasks."test:unit"]', '[tasks.test:unit]',], },);
  if (unitTable !== undefined) return { unitTask: UNIT_TEST_TASK, table: unitTable, };
  const testTable = tableWithHeader({ tables, headers: ['[tasks.test]', '[tasks."test"]',], },);
  if (testTable !== undefined) return { unitTask: TEST_TASK, table: testTable, };
  return { unitTask: undefined, table: undefined, };
}

/**
 Scans every active package for one that runs unit tests against its own build without a build dependency.

 @returns every package's scan, sorted by path

 @example
 ```ts
 const scans = await scanPackages();
 ```
 */
export async function scanPackages(): Promise<readonly PackageScan[]> {
  const manifests = await Array.fromAsync(glob('package/*/*/mise.toml', { cwd: REPOSITORY_ROOT, },),);
  const packagePaths = manifests.map(function packageOf(manifestPath,) {
    return manifestPath.slice(0, -'/mise.toml'.length,);
  },).toSorted();
  return Promise.all(packagePaths.map(async function scanPackage(path,) {
    const taskText = await readFile(join(REPOSITORY_ROOT, path, 'mise.toml',), 'utf8',);
    const tables = taskTablesOf(taskText,);
    const hasBuildTask = declaresBuildTask(tables,);
    const { unitTask, table, } = unitTaskOf(tables,);
    const manifestPath = join(REPOSITORY_ROOT, path, 'package.json',);
    const manifest = existsSync(manifestPath,)
      ? JSON.parse(await readFile(manifestPath, 'utf8',),) as Record<string, unknown>
      : {};
    const facts = manifestFacts(manifest,);
    const readerFiles = hasBuildTask ? await readerFilesOf({ packagePath: path, facts, },) : [];
    return {
      path,
      readerFiles,
      hasBuildTask,
      unitTask,
      dependencies: table === undefined ? [] : dependencyNamesOf(table.body,),
    } satisfies PackageScan;
  },),);
}

//endregion
