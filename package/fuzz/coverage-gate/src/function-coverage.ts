/**
 Function-count coverage projection (generation A).

 Reads a `NODE_V8_COVERAGE` directory and keeps,
 for each target package source file,
 the largest number of executed functions seen by any one coverage process.
 Counts, not percentages,
so a file whose reachable functions shrink fails even if another grows.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  sep,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

//region V8 shapes

/**
 One coverage range; only its execution `count` matters here.
 */
type V8Range = {
  readonly count: number;
};

/**
 One function's coverage; `ranges[0]` spans the whole function.
 */
type V8Function = {
  readonly ranges: readonly V8Range[];
};

/**
 Coverage for one script (source file).
 */
export type V8Script = {
  readonly url: string;
  readonly functions: readonly V8Function[];
};

/**
 One `NODE_V8_COVERAGE` JSON file.
 */
type V8Coverage = {
  readonly result: readonly V8Script[];
};

/**
 Covered-function count per package-relative path.
 */
export type CoverageCounts = Readonly<Record<string, number>>;

/**
 One map entry as `Map.entries()` yields it:
 a package-relative file path and its covered-function count.
 */
export type CountEntry = readonly [
  file: string,
  count: number,
];

/**
 Target rules for one function-count sidecar.
 */
export type FunctionTargetRules = {
  readonly sourceMarker: string;
  readonly excludedSourcePaths: readonly string[];
};

//endregion V8 shapes

//region Projection

/**
 Build the path marker for a subject package's `src` directory.

 @param subjectPackagePath - Repository-relative subject package path, such as `package/css/core-edit`.

 @returns Marker with a leading and trailing path separator.

 @example
 ```ts
 sourceMarkerFor('package/css/core-edit'); // => '/package/css/core-edit/src/'
 ```
 */
export function sourceMarkerFor(subjectPackagePath: string,): string {
  /**
   Path segments beneath the repository root, ending at the subject source directory.
   */
  const segments = `${subjectPackagePath}/src`.split('/',);
  return `${sep}${segments.join(sep,)}${sep}`;
}

/**
 Tests whether a package-relative path is a gate target:
 a non-test source file outside the bench,
 fuzz,
 and conformance directories,
 and outside the sidecar's explicit exclusions.

 @param relativePath - Path beneath the package `src` directory.

 @param excludedSourcePaths - Package-relative paths this sidecar excludes.

 @returns `true` when the file should be gated.

 @example
 ```ts
 isTarget({ relativePath: 'parse.ts', excludedSourcePaths: [] }); // => true
 ```
 */
function isTarget({
  relativePath,
  excludedSourcePaths,
}: {
  readonly relativePath: string;
  readonly excludedSourcePaths: readonly string[];
},): boolean {
  return (relativePath !== '')
    && relativePath.endsWith('.ts',)
    && (!relativePath.includes('.test.',))
    && (!relativePath.includes('.bench.',))
    && (!relativePath.startsWith(`bench${sep}`,))
    && (!relativePath.startsWith(`fuzz${sep}`,))
    && (!relativePath.startsWith(`conformance${sep}`,))
    && (!excludedSourcePaths.includes(relativePath,));
}

/**
 Maps a `file://` script URL to its package-relative path,
 or the empty string for URLs outside this package
 (node internals, dependencies).

 @param url - Script URL from V8 coverage.

 @param sourceMarker - Path marker locating the subject package's `src` directory.

 @returns Package-relative path, or `''` when outside the package.

 @example
 ```ts
 packageRelative({
   url: 'file:///repo/package/css/core-edit/src/parse.ts',
   sourceMarker: '/package/css/core-edit/src/',
 });
 // => 'parse.ts'
 ```
 */
function packageRelative({
  url,
  sourceMarker,
}: {
  readonly url: string;
  readonly sourceMarker: string;
},): string {
  if (!url.startsWith('file://',))
    return '';
  /**
   Absolute filesystem path of the script.
   */
  const path = fileURLToPath(url,);
  /**
   Offset of the source marker within the path.
   */
  const markerIndex = path.indexOf(sourceMarker,);
  if (markerIndex === (-1))
    return '';
  return path.slice(markerIndex + sourceMarker.length,);
}

/**
 Counts functions in a script whose whole-function range executed.

 @param script - One script's coverage.

 @returns Number of executed functions.

 @example
 ```ts
 coveredFunctions({ url: 'x', functions: [{ ranges: [{ count: 1 }] }] }); // => 1
 ```
 */
function coveredFunctions(script: V8Script,): number {
  return script.functions
    .filter(function executed(fn,): boolean {
      return (fn.ranges[0]
        ?.count
        ?? 0) > 0;
    },)
    .length;
}

//endregion Projection

//region Aggregation

/**
 Reads and parses one `NODE_V8_COVERAGE` JSON file.

 @param path - Absolute path to a coverage JSON file.

 @returns Parsed coverage.

 @example
 ```ts
 await readCoverage('/home/user/temp/cov/coverage-1.json');
 ```
 */
async function readCoverage(path: string,): Promise<V8Coverage> {
  /**
   Raw file contents.
   */
  const text = await readFile(
    path,
    'utf8',
  );
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- NODE_V8_COVERAGE writes V8 ScriptCoverage JSON
  return JSON.parse(text,) as V8Coverage;
}

/**
 Aggregates covered-function counts per gate-target file across every coverage
 JSON in a directory,
 keeping the maximum seen for each file.

 @param coverageDir - Directory written by `NODE_V8_COVERAGE`.

 @param rules - Target marker and per-sidecar explicit exclusions.

 @returns Covered-function count per package-relative path.

 @example
 ```ts
 await aggregateFunctionCoverage({ coverageDir, rules });
 ```
 */
export async function aggregateFunctionCoverage({
  coverageDir,
  rules,
}: {
  readonly coverageDir: string;
  readonly rules: FunctionTargetRules;
},): Promise<CoverageCounts> {
  /**
   Coverage JSON file names in the directory.
   */
  const entries = await readdir(coverageDir,);
  /**
   Parsed coverage for every process, read concurrently.
   */
  const coverages = await Promise.all(
    entries
      .filter(function isJson(name: string,): boolean {
        return name.endsWith('.json',);
      },)
      .map(function readEntry(name: string,): Promise<V8Coverage> {
        return readCoverage(join(
          coverageDir,
          name,
        ),);
      },),
  );
  /**
   Accumulated maximum covered-function count per file.
   */
  const counts = new Map<string, number>();
  for (const coverage of coverages)
    for (const script of coverage.result) {
      /**
       Gate-target path for this script, if any.
       */
      const relativePath = packageRelative({
        url: script.url,
        sourceMarker: rules.sourceMarker,
      },);
      if (isTarget({
        relativePath,
        excludedSourcePaths: rules.excludedSourcePaths,
      },))
        counts.set(
          relativePath,
          Math.max(
            counts.get(relativePath,) ?? 0,
            coveredFunctions(script,),
          ),
        );
    }
  return Object.fromEntries(
    [...counts.entries(),].toSorted(function byKey(
      left: CountEntry,
      right: CountEntry,
    ): number {
      return left[0]
        .localeCompare(right[0],);
    },),
  );
}

//endregion Aggregation
