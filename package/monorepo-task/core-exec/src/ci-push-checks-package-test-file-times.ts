/**
 One package's unit test file times: its measured clock time, the time one file takes when a run measured it, and the
 share a file without a known time gets of what its package's known files leave, in the same unit of seconds it runs.

 Imports only `node:` modules and sibling files that do, because the plan and the job run it with the runner's own Node.

 @module
 */

import {
  TESTED_PACKAGE_FILE_MILLISECONDS,
} from './ci-push-checks-tested-package-file-times.data.ts';
import {
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';
import {
  PACKAGE_TESTS_RUNNER_PROCESSORS,
  unitTestFilesAtATime,
} from './root-unit-test-discovery-workers.ts';

//region Constants

/**
 What one package's type check adds to its estimated time: the median Pants run of a type check target in the legs of run
 51696884631, about a fifth of it the compiler and the rest Pants. The measured package times hold none of it.
 */
export const TYPE_CHECK_MILLISECONDS: number = 2_200;

//endregion Constants

//region Reading one package's times

/**
 The measured time of one package's builds and tests, without its type check.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 packageMeasuredMillisecondsOf({ folder: 'package/mvm/cli' });
 ```
 */
export function packageMeasuredMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return TESTED_PACKAGE_MILLISECONDS.get(folder,) ?? DEFAULT_TESTED_PACKAGE_MILLISECONDS;
}

/**
 The measured time of one package's build and tests, or the default for a package no run has measured, with its type
 check.

 @param folder - the package folder

 @returns the time in milliseconds

 @example
 ```ts
 testedPackageMillisecondsOf({ folder: 'package/a/core' });
 ```
 */
export function testedPackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return packageMeasuredMillisecondsOf({ folder, },) + TYPE_CHECK_MILLISECONDS;
}

/**
 How many of a package's files the discovery program runs at a time on the job's machine.

 @param fileCount - how many unit test files the package holds

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns worker count, at least one

 @example
 ```ts
 packageFilesAtATime({ fileCount: 213 }); // 4
 ```
 */
function packageFilesAtATime({
  fileCount,
  filesAtATime,
}: {
  readonly fileCount: number;
  readonly filesAtATime: number;
},): number {
  return unitTestFilesAtATime({
    processors: filesAtATime,
    fileCount,
  },);
}

/**
 The average file time of one package when none of its files has a known time: the package's measured clock time converted
 to the seconds its files run, divided by how many unit test files it holds.

 @param folder - the package folder

 @param fileCount - how many unit test files the package holds

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns the average file time in milliseconds

 @example
 ```ts
 averageFileMillisecondsOf({ folder: 'package/a/core', fileCount: 2 });
 ```
 */
export function averageFileMillisecondsOf({
  folder,
  fileCount,
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly fileCount: number;
  readonly filesAtATime?: number;
},): number {
  /**
   How many of the package's files run at a time.
   */
  const workers = packageFilesAtATime({
    fileCount,
    filesAtATime,
  },);
  return Math.round((packageMeasuredMillisecondsOf({ folder, },) * workers) / Math.max(
    1,
    fileCount,
  ),);
}

/**
 The time one file without a known time gets: its share of what its package's known files leave, in the unit of the
 seconds a file runs. The package's measured clock time times how many files run at a time is what its files take
 together; the known files' times are taken out and the rest divided among the files without one.

 @param folder - the package folder

 @param files - every active unit test file of the package, relative to its folder

 @param fileTimes - the last known file times by package folder and file

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns the share in milliseconds, zero when every file has a known time

 @example
 ```ts
 unknownFileMillisecondsOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'] });
 ```
 */
