/**
 Dividing one package's unit test files into parts: how many parts its measured file times need, which files each part
 holds, and the check that every file is in exactly one part.

 Every file time is in one unit, the seconds the file runs; a file without a known time counts as the average of its
 package's known files. A package whose file times stay under the target stays whole, so the
 check treats all other packages as before. A package over the target is packed longest first, and no part holds more
 measured file time than the slowest file or the target, whichever is more. A part's time on the clock is the greater of
 its slowest file and its file sum divided by how many files the discovery program runs at a time on the job's machine,
 plus what the package has beside its unit test files when the first part runs that.

 @module
 */

import {
  PACKAGE_TESTS_RUNNER_PROCESSORS,
  unitTestFilesAtATime,
} from './root-unit-test-discovery-workers.ts';

//region Constants

/**
 The sum of file run seconds one part of a package's unit test files aims for: 16 minutes, which are four on the clock of
 GitHub's four-processor runners. Measured on 2026-12-25 in run 51901013856, the 213 files of `package/mvm/cli` took
 about 1,860 processor seconds and the slowest of them 93 s, so that package runs in parts of at most four minutes. The
 226 files of `package/monorepo-task/core-exec` took 596 s and stay whole, because every part builds what the package needs
 once more, which took that package as long as its tests.
 */
export const PACKAGE_PART_TARGET_MILLISECONDS: number = 960_000;

//endregion Constants

//region The parts

/**
 One file with its estimated time.
 */
type TimedFile = {
  /**
   The file relative to its package folder.
   */
  readonly file: string;
  /**
   Its last known or average time, in milliseconds.
   */
  readonly milliseconds: number;
};

/**
 One part's files and their time while packing runs.
 */
type PackingBin = {
  /**
   The files placed in this part so far.
   */
  readonly items: readonly TimedFile[];
  /**
   Their time together, in milliseconds.
   */
  readonly load: number;
};

/**
 One part of a package's unit test files.
 */
export type PackageTestPart = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The part's one-based number.
   */
  readonly index: number;
  /**
   How many parts the package has.
   */
  readonly total: number;
  /**
   The part's unit test files, relative to the package folder, sorted by path.
   */
  readonly files: readonly string[];
  /**
   How long the part's files take together when run one after another, in milliseconds.
   */
  readonly fileMilliseconds: number;
  /**
   The slowest file of the part, relative to the package folder.
   */
  readonly longestFile: string;
  /**
   The slowest file's time, in milliseconds.
   */
  readonly longestFileMilliseconds: number;
  /**
   Whether this part also runs what the package has beside its unit test files.
   */
  readonly includesOtherWork: boolean;
  /**
   The part's estimated time for the machine that runs it: the greater of its slowest file's time and its files' time
   divided by how many files the discovery program runs at a time, plus what the package has beside its unit test files
   when this part runs that, in milliseconds.
   */
  readonly milliseconds: number;
};

/**
 One package's unit test files divided into parts, or left whole under the target.
 */
export type PackageTestPartition = {
  /**
   Whether the package is over the target and runs in several parts.
   */
  readonly split: boolean;
  /**
   The parts, empty when the package stays whole.
   */
  readonly parts: readonly PackageTestPart[];
};

/**
 One package's unit test files divided into parts by their estimated times.

 Every part holds at most the part target or the slowest file, whichever is more, of its files' time; at least two parts
 hold one file each, so a package of one file stays whole. The first part carries what the package has beside its unit
 test files; its files are packed without that time so the bound above holds for every part's files.

 @param folder - the package folder

 @param files - the package's unit test files, relative to its folder

 @param fileMillisecondsOf - the estimated time of one file

 @param nonFileMilliseconds - what the package has beside its unit test files, added to the first part's time

 @param targetMilliseconds - the file time one part aims for

 @param filesAtATime - processors the discovery program may use on the job's machine

 @returns the parts, or a partition that is not split

 @example
 ```ts
 partitionOfPackageTestFiles({
   folder: 'package/a/core',
   files: ['src/a.unit.test.ts'],
   fileMillisecondsOf: () => 10_000,
   nonFileMilliseconds: 1_000,
   targetMilliseconds: PACKAGE_PART_TARGET_MILLISECONDS,
 });
 ```
 */
