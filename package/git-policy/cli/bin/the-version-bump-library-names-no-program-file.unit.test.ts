/**
 A control on the split's round 5 for the version-bump library: no file the placement data places in
 `dependent-version-bump-check` names a module the plan places in the program, and the three differential fixtures that
 read the program's policy types stand in the program's folder for the version-bump check.

 The reading is the split command's own, not a second one: `placementDataOf`, `placementsIn` and `placementTreeOf` place
 each file, `pathsIn` reads every `crate::`, `super::` and `self::` path a file writes (each entry of a brace list a path
 of its own), `moduleNamedByAPath` names the module a path reaches from the module the file stands inside, and
 `isTheProgram` says whether that module's crate is the program or one of the crate names the plan folds into it. So this
 file cannot disagree with `mise run //package/git-policy/cli:split:left` about what a use is.

 One case reads this checkout, and two read a fixture of this test's own: one whose library file names a program module,
 which is how the reading is shown able to see the state it forbids (`AGENTS.md` rule `QPC`), and one whose library file
 names only library and standard-library modules.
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
  isTheProgram,
  moduleNamedByAPath,
} from './the-crate-split-rounds-left-library-uses.ts';
import {
  type PathInText,
  pathText,
  pathsIn,
} from './the-crate-split-rounds-left-paths-in-a-text.ts';
import { CHAIN_SEPARATOR, } from './the-crate-split-rounds-left-path-characters.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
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
 The library this control is about: the crate name the plan gives the version-bump check's own files.
 */
const THE_LIBRARY = 'dependent-version-bump-check';

/**
 The program's folder the three differential fixtures build the policy of the version-bump check from.
 */
const THE_PROGRAM_FOLDER = 'checking_version_bumps_in_a_commit';

/**
 The three fixtures this round moves, by their own file names, which the move keeps.
 */
const THE_FIXTURES: readonly string[] = [
  'dependent_version_fixture_cases.rs',
  'dependent_version_fixture_json.rs',
  'dependent_version_fixture_output.rs',
];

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
interface ProgramPath {
  /** The file that writes the path, by its path under the crate's `src` folder. */
  readonly file: string;
  /** The path as the file writes it, from the crate root. */
  readonly path: string;
}

/**
 What one reading of a tree answered.
 */
interface LibraryReading {
  /** How many files the placement data places in the library, which is what keeps the reading from passing unrun. */
  readonly libraryFiles: number;
  /** Every path of those files that names a module of the program. */
  readonly programPaths: readonly ProgramPath[];
}

/**
 Every file the placement data places in one library, and every path of theirs that names the program.

 A path's module is the split command's answer: a `crate::` path is read from the crate root, a `super::` or `self::` path
 from the module the file stands inside, and each entry of a brace list is a path of its own. So a use is answered by the
 crate that defines the module it reaches and never by the folder the file stands in.

 @param root - repository root to read

 @param library - the crate name the plan places the files in

 @returns the count of the library's files and the paths of theirs that name the program

 @example
 ```ts
 const reading = await programPathsOfALibrary({ root: '/repo', library: 'dependent-version-bump-check' });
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
   The files the plan places in the library, with the run of names each stands inside.
   */
  const libraryFiles: { under: string; absolute: string; ownChain: readonly string[] }[] = [];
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
    if (row.crate === library)
      libraryFiles.push({
        under,
        absolute: file,
        ownChain: chain,
      },);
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
   The paths that name the program.
   */
  const programPaths: ProgramPath[] = [];
  for (const file of libraryFiles) {
    /**
     The text this file writes.
     */
    const text = sources.texts.get(file.absolute,) ?? '';
    for (const path of pathsIn({ text, },)) {
      if (namesTheProgram({
        path,
        ownChain: file.ownChain,
        chainsByName,
        moduleChains,
        treeChains,
        folded: data.folded,
      },)) {
        programPaths.push({
          file: file.under,
          path: pathText({ path, },),
        },);
      }
    }
  }
  return {
    libraryFiles: libraryFiles.length,
    programPaths,
  };
}

