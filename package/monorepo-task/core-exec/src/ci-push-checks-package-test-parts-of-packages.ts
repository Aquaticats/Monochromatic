/**
 One package's unit test files as the package tests check runs them: which files a package holds, their last known or
 average times, and the work items that are whole packages or parts of a package divided by time.

 Imports only `node:` modules and sibling files that do, because the plan and the job run it with the runner's own Node.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- the plan sizes and fills shards synchronously from a few test file names, before any work starts. */

import { globSync, } from 'node:fs';
import { join, } from 'node:path';

import {
  partitionOfPackageTestFiles,
  partitionProblemsOf,
  PACKAGE_PART_TARGET_MILLISECONDS,
  type PackageTestPartition,
} from './ci-push-checks-package-test-parts.ts';
import {
  TESTED_PACKAGE_FILE_MILLISECONDS,
  type JobLogFileTime,
} from './ci-push-checks-tested-package-file-times.data.ts';
import {
  DEFAULT_TESTED_PACKAGE_MILLISECONDS,
  TESTED_PACKAGE_MILLISECONDS,
} from './ci-push-checks-tested-package-times.data.ts';

//region Constants

/**
 What one package's type check adds to its estimated time: the median Pants run of a type check target in the legs of run
 51696884631, about a fifth of it the compiler and the rest Pants. The measured package times hold none of it.
 */
export const TYPE_CHECK_MILLISECONDS: number = 2_200;

//endregion Constants

//region Reading one package's unit test files and times

/**
 Whether one test file lies in the paused or deprecated trees, which no check runs.

 @param file - path relative to the package folder, with forward slashes

 @returns whether the file is inactive history

 @example
 ```ts
 isInactiveTestFile('src/deprecated/a.unit.test.ts'); // true
 ```
 */
function isInactiveTestFile(file: string,): boolean {
  return file.includes('/deprecated/',)
    || file.startsWith('package-deprecated/',)
    || file.includes('/package-deprecated/',)
    || file.startsWith('package-paused/',)
    || file.includes('/package-paused/',);
}

/**
 Whether a folder name is a dependency folder no test file search enters.

 @param name - directory name offered to the exclusion

 @returns whether it names node_modules

 @example
 ```ts
 isNodeModules('node_modules'); // true
 ```
 */
function isNodeModules(name: string,): boolean {
  return name.includes('node_modules',);
}

/**
 The package's active TypeScript unit test files, relative to its folder, sorted by path.

 @param folder - the package folder

 @param cwd - the checkout root

 @returns each unit test file, relative to the package folder

 @example
 ```ts
 unitTestFilesOfPackage({ folder: 'package/mvm/cli', cwd: process.cwd() });
 ```
 */
