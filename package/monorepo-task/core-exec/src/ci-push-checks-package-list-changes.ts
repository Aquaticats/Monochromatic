/**
 What a change of a list with one entry for each package or task reaches: the packages its changed entries name.

 Both versions of the list are loaded as the module they are, which Node does without a build, because a list is data and
 imports nothing when it runs. An entry is compared as a whole but for its `reason`, which only a person reads, and the
 order of entries does not count. Whatever this cannot follow leaves the file among the shared inputs, which choose every
 package: a list that does not load, one that holds more than data, and a changed entry that names no package.

 A list of measured times only divides work over machines and says nothing of a package, so its change reaches none.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { stripTypeScriptTypes, } from 'node:module';

import { isAmongSharedPaths, } from './ci-push-checks-per-package-selection.ts';
import { stripJsonComments, } from './rust-closure-preparation-repository.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type CommitTextReader,
} from './ci-push-checks-types.ts';

//region Which lists are read

/**
 The lists the jobs load whose entries name packages, tasks or crates.
 */
export const PACKAGE_LIST_DATA_PATHS: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-fuzz.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-no-job-runs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-exemptions.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',
  'package/crate-release/cli/releasable-crates.json',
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
function isReadList(path: string,): boolean {
  return PACKAGE_LIST_DATA_PATHS.includes(path,)
    || path.endsWith(MEASURED_TIMES_END,)
    || (path === LINTER_CONFIGURATION_NAME) || path.endsWith(`/${LINTER_CONFIGURATION_NAME}`,);
}

//endregion Which lists are read

//region Comparing two versions of one list

/**
 The key of an entry's words for a person.
 */
const REASON_KEY = 'reason';

/**
 How many leading parts of a path name a package folder, as in `package/a/core`.
 */
const PACKAGE_FOLDER_PARTS = 3;

/**
 The characters that make a path a pattern over several packages.
 */
const PATTERN_CHARACTERS: readonly string[] = [
  '*',
  '?',
  '{',
];

/**
 Whether a value is an object as a literal writes it, and not one with a class of its own.

 @param value - the value

 @returns whether it is one

 @example
 ```ts
 isPlainObject({}); // true
 ```
 */
function isPlainObject(value: unknown,): value is object {
  return ((typeof value) === 'object')
    && (value !== null)
    && (Object.getPrototypeOf(value,) === Object.prototype);
}

/**
 What of one value is compared: nothing of an entry's reason, and everything else as it is.

 @param key - the key the value stands at

 @param value - the value

 @returns the value to compare

 @throws TypeError for what JSON would drop without a word: a function, a symbol, or an object with a class of its own,
   such as a map

 @example
 ```ts
 comparedValueOf({ key: 'reason', value: 'why' }); // undefined
 ```
 */
function comparedValueOf({
  key,
  value,
}: {
  readonly key: string;
  readonly value: unknown;
},): unknown {
  if (key === REASON_KEY) return undefined;
  if (((typeof value) === 'function') || ((typeof value) === 'symbol')) throw new TypeError(`${key} holds no data`,);
  if (((typeof value) !== 'object') || (value === null)) return value;
  if (Array.isArray(value,) || isPlainObject(value,)) return value;
  throw new TypeError(`${key} holds more than data`,);
}

/**
 The entries of one exported list: an array's items, a record's keys with their values, or the one value it is.

 @param list - the exported value

 @returns its entries

 @example
 ```ts
 itemsOf({ 'package/a/core': ['zig'] }); // [['package/a/core', ['zig']]]
 ```
 */
function itemsOf(list: unknown,): readonly unknown[] {
  if (Array.isArray(list,)) return list;
  if (isPlainObject(list,)) return Object.entries(list,);
  return [list,];
}

/**
 Every entry one version of a list holds, each as JSON with the name of the export it stands in.

 @param text - the module's text

 @returns the entries

 @throws Error when the text does not load or holds more than data

 @example
 ```ts
 await entriesOf("export const A = [{ folder: 'package/a/core' }];"); // a set of '["A",{"folder":"package/a/core"}]'
 ```
 */
