/**
 The shapes, target paths and sentences of a lifted file placement.
 */

import type {
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { targetPathOf, } from './the-crate-split-rounds-left-placements.ts';
import { moduleOf, } from './the-crate-split-rounds-left-source-paths.ts';
import {
  exists,
  SOURCE_FOLDER,
} from './the-crate-split-rounds-left-sources.ts';

/**
 One row of the placing that names a library, with the key the plan's data writes it under.

 A planning row is keyed by a module's name and a decided row by the path its file came from, so the key's last segment
 names the file a row that names none keeps.
 */
export type NamedRow = {
  readonly key: string;
  readonly row: PlacementRow;
};

/**
 One file the placing gives a library that stands in the program crate, with the row or rule that placed it.
 */
export type GivenFile = {
  /**
   The file's absolute path.
   */
  readonly file: string;
  /**
   Where the placing puts it, by the row of its own or the rule that placed it.
   */
  readonly row: PlacementRow;
};

/**
 Where one row's placement puts a file: its path under the library's package folder, or the target folder's key when the
 shelf file names no row for it.
 */
export type PlacedPath = {
  /**
   The file's path under the library's package folder.
   */
  readonly path?: string;
  /**
   The target folder's key the shelf file holds no row for.
   */
  readonly missing?: string;
};

/**
 What the reading of one library's expected paths found.

 Every path is a file's absolute path inside the library's package, so a line names it from the repository's top level and
 never spells an absolute path of the machine the reading ran on.
 */
export type ExpectedFiles = {
  /**
   The paths a file must stand at, in the order the rows and declarations name them, each once.
   */
  readonly paths: readonly string[];
  /**
   How many paths those are, which is the count a line prints for the files the placing names.
   */
  readonly count: number;
  /**
   The target folders the file that names each shelf holds no row for, which are the folders whose place is unknown.
   */
  readonly missingShelves: readonly string[];
};

/**
 What the reading answers for a tree whose shelf file could not be read: no path is known, so nothing is asked.

 @returns an empty set of expected paths

 @example
 ```ts
 const none = noExpectedFiles();
 ```
 */
export function noExpectedFiles(): ExpectedFiles {
  return {
    paths: [],
    count: 0,
    missingShelves: [],
  };
}

/**
 The path one row of the placing gives a file inside a library's package: the folder the shelf names and the file's own
 name.

 The folder and the file name are `targetPathOf`'s answer. A row that names no file keeps the file's own, which is the last
 segment of the key the plan's data writes the row under, with the level the data spells its paths with taken off.

 @param row - where the plan puts the file

 @param key - the key the plan's data writes the row under

 @param stands - where each target folder of the plan's data stands after the move

 @param level - the level every path key of the plan's data carries above a file's own folder

 @returns the file's path under the library's package folder, or the target folder's key when the shelf names no row for
 it

 @example
 ```ts
 const placed = libraryTargetPathOf({ row: { crate: 'safe-file-saving', folder: 'saving_a_file', file: 'one_file' }, key: 'one_file', stands, level: 'native' });
 ```
 */
export function libraryTargetPathOf({
  row,
  key,
  stands,
  level,
}: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
  readonly key: string;
  readonly level: string;
},): PlacedPath {
  /**
   The folder and file name the placing names, and the folder's key when the shelf holds no row for it.
   */
  const target = targetPathOf({
    row,
    stands,
  },);
  if (target.missing !== undefined)
    return { missing: target.missing, };
  return {
    path: [
      SOURCE_FOLDER,
      target.folder,
      target.file === '' ? fileNameOfKey({
        key,
        level,
        stands,
      },) : target.file,
    ].filter(function isSegment(segment) {
      return segment !== '';
    },)
      .join('/',),
  };
}

/**
 The file name a row that names no file keeps: the last segment of the data's key, with the level taken off, and the Rust
 ending the placing adds to every file name.

 The ending is asked of the placing rather than typed here: `targetPathOf` gives the file name of a row that names one,
 and a row whose file name is the key's module name is the same answer.

 @param key - the key the plan's data writes the row under

 @param level - the level every path key of the plan's data carries above a file's own folder

 @param stands - where each target folder of the plan's data stands after the move

 @returns the file's name the move gives it

 @example
 ```ts
 const name = fileNameOfKey({ key: 'native/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/saving_private_files.rs', level: 'native', stands });
 ```
 */
