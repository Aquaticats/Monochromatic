/**
 What one lifted package holds beside the facts its files answer: the page and the task file step 10 asks for, its dependency
 tables against the library crates its files name, and no path of its files into the program.

 The plan's step 10 gives a lift four things beside its files
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 10): "new `Cargo.toml` with `path` dependencies
 pinned `=<version>`, a README whose first paragraph is the job line, a `mise.toml` like a sibling, the sidecars with it, the
 `pub(crate)` items that another package names widened". The stand-alone test it then asks to show also refuses a library
 that depends on anything going into the program (section "The stand-alone test"). Three of those are facts of files, which
 this file reads; the fourth is a build, which no reading of files proves, and the line says so.

 The reading that prints these facts beside a lift's own is `the-crate-split-rounds-left-whether-a-library-has-left.ts`.
 */
import { join, } from 'node:path';

import { textOutsideItsCommentsAndLiterals, } from './the-crate-split-rounds-left-code-scans.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { dependencyLinesIn, } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
import {
  cratePathOf,
  libraryCrateNameOf,
  libraryPackageFolderOf,
} from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
import { pathDependencyOf, } from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';
import {
  exists,
  isDirectory,
} from './the-crate-split-rounds-left-sources.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The page step 10 asks a lift to write beside the manifest, whose first paragraph is the library's job line.
 */
export const README_FILE = 'README.md';

/**
 The task file step 10 asks a lift to write beside the manifest, like a sibling package's.
 */
export const MISE_FILE = 'mise.toml';

/**
 The ending a Rust source carries, which is what a library's package is asked to hold.
 */
const RUST_ENDING = '.rs';

/**
 One source of one lifted library's package, with its code: the text with its comments and its literals blanked.
 */
type CodeOfAFile = {
  /**
   The file's absolute path.
   */
  readonly file: string;
  /**
   The file's code.
   */
  readonly code: string;
};

/**
 What one lifted package holds beside the files a lift brings with it.
 */
export type PackageFacts = {
  /**
   Whether a `README.md` stands beside the library's manifest.
   */
  readonly readmeStands: boolean;
  /**
   Whether a `mise.toml` stands beside the library's manifest.
   */
  readonly miseStands: boolean;
  /**
   The library crates its own files write by crate name whose manifest entry is no path dependency pinned to one version,
   named as the line names them.
   */
  readonly unpinnedDependencies: readonly string[];
  /**
   The entries of its manifest that name the program's package or a crate the plan folds into the program.
   */
  readonly programDependencies: readonly string[];
  /**
   The files of its own package that write the program crate's name.
   */
  readonly programPaths: readonly string[];
};

/**
 Read the page and the task file step 10 asks a lifted package to hold, its dependency tables against its own files, and no
 path of its files into the program.

 A package that does not stand holds no fact here, and the line says why in the reading that owns a lift.

 @param root - repository root the package is read from

 @param library - the library's job name, which the plan gives its package folder

 @param manifest - the library's manifest, whole

 @param manifestStands - whether a manifest stands and declares a package

 @param texts - each source of the library's own package, by its absolute path

 @param siblingLibraries - every library the plan lifts, which its files may name as a crate

 @param programPackages - the package names a lifted package may not depend on: the program's own and each crate the plan
 folds into it

 @param programCratePath - the path a file writes the program crate's name by, and nothing when the program's package name
 could not be read

 @returns the facts the tree answers, each empty or false when the package does not stand

 @example
 ```ts
 const facts = await whatALiftedPackageHolds({ root: '/repo', library: 'safe-file-saving', manifest, manifestStands: true, texts: new Map(), siblingLibraries: [], programPackages: [], programCratePath: 'monochromatic_git_policy_cli::' });
 ```
 */