export function unknownFileMillisecondsOf({
  folder,
  files,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly filesAtATime?: number;
},): number {
  /**
   The package's known file times, when it has any.
   */
  const known = fileTimes.get(folder,);
  /**
   How many of the package's files have no known time.
   */
  const unknownCount = files
    .filter(function isUnknown(file: string,): boolean {
      return known?.get(file,) === undefined;
    },)
    .length;
  /**
   The time the package's known files take together.
   */
  const knownMilliseconds = files.reduce(
    function addKnownTime(
      sum: number,
      file: string,
    ): number {
      return sum + (known?.get(file,) ?? 0);
    },
    0,
  );
  if (unknownCount === 0) return 0;
  /**
   How many of the package's files run at a time.
   */
  const workers = packageFilesAtATime({
    fileCount: files.length,
    filesAtATime,
  },);
  /**
   The package's file time together, in the seconds its files run.
   */
  const totalMilliseconds = packageMeasuredMillisecondsOf({ folder, },) * workers;
  /**
   What the known files leave for the files without a time.
   */
  const leftMilliseconds = Math.max(
    0,
    totalMilliseconds - knownMilliseconds,
  );
  return Math.round(leftMilliseconds / unknownCount,);
}

/**
 One file's estimated time: its last known time, or its share of what its package's known files leave when no run has
 measured it.

 @param folder - the package folder

 @param file - the test file relative to the package folder

 @param fileCount - how many unit test files the package holds

 @param fileTimes - the last known file times by package folder and file

 @param files - every active unit test file of the package, when known

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns the time in milliseconds

 @example
 ```ts
 fileMillisecondsOf({ folder: 'package/a/core', file: 'src/a.unit.test.ts', fileCount: 2 });
 ```
 */
export function fileMillisecondsOf({
  folder,
  file,
  fileCount,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  files,
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly file: string;
  readonly fileCount: number;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly files?: readonly string[];
  readonly filesAtATime?: number;
},): number {
  /**
   The measured time of this file, when a run measured it.
   */
  const measured = fileTimes.get(folder,)
    ?.get(file,);
  if (measured !== undefined) return measured;
  if (files !== undefined) {
    return unknownFileMillisecondsOf({
      folder,
      files,
      fileTimes,
      filesAtATime,
    },);
  }
  /**
   The package's known file times, when it has any.
   */
  const known = fileTimes.get(folder,);
  /**
   The known files' count and time together.
   */
  const knownCount = known?.size ?? 0;
  /**
   The time the package's known files take together.
   */
  const knownMilliseconds = [...(known?.values() ?? [])].reduce(
    function addTime(
      sum: number,
      time: number,
    ): number {
      return sum + time;
    },
    0,
  );
  /**
   How many files of the package have no known time.
   */
  const unknownCount = fileCount - knownCount;
  if (unknownCount <= 0) {
    return averageFileMillisecondsOf({
      folder,
      fileCount,
      filesAtATime,
    },);
  }
  /**
   How many of the package's files run at a time.
   */
  const workers = packageFilesAtATime({
    fileCount,
    filesAtATime,
  },);
  /**
   What the known files leave for the files without a time.
   */
  const leftMilliseconds = Math.max(
    0,
    (packageMeasuredMillisecondsOf({ folder, },) * workers) - knownMilliseconds,
  );
  return Math.round(leftMilliseconds / unknownCount,);
}

/**
 The files in the order the discovery program should start them: the longest measured time first so a slow file does not
 start after the others have taken the workers, ties by path.

 @param folder - the package folder

 @param files - the package's unit test files, relative to its folder

 @param fileTimes - the last known file times by package folder and file

 @returns the files, longest first

 @example
 ```ts
 longestFirstFilesOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'] });
 ```
 */
export function longestFirstFilesOf({
  folder,
  files,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
},): readonly string[] {
  /**
   The package's known file times, when it has any.
   */
  const known = fileTimes.get(folder,);
  return [...files,]
    .toSorted(function longestFirst(
      left: string,
      right: string,
    ): number {
      /**
       The difference between the two files' known times.
       */
      const difference = (known?.get(right,) ?? 0) - (known?.get(left,) ?? 0);
      if (difference !== 0) return difference;
      return left.localeCompare(right,);
    },);
}

//endregion Reading one package's times
