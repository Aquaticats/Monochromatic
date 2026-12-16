/**
 The paths a lifted library's files must stand at inside its package, and which of them no file stands at.

 A file the placing gives a lifted library stands, once lifted, at `package/<job>/core-rust/src/<the row's folder>/<file>`:
 the folder and the file name come from `targetPathOf`, which reads the shelf each target folder stands under from the
 file the project decides it in, and from nothing typed here. There is no group level inside a library: the shelf of a
 folder of a crate the split lifts is the folder's own name, which is what the project's file answers.

 The files the placing gives a library are read from three places, and a file none of them names is not the placing's:

 - every row of the plan's data that names the library, whether or not its file still stands anywhere, because a row is the
   record of one move and a lift that lost its file would otherwise read lifted;
 - every file that stands in the program crate and that the placing gives the library, by the row or rule that placed it,
   which is the sidecar rule and the split rule beside the rows;
 - every file that a file of the program crate or of the library's package declares in another file: a `#[path]` line names
   a sidecar, and a folder's index file names the files and folders beside it. Those declarations are read from the
   declaring file's text, so a file a lift lost is still named by the line that expects it.

 A sidecar's own name follows its subject's: `<subject>_tests.rs` becomes `<the subject's new name>_tests.rs`, which is the
 rule the placing's sidecar row keeps.
 */
import { join, } from 'node:path';