/**
 Whether one path a library's file writes names a module the plan places in the program.

 @param path - the path as the reading of the file's text gives it

 @param ownChain - the modules the file that holds the path stands inside, its own last

 @param chainsByName - each module the plan places, by its own name

 @param moduleChains - each module the plan places, by the run of names the file that declares it stands inside

 @param treeChains - every module the tree holds, by the same run of names

 @param folded - the crate names the plan folds into the program

 @returns true when the module the path names is placed in the program

 @example
 ```ts
 const names = namesTheProgram({ path, ownChain, chainsByName, moduleChains, treeChains, folded: [] });
 ```
 */
function namesTheProgram({
  path,
  ownChain,
  chainsByName,
  moduleChains,
  treeChains,
  folded,
}: {
  readonly path: PathInText;
  readonly ownChain: readonly string[];
  readonly chainsByName: ReadonlyMap<string, readonly string[]>;
  readonly moduleChains: ReadonlyMap<string, string>;
  readonly treeChains: ReadonlySet<string>;
  readonly folded: readonly string[];
},): boolean {
  const { chain, } = moduleNamedByAPath({
    path,
    ownChain,
    chainsByName,
    moduleChains,
    treeChains,
  },);
  if (chain === undefined)
    return false;
  /**
   The crate that module's file is placed in, absent when nothing places it.
   */
  const crate = moduleChains.get(chain.join(CHAIN_SEPARATOR,),);
  if (crate === undefined)
    return false;
  return isTheProgram({
    crate,
    folded,
  },);
}

/**
 One file of the crate found by its own name, with the placing the split command answers for it.
 */
interface Placing {
  /** The file's path under the crate's `src` folder, wherever the tree keeps it. */
  readonly under: string;
  /** The crate the placement data sends it to. */
  readonly crate?: string;
  /** The target folder the placement data sends it to. */
  readonly folder?: string;
}

/**
 The placing of each file of this crate whose own name is one of the given, wherever the tree keeps it.

 A name is asked rather than a path, because the control holds on both sides of the move: the same three files are read
 wherever they stand, and a row that did not follow them leaves a file with no placing.

 @param root - repository root to read

 @param names - the file names to find

 @returns each found file's path and placing, in the order the names are given

 @example
 ```ts
 const placings = await placingsOfFilesNamed({ root: '/repo', names: ['a_file.rs'] });
 ```
 */
async function placingsOfFilesNamed({
  root,
  names,
}: {
  readonly root: string;
  readonly names: readonly string[];
},): Promise<readonly Placing[]> {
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
   The placings found, in the order the names are given.
   */
  const placings: Placing[] = [];
  for (const name of names) {
    for (const file of sources.sources) {
      if (!file.endsWith(`/${name}`,))
        continue;
      /**
       The file's path under the crate's `src` folder, as a row keys it.
       */
      const under = file.slice(sourceRoot.length + 1,);
      const { row, } = placements.rowOf(under,);
      placings.push({
        under,
        crate: row?.crate,
        folder: row?.folder,
      },);
    }
  }
  return placings;
}

/**
 One file a fixture tree holds: its path under the fixture's root, and its text.
 */
interface FixtureFile {
  /** The path under the fixture's root. */
  readonly path: string;
  /** The file's text. */
  readonly text: string;
}

/**
 The placement data a fixture tree is read with: one row for the library's file, one for the program's, and the module
 each row names.
 */
const FIXTURE_PLACEMENTS: string = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        a_library_reader: [THE_LIBRARY, 'reading_a_version', 'a_library_reader',],
        a_program_module: ['cli', THE_PROGRAM_FOLDER, 'a_program_module',],
        another_library_module: [THE_LIBRARY, 'reading_a_version', 'another_library_module',],
      },
      folder_placement: {},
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

use crate::reading_a_version::another_library_module::AnotherThing;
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
 The files the fixture tree holds beside its two data files: the library file under its own name, the module it may name,
 and the program's own module.

 @param libraryFile - the library file's text

 @returns every file of the fixture tree

 @example
 ```ts
 const files = fixtureFiles({ libraryFile: FIXTURE_NAMES_THE_PROGRAM });
 ```
 */
