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

import type { WhereEachTargetFolderStands, } from './the-crate-split-rounds-left-data-shapes.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import type { Placements, } from './the-crate-split-rounds-left-placements.ts';
import {
  folderOf,
  isSidecar,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import { SOURCE_FOLDER, } from './the-crate-split-rounds-left-sources.ts';
import type { DeclaredFile, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import {
  type NamedRow,
  type GivenFile,
  type PlacedPath,
  type ExpectedFiles,
  libraryTargetPathOf,
} from './the-crate-split-rounds-left-the-path-a-lifted-file-stands-at-shapes-and-paths.ts';

export {
  type NamedRow,
  type GivenFile,
  type PlacedPath,
  type ExpectedFiles,
  noExpectedFiles,
  libraryTargetPathOf,
  unplacedFilesSentenceOf,
  pathsNoFileStandsAtOf,
} from './the-crate-split-rounds-left-the-path-a-lifted-file-stands-at-shapes-and-paths.ts';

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