export async function whatALiftedPackageHolds({
  root,
  library,
  manifest,
  manifestStands,
  texts,
  siblingLibraries,
  programPackages,
  programCratePath,
}: {
  readonly root: string;
  readonly library: string;
  readonly manifest: string;
  readonly manifestStands: boolean;
  readonly texts: ReadonlyMap<string, string>;
  readonly siblingLibraries: readonly string[];
  readonly programPackages: readonly string[];
  readonly programCratePath?: string;
},): Promise<PackageFacts> {
  if (!manifestStands) {
    return {
      readmeStands: false,
      miseStands: false,
      unpinnedDependencies: [],
      programDependencies: [],
      programPaths: [],
    };
  }
  /**
   The folder the library's manifest stands in, which the page and the task file stand beside it.
   */
  const packageFolder = libraryPackageFolderOf({
    root,
    library,
  },);
  /**
   Each source of its own package, with its code: the text with its comments and its literals blanked, which is what a path
   it writes is read from.
   */
  const code: CodeOfAFile[] = [];
  for (const file of texts.keys()) {
    code.push({
      file,
      code: textOutsideItsCommentsAndLiterals({
        text: texts.get(file,)
          ?? '',
      },),
    },);
  }
  /**
   The library crates its own files write by crate name, which its manifest owes a path dependency pinned to one version.
   */
  const namedLibraries = siblingLibraries
    .filter(function isAnother(one) {
      return one !== library;
    },)
    .filter(function namesIt(one) {
      /**
       The path a file writes that crate's name by.
       */
      const written = cratePathOf({ library: one, },);
      return code.some(function writesIt(file: CodeOfAFile) {
        /**
         The file's code, which the path it writes is read from.
         */
        const { code: written_in } = file;
        return written_in.includes(written,);
      },);
    },);
  return {
    readmeStands: await exists({ path: join(
      packageFolder,
      README_FILE,
    ), },),
    miseStands: await exists({ path: join(
      packageFolder,
      MISE_FILE,
    ), },),
    unpinnedDependencies: namedLibraries
      .filter(function owes(one) {
        /**
         What its manifest says about that crate.
         */
        const dependency = pathDependencyOf({
          text: manifest,
          crate: libraryCrateNameOf({ library: one, },),
        },);
        /**
         Whether the entry names the crate, writes a path and pins its version.
         */
        const {
          named,
          path,
          pinned,
        } = dependency;
        if (!named)
          return true;
        if (!path)
          return true;
        return !pinned;
      },)
      .map(function named(one) {
        return libraryCrateNameOf({ library: one, },);
      },),
    programDependencies: dependencyLinesIn({ text: manifest, },)
      .filter(function namesTheProgram(entry) {
        return programPackages.includes(entry.package,);
      },)
      .map(function shown(entry) {
        return `${entry.table}: ${entry.crate} -> ${entry.package}`;
      },),
    programPaths: programCratePath === undefined
      ? []
      : code.filter(function writesIt(file: CodeOfAFile) {
        /**
         The file's code, which the program crate's name is read in.
         */
        const { code: written } = file;
        return written.includes(programCratePath,);
      },)
        .map(function named(file: CodeOfAFile) {
          return nameInTree({
            root,
            path: file.file,
          },);
        },),
  };
}

/**
 How many Rust sources a library's package holds of its own.

 A package folder that does not stand holds none, which is the state of a library no round has touched.

 @param root - repository root the package folders are read from

 @param library - the library's job name, which the plan gives its package folder

 @returns how many `.rs` files stand under `package/<job>/core-rust`

 @throws Error when a folder of the package cannot be read

 @example
 ```ts
 const held = await packageSourceCountOf({ root: '/repo', library: 'safe-file-saving' });
 ```
 */
export async function packageSourceCountOf({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): Promise<number> {
  /**
   The library's package folder.
   */
  const folder = libraryPackageFolderOf({
    root,
    library,
  },);
  if (!await isDirectory({ path: folder, },))
    return 0;
  /**
   Every file the package holds.
   */
  const files = await sourceTreeFiles({ root: folder, },);
  return files.filter(function isSource(file) {
    return file.endsWith(RUST_ENDING,);
  },)
    .length;
}

/**
 One sentence for each fact step 10 asks a lifted package to hold that does not hold, which a lift's line prints.

 @param packageFacts - what the package's manifest, page, task file and own files answer

 @param named - the manifest's path as a reader opens it from the repository's top level

 @returns one sentence per fact that does not hold, and none when every one holds

 @example
 ```ts
 const said = whyThePackageFallsShort({ packageFacts, named: 'package/a/core-rust/Cargo.toml' });
 ```
 */
export function whyThePackageFallsShort({
  packageFacts,
  named,
}: {
  readonly packageFacts: PackageFacts;
  readonly named: string;
},): readonly string[] {
  /**
   The sentences this reading adds.
   */
  const said: string[] = [];
  if (!packageFacts.readmeStands)
    said.push(`no ${README_FILE} stands beside ${named}`,);
  if (!packageFacts.miseStands)
    said.push(`no ${MISE_FILE} stands beside ${named}`,);
  /**
   The library crates its manifest owes a pinned path dependency for, as one phrase.
   */
  const {
    unpinnedDependencies,
    programDependencies,
    programPaths,
  } = packageFacts;
  if (unpinnedDependencies.length > 0) {
    said.push(`its manifest holds no path dependency pinned to one version for ${
      unpinnedDependencies.join(', ',)
    }`,);
  }
  if (programDependencies.length > 0)
    said.push(`its manifest depends on the program: ${programDependencies.join('; ',)}`,);
  if (programPaths.length > 0)
    said.push(`files of its package write the program crate's name: ${firstFew(programPaths,)}`,);
  return said;
}