export function partitionOfPackageTestFiles({
  folder,
  files,
  fileMillisecondsOf,
  nonFileMilliseconds,
  targetMilliseconds,
  filesAtATime = PACKAGE_TESTS_RUNNER_PROCESSORS,
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly fileMillisecondsOf: (file: string,) => number;
  readonly nonFileMilliseconds: number;
  readonly targetMilliseconds: number;
  readonly filesAtATime?: number;
},): PackageTestPartition {
  if (files.length < 2) return {
    split: false,
    parts: [],
  };
  /**
   Each file with its estimated time.
   */
  const timed: readonly TimedFile[] = files
    .map(function timeOfFile(file: string,): TimedFile {
      return {
        file,
        milliseconds: fileMillisecondsOf(file,),
      };
    },)
    .toSorted(function longestFirst(
      left: TimedFile,
      right: TimedFile,
    ): number {
      /**
       The difference between the two files' times.
       */
      const difference = right.milliseconds - left.milliseconds;
      if (difference !== 0) return difference;
      return left.file
        .localeCompare(right.file,);
    },);
  /**
   The time all the files take together.
   */
  const sum = timed.reduce(
    function addTime(
      total: number,
      item: TimedFile,
    ): number {
      return total + item.milliseconds;
    },
    0,
  );
  if (sum <= targetMilliseconds) return {
    split: false,
    parts: [],
  };
  /**
   The slowest file's time.
   */
  const slowest = timed[0]
    ?.milliseconds
    ?? 0;
  /**
   The most file time one part may hold.
   */
  const capacity = Math.max(
    targetMilliseconds,
    slowest,
  );
  /**
   How many parts the files' sum and the target ask for, and no more than there are files.
   */
  const asked = Math.min(
    files.length,
    Math.max(
      2,
      Math.ceil(sum / targetMilliseconds,),
    ),
  );
  /**
   Each part's files and their time while packing starts.
   */
  const bins: PackingBin[] = Array.from(
    { length: asked, },
    function emptyBin(): PackingBin {
      return {
        items: [],
        load: 0,
      };
    },
  );
  for (const item of timed) {
    /**
     The lightest bin this file fits in, ties going to the lower index.
     */
    let chosen = -1;
    for (let at = 0; at < bins.length; at += 1) {
      /**
       The bin at this index.
       */
      const bin = bins[at];
      if (bin === undefined) continue;
      if ((bin.load + item.milliseconds) > capacity) continue;
      if ((chosen === (-1)) || (bin.load < (bins[chosen]
        ?.load
        ?? Number.POSITIVE_INFINITY))) chosen = at;
    }
    if (chosen === (-1)) {
      bins.push({
        items: [item,],
        load: item.milliseconds,
      },);
      continue;
    }
    /**
     The chosen bin, which the loop just confirmed.
     */
    const bin = bins[chosen];
    if (bin === undefined) throw new Error(`part index ${String(chosen,)} is outside ${String(bins.length,)} parts`,);
    bins[chosen] = {
      items: [
        ...bin.items,
        item,
      ],
      load: bin.load + item.milliseconds,
    };
  }
  /**
   How many parts there are.
   */
  const total = bins.length;
  return {
    split: true,
    parts: bins.map(function partOfBin(
      bin: PackingBin,
      at: number,
    ): PackageTestPart {
      /**
       The files of this part, sorted by path.
       */
      const partFiles = bin.items
        .map(function fileOf(item: TimedFile,): string {
          return item.file;
        },)
        .toSorted(function byPath(
          left: string,
          right: string,
        ): number {
          return left.localeCompare(right,);
        },);
      /**
       The slowest file of this part.
       */
      const [longest,] = bin.items
        .toSorted(function longestFirst(
          left: TimedFile,
          right: TimedFile,
        ): number {
          /**
           The difference between the two files' times.
           */
          const difference = right.milliseconds - left.milliseconds;
          if (difference !== 0) return difference;
          return left.file
            .localeCompare(right.file,);
        },);
      /**
       The part's one-based number.
       */
      const index = at + 1;
      /**
       Whether this part runs what the package has beside its unit test files.
       */
      const includesOtherWork = index === 1;
      /**
       How many of this part's files the discovery program runs at a time.
       */
      const workers = unitTestFilesAtATime({
        processors: filesAtATime,
        fileCount: partFiles.length,
      },);
      /**
       The part's estimated time on the clock from its files, never less than its slowest file.
       */
      const clockMilliseconds = Math.max(
        longest?.milliseconds ?? 0,
        bin.load / workers,
      );
      return {
        folder,
        index,
        total,
        files: partFiles,
        fileMilliseconds: bin.load,
        longestFile: longest?.file ?? '',
        longestFileMilliseconds: longest?.milliseconds ?? 0,
        includesOtherWork,
        milliseconds: clockMilliseconds + (includesOtherWork ? nonFileMilliseconds : 0),
      };
    },),
  };
}

//endregion The parts

//region Checking the parts together

/**
 Why a set of parts does not hold every one of a package's unit test files exactly once: a file in no part, a file in two
 parts, a part naming a file that is no unit test file of the package, or a part with no files.

 @param files - every unit test file of the package, relative to its folder

 @param parts - the parts to check together

 @returns each problem, empty when every file is in exactly one part and every part has a file

 @example
 ```ts
 partitionProblemsOf({ files: ['src/a.unit.test.ts'], parts: [] }); // ['src/a.unit.test.ts is in no part']
 ```
 */
export function partitionProblemsOf({
  files,
  parts,
}: {
  readonly files: readonly string[];
  readonly parts: readonly PackageTestPart[];
},): readonly string[] {
  /**
   Every file the package holds.
   */
  const known = new Set(files,);
  /**
   Where each file was seen, by its name.
   */
  const seen = new Map<string, number>();
  /**
   The problems found so far.
   */
  const problems: string[] = [];
  for (const part of parts) {
    /**
     The files this part runs.
     */
    const partFiles = part.files;
    if (partFiles.length === 0) {
      problems.push(`part ${String(part.index,)}/${String(part.total,)} of ${part.folder} has no files`,);
      continue;
    }
    for (const file of partFiles) {
      if (!known.has(file,)) {
        problems.push(`${file} of part ${String(part.index,)}/${String(part.total,)} of ${part.folder} is no unit test file of the package`,);
        continue;
      }
      /**
       The earlier part that already held this file, when one did.
       */
      const earlier = seen.get(file,);
      if (earlier !== undefined) {
        problems.push(`${file} is in parts ${String(earlier,)} and ${String(part.index,)} of ${part.folder}`,);
        continue;
      }
      seen.set(
        file,
        part.index,
      );
    }
  }
  for (const file of files) {
    if (!seen.has(file,)) problems.push(`${file} is in no part of the package`,);
  }
  return problems;
}

//endregion Checking the parts together