async function entriesOf(text: string,): Promise<ReadonlySet<string>> {
  /**
   The list as a module of its own, or as JSON text wrapped in one export.
   */
  let loaded: unknown;
  try {
    loaded = { LIST: JSON.parse(text,), };
  }
  catch (error) {
    void String(error,);
    loaded = await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(text,),)}`);
  }
  if (((typeof loaded) !== 'object') || (loaded === null)) throw new TypeError('the list did not load as a module',);
  return new Set(Object.entries(loaded,)
    .flatMap(function entriesOfExport([
      name,
      list,
    ]: readonly [
      string,
      unknown,
    ],): readonly string[] {
      return itemsOf(list,)
        .map(function textOfItem(item: unknown,): string {
          return JSON.stringify(
            [
              name,
              item,
            ],
            function leaveReasonsOut(
              key: string,
              value: unknown,
            ): unknown {
              return comparedValueOf({
                key,
                value,
              },);
            },
          );
        },);
    },),);
}

/**
 The package folders one entry names, in a folder, a path or a task's address.

 @param entry - the entry as JSON

 @returns each folder, and for a longer path that path too, since a package can lie inside another

 @example
 ```ts
 foldersNamedIn('["A",{"tasks":["//package/a/core:test.unit"]}]'); // ['package/a/core', 'package/a/core']
 ```
 */
function foldersNamedIn(entry: string,): readonly string[] {
  return entry.split('"',)
    .flatMap(function foldersOfPiece(piece: string,): readonly string[] {
      /**
       The piece without an address's slashes and task.
       */
      const [path = '',] = (piece.startsWith('//',) ? piece.slice('//'.length,) : piece).split(':',);
      if (!path.startsWith('package/',)) return [];
      /**
       The path's parts.
       */
      const parts = path.split('/',);
      /**
       The parts that name a package folder.
       */
      const folderParts = parts.slice(
        0,
        PACKAGE_FOLDER_PARTS,
      );
      return [
        path,
        folderParts.join('/',),
      ];
    },);
}

/**
 The package folders named by the entries that only one of two versions of a list holds.

 @param before - the list at the start of the range

 @param after - the list at the commit under test

 @returns each folder once, or nothing when a version does not load or a changed entry names no package

 @example
 ```ts
 await changedFoldersOfListTexts({ before: 'export const A = [];', after: "export const A = ['package/a/core'];" });
 ```
 */
export async function changedFoldersOfListTexts({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Promise<Absence<readonly string[]>> {
  try {
    /**
     The entries of both versions.
     */
    const [
      earlier,
      later,
    ] = await Promise.all([
      entriesOf(before,),
      entriesOf(after,),
    ],);
    /**
     What each entry that only one version holds names.
     */
    const named = [...earlier.symmetricDifference(later,),].map(foldersNamedIn,);
    if (named.some(function isUnclear(folders: readonly string[],): boolean {
      return (folders.length === 0) || folders.some(function isPattern(folder: string,): boolean {
        return PATTERN_CHARACTERS.some(function isInIt(character: string,): boolean {
          return folder.includes(character,);
        },);
      },);
    },)) return NOTHING_FOUND;
    return present([...new Set(named.flat(),),],);
  }
  catch (error) {
    // A list that does not load counts as changed for every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 The package folders a changed linter configuration block names in its `files` patterns, or nothing when any changed block
 names no single package.

 @param before - the configuration at the start of the range

 @param after - the configuration at the commit under test

 @returns each folder once, or nothing when a version cannot be read or a changed block names no package

 @example
 ```ts
 changedFoldersOfLinterConfigTexts({ before: '[]', after: '[{"files":["package/a/core/**\/*.rs"]}]' });
 ```
 */
export function changedFoldersOfLinterConfigTexts({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Absence<readonly string[]> {
  try {
    /**
     One configuration's blocks as canonical JSON text.
     */
    const blocksOf = function blocksOfText(text: string,): readonly string[] {
      /**
       The parsed blocks.
       */
      const parsed: unknown = JSON.parse(stripJsonComments(text,),);
      if (!Array.isArray(parsed,)) throw new TypeError('the configuration is not an array of blocks',);
      return parsed.map(function textOfBlock(block: unknown,): string {
        if (((typeof block) !== 'object') || (block === null)) throw new TypeError('a block is not an object',);
        return JSON.stringify(block,);
      },);
    };
    /**
     The changed blocks.
     */
    const changed = new Set(blocksOf(before,),).symmetricDifference(new Set(blocksOf(after,),));
    /**
     The package folders each changed block names in its files patterns.
     */
    const folders = [...changed,].flatMap(function foldersOfBlock(block: string,): readonly string[] {
      /**
       The files patterns of the block.
       */
      const value: unknown = JSON.parse(block,);
      /**
       The files list of the block, when it is an object with one.
       */
      const files = ((typeof value) === 'object') && (value !== null) && Array.isArray((value as { readonly files?: unknown; }).files,)
        ? (value as { readonly files: readonly unknown[]; }).files
        : [];
      if (files.length === 0) throw new TypeError('a changed block names no package',);
      return files.map(function folderOfFile(file: unknown,): string {
        if (((typeof file) !== 'string') || (!file.startsWith('package/',))) throw new TypeError('a changed block names no package',);
        /**
         The first three parts of the pattern, which name the package folder.
         */
        const parts = file.split('/',);
        if ((parts.length < PACKAGE_FOLDER_PARTS) || parts.slice(
          0,
          PACKAGE_FOLDER_PARTS,
        )
          .some(function isUnclear(part: string,): boolean {
            return (part === '') || PATTERN_CHARACTERS.some(function isPattern(character: string,): boolean {
              return part.includes(character,);
            },);
          },)) throw new TypeError('a changed block names no single package',);
        return parts.slice(
          0,
          PACKAGE_FOLDER_PARTS,
        )
          .join('/',);
      },);
    },);
    return present([...new Set(folders,),],);
  }
  catch (error) {
    // A configuration that cannot be read or compared counts as changed for every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

//endregion Comparing two versions of one list

//region Reading one range's lists

/**
 The changed lists among a check's shared inputs, each read by its entries.

 @param paths - the changed paths of the range

 @param sharedPatterns - the check's shared input patterns

 @param jobFiles - the files the check's job runs, when they are not among the patterns

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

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
}: {
  readonly paths: readonly string[];
  readonly sharedPatterns: readonly string[];
  readonly jobFiles?: readonly string[];
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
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
      && (jobFiles.includes(path,) || sharedPatterns.includes(path,))
      && isAmongSharedPaths({
        path,
        patterns: sharedPatterns,
      },);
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
        ? NOTHING_FOUND
        : (path === LINTER_CONFIGURATION_NAME) || path.endsWith(`/${LINTER_CONFIGURATION_NAME}`,)
          ? changedFoldersOfLinterConfigTexts({
            before,
            after,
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
    foldersByPath: new Map(followed.map(function entryOf({ path, folders, },): readonly [string, readonly string[]] {
      return [
        path,
        folders,
      ];
    },),),
  };
}

//endregion Reading one range's lists
