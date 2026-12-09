/**
 A control on the split's round 5 for the parallel library: no file the placement data places in
 `parallel-work-within-a-budget` names a module the plan places in the program, the one test that needs real Git stands
 beside the program file whose row sends it to `running_git_for_a_transaction`, and the panic control stands with its
 own subject and names no other module's test helper.

 The counting is the split command's own, not a second one: `placementDataOf`, `placementsIn` and `placementTreeOf` place
 each file, and `countedPathsOfACrateFile` counts the paths one file of the program crate writes and the use each makes,
 which is the function round 5 counts every library file with. The file side a path stands on is the rule the measured
 list of round 5 used, `/_tests?\.rs$|_test_support|fixture/` on the file's path under `src`
 (`the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`,
 its `is_test`), so the cases below assert on the test-side files alone: this round's brief counts the 14 paths those
 files wrote, and the release-side paths of the same library are the briefs of round 5's other half. This file gathers the library's own files and the four maps
 that function needs, exactly as round 5 gathers them, and asserts on the paths whose use it names the program; the order
 the crates stand in is the command's `orderOf`. A brace list's entries are paths of their own, and a `super::` or `self::`
 path is read from the module the file stands inside, so this file cannot disagree with
 `mise run //package/git-policy/cli:split:left` about what a use is.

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
  basename,
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { countedPathsOfACrateFile, } from './the-crate-split-rounds-left-library-file-uses.ts';
import { orderOf, } from './the-crate-split-rounds-left-library-uses.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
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
import {
  readCrateSources,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';

/**
 The library this control is about: the crate name the plan gives the parallel runner's own files.
 */
const THE_LIBRARY = 'parallel-work-within-a-budget';

/**
 The target folder the plan gives the program file the moved control exercises, which its row names.
 */
const THE_PROGRAM_FOLDER = 'running_git_for_a_transaction';

/**
 The program file the moved control runs Git through, by its own name, wherever the tree keeps it.
 */
const THE_PROGRAM_FILE = 'transaction_git_awaiting.rs';

/**
 The moved control, by its own name, wherever the tree keeps it.
 */
const THE_MOVED_CONTROL = 'an_item_may_await_a_git_child_tests.rs';

/**
 The library's subject of the panic control, by its own name, wherever the tree keeps it.
 */
const THE_PANIC_SUBJECT = 'a_panic_that_ends_one_item.rs';

/**
 The panic control, by its own name, wherever the tree keeps it.
 */
const THE_PANIC_CONTROL = 'a_panic_that_ends_one_item_tests.rs';

/**
 A path the panic control must not write: the test helper of a module the plan places in the program.
 */
const THE_PROGRAMS_TEST_HELPER = 'crate::merge::';

/**
 The fixture's own library file, which its decided row keyed with the level places in both shapes of the tree.
 */
const THE_LIBRARY_READER = 'a_library_reader_test_support.rs';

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
  /** How many files the placement data places in the library. */
  readonly libraryFiles: number;
  /** How many of those files are test-side, which is what keeps the reading from passing unrun. */
  readonly testFiles: number;
  /** Every path a test-side file writes that names a module of the program, which this round's brief is about. */
  readonly programPaths: readonly ProgramPath[];
  /** Every path a release-side file writes that names a module of the program, which round 5's other half closes. */
  readonly releaseProgramPaths: readonly ProgramPath[];
};

/**
 Whether a file is test-side, by the rule the measured list of round 5 used.

 That list's own script writes the rule as the regular expression `/_tests?\.rs$|_test_support|fixture/` on the file's
 path under `src`, and the four tests below ask its two halves with string methods instead, which this repository's lint
 asks for in place of a regular expression: a path that ends `_tests.rs` or `_test.rs` is a control's file, and one that
 holds `_test_support` or `fixture` is a test-support or fixture file. Everything else is release-side.

 @param under - the file's path under the crate's `src` folder

 @returns true when the file holds no line the release build ships

 @example
 ```ts
 isTestSide({ under: 'foundation/a_panic_that_ends_one_item_tests.rs' }); // true
 ```
 */
