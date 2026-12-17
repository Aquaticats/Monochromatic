/**
 The reading of round five out of the placement data.
 */

import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  isTheProgram,
  orderOf,
} from './the-crate-split-rounds-left-library-uses.ts';
import {
  countedBy,
  countedPathsOfACrateFile,
  countedPathsOfALiftedFile,
  noUsesFound,
  totalOf,
} from './the-crate-split-rounds-left-library-file-uses.ts';
import { libraryManifestUsesOf, } from './the-crate-split-rounds-left-library-manifest-uses.ts';
import { liftedCratesOf, } from './the-crate-split-rounds-left-the-crates-the-lifted-packages-hold.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  isPlacedByItsOwnRow,
  moduleChainOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import {
  liftedLibraryFilesOf,
  readLiftedLibrarySources,
} from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  CORE_RUST_FOLDER,
  type CrateSources,
  PACKAGE_FOLDER,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

/**
 What the line says it did not read, which every run ends with: the plan's stand-alone test also asks that the package
 builds, lints and passes its tests from its own `Cargo.toml` alone, and no reading of files proves a build.
 */
const UNREAD_STAND_ALONE = 'it does not read whether a lifted package builds without the program';

/**
 The two places a library file stands in, as a line about the count says it read them: the program crate's own sources,
 and the packages the libraries the plan lifts own.
 */
const SOURCE_PLACES = `${PACKAGE_FOLDER}/src or in a lifted library's package under package/<job>/${CORE_RUST_FOLDER}/src`;

/**
 Round 5, `refactor/git-policy-cli-split-libraries-stand-alone`: step 5's changes, which remove the uses that keep a
 library from standing alone.

 The program a library may not use is the program crate and every crate name the plan folds into it, and the order a
 library's uses must follow is the plan's own lift order, read from
 `layout-placement/the-libraries-the-split-lifts.json`.

 @param root - repository root the plan's data is read from

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no library file names the program or a library below it, and every path can be placed

 @example
 ```ts
 const reading = await roundFive({ root: '/repo', sources });
 ```
 */
