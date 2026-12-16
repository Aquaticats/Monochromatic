/**
 A control on the split's round 5 for the repair library: no test file the placement data places in
 `fix-packages-after-copying-a-folder` names a module the plan places in the program, and the library's test files are read
 by name.

 The counting is the split command's own, not a second one: `placementDataOf`, `placementsIn` and `placementTreeOf` place
 each file, and `countedPathsOfACrateFile` counts the paths one file of the program crate writes and the use each makes,
 which is the function round 5 counts every library file with. This file gathers the library's own sidecars and the four
 maps that function needs, exactly as round 5 gathers them, and asserts on the paths whose use it names the program; the
 order the crates stand in is the command's `orderOf`.

 What this control adds to round 5's own line is the pair of facts the round is about and no line of the command prints:
 that the reading reached the library's test files at all, and that none of them names the program. A tree whose placement
 stopped placing those files would otherwise read as a tree with no use.

 The lift took the library's files out of the program crate and into `package/<job>/core-rust/src`
 (`the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`), so this file reads that place too, as round 5 does:
 `readLiftedLibrarySources`, `liftedLibraryFilesOf` and `liftedCratesOf` gather it, and `countedPathsOfALiftedFile` counts
 each of its files. Inside a lifted crate `crate::` names one of the library's own modules, so a file there names the
 program by the program crate's name, `monochromatic_git_policy_cli::`, which is what round 5 counts as a use of the
 program for a lifted library.

 The placement data keys a row's path with the level the crate's sources stood under (`native/`), and a file standing one
 level up is placed by the same row (`the-crate-split-rounds-left-level-a-data-path-carries.ts`). So the fixture below
 holds one row set and is read twice: once with its files under the level and once with them one level up, which is the
 shape the tree takes when that level leaves it.
 */
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  countedPathsOfACrateFile,
  countedPathsOfALiftedFile,
  type LiftedCrate,
} from './the-crate-split-rounds-left-library-file-uses.ts';
import {
  isTheProgram,
  orderOf,
  writtenNameOf,
} from './the-crate-split-rounds-left-library-uses.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import { PROGRAM_CRATE, } from './the-crate-split-rounds-left-reading.ts';
import {
  isPlacedByItsOwnRow,
  moduleChainOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  liftedLibraryFilesOf,
  readLiftedLibrarySources,
} from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import {
  readCrateSources,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import { liftedCratesOf, } from './the-crate-split-rounds-left-the-crates-the-lifted-packages-hold.ts';

/**
 The library this control is about: the crate name the plan gives the repair's own files.
 */
const THE_LIBRARY = 'fix-packages-after-copying-a-folder';

/**
 The crate name the plan gives the program, which is the one every other folder of the crate belongs to until its
 library is lifted.
 */
const THE_PROGRAM = 'cli';

/**
 The test files the library holds once its lift has taken them into its own package, read by name so that a reading which
 reached none fails here instead of passing as a tree with no use.

 Five of the six the placement data placed in the library before the lift kept their names. The lift renamed the sixth,
 whose subject `shell_quote.rs` became `quoting_bytes_for_a_shell_command.rs`, because a library may name no worktree of
 the program it repairs (`the-paths-the-copied-folder-repair-library-took-out-of-the-program-crate.md`). The copy control
 `package_repair_tree_clone_placing_tests` was written into the library after its lift, beside the placing it controls.
 */
const THE_LIBRARYS_TEST_FILES: readonly string[] = [
  'package_repair_cargo_concurrent_tests',
  'package_repair_prewarm_entry_tests',
  'package_repair_relink_words_tests',
  'package_repair_report_tests',
  'package_repair_toolchain_copy_removal_tests',
  'package_repair_tree_clone_placing_tests',
  'quoting_bytes_for_a_shell_command_tests',
];

/**
 The program crate's name as a Rust file writes it, which is how a file of a lifted library names the program.
 */
const PROGRAM_CRATE_NAME = writtenNameOf({ crate: PROGRAM_CRATE, },);

/**
 The one test file this round moves whole, whose controls all need a directory of the program's own read: it must read as
 the program's after the move, and this is the name it takes there.
 */
const THE_MOVED_TOOLCHAIN_FILE = 'the_toolchain_repair_of_a_worktree_that_starts_there_tests';

/**
 The program folder the placement data gives the directory a repair's command starts in, which is where the controls that
 build one stand once this round has moved them there.
 */
const THE_START_DIRECTORY_FOLDER = 'the_control_words_policy_names_and_process_start_directory';

/**
 The repository root this file stands in, four folders below the file itself.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const SCRATCH_PARENT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 One path a library file writes that names a module of the program.
 */
type ProgramPath = {
  /** The file that writes the path, by its path under the crate's `src` folder. */
  readonly file: string;
  /** The path as the file writes it, from the crate root. */
  readonly path: string;
};

/**
 What one reading of a tree answered.
 */
type LibraryReading = {
  /**
   How many test files the reading found the library holding, wherever its lift has put them, which is what keeps the
   reading from passing unrun.
   */
  readonly testFiles: number;
  /** The module names of those files, so a case can ask for one by name. */
  readonly names: readonly string[];
  /** Every path of those files that names a module of the program. */
  readonly programPaths: readonly ProgramPath[];
};

/**
 Whether a file's own name makes it a sidecar, which is the shape every test file of this crate takes.
 */
function isASidecar({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): boolean {
  return pathUnderSource.endsWith('_tests.rs',);
}

/**
 Every test file the placement data places in one library, and every path of theirs that names the program.

 The four maps this builds are the ones round 5 builds for the whole crate: each module the plan places by the run of
 names its file stands inside and by its own name, and every module the tree holds. A file with no row is left out, which
 is what round 5 does and what lets it read a crate whose placement is not finished.

 @param root - repository root to read

 @param library - the crate name the plan places the files in

 @returns the count of the library's test files, their module names, and the paths of theirs that name the program

 @example
 ```ts
 const reading = await programPathsOfTheLibrarysTestFiles({ root: '/repo', library: 'fix-packages-after-copying-a-folder' });
 ```
 */
async function programPathsOfTheLibrarysTestFiles({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): Promise<LibraryReading> {
  /**
   Every file of the crate's sources, with their text read once.
   */
  const sources = await readCrateSources({ root, },);
  /**
   The plan's placement data.
   */
  const data = await placementDataOf({ root, },);
  /**
   The folder the crate's sources sit in, which is where every path of a row starts.
   */
  const sourceRoot: string = sourceRootOf({ root, },);
  /**
   The tree's two facts about the crate, which the module a `super::` path is read from comes from.
   */
  const tree = placementTreeOf({
    sources,
    sourceRoot,
  },);
  /**
   The placing of every file, in the order the placement guide gives.
   */
  const placements: Placements = placementsIn({ data, tree, },);
  /**
   The order the crates stand in for a use of one by another.
   */
  const order: readonly string[] = orderOf({
    lifted: data.lifted,
    folded: data.folded,
  },);
  /**
   Each module the plan places, by the run of names the file that declares it stands inside, with the crate it is placed in.
   */
  const moduleChains = new Map<string, string>();
  /**
   Each module the plan places, by its own name, with the run of names it stands inside.
   */
  const chainsByName = new Map<string, readonly string[]>();
  /**
   Every module the tree holds, placed or not, by the same run of names.
   */
  const treeChains = new Set<string>();
  /**
   The test files the plan places in the library, with the run of names each stands inside and its text.
   */
  const testFiles: {
    readonly under: string;
    readonly ownChain: readonly string[];
    readonly text: string
  }[] = [];
  for (const file of sources.sources) {
    /**
     The file's path under the crate's `src` folder, as a row keys it.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    /**
     The modules this file stands inside, its own last.
     */
    const chain = moduleChainOf({
      pathUnderSource: under,
      subjects: tree.subjects,
    },);
    treeChains.add(chain.join(CHAIN_SEPARATOR,),);
    const { row, } = placements.rowOf(under,);
    if (row === undefined)
      continue;
    if ((row.crate === library) && isASidecar({ pathUnderSource: under, },)) {
      testFiles.push({
        under,
        ownChain: chain,
        text: sources.texts.get(file,) ?? '',
      },);
    }
    if (!isPlacedByItsOwnRow({ pathUnderSource: under, },))
      continue;
    moduleChains.set(
      chain.join(CHAIN_SEPARATOR,),
      row.crate,
    );
    if (!chainsByName.has(moduleOf({ pathUnderSource: under, },),)) {
      chainsByName.set(
        moduleOf({ pathUnderSource: under, },),
        chain,
      );
    }
  }
  /**
   The paths that name the program, counted by the command's own reading of one file.
   */
  const programPaths: ProgramPath[] = [];
  for (const file of testFiles) {
    for (const path of countedPathsOfACrateFile({
      text: file.text,
      ownChain: file.ownChain,
      chainsByName,
      moduleChains,
      treeChains,
      own: library,
      order,
      folded: data.folded,
    },)) {
      if (path.use === 'program') {
        programPaths.push({
          file: file.under,
          path: path.written,
        },);
      }
    }
  }
  /**
   The names a path names a module of the program's crate by at that crate's root, which is what a lifted file's `crate::`
   path names when the library it stands in holds no module of that name.
   */
  const programRoots = new Set<string>();
  for (const [chain, crate] of moduleChains) {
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
   Every lifted library's own sources, read in the packages the plan's decision names and in no folder of the crate.
   */
  const libraries = await readLiftedLibrarySources({ root, },);
  /**
   Each lifted library's own crate, as its files declare it, and the modules each of its files stands inside.
   */
  const held = liftedCratesOf({
    libraries,
    programRoots,
  },);
  /**
   This library's own test files, wherever its lift has put them: a test file's own name makes it a sidecar, so the same
   rule reads both places.
   */
  const filesOfThePackage = liftedLibraryFilesOf({ libraries, },)
    .filter(function ofThisLibrary(file) {
      return file.library === library;
    },)
    .filter(function isATestFile(file) {
      return isASidecar({ pathUnderSource: nameInTree({
        root,
        path: file.file,
      },), },);
    },);
  /**
   This library's own crate, as the files of its package declare it.
   */
  const liftedCrate: LiftedCrate = held.crates.get(library,)
    ?? {
      chains: new Set<string>(),
      items: new Set<string>(),
      programRoots,
    };
  for (const file of filesOfThePackage) {
    for (const path of countedPathsOfALiftedFile({
      text: file.text,
      ownChain: held.chainsOfFiles.get(file.file,)
        ?? [],
      crate: liftedCrate,
      own: library,
      order,
      folded: data.folded,
    },)) {
      if (path.use === 'program') {
        programPaths.push({
          file: nameInTree({
            root,
            path: file.file,
          },),
          path: path.written,
        },);
      }
    }
  }
  return {
    testFiles: testFiles.length + filesOfThePackage.length,
    names: [
      ...testFiles.map(function moduleOfFile(one) {
        return moduleOf({ pathUnderSource: one.under, },);
      },),
      ...filesOfThePackage.map(function moduleOfLiftedFile(file) {
        return moduleOf({ pathUnderSource: nameInTree({
          root,
          path: file.file,
        },), },);
      },),
    ],
    programPaths,
  };
}

/**
 One file of the crate found by its own name, with the placing the split command answers for it.
 */
type Placing = {
  /** The file's path under the crate's `src` folder, wherever the tree keeps it. */
  readonly under: string;
  /** The crate the file's row sends it to. */
  readonly crate: string;
  /** The target folder the file's row sends it to. */
  readonly folder: string;
};

/**
 What looking for files by their own names answered: the files a row places, and the files no row places.
 */
type PlacingsFound = {
  /** The files a row of the placement data places, in the order the names are given. */
  readonly placings: readonly Placing[];
  /** The paths of the files the names reached and no row places. */
  readonly unplaced: readonly string[];
};

/**
 The placing of each file of this crate whose own name is one of the given, wherever the tree keeps it.

 @param root - repository root to read

 @param names - the file names to find

 @returns the placings found, and the paths no row places

 @example
 ```ts
 const found = await placingsOfFilesNamed({ root: '/repo', names: ['a_file_tests.rs'] });
 ```
 */
async function placingsOfFilesNamed({
  root,
  names,
}: {
  readonly root: string;
  readonly names: readonly string[];
},): Promise<PlacingsFound> {
  /**
   Every file of the crate's sources, which a placing reads the tree through.
   */
  const sources = await readCrateSources({ root, },);
  /**
   The plan's placement data.
   */
  const data = await placementDataOf({ root, },);
  /**
   The folder the crate's sources sit in, which is where every path of a row starts.
   */
  const sourceRoot: string = sourceRootOf({ root, },);
  /**
   The placing of every file, in the order the placement guide gives.
   */
  const placements: Placements = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  /**
   The files the names reach, each with the file of the crate it is and the placing its row answers.
   */
  const found = sources.sources
    .filter(function named(file) {
      return names.some(function endsWith(name) {
        return file.endsWith(`/${name}`,);
      },);
    },)
    .map(function placingOf(file) {
      /**
       The file's path under the crate's `src` folder, as a row keys it.
       */
      const under = nameInTree({
        root: sourceRoot,
        path: file,
      },);
      return {
        under,
        row: placements.rowOf(under,).row,
      };
    },);
  return {
    placings: found
      .filter(function placed(one) {
        return one.row !== undefined;
      },)
      .map(function placing(one) {
        return {
          under: one.under,
          crate: one.row?.crate ?? '',
          folder: one.row?.folder ?? '',
        };
      },),
    unplaced: found
      .filter(function noRow(one) {
        return one.row === undefined;
      },)
      .map(function path(one) {
        return one.under;
      },),
  };
}

/**
 One file a fixture tree holds: its path under the fixture's root, and its text.
 */
type FixtureFile = {
  /** The path under the fixture's root. */
  readonly path: string;
  /** The file's text. */
  readonly text: string;
};

/**
 The placement data a fixture tree is read with: no planning row and no source folder's target, because the fixture's
 rows are decided rows keyed by a path, which is the shape the crate's own rows have.
 */
const FIXTURE_PLACEMENTS: string = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: {},
      folder_placement: {},
    },
  },
  undefined,
  2,
)}
`;

/**
 The three decided rows of the fixture, keyed by the paths they name with the level the crate's sources stood under. One
 row set serves both shapes of the tree: a file standing under the level, and the same file one level up.
 */
const FIXTURE_DECIDED_ROWS: string = `${JSON.stringify(
  {
    [`native/repair/a_library_test_file.rs`]: {
      crate: THE_LIBRARY,
      folder: 'repairing_installed_packages',
      file: 'a_library_test_file',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
    [`native/repair/a_library_module.rs`]: {
      crate: THE_LIBRARY,
      folder: 'repairing_installed_packages',
      file: 'a_library_module',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
    [`native/foundation/a_program_module.rs`]: {
      crate: THE_PROGRAM,
      folder: 'the_words_meant_for_this_wrapper',
      file: 'a_program_module',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
  },
  undefined,
  2,
)}
`;

/**
 The decision about which libraries the plan lifts, which a placing reads beside the rows: the one library is lifted, and
 no crate name folds into the program.
 */
const FIXTURE_LIFTED_LIBRARIES: string = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [THE_LIBRARY,],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The library's test file that names a program module, which a tree holding it must report.
 */
const FIXTURE_NAMES_THE_PROGRAM = `//! A library test file that names a module the plan places in the program.

use crate::foundation::a_program_module::AThing;
`;

/**
 The library's test file that names only a module of its own crate and one of the standard library, which no reading
 reports.
 */
const FIXTURE_NAMES_NO_PROGRAM = `//! A library test file that names no module the plan places in the program.

use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::a_library_module::AnotherThing;
use std::path::PathBuf;
`;

/**
 The file the library's test file is a sidecar of, which the plan places in the library: a test file's own name follows
 its subject's, so the fixture needs one.
 */
const FIXTURE_A_LIBRARY_SUBJECT = `//! A module the plan places in the library, whose sidecar holds the controls.

/// A shape the library's own file names.
pub struct ASubject;

#[cfg(test)]
#[path = "a_library_test_file_tests.rs"]
mod a_library_test_file_tests;
`;

/**
 The module the library's test file may name, which the plan places in the library.
 */
const FIXTURE_ANOTHER_LIBRARY_MODULE = `//! A module the plan places in the library.

/// A shape the library's test file names.
pub struct AnotherThing;
`;

/**
 The module the plan places in the program, which the naming test file reaches.
 */
const FIXTURE_PROGRAM_MODULE = `//! A module the plan places in the program.

/// A shape the program's folder owns.
pub struct AThing;
`;

/**
 The manifest a lifted library's package publishes itself with, which is what makes its folder a package: the command
 reads a package only where a manifest declares one, and no file of a folder no manifest declares is compiled by anything.
 */
const FIXTURE_LIFTED_PACKAGE_MANIFEST = `[package]
name = "monochromatic-${THE_LIBRARY}"
`;

/**
 The test file of a lifted library that names a module of the program, which a file of a lifted crate writes by the
 program crate's name, and one module of its own crate, which `crate::` names there.
 */
const FIXTURE_LIFTED_NAMES_THE_PROGRAM = `//! A library test file, standing in the library's own package, that names a program module and one of its own crate.

use crate::a_library_module::AnotherThing;
use ${PROGRAM_CRATE_NAME}::foundation::a_program_module::AThing;
`;

/**
 The path that lifted test file writes to the program's module, as this control reads it out of the file.
 */
const THE_PROGRAM_PATH_IN_A_LIFTED_FILE =
  `${PROGRAM_CRATE_NAME}::foundation::a_program_module::AThing`;

/**
 The name the lifted fixture's own test file carries, which is what a case asks for by name.
 */
const THE_LIFTED_TEST_FILE = 'a_lifted_library_test_file_tests';

/**
 The folder one shape of the fixture tree keeps its source files under: the level, or nothing when the tree stands one
 level up.
 */
type ShapeOfTheTree = {
  /** The leading segment of every source file's path, empty when the files stand one level up. */
  readonly level: string;
};

/**
 The shape whose files stand under the level every row key names.
 */
const UNDER_THE_LEVEL: ShapeOfTheTree = { level: 'native/', };

/**
 The shape whose files stand one level up, which is the tree's shape once the level leaves it.
 */
const ONE_LEVEL_UP: ShapeOfTheTree = { level: '', };

/**
 The files one fixture tree holds: its two data files, its decided rows, and its sources at the given shape.

 @param libraryFile - the library test file's text, or nothing for a tree that holds none

 @param shape - the level the tree's source files stand under

 @returns every file of the fixture tree

 @example
 ```ts
 const files = fixtureFiles({ libraryFile: FIXTURE_NAMES_THE_PROGRAM, shape: ONE_LEVEL_UP });
 ```
 */
function fixtureFiles({
  libraryFile,
  shape,
}: {
  readonly libraryFile?: string;
  readonly shape: ShapeOfTheTree;
},): readonly FixtureFile[] {
  /**
   The files every shape of the tree holds.
   */
  const files: FixtureFile[] = [
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      text: FIXTURE_LIFTED_LIBRARIES,
    },
    {
      path: 'package/git-policy/cli/layout-placement/decided/native__repair.json',
      text: FIXTURE_DECIDED_ROWS,
    },
    {
      path: `package/git-policy/cli/src/${shape.level}foundation/a_program_module.rs`,
      text: FIXTURE_PROGRAM_MODULE,
    },
  ];
  if (libraryFile === undefined)
    return files;
  return [
    ...files,
    {
      path: `package/git-policy/cli/src/${shape.level}repair/a_library_test_file.rs`,
      text: FIXTURE_A_LIBRARY_SUBJECT,
    },
    {
      path: `package/git-policy/cli/src/${shape.level}repair/a_library_test_file_tests.rs`,
      text: libraryFile,
    },
    {
      path: `package/git-policy/cli/src/${shape.level}repair/a_library_module.rs`,
      text: FIXTURE_ANOTHER_LIBRARY_MODULE,
    },
  ];
}

/**
 The files a fixture tree holds whose library the lift has taken into its own package: the crate's own sources, the
 decision that lifts the library, and the library's package with its manifest, its module and its test file. The crate
 holds no library file of its own, which is the state the lift leaves.

 @param shape - the level the tree's source files stand under

 @returns every file of the fixture tree

 @example
 ```ts
 const files = liftedFixtureFiles({ shape: ONE_LEVEL_UP });
 ```
 */
function liftedFixtureFiles({ shape, }: {
  readonly shape: ShapeOfTheTree;
},): readonly FixtureFile[] {
  return [
    ...fixtureFiles({ shape, },),
    {
      path: `package/${THE_LIBRARY}/core-rust/Cargo.toml`,
      text: FIXTURE_LIFTED_PACKAGE_MANIFEST,
    },
    {
      path: `package/${THE_LIBRARY}/core-rust/src/a_library_module.rs`,
      text: FIXTURE_ANOTHER_LIBRARY_MODULE,
    },
    {
      path: `package/${THE_LIBRARY}/core-rust/src/${THE_LIFTED_TEST_FILE}.rs`,
      text: FIXTURE_LIFTED_NAMES_THE_PROGRAM,
    },
  ];
}

/**
 A fixture tree of the files given, in a folder of its own, which its holder disposes with `await using`.

 @param files - every file the tree holds

 @returns the fixture's folder, which disposes itself when the case ends

 @example
 ```ts
 await using fixture = await fixtureTree({ files: fixtureFiles({ libraryFile: FIXTURE_NAMES_NO_PROGRAM, shape: ONE_LEVEL_UP }) });
 ```
 */
async function fixtureTree({ files, }: {
  readonly files: readonly FixtureFile[];
},): Promise<{ readonly path: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  const folder = await mkdtempDisposable(join(
    SCRATCH_PARENT,
    'the-repair-librarys-test-files-name-no-program-file-',
  ),);
  await Promise.all(files.map(async function written(file) {
    const path = join(
      folder.path,
      file.path,
    );
    await mkdir(dirname(path,), { recursive: true, },);
    await writeFile(
      path,
      file.text,
    );
  },),);
  return folder;
}

await describe({
  name: 'the repair librarys test files name no program file',
  children: [
    //region The checkout this control stands in

    it({
      name: 'reads every test file the placement data places in the repair library',
      fn: async () => {
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: REPOSITORY_ROOT,
          library: THE_LIBRARY,
        },);
        expect([...reading.names,].toSorted(),).toEqual([...THE_LIBRARYS_TEST_FILES,].toSorted(),);
      },
    },),

    it({
      name: 'finds no test file of the repair library that names a program module',
      fn: async () => {
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: REPOSITORY_ROOT,
          library: THE_LIBRARY,
        },);
        expect(
          reading.programPaths
            .map(function line(one) {
              return `${one.file}: ${one.path}`;
            },)
            .join('\n',),
        ).toBe('',);
      },
    },),

    it({
      name: 'places the toolchain repair\'s controls in the program, and reads no test file of the library by that name',
      fn: async () => {
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: REPOSITORY_ROOT,
          library: THE_LIBRARY,
        },);
        expect(reading.names.includes(THE_MOVED_TOOLCHAIN_FILE,),).toBe(false,);
        const found = await placingsOfFilesNamed({
          root: REPOSITORY_ROOT,
          names: [`${THE_MOVED_TOOLCHAIN_FILE}.rs`,],
        },);
        expect(found.unplaced,).toEqual([],);
        expect(found.placings.map(function target(row) {
          return `${row.crate}/${row.folder}`;
        },),).toEqual([`${THE_PROGRAM}/${THE_START_DIRECTORY_FOLDER}`,],);
      },
    },),

    //endregion The checkout this control stands in

    //region A fixture tree, in the two shapes the level leaves

    it({
      name: 'reports the library test file that names a program module, under the level',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_THE_PROGRAM,
            shape: UNDER_THE_LEVEL,
          },),
        },);
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.programPaths,).toEqual([
          {
            file: 'native/repair/a_library_test_file_tests.rs',
            path: 'crate::foundation::a_program_module::AThing',
          },
        ],);
      },
    },),

    it({
      name: 'reports the same library test file one level up, by the row keyed with the level',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_THE_PROGRAM,
            shape: ONE_LEVEL_UP,
          },),
        },);
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.programPaths,).toEqual([
          {
            file: 'repair/a_library_test_file_tests.rs',
            path: 'crate::foundation::a_program_module::AThing',
          },
        ],);
      },
    },),

    it({
      name: 'reports no path of a library test file that names no program module, in either shape',
      fn: async () => {
        await using underTheLevel = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_NO_PROGRAM,
            shape: UNDER_THE_LEVEL,
          },),
        },);
        await using oneLevelUp = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_NO_PROGRAM,
            shape: ONE_LEVEL_UP,
          },),
        },);
        const readings = await Promise.all([underTheLevel.path, oneLevelUp.path,].map(async function read(root) {
          return programPathsOfTheLibrarysTestFiles({
            root,
            library: THE_LIBRARY,
          },);
        },),);
        expect(readings.map(function testFiles(one) {
          return one.testFiles;
        },),).toEqual([1, 1,],);
        expect(readings.map(function programPaths(one) {
          return one.programPaths;
        },),).toEqual([[], [],],);
      },
    },),

    it({
      name: 'reads no library test file in a tree that holds none, which the first case refuses',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({ shape: ONE_LEVEL_UP, },),
        },);
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.testFiles,).toBe(0,);
        expect(reading.programPaths,).toEqual([],);
        expect(reading.testFiles >= THE_LIBRARYS_TEST_FILES.length,).toBe(false,);
      },
    },),

    //endregion A fixture tree, in the two shapes the level leaves

    //region A tree whose library the lift has taken into its own package

    it({
      name: 'reads the library\'s test file in its own package, and reports the program crate\'s name it writes',
      fn: async () => {
        const files = liftedFixtureFiles({ shape: ONE_LEVEL_UP, },);
        await using fixture = await fixtureTree({ files, },);
        const reading = await programPathsOfTheLibrarysTestFiles({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.testFiles,).toBe(1,);
        expect(reading.names,).toEqual([THE_LIFTED_TEST_FILE,],);
        expect(reading.programPaths,).toEqual([
          {
            file: `package/${THE_LIBRARY}/core-rust/src/${THE_LIFTED_TEST_FILE}.rs`,
            path: THE_PROGRAM_PATH_IN_A_LIFTED_FILE,
          },
        ],);
      },
    },),

    //endregion A tree whose library the lift has taken into its own package
  ],
},);
