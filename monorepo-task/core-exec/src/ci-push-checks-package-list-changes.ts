/**
 What a change of a list with one entry for each package or task reaches: the packages its changed entries name.

 A list of measured times only divides work over machines and says nothing of a package, so its change reaches none.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { isAmongSharedPaths, } from './ci-push-checks-per-package-selection.ts';
import {
  changedFoldersOfLinterConfigTexts,
  changedFoldersOfListTexts,
} from './ci-push-checks-package-list-texts.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type CommitTextReader,
} from './ci-push-checks-types.ts';

export {
  changedFoldersOfLinterConfigTexts,
  changedFoldersOfListTexts,
} from './ci-push-checks-package-list-texts.ts';

//region Which lists are read

/**
 The lists the jobs load whose entries name packages, tasks or crates.
 */
export const PACKAGE_LIST_DATA_PATHS: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-fuzz.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-no-job-runs-groups.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-run-as-program.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',
];

/**
 The name of a linter configuration, whose blocks name package files.
 */
const LINTER_CONFIGURATION_NAME = 'monochromatic-lint.config.jsonc';

/**
 How the name of a list of measured times ends.
 */
const MEASURED_TIMES_END = '-times.data.json';

/**
 What the changed lists of one range choose.
 */
export type PackageListChanges = {
  /**
   The changed lists that no longer choose every package.
   */
  readonly readPaths: ReadonlySet<string>;
  /**
   The package folders their changed entries name.
   */
  readonly listed: readonly string[];
  /**
   The package folders each followed list's changed entries name, by path.
   */
  readonly foldersByPath: ReadonlyMap<string, readonly string[]>;
};

/**
 Whether one path is a list whose change is judged here.

 @param path - repository-relative path

 @returns whether it is a list of packages or of measured times

 @example
 ```ts
 isReadList('package/monorepo-task/core-exec/src/ci-push-checks-fuzz.data.ts'); // true
 ```
 */
export function isReadList(path: string,): boolean {
  return PACKAGE_LIST_DATA_PATHS.includes(path,)
    || path.endsWith(MEASURED_TIMES_END,)
    || (path === LINTER_CONFIGURATION_NAME)
    || path.endsWith(`/${LINTER_CONFIGURATION_NAME}`,);
}

//endregion Which lists are read


//region Reading one range's lists

/**
 The changed lists among a check's shared inputs, each read by its entries.

 @param paths - the changed paths of the range

 @param sharedPatterns - the check's shared input patterns

 @param jobFiles - the files the check's job runs, when they are not among the patterns

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param linterConfigurationRule - the one linter rule whose configuration changes count, left out for every block

 @returns the lists that no longer choose every package, and the folders they name

 @example
 ```ts
 await packageListChangesAmongShared({ paths, sharedPatterns, start, headCommit, textAt });
 ```
 */
export async function packageListChangesAmongShared({
  paths,
  sharedPatterns,
  jobFiles = [],
  start,
  headCommit,
  textAt,
  linterConfigurationRule,
}: {
  readonly paths: readonly string[];
  readonly sharedPatterns: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly linterConfigurationRule?: string;
},): Promise<PackageListChanges> {
  if (start === WHOLE_TREE_START) return {
    readPaths: new Set(),
    listed: [],
    foldersByPath: new Map(),
  };
  /**
   The changed lists this check's job loads.
   */
  const changedLists = paths.filter(function isLoadedList(path: string,): boolean {
    return isReadList(path,)
      && (jobFiles.includes(path,) || sharedPatterns.includes(path,));
  },);
  /**
   What each of them names, or nothing for one that could not be followed.
   */
  const readings = await Promise.all(changedLists.map(async function readList(path: string,): Promise<{
    readonly path: string;
    readonly folders: Absence<readonly string[]>;
  }> {
    if (path.endsWith(MEASURED_TIMES_END,)) return {
      path,
      folders: present([],),
    };
    /**
     The list at both ends of the range.
     */
    const [
      before,
      after,
    ] = await Promise.all([
      textAt({
        commit: start,
        path,
      },),
      textAt({
        commit: headCommit,
        path,
      },),
    ],);
    return {
      path,
      folders: (before === '') || (after === '')
        // A list a job file names that one side lacks is a new or removed program file, which the job-file sample
        // covers; a list in a shared pattern that one side lacks keeps every package.
        ? ((jobFiles.includes(path,) && (!isAmongSharedPaths({
          path,
          patterns: sharedPatterns,
        },)))
          ? present([],)
          : NOTHING_FOUND)
        : (path === LINTER_CONFIGURATION_NAME) || path.endsWith(`/${LINTER_CONFIGURATION_NAME}`,)
          ? changedFoldersOfLinterConfigTexts({
            before,
            after,
            ...(linterConfigurationRule === undefined ? {} : { rule: linterConfigurationRule, }),
          },)
          : await changedFoldersOfListTexts({
            before,
            after,
          },),
    };
  },),);
  /**
   The lists that could be followed.
   */
  const followed = readings.flatMap(function followedOf({
    path,
    folders,
  },): readonly {
    readonly path: string;
    readonly folders: readonly string[];
  }[] {
    return folders.present
      ? [
        {
          path,
          folders: folders.value,
        },
      ]
      : [];
  },);
  return {
    readPaths: new Set(followed.map(function pathOf({ path, },): string {
      return path;
    },),),
    listed: [
      ...new Set(followed.flatMap(function foldersOf({ folders, },): readonly string[] {
        return folders;
      },),),
    ],
    foldersByPath: new Map(followed.map(function entryOf(
      {
        path,
        folders,
      }: {
        readonly path: string;
        readonly folders: readonly string[];
      },
    ): readonly [
      string,
      readonly string[],
    ] {
      return [
        path,
        folders,
      ];
    },),),
  };
}

//endregion Reading one range's lists