export async function roundFive({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's placement data.
   */
  const data = await placementDataOf({ root, },);
  if (data.liftedLibrariesProblem !== undefined) {
    /**
     The order the crates stand in cannot be read, so no file can be counted in a library and no use of one can be ranked:
     the line names the list that refused, as rounds 10, 11 and 13 name it, rather than only that the predicate threw.
     */
    return {
      number: 5,
      round: 'split-libraries-stand-alone',
      done: false,
      read: {
        count: 0,
        noun: 'library files',
      },
      reason: `no library file can be counted, because the order the libraries stand in could not be read: ${
        data.liftedLibrariesProblem
      }`,
    };
  }
  /**
   The folder the crate's sources sit in, which is where every path starts.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   The tree's two facts about the crate: the modules that stand in each source folder, and the subject each sidecar
   follows.
   */
  const tree = placementTreeOf({
    sources,
    sourceRoot,
  },);
  /**
   The placing of one file, in the order the placement README gives, told what stands in each source folder and what each
   sidecar follows: the plan's data keys a row by a module's own name, so the folder a module stands in is the tree's fact
   (`AGENTS.md` rule `PLK`; `layout-placement/README.md`, "Where a file's placement comes from").
   */
  const placements: Placements = placementsIn({
    data,
    tree,
  },);
  /**
   The order the crates stand in for a use of one by another, which the plan's own lift order fixes.
   */
  const order = orderOf({
    lifted: data.lifted,
    folded: data.folded,
  },);
  /**
   Each file of the crate, by the crate the plan places it in, and each module the plan places: by the run of modules the
   file that declares it stands inside, from which a path read from that file names it, and by its own name, from which a
   path read from the crate root names it.
   */
  const known = {
    files: [] as {
      readonly named: string;
      readonly absolute: string;
      readonly text: string;
      readonly ownChain: readonly string[];
      readonly crate: string
    }[],
    moduleChains: new Map<string, string>(),
    chainsByName: new Map<string, readonly string[]>(),
    treeChains: new Set<string>(),
  };
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    /**
     The modules this file stands inside, which its own row places when it has one and which the tree holds either way.
     */
    const chain = moduleChainOf({
      pathUnderSource: under,
      subjects: tree.subjects,
    },);
    known.treeChains
      .add(chain.join(CHAIN_SEPARATOR,),);
    /**
     Where the plan puts this file.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined)
      continue;
    known.files
      .push({
        named: under,
        absolute: file,
        text: sources.texts
          .get(file,)
          ?? '',
        ownChain: chain,
        crate: row.crate,
      },);
    if (!isPlacedByItsOwnRow({ pathUnderSource: under, },))
      continue;
    known.moduleChains
      .set(
      chain.join(CHAIN_SEPARATOR,),
      row.crate,
      );
    /**
     The name this file's module is read by, which the reading keeps the first answer for, as it always has: two files of
     two folders may declare one module name, and a `crate::` path names the first of them the walk reaches.
     */
    if (!known.chainsByName
      .has(moduleOf({ pathUnderSource: under, },),))
      known.chainsByName
        .set(
        moduleOf({ pathUnderSource: under, },),
        chain,
        );
  }
  /**
   What the reading found: the uses it counts, the uses the plan lets stand, and the paths it cannot place, each counted for
   every beginning a path may carry.
   */
  const found = {
    uses: noUsesFound(),
    program: [] as string[],
    below: [] as string[],
    unplaced: [] as string[],
    libraryFiles: [] as string[],
  };
  /**
   The files the crate holds that the placing gives a library, each with every path it writes and the use that path makes.

   A file of this place is read as a file of the program crate, which is what it is until its library's lift: a `crate::`
   path names a module of that crate, and a `super::` or `self::` path is read from the module of the file that holds it.
   */
  const filesOfTheCrate = known.files
    .filter(function inALibrary(file) {
      return !isTheProgram({
        crate: file.crate,
        folded: data.folded,
      },);
    },)
    .map(function counted(file) {
      return {
        named: file.named,
        paths: countedPathsOfACrateFile({
          text: file.text,
          ownChain: file.ownChain,
          chainsByName: known.chainsByName,
          moduleChains: known.moduleChains,
          treeChains: known.treeChains,
          own: file.crate,
          order,
          folded: data.folded,
        },),
      };
    },);
  /**
   Every lifted library's own sources, read in the packages the plan's decision names and in no folder of the crate.
   */
  const libraries = await readLiftedLibrarySources({ root, },);
  /**
   The module names the program's crate holds at its root, which is what a lifted file's `crate::` path names when the
   library holds no module of that name: a path a lift carried over from the program still names the program.
   */
  const programRoots = new Set<string>();
  for (const [chain, crate] of known.moduleChains) {
    if (!isTheProgram({
      crate,
      folded: data.folded,
    },))
      continue;
    /**
     The first module of that chain, which is the name a path from the crate root begins with.
     */
    const [first] = chain.split(CHAIN_SEPARATOR,);
    if (first !== undefined)
      programRoots.add(first,);
  }
  /**
   Each lifted library's own crate, as its files declare it, and the modules each of its files stands inside.
   */
  const held = liftedCratesOf({
    libraries,
    programRoots,
  },);
  /**
   The files those packages hold, each with every path it writes: a file of this place belongs to its library's crate, so a
   `crate::` path is resolved against that library's own modules and items, and the only other crate it can name is a
   crate's own name.
   */
  const everyPackageFile = liftedLibraryFilesOf({ libraries, },);
  /**
   Each of those files with every path it writes.
   */
  const filesOfThePackages = everyPackageFile.map(function counted(file) {
    /**
     The crate its library's package holds.
     */
    const { crates: heldCrates } = held;
    /**
     The modules each of its package's files stands inside.
     */
    const { chainsOfFiles } = held;
    /**
     The crate this file belongs to, and no crate of its own when its library holds none.
     */
    const crate = heldCrates.get(file.library,)
      ?? {
        chains: new Set<string>(),
        items: new Set<string>(),
        programRoots,
      };
    /**
     The modules this file stands inside, its own last.
     */
    const ownChain = chainsOfFiles.get(file.file,)
      ?? [];
    return {
      named: nameInTree({
        root,
        path: file.file,
      },),
      paths: countedPathsOfALiftedFile({
        text: file.text,
        ownChain,
        crate,
        own: file.library,
        order,
        folded: data.folded,
      },),
    };
  },);
  /**
   Every entry of every standing lifted library's manifest that names the program's package or a library the order puts
   below the library's own.

   An entry is read because no alias of a crate in a file can hide it: `extern crate … as program;`, a bare
   `use monochromatic_git_policy_cli;` and a manifest's own `package = "…"` rename all leave the file writing a path this
   reading cannot follow, and every one of them needs the manifest to name the package first.
   */
  const manifestUses = await libraryManifestUsesOf({
    root,
    lifted: data.lifted,
    folded: data.folded,
    order,
  },);
  /**
   Every entry is one use, counted under the beginning a manifest entry carries and named by the manifest's path, the table
   and the key, so a reader opens the file at the line that holds it.
   */
  for (const use of manifestUses) {
    found.uses[use.use]
      .manifestEntry += 1;
    found[use.use]
      .push(`${use.manifest}: [${use.table}] ${use.key}`,);
  }
  /**
   Every library file the placing gives a library, wherever it stands, counted for the uses of every path it writes.
   */
  for (const file of [
    ...filesOfTheCrate,
    ...filesOfThePackages,
  ]) {
    found.libraryFiles
      .push(file.named,);
    for (const path of file.paths) {
      found.uses
        .all[path.beginning] += 1;
      found.uses[path.use][path.beginning] += 1;
      if (path.inBraceList)
        found.uses
          .brace[path.beginning] += 1;
      if (path.use === 'program')
        found.program
          .push(`${file.named}: ${path.written}`,);
      if (path.use === 'below')
        found.below
          .push(`${file.named}: ${path.written}`,);
      if (path.use === 'unplaced')
        found.unplaced
          .push(`${file.named}: ${path.written}`,);
    }
  }
  /**
   How many paths of each use were counted, over every beginning.
   */
  const totals = {
    program: totalOf({ counts: found.uses
      .program, },),
    below: totalOf({ counts: found.uses
      .below, },),
    above: totalOf({ counts: found.uses
      .above, },),
    own: totalOf({ counts: found.uses
      .own, },),
    unplaced: totalOf({ counts: found.uses
      .unplaced, },),
    brace: totalOf({ counts: found.uses
      .brace, },),
    all: totalOf({ counts: found.uses
      .all, },),
  };
  /**
   The uses the plan's criterion forbids, and the paths the reading cannot place, which a line names first.
   */
  const forbidden = [
    ...found.program,
    ...found.below,
    ...found.unplaced,
  ];
  return {
    number: 5,
    round: 'split-libraries-stand-alone',
    done: (found.libraryFiles
      .length
      > 0)
      && (forbidden.length
        === 0),
    read: {
      count: found.libraryFiles
        .length,
      noun: 'library files',
    },
    reason: found.libraryFiles
      .length
      === 0
      ? `no library file stands in ${SOURCE_PLACES}, so no use of a library file was counted${
        forbidden.length === 0 ? '' : `; first: ${firstFew(forbidden,)}`
      }; ${UNREAD_STAND_ALONE}`
      : `${String(totals.all,)} paths in library files (${
        countedBy({ counts: found.uses
          .all, },)
      }), of which ${String(totals.brace,)} are entries of a brace list: ${String(totals.program,)} name the program (${
        countedBy({ counts: found.uses
          .program, },)
      }), ${String(totals.below,)} name a library the order puts below their own (${
        countedBy({ counts: found.uses
          .below, },)
      }), and ${String(totals.unplaced,)} cannot be placed (${
        countedBy({ counts: found.uses
          .unplaced, },)
      }); ${String(totals.above,)} name a library the order puts above their own, which the plan lets a library use (${
        countedBy({ counts: found.uses
          .above, },)
      }), and ${String(totals.own,)} name the file's own crate, which is not counted (${
        countedBy({ counts: found.uses
          .own, },)
      }); the reading looked in ${SOURCE_PLACES}${
        forbidden.length === 0 ? '' : `; first: ${firstFew(forbidden,)}`
      }; ${UNREAD_STAND_ALONE}`,
  };
}