function isTestSide({ under, }: { readonly under: string },): boolean {
  return under.endsWith('_tests.rs',)
    || under.endsWith('_test.rs',)
    || under.includes('_test_support',)
    || under.includes('fixture',);
}

/**
 Every file the placement data places in one library, and every path of theirs that names the program.

 The four maps this builds are the ones round 5 builds for the whole crate: each module the plan places by the run of
 names its file stands inside and by its own name, and every module the tree holds. A file with no row is left out, which
 is what round 5 does and what lets it read a crate whose placement is not finished.

 @param root - repository root to read

 @param library - the crate name the plan places the files in

 @returns the count of the library's files and the paths of theirs that name the program

 @example
 ```ts
 const reading = await programPathsOfALibrary({ root: '/repo', library: 'parallel-work-within-a-budget' });
 ```
 */
async function programPathsOfALibrary({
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
  const placements: Placements = placementsIn(data, tree,);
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
   The files the plan places in the library, with the run of names each stands inside and its text.
   */
  const libraryFiles: {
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
    if (row.crate === library) {
      libraryFiles.push({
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
   The paths a test-side file writes that name the program, counted by the command's own reading of one file.
   */
  const programPaths: ProgramPath[] = [];
  /**
   The same paths of a release-side file, which round 5's other half closes and this round does not count.
   */
  const releaseProgramPaths: ProgramPath[] = [];
  for (const file of libraryFiles) {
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
      if (path.use !== 'program')
        continue;
      const found: ProgramPath = {
        file: file.under,
        path: path.written,
      };
      if (isTestSide({ under: file.under, },)) {
        programPaths.push(found,);
        continue;
      }
      releaseProgramPaths.push(found,);
    }
  }
  return {
    libraryFiles: libraryFiles.length,
    testFiles: libraryFiles.filter(function testSide(file) {
      return isTestSide({ under: file.under, },);
    },).length,
    programPaths,
    releaseProgramPaths,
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

 A file found with no row is no placing, and it is reported apart rather than as a placing whose crate is missing: a tree
 whose row did not follow a moved file then fails the case with the path named.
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
 const found = await placingsOfFilesNamed({ root: '/repo', names: ['transaction_git_awaiting.rs'] });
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
  const placements: Placements = placementsIn(data, placementTreeOf({
    sources,
    sourceRoot,
  },),);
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
 One source file of the crate found by its own name, with the folder it stands in and its text.
 */
type SourceFound = {
  /** The folder the file stands in, by its absolute path. */
  readonly folder: string;
  /** The file's text. */
  readonly text: string;
};

/**
 The file of the crate's sources whose own name is each of the names given.

 A name no file of the tree has is left out of the answer, so the case that asked for it fails on its own assertion,
 which names the file the tree is missing, rather than on a reading that refused.

 @param root - repository root to read

 @param names - the files' own names

 @returns each file found, by its own name, with the folder it stands in and its text

 @throws Error when two files of the tree have one of the names, because the case would read the wrong one

 @example
 ```ts
 const found = await sourcesNamed({ root: '/repo', names: ['transaction_git_awaiting.rs'] });
 ```
 */
async function sourcesNamed({
  root,
  names,
}: {
  readonly root: string;
  readonly names: readonly string[];
},): Promise<ReadonlyMap<string, SourceFound>> {
  /**
   Every file of the crate's sources, with their text read once.
   */
  const sources = await readCrateSources({ root, },);
  /**
   The files found, by their own names.
   */
  const found = new Map<string, SourceFound>();
  for (const name of names) {
    /**
     The files whose own name is the one given.
     */
    const reaches = sources.sources.filter(function named(file) {
      return basename(file,) === name;
    },);
    if (reaches.length > 1)
      throw new Error(`two files of the tree are named ${name}`,);
    /**
     The one file whose own name is the one given, or nothing when the tree holds none.
     */
    const [reached,] = reaches;
    if (reached === undefined)
      continue;
    found.set(
      name,
      {
        folder: dirname(reached,),
        text: sources.texts.get(reached,) ?? '',
      },
    );
  }
  return found;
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
    [`native/running_independent_jobs_side_by_side/a_library_reader_test_support.rs`]: {
      crate: THE_LIBRARY,
      folder: 'running_independent_jobs_side_by_side',
      file: 'a_library_reader_test_support',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
    [`native/running_independent_jobs_side_by_side/another_library_module_test_support.rs`]: {
      crate: THE_LIBRARY,
      folder: 'running_independent_jobs_side_by_side',
      file: 'another_library_module_test_support',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
    [`native/running_the_real_git_program/${THE_PROGRAM_FOLDER}/a_program_module.rs`]: {
      crate: 'cli',
      folder: THE_PROGRAM_FOLDER,
      file: 'a_program_module',
      why: 'The fixture places this file by one decided row keyed with the level the crate\'s sources stood under.',
    },
  },
  undefined,
  2,
)}
`;

/**
 The decision about which libraries the plan lifts, which a placing reads beside the rows: none is lifted, and no crate
 name folds into the program.
 */
const FIXTURE_LIFTED_LIBRARIES: string = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The library file that names a program module, which a tree holding it must report.
 */
const FIXTURE_NAMES_THE_PROGRAM = `//! A library file that names a module the plan places in the program.

use crate::${THE_PROGRAM_FOLDER}::a_program_module::AThing;
`;

/**
 The library file that names only a module of its own crate and one of the standard library, which no reading reports.
 */
const FIXTURE_NAMES_NO_PROGRAM = `//! A library file that names no module the plan places in the program.

use crate::running_independent_jobs_side_by_side::another_library_module_test_support::AnotherThing;
use std::path::PathBuf;
`;

/**
 The module the library's file may name, which the plan places in the library.
 */
const FIXTURE_ANOTHER_LIBRARY_MODULE = `//! A module the plan places in the library.

/// A shape the library's other file names.
pub struct AnotherThing;
`;

/**
 The module the plan places in the program, which the naming library file reaches.
 */
const FIXTURE_PROGRAM_MODULE = `//! A module the plan places in the program.

/// A shape the program's folder owns.
pub struct AThing;
`;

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

 @param libraryFile - the library reader's text, or nothing for a tree that holds no library file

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
      path: 'package/git-policy/cli/layout-placement/decided/native__running_independent_jobs_side_by_side.json',
      text: FIXTURE_DECIDED_ROWS,
    },
    {
      path: `package/git-policy/cli/src/${shape.level}running_the_real_git_program/${THE_PROGRAM_FOLDER}/a_program_module.rs`,
      text: FIXTURE_PROGRAM_MODULE,
    },
  ];
  if (libraryFile === undefined)
    return files;
  return [
    ...files,
    {
      path: `package/git-policy/cli/src/${shape.level}running_independent_jobs_side_by_side/a_library_reader_test_support.rs`,
      text: libraryFile,
    },
    {
      path: `package/git-policy/cli/src/${shape.level}running_independent_jobs_side_by_side/another_library_module_test_support.rs`,
      text: FIXTURE_ANOTHER_LIBRARY_MODULE,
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
    'the-parallel-library-names-no-program-file-',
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
  name: 'the parallel library\'s test files name no program file',
  children: [
    //region The checkout this control stands in

    it({
      name: 'reads every test file the placement data places in the parallel library',
      fn: async () => {
        const reading = await programPathsOfALibrary({
          root: REPOSITORY_ROOT,
          library: THE_LIBRARY,
        },);
        expect(reading.libraryFiles,).toBeGreaterThan(0,);
        expect(reading.testFiles,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'finds no test file of the parallel library that names a program module',
      fn: async () => {
        const reading = await programPathsOfALibrary({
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
      name: 'places the program file the moved control exercises in running_git_for_a_transaction',
      fn: async () => {
        const found = await placingsOfFilesNamed({
          root: REPOSITORY_ROOT,
          names: [THE_PROGRAM_FILE,],
        },);
        expect(found.unplaced,).toEqual([],);
        expect(
          found.placings.map(function target(row) {
            return `${row.crate}/${row.folder}`;
          },),
        ).toEqual([`cli/${THE_PROGRAM_FOLDER}`,],);
      },
    },),

    it({
      name: 'stands the moved control beside that program file, which declares it by its path line',
      fn: async () => {
        const found = await sourcesNamed({
          root: REPOSITORY_ROOT,
          names: [THE_PROGRAM_FILE, THE_MOVED_CONTROL,],
        },);
        const program = found.get(THE_PROGRAM_FILE,);
        const control = found.get(THE_MOVED_CONTROL,);
        expect(program,).toBeDefined();
        expect(control,).toBeDefined();
        expect(control?.folder,).toBe(program?.folder,);
        expect(program?.text.includes(`#[path = "${THE_MOVED_CONTROL}"]`,),).toBe(true,);
      },
    },),

    it({
      name: 'stands the panic control beside its own subject, which declares it by its path line',
      fn: async () => {
        const found = await sourcesNamed({
          root: REPOSITORY_ROOT,
          names: [THE_PANIC_SUBJECT, THE_PANIC_CONTROL,],
        },);
        const subject = found.get(THE_PANIC_SUBJECT,);
        const control = found.get(THE_PANIC_CONTROL,);
        expect(subject,).toBeDefined();
        expect(control,).toBeDefined();
        expect(control?.folder,).toBe(subject?.folder,);
        expect(subject?.text.includes(`#[path = "${THE_PANIC_CONTROL}"]`,),).toBe(true,);
        expect(control?.text.includes(THE_PROGRAMS_TEST_HELPER,),).toBe(false,);
      },
    },),

    //endregion The checkout this control stands in

    //region A fixture tree, in the two shapes the level leaves

    it({
      name: 'reports the library file that names a program module, under the level',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_THE_PROGRAM,
            shape: UNDER_THE_LEVEL,
          },),
        },);
        const reading = await programPathsOfALibrary({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.programPaths,).toEqual([
          {
            file: 'native/running_independent_jobs_side_by_side/a_library_reader_test_support.rs',
            path: `crate::${THE_PROGRAM_FOLDER}::a_program_module::AThing`,
          },
        ],);
      },
    },),

    it({
      name: 'reports the same library file one level up, by the row keyed with the level',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({
            libraryFile: FIXTURE_NAMES_THE_PROGRAM,
            shape: ONE_LEVEL_UP,
          },),
        },);
        const reading = await programPathsOfALibrary({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.programPaths,).toEqual([
          {
            file: 'running_independent_jobs_side_by_side/a_library_reader_test_support.rs',
            path: `crate::${THE_PROGRAM_FOLDER}::a_program_module::AThing`,
          },
        ],);
      },
    },),

    it({
      name: 'reports no path of a library file that names no program module, in either shape',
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
          return programPathsOfALibrary({
            root,
            library: THE_LIBRARY,
          },);
        },),);
        expect(readings.map(function testFiles(one) {
          return one.testFiles;
        },),).toEqual([2, 2,],);
        expect(readings.map(function programPaths(one) {
          return one.programPaths;
        },),).toEqual([[], [],],);
      },
    },),

    it({
      name: 'reads no library file in a tree that holds none, which the first case refuses',
      fn: async () => {
        await using fixture = await fixtureTree({
          files: fixtureFiles({ shape: ONE_LEVEL_UP, },),
        },);
        const reading = await programPathsOfALibrary({
          root: fixture.path,
          library: THE_LIBRARY,
        },);
        expect(reading.testFiles,).toBe(0,);
        expect(reading.programPaths,).toEqual([],);
        expect(reading.testFiles > 0,).toBe(false,);
      },
    },),

    //endregion A fixture tree, in the two shapes the level leaves
  ],
},);
