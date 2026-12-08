/**
 The paths one lifted library's package owes, and the ones no file stands at: every path the placing names inside the
 package, compared with the files the lift has written.

 Round 11 reads that a lift wrote each of its files at the path its placement names, as round 7 reads it for the program
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the crate":
 "Round 11 also reads that each lifted file stands at the path its placement names inside its package"). The reading of the
 paths themselves is `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts`; this file asks it for one library
 and answers with the two facts a lift's line prints.

 The reading that prints them is `the-crate-split-rounds-left-whether-a-library-has-left.ts`.
 */
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { libraryPackageFolderOf, } from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
import type { Placements, } from './the-crate-split-rounds-left-placements.ts';
import type { DeclaredFile, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import type { LiftedLibrarySources, } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import {
  type ExpectedFiles,
  expectedFilesOf,
  noExpectedFiles,
  pathsNoFileStandsAtOf,
} from './the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts';

/**
 What one lift owes: every path of its package the placing names, and the paths no file stands at.
 */
export type PathsALiftOwes = {
  /**
   The paths inside its package a file must stand at, and the folders the shelf file names no row for.
   */
  readonly expected: ExpectedFiles;
  /**
   The paths inside its package that no file stands at, as a reader opens them from the repository's top level.
   */
  readonly pathsNoFileStandsAt: readonly string[];
};

/**
 Read the paths one lifted library's package owes and the ones no file stands at.

 @param root - repository root the package is read from

 @param library - the library's job name, which the plan gives its package folder

 @param data - the plan's placement data, whose shelf file names each target folder's place

 @param level - the level every path key of the plan's data carries above a file's own folder

 @param placements - the placing of one file of the crate, in the order the placement guide gives

 @param rows - the rows of the plan's data that name this library

 @param given - the files the placing gives this library, each with the row or rule that placed it

 @param crateDeclarations - every file the crate's own files declare in another file

 @param crateUnderOf - each crate file's path under the crate's `src` folder, by the file's absolute path

 @param ownPackage - the library's own package's sources, and nothing when no package stands for it

 @param packageDeclarations - every file the package's own files declare, and nothing when no package stands for it

 @returns the paths the lift owes and the ones no file stands at

 @example
 ```ts
 const paths = await pathsThePlacingGivesALibrary({ root: '/repo', library, data, level: 'native', placements, rows: [], given: [], crateDeclarations: new Map(), crateUnderOf: new Map() });
 ```
 */
export async function pathsThePlacingGivesALibrary({
  root,
  library,
  data,
  level,
  placements,
  rows,
  given,
  crateDeclarations,
  crateUnderOf,
  ownPackage,
  packageDeclarations,
}: {
  readonly root: string;
  readonly library: string;
  readonly data: PlacementData;
  readonly level: string;
  readonly placements: Placements;
  readonly rows: readonly {
    readonly key: string;
    readonly row: PlacementRow
  }[];
  readonly given: readonly {
    readonly file: string;
    readonly row: PlacementRow
  }[];
  readonly crateDeclarations: ReadonlyMap<string, readonly DeclaredFile[]>;
  readonly crateUnderOf: ReadonlyMap<string, string>;
  readonly ownPackage?: LiftedLibrarySources;
  readonly packageDeclarations?: ReadonlyMap<string, readonly DeclaredFile[]>;
},): Promise<PathsALiftOwes> {
  /**
   The paths inside its package a file must stand at.
   */
  const expected: ExpectedFiles = data.stands === undefined
    ? noExpectedFiles()
    : expectedFilesOf({
      library,
      packageFolder: libraryPackageFolderOf({
        root,
        library,
      },),
      stands: data.stands,
      level,
      placements,
      rows,
      given,
      crateDeclarations,
      crateUnderOf,
      packageSourceFolder: ownPackage?.sourceFolder
        ?? '',
      ...(packageDeclarations === undefined ? {} : { packageDeclarations }),
    },);
  return {
    expected,
    pathsNoFileStandsAt: await pathsNoFileStandsAtOf({
      root,
      paths: expected.paths,
    },),
  };
}