function fileNameOfKey({
  key,
  level,
  stands,
}: {
  readonly key: string;
  readonly level: string;
  readonly stands: WhereEachTargetFolderStands;
},): string {
  /**
   The key with the level's own segment taken off, which is how the tree spells the file's path.
   */
  const under = (level === '') || (!key.startsWith(`${level}/`,))
    ? key
    : key.slice(level.length + 1,);
  /**
   The module the key's last segment names, which is the file's name without its ending; an old index file is no file a
   row places, so the one name `moduleOf` reads as its folder cannot reach this.
   */
  const module = moduleOf({ pathUnderSource: under, },);
  return targetPathOf({
    row: {
      crate: '',
      folder: '',
      file: module,
    },
    stands,
  },)
    .file;
}

/**
 The sentence a library's line owes a reader for the files the placing gives it that do not stand at their paths, and
 nothing when every one of them stands.

 A tree whose shelf file could not be read is named first: no path inside the package is known then, so no missing file is
 counted. A folder the shelf file holds no row for is named next, for the same reason. Only a tree whose paths are all
 known counts the files no file stands at, and the count of paths it asks is the count the sentence prints.

 @param library - the library's job name, which the plan gives its package folder

 @param expected - the paths a file must stand at, and the folders the shelf file names no row for

 @param pathsNoFileStandsAt - the paths of those no file stands at, as a reader opens them

 @param shelfReadable - whether the file that names each target folder's shelf could be read

 @param shelfProblem - why that file could not be read, when it could not

 @returns the sentence, and nothing when the library's files stand where the placing names them

 @example
 ```ts
 const said = unplacedFilesSentenceOf({ library: 'safe-file-saving', expected, pathsNoFileStandsAt: [], shelfReadable: true });
 ```
 */
export function unplacedFilesSentenceOf({
  library,
  expected,
  pathsNoFileStandsAt,
  shelfReadable,
  shelfProblem,
}: {
  readonly library: string;
  readonly expected: ExpectedFiles;
  readonly pathsNoFileStandsAt: readonly string[];
  readonly shelfReadable: boolean;
  readonly shelfProblem?: string;
},): { readonly sentence?: string } {
  /**
   The folders the shelf file holds no row for.
   */
  const missingFolders = expected.missingShelves;
  if (!shelfReadable) {
    return {
      sentence: `the file that names each target folder's shelf could not be read, so no path inside its package is `
        + `known: ${shelfProblem ?? 'no file names it'}`,
    };
  }
  if (missingFolders.length > 0) {
    return {
      sentence: `the file that names each target folder's shelf holds no row for ${firstFew(missingFolders,)}, so the `
        + 'place of that folder inside its package is unknown',
    };
  }
  if (pathsNoFileStandsAt.length === 0)
    return {};
  return {
    sentence: `no file stands at ${String(pathsNoFileStandsAt.length,)} of the ${String(expected.count,)} paths the `
      + `placing names for ${library} inside its package, first ${firstFew(pathsNoFileStandsAt,)}`,
  };
}

/**
 The paths of one library's expected files that no file stands at.

 @param root - repository root the paths are named from

 @param paths - every path a file must stand at, as absolute paths inside the library's package

 @returns the paths no file stands at, as a reader opens them from the repository's top level, in the order they were
 asked

 @example
 ```ts
 const missing = await pathsNoFileStandsAtOf({ root: '/repo', paths: [] });
 ```
 */
export async function pathsNoFileStandsAtOf({
  root,
  paths,
}: {
  readonly root: string;
  readonly paths: readonly string[];
},): Promise<readonly string[]> {
  /**
   Each path, and whether a file stands at it.
   */
  const answered = await Promise.all(paths.map(async function standsAt(path) {
    return await exists({ path, },) ? undefined : nameInTree({
      root,
      path,
    },);
  },),);
  return answered.filter(function noFileStandsThere(path): path is string {
    return path !== undefined;
  },);
}
