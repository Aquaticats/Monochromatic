/**
 The sources of the libraries the plan lifts, read where they stand once a library's lift has taken them out of the program
 crate: `package/<job>/core-rust/src` for each library the plan's own decision names.

 A library file stands in one of two places, and a round that counts its uses reads both:

 - inside the program crate, at `package/git-policy/cli/src`, which is the crate's own walk
   (`the-crate-split-rounds-left-sources.ts`) and is where a library's files stand before its lift;
 - inside the library's own package, at `package/<job>/core-rust/src`, which is where the lift puts them and where they
   stay (`doc/planning/cli-git-source-layout-target-tree.md`, "A file that is lifted leaves the crate for its package",
   "on its final path").

 This file reads the second place and no folder of the first. The packages read are the ones the plan's own decision names
 (`layout-placement/the-libraries-the-split-lifts.json`, through `liftedLibrariesIn`), never a list written here: a
 library the plan does not lift has no package of its own, so no folder of the tree is read on its word.

 A package is walked by the walk the crate's own sources are walked by, over the folder the library's crate stands in:
 each folder is entered once, a link is listed as nothing and descended never, and the `uses/` folder each source folder
 holds is no source of the crate, because it holds links to the folders its code uses (`AGENTS.md` rules `LYD`, `LYL` and
 `LYF`).

 Nothing here widens the crate's own walk: `readCrateSources` reads `package/git-policy/cli/src` and no other folder, and
 the twelve other rounds are told what it holds, so this file reads its packages beside it rather than into it.

 The plan's decision is read here, and again by the placing every round reads, because this file names no library of its
 own: it holds no copy of a list another file owns, so one run reads one small file twice.
 */
import { join, } from 'node:path';

import { liftedLibrariesIn, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  CORE_RUST_FOLDER,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  isDirectory,
  manifestStands,
  readText,
  SOURCE_FOLDER,
} from './the-crate-split-rounds-left-sources.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

//region Where a lifted library's files stand

/**
 The folder inside a crate that holds only links to the folders its code uses, which is no source of the crate.
 */
const USES_FOLDER = 'uses';

/**
 The ending a Rust source carries, which is what a library's package is asked to hold.
 */
const RUST_ENDING = '.rs';

/**
 The name of the manifest every Cargo package publishes itself with.
 */
const MANIFEST_FILE = 'Cargo.toml';

/**
 The separator an absolute path of this tree is written with, which a path under a package's `src` folder is read from.
 */
const FOLDER_SEPARATOR = '/';

//endregion Where a lifted library's files stand

//region One lifted library's sources

/**
 One lifted library's sources, as the rounds that read a library's files take them.

 A library whose package folder does not stand, or whose manifest does not stand yet, is read as a library that is not
 there: its `sources` and `texts` are empty, and no file of it reaches a round.
 */
export type LiftedLibrarySources = {
  /**
   The library's job name, which the plan gives its package folder and its crate's name.
   */
  readonly library: string;
  /**
   Absolute path of the folder this library's crate stands in, `package/<job>/core-rust`.
   */
  readonly packageFolder: string;
  /**
   Absolute path of the folder its sources stand in, `package/<job>/core-rust/src`.
   */
  readonly sourceFolder: string;
  /**
   Every file the package holds, in code unit order, Rust sources and everything beside them: a ledger of notes under a
   package's `src` is one of these and no Rust source. A link is listed as nothing, so the links of a `uses/` folder are
   not among them.
   */
  readonly files: readonly string[];
  /**
   Every Rust source the package holds, in code unit order. A link is listed as nothing, so the links of a `uses/` folder
   are not among them; a real file that stands under a `uses/` folder is, and `liftedLibraryFilesOf` then leaves out
   the files under the `uses/` folder that stands directly in `src`, and no other.
   */
  readonly sources: readonly string[];
  /**
   Each of those sources' text, keyed by its absolute path, read once.
   */
  readonly texts: ReadonlyMap<string, string>;
};

/**
 Read every lifted library's sources, from the packages the plan's decision names and none other.

 A library whose package folder does not stand, or whose manifest does not stand yet, is read as a library that is not
 there: it is one answer with no source, which is the state of a lift that has not happened. It is never a refusal, since
 the round that asks whether a library has left the program crate answers that on its own, and a walk that refused would
 report a lift nobody has made as a tool failure.

 A package's `sources` are the Rust files under its own `src` folder. The links a `uses/` folder holds are not among
 them, because the walk lists a link as nothing; a real file standing under a `uses/` folder is among them, at any
 depth. `liftedLibraryFilesOf` leaves out only the files under the `uses/` folder that stands directly in `src`.

 @param context - repository root the packages are read from

 @returns one reading per lifted library, in the order the plan lifts them

 @throws Error when the plan's decision cannot be read, or a folder of a package that stands cannot be walked or read

 @example
 ```ts
 const libraries = await readLiftedLibrarySources({ root: '/repo' });
 ```
 */