function fixtureFiles({
  libraryFile,
}: {
  readonly libraryFile: string;
},): readonly FixtureFile[] {
  return [
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      text: FIXTURE_LIFTED_LIBRARIES,
    },
    {
      path: `package/git-policy/cli/src/native/reading_a_version/a_library_reader.rs`,
      text: libraryFile,
    },
    {
      path: 'package/git-policy/cli/src/native/reading_a_version/another_library_module.rs',
      text: FIXTURE_ANOTHER_LIBRARY_MODULE,
    },
    {
      path: `package/git-policy/cli/src/native/running_every_check_in_order/${THE_PROGRAM_FOLDER}/a_program_module.rs`,
      text: FIXTURE_PROGRAM_MODULE,
    },
  ];
}

/**
 A fixture tree of the files given, in a folder of its own.

 @param files - every file the tree holds

 @returns the fixture's root

 @example
 ```ts
 const fixture = await fixtureTree({ files: fixtureFiles({ libraryFile: FIXTURE_NAMES_NO_PROGRAM }) });
 ```
 */
async function fixtureTree({ files, }: {
  readonly files: readonly FixtureFile[];
},): Promise<{ readonly path: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  const folder = await mkdtempDisposable(join(
    SCRATCH_PARENT,
    'the-version-bump-library-names-no-program-file-',
  ),);
  for (const file of files) {
    const path = join(
      folder.path,
      file.path,
    );
    await mkdir(dirname(path,), { recursive: true, },);
    await writeFile(
      path,
      file.text,
    );
  }
  return folder;
}

await describe({
  name: '',
  children: [
    //region The checkout this control stands in

    it({
      name: 'reads every file the placement data places in the version-bump library',
      fn: async () => {
        const reading = await programPathsOfALibrary({
          root: REPOSITORY_ROOT,
          library: THE_LIBRARY,
        },);
        expect(reading.libraryFiles,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'finds no file of the version-bump library that names a program module',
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
      name: 'places the three differential fixtures in the program folder for the version-bump check',
      fn: async () => {
        const placings = await placingsOfFilesNamed({
          root: REPOSITORY_ROOT,
          names: THE_FIXTURES,
        },);
        expect(placings.length,).toBe(THE_FIXTURES.length,);
        expect(
          placings.map(function line(row) {
            return `${String(row.crate,)}/${String(row.folder,)}`;
          },),
        ).toEqual(THE_FIXTURES.map(function theProgram() {
          return `cli/${THE_PROGRAM_FOLDER}`;
        },),);
      },
    },),

    //endregion The checkout this control stands in

    //region A fixture tree, which shows what the reading can see

    it({
      name: 'reports the library file that names a program module',
      fn: async () => {
        const fixture = await fixtureTree({ files: fixtureFiles({ libraryFile: FIXTURE_NAMES_THE_PROGRAM, },), },);
        try {
          const reading = await programPathsOfALibrary({
            root: fixture.path,
            library: THE_LIBRARY,
          },);
          expect(reading.programPaths,).toEqual([
            {
              file: 'native/reading_a_version/a_library_reader.rs',
              path: `crate::${THE_PROGRAM_FOLDER}::a_program_module::AThing`,
            },
          ],);
        }
        finally {
          await fixture[Symbol.asyncDispose]();
        }
      },
    },),

    it({
      name: 'reports no path of a library file that names no program module',
      fn: async () => {
        const fixture = await fixtureTree({ files: fixtureFiles({ libraryFile: FIXTURE_NAMES_NO_PROGRAM, },), },);
        try {
          const reading = await programPathsOfALibrary({
            root: fixture.path,
            library: THE_LIBRARY,
          },);
          expect(reading.libraryFiles,).toBe(2,);
          expect(reading.programPaths,).toEqual([],);
        }
        finally {
          await fixture[Symbol.asyncDispose]();
        }
      },
    },),

    //endregion A fixture tree, which shows what the reading can see
  ],
},);
