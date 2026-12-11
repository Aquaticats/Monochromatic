/**
 What rounds 10 and 11 of the crate split are read from: whether one library the plan lifts has left the program crate, or
 only had a manifest written for it.

 A manifest under `package/<job>/core-rust` is a package and never a lift. The file can be written while every file the
 plan places in the library still stands under the program crate's `src` folder, and a manifest written before the files
 move would turn both rounds done with the library still inside the program. So one library reads lifted only when five
 things hold together, and the line names each one that does not:

 - a manifest stands at `package/<job>/core-rust/Cargo.toml` and declares a package, which is the test
   `the-crate-split-rounds-left-sources.ts` makes for every round that asks it;
 - that package holds Rust source of its own, under `package/<job>/core-rust`;
 - none of the files the command's placing gives the library still stands under the program crate's source root, which is
   the reading `placementsIn({ data, tree: placementTreeOf(...) })` answers and the one round 5 counts with;
 - a file stands at every path the placing names for it inside its own package, which is the state round 7 reads for the
   program and which a lift that wrote its files elsewhere inside the package would otherwise leave short of the plan. The
   files are every file the placing gives the library, however it is placed: each row that names it, each file that stands
   in the program crate under the sidecar or split rule, and each file its own files declare beside them;
 - the program's manifest names the library wherever a file of the program names the library's crate. That is the plan's
   own sentence for the last round of the split: "its `Cargo.toml` keeps `[[bin]]`, the one `[[test]]` target for the
   built program, the binstall metadata and the release profile, and loses the dependencies the libraries took"
   (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 11), read beside "It depends on the eight
   libraries in its `Cargo.toml`" (same page, "The program crate"). A program file that names a library's crate is a
   program that depends on it, so the manifest owes that library a dependency line; a program file and a manifest that
   disagree about it are a program that cannot build.

 The line also prints, for each library, how many places the plan's data names it at and how many files the placing gives
 it that still stand in the program crate, so a reader sees how far each lift has come rather than only that it is not done.
 */
import { join, } from 'node:path';

import type { PlacementRow, } from './the-crate-split-rounds-left-data-shapes.ts';
import { isTheProgram, } from './the-crate-split-rounds-left-library-uses.ts';
import { levelOfDataPaths, } from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  firstFew,
  linesOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { dependencyOn, } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
import { programPackagesIn, } from './the-crate-split-rounds-left-what-the-program-may-take.ts';
import {
  cratePathOf,
  libraryCrateNameOf,
  libraryManifestPathOf,
  libraryPackageFolderOf,
} from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
import {
  packageSourceCountOf,
  whatALiftedPackageHolds,
  whyThePackageFallsShort,
} from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  CORE_RUST_FOLDER,
  type CrateSources,
  PACKAGE_FOLDER,
  PLACEMENT_DATA,
  PROGRAM_MANIFEST,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  exists,
  isDirectory,
  manifestStands,
  readText,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import { unplacedFilesSentenceOf, } from './the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts';
import { pathsThePlacingGivesALibrary, } from './the-crate-split-rounds-left-the-paths-a-lift-owes.ts';
import {
  readLiftedLibrarySources,
  type LiftedLibrarySources,
} from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import { declaredFilesOf, } from './the-crate-split-rounds-left-subjects-of-sidecars.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 One library's lift, as the facts of the tree answer it and as the line prints them.
 */
