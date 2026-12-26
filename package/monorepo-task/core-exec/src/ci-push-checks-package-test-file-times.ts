/**
 One package's unit test file times: its measured clock time, the time one file takes when a run measured it, and the
 time a file counts as that no run has measured, in the same unit of seconds it runs.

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
 The time one file without a known time counts as: the average of its package's known files, or, when the package has
 none, the package's measured time shared by all its files. What the known files leave of the package's measured time is
 no answer, because that time holds the package's builds too: three new files of `package/monorepo-task/core-exec` would
 have counted 213 s each, where its 226 measured files take 2.6 s on average.

 @param folder - the package folder

 @param fileCount - how many unit test files the package holds

 @param fileTimes - the last known file times by package folder and file

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns the time in milliseconds

 @example
 ```ts
 unknownFileMillisecondsOf({ folder: 'package/a/core', fileCount: 2 });
 ```
 */
export function unknownFileMillisecondsOf({
  folder,
  fileCount,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly fileCount: number;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly filesAtATime?: number;
},): number {
  /**
   The times of the package's measured files.
   */
  const known = [...(fileTimes.get(folder,) ?? new Map<string, number>()).values(),];
  if (known.length === 0) {
    return averageFileMillisecondsOf({
      folder,
      fileCount,
      filesAtATime,
    },);
  }
  /**
   What the measured files take together.
   */
  const together = known.reduce(
    function addTime(
      sum: number,
      time: number,
    ): number {
      return sum + time;
    },
    0,
  );
  return Math.round(together / known.length,);
}

/**
 One file's estimated time: its last known time, or what a file of its package counts as when no run has measured it.

 @param folder - the package folder

 @param file - the test file relative to the package folder

 @param fileCount - how many unit test files the package holds

 @param fileTimes - the last known file times by package folder and file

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
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly file: string;
  readonly fileCount: number;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly filesAtATime?: number;
},): number {
  /**
   The measured time of this file, when a run measured it.
   */
  const measured = fileTimes.get(folder,)
    ?.get(file,);
  if (measured !== undefined) return measured;
  return unknownFileMillisecondsOf({
    folder,
    fileCount,
    fileTimes,
    filesAtATime,
  },);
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
