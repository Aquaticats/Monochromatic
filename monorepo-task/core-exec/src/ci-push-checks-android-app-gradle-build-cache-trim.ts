/**
 Trims the Android app's local Gradle build cache folder to the entries one build used or wrote.

 Gradle's info-level log names every cache entry it loads or stores. A file in the cache folder stays only when its
 name is one of those, or when it is Gradle's own metadata: `gc.properties` and the `*.lock` files. Every other file
 the restored entry held is removed before the cache is saved, and the helper reports how many files and bytes it kept
 and removed.

 Imports only `node:` modules, because the workflow runs the step program before any dependency is installed, on the
 runner's own Node.

 @module
 */

import {
  readdir,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Names

/**
 The metadata file Gradle keeps in the local build cache folder, which is not a cache entry.
 */
const GRADLE_METADATA_FILE = 'gc.properties';

/**
 What Gradle's lock files in the cache folder end with.
 */
const GRADLE_LOCK_FILE_ENDING = '.lock';

//endregion Names

//region Shapes

/**
 What trimming the local build cache folder kept and removed.
 */
export type GradleBuildCacheTrim = {
  /**
   The names of the files left in the folder.
   */
  readonly kept: readonly string[];
  /**
   The names of the files removed from the folder.
   */
  readonly removed: readonly string[];
  /**
   The total size of the files left, in bytes.
   */
  readonly keptBytes: number;
  /**
   The total size of the files removed, in bytes.
   */
  readonly removedBytes: number;
};

/**
 What became of one file in the local build cache folder.
 */
type GradleBuildCacheFileOutcome = {
  /**
   The file's name.
   */
  readonly name: string;
  /**
   Whether the file stays.
   */
  readonly kept: boolean;
  /**
   How big the file is, in bytes.
   */
  readonly bytes: number;
};

//endregion Shapes

//region Trimming

/**
 Whether a file in the local build cache folder stays: a cache entry this build used or wrote, or Gradle's metadata.

 @param name - the file's name

 @param used - the cache entry names this build loaded or stored

 @returns whether the file stays

 @example
 ```ts
 keepsGradleBuildCacheFile({ name: 'gc.properties', used: new Set() }); // true
 ```
 */
function keepsGradleBuildCacheFile({
  name,
  used,
}: {
  readonly name: string;
  readonly used: ReadonlySet<string>;
},): boolean {
  return used.has(name,)
    || (name === GRADLE_METADATA_FILE)
    || name.endsWith(GRADLE_LOCK_FILE_ENDING,);
}

/**
 Removes every file from the local build cache folder except the entries this build used or wrote and Gradle's metadata.

 @param directory - the local build cache folder

 @param entryNames - the cache entry names Gradle logged as loaded or stored during the build

 @returns the kept and removed file names and their byte sizes

 @example
 ```ts
 await trimGradleBuildCacheToUses({ directory: '/home/runner/.gradle/caches/build-cache-1', entryNames: ['a'] });
 ```
 */
export async function trimGradleBuildCacheToUses({
  directory,
  entryNames,
}: {
  readonly directory: string;
  readonly entryNames: readonly string[];
},): Promise<GradleBuildCacheTrim> {
  /**
   The entry names this build used or wrote.
   */
  const used = new Set(entryNames,);
  /**
   The folder's entries.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   What became of each entry.
   */
  const outcomes: readonly GradleBuildCacheFileOutcome[] = await Promise.all(entries.map(
    async function outcomeOf(entry,): Promise<GradleBuildCacheFileOutcome> {
      /**
       Where the entry sits.
       */
      const path = join(
        directory,
        entry.name,
      );
      /**
       How big the entry is, in bytes.
       */
      const bytes = entry.isFile() ? (await stat(path,)).size : 0;
      /**
       Whether the entry stays.
       */
      const kept = keepsGradleBuildCacheFile({
        name: entry.name,
        used,
      },);
      if (!kept) {
        await rm(
          path,
          {
            recursive: true,
            force: true,
          },
        );
      }
      return {
        name: entry.name,
        kept,
        bytes,
      };
    },
  ),);
  /**
   The outcomes of the files that stay.
   */
  const keptOutcomes = outcomes.filter(function wasKept(outcome: GradleBuildCacheFileOutcome,): boolean {
    return outcome.kept;
  },);
  /**
   The outcomes of the files that are removed.
   */
  const removedOutcomes = outcomes.filter(function wasRemoved(outcome: GradleBuildCacheFileOutcome,): boolean {
    return !outcome.kept;
  },);
  return {
    kept: keptOutcomes.map(function nameOf(outcome: GradleBuildCacheFileOutcome,): string {
      return outcome.name;
    },)
      .toSorted(),
    removed: removedOutcomes.map(function nameOf(outcome: GradleBuildCacheFileOutcome,): string {
      return outcome.name;
    },)
      .toSorted(),
    keptBytes: keptOutcomes.reduce(
      function addBytes(
        sum: number,
        outcome: GradleBuildCacheFileOutcome,
      ): number {
        return sum + outcome.bytes;
      },
      0,
    ),
    removedBytes: removedOutcomes.reduce(
      function addBytes(
        sum: number,
        outcome: GradleBuildCacheFileOutcome,
      ): number {
        return sum + outcome.bytes;
      },
      0,
    ),
  };
}

//endregion Trimming