export type LiftedLibraryReading = {
  /**
   The library's job name, which the plan gives its package folder.
   */
  readonly library: string;
  /**
   Its manifest's path, as a reader opens it from the repository's top level.
   */
  readonly manifest: string;
  /**
   Whether a manifest stands there and declares a package.
   */
  readonly manifestStands: boolean;
  /**
   How many Rust sources its package holds, under `package/<job>/core-rust`.
   */
  readonly packageSources: number;
  /**
   How many rows of the plan's data name the library, which is how many moves the plan gives it; a library no row names
   has no file the placing gives it.
   */
  readonly namedPlaces: number;
  /**
   The files standing under the program crate's source root that the placing gives it, by their path under `src`, and
   none once the library has left.
   */
  readonly stillStanding: readonly string[];
  /**
   The paths inside the library's own package that the placing names for its files and no file stands at, as a reader
   opens them from the repository's top level, and none once the lift has written every one of its files where its
   placement names it.
   */
  readonly pathsNoFileStandsAt: readonly string[];
  /**
   How many paths inside its package the placing names for the library's files: every row that names it, every file the
   placing gives it that stands in the program crate, and every file its own files declare beside them.
   */
  readonly filesExpected: number;
  /**
   The files of the program that name the library's crate, by their path under the crate's `src` folder.
   */
  readonly programFilesNaming: readonly string[];
  /**
   Whether the program's manifest names the library as a dependency.
   */
  readonly manifestNames: boolean;
  /**
   Whether a `README.md` stands beside the library's manifest, which step 10 asks the lift to write with the job line in its
   first paragraph.
   */
  readonly readmeStands: boolean;
  /**
   Whether a `mise.toml` stands beside the library's manifest, which step 10 asks for like a sibling package's.
   */
  readonly miseStands: boolean;
  /**
   The library crates its own files write by crate name whose manifest entry is no path dependency pinned to one version,
   named as the line names them, and none when every one of them is one.
   */
  readonly unpinnedDependencies: readonly string[];
  /**
   The dependency entries of its manifest that name the program's package or a crate the plan folds into the program,
   named as a reader searches the manifest, and none when its manifest names neither.
   */
  readonly programDependencies: readonly string[];
  /**
   The files of its own package that write the program crate's name, which name a crate it cannot reach once it is lifted.
   */
  readonly programPaths: readonly string[];
  /**
   Whether every fact the tree can answer about the lift holds: the five the lift's files and manifest answer, the two files
   step 10 asks beside the manifest, its dependency tables, and no path of its files into the program.
   */
  readonly lifted: boolean;
  /**
   One sentence for each fact that does not hold, naming what a reader would mend.
   */
  readonly why: readonly string[];
};

/**
 Read whether each library the plan lifts has left the program crate.

 The plan's placement data is read here, so the calling round holds no copy of the lists that say which files are the
 program's. A library the caller names that no row of the plan's data names is refused: the line says so, and no empty list
 of files counts it lifted.

 @param root - repository root the data, the manifest and the package folders are read from

 @param sources - the program crate's sources, read once for every predicate

 @param libraries - the libraries to read, in the order the line prints them

 @returns one reading per library, in that order

 @throws Error when the plan's placement data or the program's manifest cannot be read

 @example
 ```ts
 const readings = await liftedLibraryReadingsOf({ root: '/repo', sources, libraries: ['safe-file-saving'] });
 ```
 */