export function unitTestFilesOfPackage({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): readonly string[] {
  return globSync(
    '**/*.unit.test.ts',
    {
      cwd: join(
        cwd,
        folder,
      ),
      exclude: isNodeModules,
    },
  )
    .map(function forwardSlashes(file: string,): string {
      return file.split('\\',)
        .join('/',);
    },)
    .filter(function isActive(file: string,): boolean {
      return (!isInactiveTestFile(file,)) && (!file.includes('.expensive.',));
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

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
 The average file time of one package: its measured build and test time divided by how many unit test files it holds.

 @param folder - the package folder

 @param fileCount - how many unit test files the package holds

 @returns the average file time in milliseconds

 @example
 ```ts
 averageFileMillisecondsOf({ folder: 'package/a/core', fileCount: 2 });
 ```
 */
export function averageFileMillisecondsOf({
  folder,
  fileCount,
}: {
  readonly folder: string;
  readonly fileCount: number;
},): number {
  return Math.round(packageMeasuredMillisecondsOf({ folder, },) / Math.max(
    1,
    fileCount,
  ),);
}

/**
 One file's estimated time: its last known time, or the average file time of its package when no run has measured it.

 @param folder - the package folder

 @param file - the test file relative to the package folder

 @param fileCount - how many unit test files the package holds

 @param fileTimes - the last known file times by package folder and file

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
}: {
  readonly folder: string;
  readonly file: string;
  readonly fileCount: number;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
},): number {
  /**
   The measured time of this file, when a run measured it.
   */
  const measured = fileTimes.get(folder,)
    ?.get(file,);
  if (measured !== undefined) return measured;
  return averageFileMillisecondsOf({
    folder,
    fileCount,
  },);
}

/**
 One package's unit test files and how they are divided, computed together so the times are read once.

 @param folder - the package folder

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns the package's files and its partition

 @example
 ```ts
 packageTestPartitionOf({ folder: 'package/mvm/cli', cwd: process.cwd() });
 ```
 */
export function packageTestPartitionOf({
  folder,
  cwd,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  partitionOf = partitionOfPackageTestFiles,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly partitionOf?: typeof partitionOfPackageTestFiles;
},): {
  readonly folder: string;
  readonly files: readonly string[];
  readonly partition: PackageTestPartition;
} {
  /**
   Every active unit test file of the package.
   */
  const files = unitTestFilesOfPackage({
    folder,
    cwd,
  },);
  return {
    folder,
    files,
    partition: partitionOf({
      folder,
      files,
      fileMillisecondsOf: function timeOf(file: string,): number {
        return fileMillisecondsOf({
          folder,
          file,
          fileCount: files.length,
          fileTimes,
        },);
      },
      nonFileMilliseconds: TYPE_CHECK_MILLISECONDS,
      targetMilliseconds,
    },),
  };
}

//endregion Reading one package's unit test files and times

//region The work items

/**
 One thing one machine runs for a package: the whole package, or one part of a package divided by time.
 */
export type PackageTestWork = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The part's one-based number, one for a whole package.
   */
  readonly partIndex: number;
  /**
   How many parts the package has, one for a whole package.
   */
  readonly partCount: number;
  /**
   This part's unit test files, relative to the package folder.
   */
  readonly files: readonly string[];
  /**
   Whether this work also runs what the package has beside its unit test files.
   */
  readonly includesOtherWork: boolean;
  /**
   The part's estimated time for the machine that runs it, in milliseconds.
   */
  readonly milliseconds: number;
  /**
   The slowest file of the part, absent when the package holds no unit test file.
   */
  readonly longestFile?: string;
  /**
   The slowest file's time, in milliseconds, zero when the package holds no unit test file.
   */
  readonly longestFileMilliseconds: number;
};

/**
 The work items one package's unit test files make: the package whole when it stays under the target, otherwise each of
 its parts.

 @param folder - the package folder

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns one whole work item, or one for each part

 @example
 ```ts
 packageTestWorksOf({ folder: 'package/a/core', cwd: process.cwd() });
 ```
 */
export function packageTestWorksOf({
  folder,
  cwd,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
  partitionOf,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
  readonly partitionOf?: typeof partitionOfPackageTestFiles;
},): readonly PackageTestWork[] {
  /**
   The package's files and their partition.
   */
  const {
    files,
    partition,
  } = packageTestPartitionOf({
    folder,
    cwd,
    fileTimes,
    targetMilliseconds,
    ...(partitionOf === undefined ? {} : { partitionOf, }),
  },);
  if (!partition.split) {
    /**
     The slowest file of the whole package, when it has one.
     */
    const longest = files
      .map(function timedOf(file: string,): { readonly file: string; readonly milliseconds: number; } {
        return {
          file,
          milliseconds: fileMillisecondsOf({
            folder,
            file,
            fileCount: files.length,
            fileTimes,
          },),
        };
      },)
      .toSorted(function longestFirst(
        left,
        right,
      ): number {
        /**
         The difference between the two files' times.
         */
        const difference = right.milliseconds - left.milliseconds;
        if (difference !== 0) return difference;
        return left.file.localeCompare(right.file,);
      },)[0];
    return [
      {
        folder,
        partIndex: 1,
        partCount: 1,
        files,
        includesOtherWork: true,
        milliseconds: testedPackageMillisecondsOf({ folder, },),
        ...(longest === undefined ? {} : { longestFile: longest.file, }),
        longestFileMilliseconds: longest?.milliseconds ?? 0,
      },
    ];
  }
  /**
   Why the parts together do not hold every file exactly once.
   */
  const problems = partitionProblemsOf({
    files,
    parts: partition.parts,
  },);
  if (problems.length > 0) throw new Error(`package ${folder} parts do not divide its files: ${problems.join('; ',)}`,);
  return partition.parts.map(function workOfPart(part,) {
    return {
      folder,
      partIndex: part.index,
      partCount: part.total,
      files: part.files,
      includesOtherWork: part.includesOtherWork,
      milliseconds: part.milliseconds,
      longestFile: part.longestFile,
      longestFileMilliseconds: part.longestFileMilliseconds,
    };
  },);
}

/**
 What names one work item among a selection's work items.

 @param work - the work item

 @returns its package folder and, for a part, its part number

 @example
 ```ts
 workKeyOf({ folder: 'package/mvm/cli', partIndex: 1, partCount: 4 });
 ```
 */
export function workKeyOf(work: Pick<PackageTestWork, 'folder' | 'partIndex' | 'partCount'>,): string {
  if (work.partCount === 1) return work.folder;
  return `${work.folder}#${String(work.partIndex,)}/${String(work.partCount,)}`;
}

/**
 Every work item the selected packages make, ordered by package folder and part.

 @param folders - the selected package folders

 @param cwd - the checkout root

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns each work item

 @example
 ```ts
 packageTestWorksOfSelection({ folders: ['package/a/core'], cwd: process.cwd() });
 ```
 */
export function packageTestWorksOfSelection({
  folders,
  cwd,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
},): readonly PackageTestWork[] {
  return folders.flatMap(function worksOfFolder(folder: string,): readonly PackageTestWork[] {
    return packageTestWorksOf({
      folder,
      cwd,
      fileTimes,
      targetMilliseconds,
    },);
  },);
}

/**
 The work item a shard runs for one folder part, recomputed from the same files and times that sized the shards.

 @param folder - the package folder

 @param cwd - the checkout root

 @param partIndex - the part's one-based number

 @param partCount - how many parts the package has

 @param fileTimes - the last known file times by package folder and file

 @param targetMilliseconds - the wall time one part aims for

 @returns the work item

 @throws When the package's parts no longer match the part asked for

 @example
 ```ts
 packageTestWorkPartOf({ folder: 'package/a/core', cwd: process.cwd(), partIndex: 1, partCount: 1 });
 ```
 */
export function packageTestWorkPartOf({
  folder,
  cwd,
  partIndex,
  partCount,
  fileTimes = TESTED_PACKAGE_FILE_MILLISECONDS,
  targetMilliseconds = PACKAGE_PART_TARGET_MILLISECONDS,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly partIndex: number;
  readonly partCount: number;
  readonly fileTimes?: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly targetMilliseconds?: number;
},): PackageTestWork {
  /**
   The work items the package makes now.
   */
  const works = packageTestWorksOf({
    folder,
    cwd,
    fileTimes,
    targetMilliseconds,
  },);
  /**
   The work item this part names.
   */
  const found = works.find(function isThisPart(work: PackageTestWork,): boolean {
    return (work.partIndex === partIndex) && (work.partCount === partCount);
  },);
  if (found === undefined) {
    throw new Error(`package ${folder} has no part ${String(partIndex,)}/${String(partCount,)}: it now makes ${works.map(function keyOf(work) {
      return `${String(work.partIndex,)}/${String(work.partCount,)}`;
    },)
      .join(', ',)}`,);
  }
  return found;
}

/**
 The times of one job log as a table a test can read.

 @param times - the times a log named

 @returns the table by folder and file

 @example
 ```ts
 fileTimesOfLogTimes([{ folder: 'package/a/core', file: 'src/a.unit.test.ts', milliseconds: 1_000 }]);
 ```
 */
export function fileTimesOfLogTimes(times: readonly JobLogFileTime[],): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The table being filled.
   */
  const table = new Map<string, Map<string, number>>();
  for (const time of times) {
    /**
     The folder's files, made at its first time.
     */
    let files = table.get(time.folder,);
    if (files === undefined) {
      files = new Map();
      table.set(
        time.folder,
        files,
      );
    }
    files.set(
      time.file,
      time.milliseconds,
    );
  }
  return table;
}

//endregion The work items