import type {
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  type Placements,
  targetPathOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  folderOf,
  isSidecar,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  exists,
  SOURCE_FOLDER,
} from './the-crate-split-rounds-left-sources.ts';
import type { DeclaredFile, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';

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
 The paths a lifted library's files must stand at inside its package, and the target folders whose shelf is unknown.

 @param library - the library's job name, which the plan gives its package folder

 @param packageFolder - absolute path of the folder the library's crate stands in, `package/<job>/core-rust`

 @param stands - where each target folder of the plan's data stands after the move

 @param level - the level every path key of the plan's data carries above a file's own folder

 @param placements - the placing of one file, which answers where a declared file the command cannot place goes

 @param rows - the rows of the plan's data that name the library, with the keys they are written under

 @param given - the files standing in the program crate that the placing gives the library, with their rows

 @param crateDeclarations - every file the program crate's own files declare, by the declaring file

 @param crateUnderOf - each of those files' path under the program crate's `src` folder

 @param packageSourceFolder - absolute path of the folder the library's package's sources stand in

 @param packageDeclarations - every file the library's package's own files declare, by the declaring file

 @returns the paths and the shelves no row names

 @example
 ```ts
 const expected = expectedFilesOf({ library: 'safe-file-saving', packageFolder, stands, level, placements, rows: [], given: [], crateDeclarations: new Map(), crateUnderOf: new Map(), packageSourceFolder, packageDeclarations: new Map() });
 ```
 */
export function expectedFilesOf({
  library,
  packageFolder,
  stands,
  level,
  placements,
  rows,
  given,
  crateDeclarations,
  crateUnderOf,
  packageSourceFolder,
  packageDeclarations,
}: {
  readonly library: string;
  readonly packageFolder: string;
  readonly stands: WhereEachTargetFolderStands;
  readonly level: string;
  readonly placements: Placements;
  readonly rows: readonly NamedRow[];
  readonly given: readonly GivenFile[];
  readonly crateDeclarations: ReadonlyMap<string, readonly DeclaredFile[]>;
  readonly crateUnderOf: ReadonlyMap<string, string>;
  readonly packageSourceFolder: string;
  /**
   Every file the library's package's own files declare, and nothing when no package stands for it.
   */
  readonly packageDeclarations?: ReadonlyMap<string, readonly DeclaredFile[]>;
},): ExpectedFiles {
  /**
   The paths found so far, each once.
   */
  const expected = new Set<string>();
  /**
   The target folders the shelf holds no row for.
   */
  const missingShelves = new Set<string>();
  /**
   Hold one path if the file name is one.

   @param placed - the file's path under the library's package folder, and the shelf's refusal
   */
  function hold({ placed, }: {
    readonly placed: PlacedPath;
  },): void {
    if (placed.missing !== undefined)
      missingShelves.add(placed.missing,);
    if (placed.path !== undefined)
      expected.add(join(
        packageFolder,
        placed.path,
      ),);
  }
  for (const named of rows) {
    hold({ placed: libraryTargetPathOf({
      row: named.row,
      key: named.key,
      stands,
      level,
    },), },);
  }
  for (const file of given) {
    hold({ placed: libraryTargetPathOf({
      row: file.row,
      key: fileNameOfGivenFile({
        file,
        crateUnderOf,
      },),
      stands,
      level: '',
    },), },);
  }
  for (const [declaringFile, declared,] of crateDeclarations) {
    /**
     The declaring file's path under the program crate's `src` folder.
     */
    const declaringUnder = crateUnderOf.get(declaringFile,)
      ?? '';
    for (const one of declared) {
      /**
       The declared file's old path, which the placing is asked about.
       */
      const declaredUnder = underOfDeclared({
        declaringUnder,
        name: one.name,
      },);
      /**
       The row that places that file, when a row or rule of the placing does.
       */
      const { row: placed } = placements.rowOf(declaredUnder,);
      if ((placed !== undefined) && (placed.crate === library)) {
        hold({ placed: libraryTargetPathOf({
          row: placed,
          key: declaredUnder,
          stands,
          level,
        },), },);
        continue;
      }
      holdSidecarOf({
        declared: one,
        declaringFile,
        declaringUnder,
        given,
        library,
        stands,
        level,
        hold,
      },);
    }
  }
  for (const [declaringFile, declared,] of packageDeclarations ?? []) {
    /**
     The declaring file's path under the library's package's source folder.
     */
    const declaringUnder = nameInTree({
      root: packageSourceFolder,
      path: declaringFile,
    },);
    /**
     The folder the declaring file stands in, which a declared file stands in beside it.
     */
    const folder = folderOf({ pathUnderSource: declaringUnder, },);
    for (const one of declared) {
      /**
       The declared file's path under the package's source folder.
       */
      const declaredUnder = underOfDeclared({
        declaringUnder,
        name: one.name,
      },);
      /**
       The row that places that file, which the placing answers even after the lift because the module's row still names
       its target folder.
       */
      const { row: placed } = placements.rowOf(declaredUnder,);
      if ((placed !== undefined) && (placed.crate === library)) {
        hold({ placed: libraryTargetPathOf({
          row: placed,
          key: declaredUnder,
          stands,
          level,
        },), },);
        continue;
      }
      /**
       A sidecar the placing cannot place because its subject's declaration is read here rather than by the crate's own
       tree keeps the name the declaring file's `#[path]` line spells, which the move rewrote with the subject's.
       */
      if (isSidecar({ pathUnderSource: one.name, },)) {
        hold({ placed: { path: [
          SOURCE_FOLDER,
          folder,
          one.name,
        ].filter(function isSegment(segment) {
          return segment !== '';
        },)
          .join('/',), }, },);
      }
    }
  }
  /**
   The paths found, as the list this reading answers with.
   */
  const paths = [...expected,];
  return {
    paths,
    count: paths.length,
    missingShelves: [...missingShelves,],
  };
}

/**
 Hold the path of a sidecar whose declaring file stands in the program crate, when the placing cannot place it.

 A sidecar whose file the lift lost has no row of its own: the placing's sidecar rule follows the entry the declared file
 has only while the file stands. Its name still follows its subject's, and its folder is the one the subject's placement
 names.

 @param declared - the declared file, which must be a sidecar for this reading to expect it

 @param declaringFile - the absolute path of the file that declares it

 @param declaringUnder - the declaring file's path under the program crate's `src` folder

 @param given - the files the placing gives the library that stand in the program crate, with their rows

 @param library - the library whose package the path is read in

 @param stands - where each target folder of the plan's data stands after the move

 @param level - the level every path key of the plan's data carries

 @param hold - the paths found so far, which this reading adds to
 */
function holdSidecarOf({
  declared,
  declaringFile,
  declaringUnder,
  given,
  library,
  stands,
  level,
  hold,
}: {
  readonly declared: DeclaredFile;
  readonly declaringFile: string;
  readonly declaringUnder: string;
  readonly given: readonly GivenFile[];
  readonly library: string;
  readonly stands: WhereEachTargetFolderStands;
  readonly level: string;
  readonly hold: (placed: {
    readonly placed: PlacedPath
  },) => void;
},): void {
  if (!isSidecar({ pathUnderSource: declared.name, },))
    return;
  /**
   The row the placing gives the declaring file standing where it stands.
   */
  const declaringRow = given.find(function named(file) {
    return file.file === declaringFile;
  },)
    ?.row;
  if ((declaringRow === undefined) || (declaringRow.crate !== library))
    return;
  /**
   The module the declaring file's own name spells, which is the name a sidecar named after it carries.
   */
  const subject = moduleOf({ pathUnderSource: declaringUnder, },);
  /**
   Whether the sidecar's name follows its subject's, or keeps a name of its own.
   */
  const follows = moduleOf({ pathUnderSource: declared.name, },) === `${subject}_tests`;
  /**
   The module the sidecar's name carries: the subject's new name when it follows it, and its own name otherwise.
   */
  const module = follows
    ? `${declaringRow.file === '' ? subject : declaringRow.file}_tests`
    : moduleOf({ pathUnderSource: declared.name, },);
  hold({ placed: libraryTargetPathOf({
    row: {
      crate: declaringRow.crate,
      folder: declaringRow.folder,
      file: module,
    },
    key: `${module}.rs`,
    stands,
    level,
  },), },);
}

/**
 The key a row that names no file is asked with for one file the placing gives a library, which is that file's own path
 without a folder.

 A file the placing gives a library and whose row names no file keeps its own name, which is the file's module, so the key
 is that module's name.

 @param file - the file and the row that placed it

 @param crateUnderOf - each file's path under the program crate's `src` folder

 @returns the key the row that names no file is asked with

 @example
 ```ts
 const key = fileNameOfGivenFile({ file, crateUnderOf });
 ```
 */
function fileNameOfGivenFile({
  file,
  crateUnderOf,
}: {
  readonly file: GivenFile;
  readonly crateUnderOf: ReadonlyMap<string, string>;
},): string {
  return moduleOf({ pathUnderSource: crateUnderOf.get(file.file,)
    ?? '', },);
}

/**
 The path of one declared file under the source folder that declares it.

 @param declaringUnder - the declaring file's path under that source folder

 @param name - the declared file's name, ending in the Rust ending

 @returns the declared file's path under that source folder

 @example
 ```ts
 const under = underOfDeclared({ declaringUnder: 'testing/mod.rs', name: 'a_child.rs' });
 ```
 */
function underOfDeclared({
  declaringUnder,
  name,
}: {
  readonly declaringUnder: string;
  readonly name: string;
},): string {
  /**
   The folder the declaring file stands in.
   */
  const folder = folderOf({ pathUnderSource: declaringUnder, },);
  return folder === '' ? name : `${folder}/${name}`;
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