export async function liftedLibraryReadingsOf({
  root,
  sources,
  libraries,
}: ReadingContext & {
  readonly sources: CrateSources;
  readonly libraries: readonly string[];
},): Promise<readonly LiftedLibraryReading[]> {
  /**
   The folder the program crate's sources sit in.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   The plan's data, whose two crate lists say which files are the program's.
   */
  const data = await placementDataOf({ root, },);
  /**
   The placing of one file of the crate, in the order the placement guide gives.
   */
  const placements: Placements = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  /**
   Each file the placing gives a library, by the library's crate name, with the row or rule that placed it.
   */
  const given = new Map<string, {
    readonly file: string;
    readonly row: PlacementRow
  }[]>();
  /**
   The files of the program, by their absolute path.
   */
  const program: string[] = [];
  /**
   Each file of the crate's path under its `src` folder, by the file's absolute path.
   */
  const underOf = new Map<string, string>();
  for (const source of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: source,
    },);
    underOf.set(
      source,
      under,
    );
    /**
     Where the plan puts this file, and nothing when none of the placing's rules places it.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined)
      continue;
    if (isTheProgram({
      crate: row.crate,
      folded: data.folded,
    },)) {
      program.push(source,);
      continue;
    }
    /**
     The files this placing has given that library so far, or the empty list its first file starts.
     */
    const held = given.get(row.crate,) ?? [];
    held.push({
      file: source,
      row,
    },);
    given.set(
      row.crate,
      held,
    );
  }
  /**
   Every row of the plan's data, the planning rows and the decided ones, each with the key the data writes it under: a
   planning row is keyed by a module's name and a decided row by the path its file came from.
   */
  const rows = [
    ...data.placements
      .entries(),
    ...data.decided
      .entries(),
  ];
  /**
   Each crate's rows, by the crate's name, in the order the data writes them.

   A row is the record of one move and is never rewritten after it, so this list says how many moves the plan gives a
   library whether or not any of them still stands in the program crate, and a rule that places a file with no row of its
   own gives it files this list does not hold. That is what shows how far a lift has come: the places stay and the files
   standing under them go, and each row's target path inside its crate is what the fifth fact asks about.
   */
  const rowsOfCrate = new Map<string, {
    readonly key: string;
    readonly row: PlacementRow
  }[]>();
  for (const [key, row] of rows) {
    /**
     This crate's rows so far, or the empty list its first row starts.
     */
    const named = rowsOfCrate.get(row.crate,) ?? [];
    named.push({
      key,
      row,
    },);
    rowsOfCrate.set(
      row.crate,
      named,
    );
  }
  /**
   The level every path key of the plan's data carries above a file's own folder, which a row that names no file has its
   file name read from.
   */
  const level = levelOfDataPaths({ data, },);
  /**
   Every file the program crate's own files declare in another file, which names the sidecars a lift must not lose.
   */
  const crateDeclarations = declaredFilesOf({ sources, },);
  /**
   Each library's own package's sources, by the library's job name, and none for a library no package stands for.
   */
  const packages = new Map<string, LiftedLibrarySources>();
  for (const one of await readLiftedLibrarySources({ root, },)) {
    packages.set(
      one.library,
      one,
    );
  }
  /**
   The program's manifest, whole, which says which libraries it depends on and what its own package is called.
   */
  const programManifestText = await readText({ path: join(
    root,
    PROGRAM_MANIFEST,
  ), },);
  /**
   The program's manifest's lines, which say which libraries it depends on.
   */
  const programManifest = linesOf({ text: programManifestText, },);
  /**
   The package names a lifted package may not depend on, and the path a file writes the program crate's name by.
   */
  const forbidden = programPackagesIn({
    text: programManifestText,
    folded: data.folded,
  },);
  return await Promise.all(libraries.map(async function readingOf(library) {
    /**
     The manifest this library would publish itself with.
     */
    const manifest = libraryManifestPathOf({
      root,
      library,
    },);
    /**
     Whether a file stands at that path, and whether it declares a package.
     */
    const asked = {
      there: await exists({ path: manifest, },),
      stands: await manifestStands({ path: manifest, },),
    };
    /**
     The manifest's path as a reader opens it from the repository's top level.
     */
    const named = nameInTree({
      root,
      path: manifest,
    },);
    /**
     The files the placing gives it that still stand under the program crate's source root, by their path under `src`.
     */
    const stillStanding = (given.get(library,) ?? []).map(function under(one) {
      return underOf.get(one.file,) ?? '';
    },);
    /**
     The files of the program that name the library's crate, by their path under `src`.
     */
    const programFilesNaming = program.filter(function namesTheCrate(file) {
      /**
       This file's text.
       */
      const text = sources.texts
        .get(file,)
        ?? '';
      return text.includes(cratePathOf({ library, },),);
    },)
      .map(function under(file) {
        return underOf.get(file,) ?? '';
      },);
    /**
     Whether the program's manifest names the library as a dependency, read by the rule round 13 reads it with.
     */
    const manifestNames = programManifest.some(function dependsOn(line) {
      /**
       The library this line depends on, when it depends on one of the libraries asked about.
       */
      const dependency = dependencyOn({
        line,
        libraries: [library,],
      },);
      return dependency.library === library;
    },);
    /**
     How many Rust sources the library's package holds.
     */
    const packageSources = await packageSourceCountOf({
      root,
      library,
    },);
    /**
     The library's own package's sources and the files they declare, which name the sidecars and files a lift must not
     lose, and nothing when no package stands for it.
     */
    const ownPackage = packages.get(library,);
    /**
     Every file the library's package's own files declare, and nothing when no package stands for it.
     */
    const packageDeclarations = ownPackage === undefined
      ? undefined
      : declaredFilesOf({ sources: ownPackage, },);
    /**
     The paths inside its package a file must stand at, and the paths no file stands at, which the placing names.
     */
    const placed = await pathsThePlacingGivesALibrary({
      root,
      library,
      data,
      level,
      placements,
      rows: rowsOfCrate.get(library,)
        ?? [],
      given: given.get(library,)
        ?? [],
      crateDeclarations,
      crateUnderOf: underOf,
      ...(ownPackage === undefined ? {} : { ownPackage }),
      ...(packageDeclarations === undefined ? {} : { packageDeclarations }),
    },);
    /**
     What its manifest, its page, its task file and its own files say about the lift, which step 10 asks beside the facts
     above.
     */
    const packageFacts = await whatALiftedPackageHolds({
      root,
      library,
      manifest: asked.stands
        ? await readText({ path: manifest, },)
        : '',
      manifestStands: asked.stands,
      texts: ownPackage?.texts
        ?? new Map<string, string>(),
      siblingLibraries: data.lifted,
      programPackages: forbidden.programPackages,
      ...(forbidden.programCratePath === undefined ? {} : { programCratePath: forbidden.programCratePath }),
    },);
    /**
     The rows of the plan's data that name this library, which is what the line's count of places prints.
     */
    const places = rowsOfCrate.get(library,);
    /**
     The paths inside its package a file must stand at.
     */
    const owedPaths = placed.expected;
    /**
     The paths inside its package that no file stands at.
     */
    const { pathsNoFileStandsAt } = placed;
    /**
     One sentence for each fact that does not hold.
     */
    const why: string[] = [];
    if (!asked.stands) {
      why.push(asked.there
        ? `the manifest at ${named} declares no package`
        : `no manifest stands at ${named}`,);
    }
    if (packageSources === 0) {
      /**
       The library's package folder as a reader opens it.
       */
      const folder = nameInTree({
        root,
        path: libraryPackageFolderOf({
          root,
          library,
        },),
      },);
      why.push(`its package at ${folder} holds no Rust source of its own`,);
    }
    if (!rowsOfCrate.has(library,)) {
      why.push(`no row of ${PLACEMENT_DATA} names it, so the plan gives it no file`,);
    }
    if (stillStanding.length > 0) {
      why.push(`files the placing gives it that still stand in ${PACKAGE_FOLDER}/src: ${
        String(stillStanding.length,)
      }, first ${firstFew(stillStanding,)}`,);
    }
    /**
     Whether the first two facts hold, which is the state the fifth fact speaks about: a package that stands and holds
     source of its own.
     */
    const packageStandsWithSource = asked.stands && (packageSources > 0);
    /**
     The sentence the fifth fact owes a reader, and no sentence when every file the placing gives it stands at its path.
     */
    const unplaced = packageStandsWithSource
      ? unplacedFilesSentenceOf({
        library,
        expected: placed.expected,
        pathsNoFileStandsAt: placed.pathsNoFileStandsAt,
        shelfReadable: data.stands !== undefined,
        ...(data.standsProblem === undefined ? {} : { shelfProblem: data.standsProblem, }),
      },)
      : {};
    if (unplaced.sentence !== undefined)
      why.push(unplaced.sentence,);
    if ((programFilesNaming.length > 0) && (!manifestNames)) {
      why.push(`${PROGRAM_MANIFEST} names no ${libraryCrateNameOf({ library, },)}, which ${
        String(programFilesNaming.length,)
      } files of the program name`,);
    }
    if (packageStandsWithSource) {
      /**
       One sentence for each fact step 10 asks the package to hold that does not hold.
       */
      const short = whyThePackageFallsShort({
        packageFacts,
        named,
      },);
      why.push(...short,);
    }
    return {
      library,
      manifest: named,
      manifestStands: asked.stands,
      packageSources,
      namedPlaces: places === undefined ? 0 : places.length,
      stillStanding,
      pathsNoFileStandsAt,
      filesExpected: owedPaths.count,
      programFilesNaming,
      manifestNames,
      readmeStands: packageFacts.readmeStands,
      miseStands: packageFacts.miseStands,
      unpinnedDependencies: packageFacts.unpinnedDependencies,
      programDependencies: packageFacts.programDependencies,
      programPaths: packageFacts.programPaths,
      lifted: why.length === 0,
      why,
    };
  },),);
}