export async function readLiftedLibrarySources(context: ReadingContext,): Promise<readonly LiftedLibrarySources[]> {
  /**
   The libraries the plan lifts, in the order it lifts them.
   */
  const { lifted, } = await liftedLibrariesIn(context,);
  return await Promise.all(lifted.map(async function readOne(library) {
    /**
     The folder this library's crate stands in.
     */
    const packageFolder = join(
      context.root,
      'package',
      library,
      CORE_RUST_FOLDER,
    );
    /**
     The folder this library's sources stand in.
     */
    const sourceFolder = join(
      packageFolder,
      SOURCE_FOLDER,
    );
    /**
     The manifest this library's package publishes itself with, which is what makes the folder a package at all: a
     folder of Rust files with no manifest that declares a package is no crate, so nothing compiles it and nothing reads
     it.
     */
    const manifest = join(
      packageFolder,
      MANIFEST_FILE,
    );
    /**
     Whether the package stands: a manifest that declares a package, and the folder its sources stand in.
     */
    const stands = await manifestStands({ path: manifest, },)
      && await isDirectory({ path: sourceFolder, },);
    /**
     Every file of that folder and of the folders below it, each entered once and no link followed, and none for a package
     that does not stand.
     */
    const files = stands
      ? await sourceTreeFiles({ root: sourceFolder, },)
      : [];
    /**
     The Rust sources among them, which is what a reading of the code walks.
     */
    const sources = files.filter(function isRust(file) {
      return file.endsWith(RUST_ENDING,);
    },);
    /**
     Each source's text, read together so one instruction waits on the kernel once rather than once per file.
     */
    const read = await Promise.all(sources.map(async function textOf(source) {
      return {
        source,
        text: await readText({ path: source, },),
      };
    },),);
    return {
      library,
      packageFolder,
      sourceFolder,
      files,
      sources,
      texts: new Map(read.map(function pairOf(one: {
        readonly source: string;
        readonly text: string;
      },) {
        return [
          one.source,
          one.text,
        ] as const;
      },),),
    };
  },),);
}

//endregion One lifted library's sources

//region Each file of a package, named as a line names it

/**
 One source of one lifted library, as a reading of its text needs it.
 */
export type LiftedLibraryFile = {
  /**
   The library whose package the file stands in, which is the crate the file belongs to.
   */
  readonly library: string;
  /**
   Absolute path of the file.
   */
  readonly file: string;
  /**
   The file's text.
   */
  readonly text: string;
};

/**
 Whether a path stands in the `uses/` folder of a crate, which holds links and no source.

 @param sourceFolder - absolute path of the crate's `src` folder

 @param file - absolute path of the file to ask about

 @returns true when the file stands under that crate's `uses/` folder

 @example
 ```ts
 const inLinks = standsInLinksFolder({ sourceFolder: '/repo/package/a/core-rust/src', file: '/repo/package/a/core-rust/src/uses/b' });
 ```
 */
function standsInLinksFolder({
  sourceFolder,
  file,
}: {
  readonly sourceFolder: string;
  readonly file: string;
},): boolean {
  return file.startsWith(`${sourceFolder}${FOLDER_SEPARATOR}${USES_FOLDER}${FOLDER_SEPARATOR}`,);
}

/**
 Every source of every lifted library, each with the library it belongs to and its text.

 The libraries are the ones `readLiftedLibrarySources` read, so a round that asks two questions of one library's sources
 walks it once. A library whose package folder does not stand, or whose manifest does not stand yet, is answered with no
 file at all, as it is there: a folder no manifest declares is no crate, and its files are compiled by nothing.

 @param libraries - each lifted library's sources, from `readLiftedLibrarySources`

 @returns each source of each library, in the order the libraries were read and the walk found them

 @example
 ```ts
 const files = liftedLibraryFilesOf({ libraries });
 ```
 */
export function liftedLibraryFilesOf({ libraries, }: {
  readonly libraries: readonly LiftedLibrarySources[];
},): readonly LiftedLibraryFile[] {
  return libraries.flatMap(function filesOf(one) {
    return one.sources
      .filter(function notALink(file) {
        return !standsInLinksFolder({
          sourceFolder: one.sourceFolder,
          file,
        },);
      },)
      .map(function named(file) {
        return {
          library: one.library,
          file,
          text: one.texts
            .get(file,)
            ?? '',
        };
      },);
  },);
}

//endregion Each file of a package, named as a line names it
