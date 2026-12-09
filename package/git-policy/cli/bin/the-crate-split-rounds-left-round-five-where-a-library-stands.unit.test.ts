/**
 The planted controls of round 5's reading of where a library's files stand: one fixture tree for each of the two places
 a file the plan places in a library may stand, and what the reading makes of each.

 The round's count exists so that held work is released only when no library's files name the program, and a count of the
 files standing under the program crate's `src` alone released it with the last library's files in the library's own
 package untouched. So every case here plants a library's files in one of the two places, and each is read from a fixture
 tree of this test's own rather than from this checkout, whose own count changes every day (`AGENTS.md` rule `THR`).

 The fixture holds the shape the plan's data has: a row for each module of the crate, naming the crate, the target folder
 and the file, and the decision about which libraries the plan lifts, in the order it lifts them. A library's package
 holds the manifest and the source the lift gives it, under `package/<job>/core-rust`.
 */
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  symlink,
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

import { roundFive, } from './the-crate-split-rounds-left-round-five.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

/**
 Milliseconds one case may take: a case writes a handful of files and walks them, and this host wakes a thread late.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The first library the fixture lifts, which the plan's order puts above the second.
 */
const FIRST_LIBRARY = 'first-library';

/**
 The second library the fixture lifts, which the plan's order puts below the first.
 */
const SECOND_LIBRARY = 'second-library';

/**
 A crate name the fixture folds into the program, as the plan folds four of them.
 */
const FOLDED_LIBRARY = 'safe-file-saving';

/**
 The program crate of the fixture, which every library file may not use.
 */
const PROGRAM = 'cli';

/**
 The one target folder the fixture names for the program, so its rows read as the plan's does.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The one target folder the fixture names for a library, so its rows read as the plan's does.
 */
const LIBRARY_FOLDER = 'reading_a_library';

/**
 The path the fixture's placement data is written at, which every reading of round 5 opens.
 */
const PLACEMENT_DATA_PATH = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The path the fixture's decision about its lifted libraries is written at, which is the real one's own path too.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The member the plan's decision lists its libraries under.
 */
const LIFTED_MEMBER = 'lifted, in the order of the lifts';

/**
 The folder a source of the crate stands under, which every file of the crate is named by.
 */
const SOURCE_FOLDER = 'package/git-policy/cli/src';

/**
 The folder a library's own package and crate stand in, under `package/<job>`.
 */
const CORE_RUST_FOLDER = 'core-rust';

/**
 The folder inside a crate that holds only links to the folders its code uses, which a walk of its sources follows into
 nowhere.
 */
const USES_FOLDER = 'uses';

/**
 The name of the manifest every Cargo package publishes itself with.
 */
const MANIFEST_FILE = 'Cargo.toml';

/**
 The ending a Rust source's name carries.
 */
const RUST_ENDING = '.rs';

/**
 Folders up from this file's own folder to the repository's top, which the plan's decision is read from.
 */
const TO_THE_REPOSITORY_TOP = [
  '..',
  '..',
  '..',
  '..',
];

/**
 The two places a line about the reading names a library file may stand in.
 */
const PLACES = `${SOURCE_FOLDER} or in a lifted library's package under package/<job>/${CORE_RUST_FOLDER}/src`;

/**
 One file of a fixture tree, at the path it stands at from the tree's root.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The row that places one module: the crate, the target folder and the file name the plan gives it.
 */
type Row = readonly [string, string, string];

/**
 A folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'round-five-standing-' });
 ```
 */
async function scratchFolder({ name, }: {
  readonly name: string;
},) {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  return await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
}

/**
 Write one file of the fixture tree, making the folders above it first.

 @param root - the fixture's root

 @param path - the file's path under that root

 @param text - the file's whole text
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   The file's absolute path.
   */
  const file = join(
    root,
    path,
  );
  await mkdir(dirname(file,), { recursive: true, },);
  await writeFile(
    file,
    text,
    'utf8',
  );
}

/**
 The fixture's decision about its libraries, as its own file holds it.

 @param lifted - the libraries the fixture lifts, in the order it lifts them

 @param folded - the crate names the fixture folds into the program

 @returns the decision as its own file holds it

 @example
 ```ts
 const decision = decisionOf({ lifted: ['first-library'], folded: [] });
 ```
 */
function decisionOf({
  lifted,
  folded,
}: {
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
},): string {
  return `${JSON.stringify(
    {
      [LIFTED_MEMBER]: lifted,
      'folded into the program': folded,
      decided: 'the fixture\'s own decision',
    },
    undefined,
    2,
  )}\n`;
}

/**
 The plan's placement data as the fixture writes it.

 @param rows - the crate, the target folder and the file name of each module, by the module's name

 @returns the placement data as its own file holds it

 @example
 ```ts
 const written = placementsOf({ rows: { one_module: ['cli', 'reading_the_command', 'one_module'] } });
 ```
 */
function placementsOf({ rows, }: {
  readonly rows: Readonly<Record<string, Row>>;
},): string {
  return `${JSON.stringify(
    {
      after_the_reformat: {
        placements: rows,
        folder_placement: {},
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The row that places a module in the program.

 @param module - the module the file declares

 @returns the row, as the plan's data writes it

 @example
 ```ts
 const row = inTheProgram({ module: 'one_module' });
 ```
 */
function inTheProgram({ module, }: {
  readonly module: string;
},): Row {
  return [
    PROGRAM,
    PROGRAM_FOLDER,
    module,
  ];
}

/**
 The row that places a module in a library.

 @param library - the library the file is placed in

 @param module - the module the file declares

 @returns the row, as the plan's data writes it

 @example
 ```ts
 const row = inALibrary({ library: FIRST_LIBRARY, module: 'reading' });
 ```
 */
function inALibrary({
  library,
  module,
}: {
  readonly library: string;
  readonly module: string;
},): Row {
  return [
    library,
    LIBRARY_FOLDER,
    module,
  ];
}

/**
 One file standing under the program crate's `src`.

 @param under - the file's path under the crate's `src` folder

 @param text - the file's whole text

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const file = aCrateFile({ under: 'one_module.rs', text: '//! A module.\n' });
 ```
 */
function aCrateFile({
  under,
  text,
}: {
  readonly under: string;
  readonly text: string;
},): FixtureFile {
  return {
    path: `${SOURCE_FOLDER}/${under}`,
    text,
  };
}

/**
 The manifest one library publishes itself with, under its package folder.

 @param library - the library the package belongs to

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const manifest = aLibraryManifest({ library: FIRST_LIBRARY });
 ```
 */
function aLibraryManifest({ library, }: {
  readonly library: string;
},): FixtureFile {
  return {
    path: `package/${library}/${CORE_RUST_FOLDER}/${MANIFEST_FILE}`,
    text: `[package]\nname = "monochromatic-${library}"\nversion = "0.0.0"\n`,
  };
}

/**
 One source standing in a library's own package.

 @param library - the library the file belongs to

 @param under - the file's path under the package's `src` folder

 @param text - the file's whole text

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const file = aPackageFile({ library: FIRST_LIBRARY, under: 'reading.rs', text: '//! A file.\n' });
 ```
 */
function aPackageFile({
  library,
  under,
  text,
}: {
  readonly library: string;
  readonly under: string;
  readonly text: string;
},): FixtureFile {
  return {
    path: `package/${library}/${CORE_RUST_FOLDER}/src/${under}`,
    text,
  };
}

/**
 The manifest and one source of every library a case lifts, which is the state a lift leaves.

 @param libraries - the libraries the case lifts

 @returns the files, each library's own

 @example
 ```ts
 const files = aPackageOfEachLibrary({ libraries: ['first-library'] });
 ```
 */
function aPackageOfEachLibrary({ libraries, }: {
  readonly libraries: readonly string[];
},): readonly FixtureFile[] {
  return libraries.flatMap(function filesOf(library) {
    return [
      aLibraryManifest({ library, },),
      aPackageFile({
        library,
        under: `lib${RUST_ENDING}`,
        text: `//! The crate root of ${library}, which names no other crate.\n`,
      },),
    ];
  },);
}

/**
 The program's one module, which every case's fixture holds so the crate's `src` stands with a file of the program in it.

 @returns the file, at its path under the crate's `src` folder

 @example
 ```ts
 const file = theProgramsModule();
 ```
 */
function theProgramsModule(): FixtureFile {
  return aCrateFile({
    under: `one_module${RUST_ENDING}`,
    text: '//! A module the plan places in the program crate.\n\n/// A name a library file must not reach.\npub const ONE: u8 = 1;\n',
  },);
}

/**
 Make the fixture tree one case reads: the plan's data, the decision about the lifted libraries, and each file.

 @param where - the folder this tree is written under

 @param rows - the row that places each module of the crate

 @param decision - the decision about the libraries the fixture lifts

 @param files - the files that stand in the tree

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, rows, decision, files });
 ```
 */
async function makeFixture({
  where,
  rows,
  decision,
  files,
}: {
  readonly where: string;
  readonly rows: Readonly<Record<string, Row>>;
  readonly decision: string;
  readonly files: readonly FixtureFile[];
},): Promise<string> {
  await writeFixtureFile({
    root: where,
    path: PLACEMENT_DATA_PATH,
    text: placementsOf({ rows, },),
  },);
  await writeFixtureFile({
    root: where,
    path: LIFTED_LIBRARIES_PATH,
    text: decision,
  },);
  await Promise.all(files.map(async function written(file) {
    await writeFixtureFile({
      root: where,
      path: file.path,
      text: file.text,
    },);
  },),);
  return where;
}

/**
 Read round 5 of one fixture tree, in a scratch folder this case owns.

 @param name - what the case reads, in the scratch folder's own name

 @param rows - the row that places each module of the crate

 @param decision - the decision about the libraries the fixture lifts

 @param files - the files that stand in the tree

 @returns the reading

 @example
 ```ts
 const reading = await readRoundFive({ name: 'round-five-standing-', rows, decision, files });
 ```
 */
async function readRoundFive({
  name,
  rows,
  decision,
  files,
}: {
  readonly name: string;
  readonly rows: Readonly<Record<string, Row>>;
  readonly decision: string;
  readonly files: readonly FixtureFile[];
},) {
  await using scratch = await scratchFolder({ name, },);
  /**
   The fixture's root.
   */
  const root = await makeFixture({
    where: join(
      scratch.path,
      'tree',
    ),
    rows,
    decision,
    files,
  },);
  return await roundFive({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

/**
 The plan's own decision about the libraries it lifts, read from the tree this package ships.

 @returns the libraries that decision lifts, in the order it lifts them

 @throws Error when the decision cannot be read

 @example
 ```ts
 const libraries = await thePlansLiftedLibraries();
 ```
 */
async function thePlansLiftedLibraries(): Promise<readonly string[]> {
  /**
   The decision's text, read from the repository this test stands in.
   */
  const text = await readFile(
    join(
      import.meta.dirname,
      ...TO_THE_REPOSITORY_TOP,
      LIFTED_LIBRARIES_PATH,
    ),
    'utf8',
  );
  return (JSON.parse(text,) as Record<string, readonly string[]>)[LIFTED_MEMBER] ?? [];
}

await describe({
  name: 'the planted controls of round 5\'s reading of where a library\'s files stand',
  concurrency: 1,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region Every library standing in its own package

    it({
      name: 'round 5 reads done when every library the plan lifts stands as a package, and counts every file of theirs',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The libraries the plan's own decision lifts, which this case reads rather than writing a list of its own.
         */
        const libraries = await thePlansLiftedLibraries();
        expect(libraries.length,).toBeGreaterThan(0,);
        /**
         The reading of a tree where every one of them stands as a package whose crate root names no other crate.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-every-library-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: libraries,
            folded: [],
          },),
          files: [
            theProgramsModule(),
            ...aPackageOfEachLibrary({ libraries, },),
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(libraries.length,);
        expect(reading.reason,).toContain('0 paths in library files (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s file names the program crate',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library names a module of the program crate.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-program-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aLibraryManifest({ library: FIRST_LIBRARY, },),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of the first library that names the program crate.\n\nuse monochromatic_git_policy_cli::one_module::ONE;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(1,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::1)',);
        expect(reading.reason,).toContain(
          `first: package/${FIRST_LIBRARY}/${CORE_RUST_FOLDER}/src/reading${RUST_ENDING}: monochromatic_git_policy_cli::one_module::ONE`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s file names a library the order puts below its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library names a module of the second, in the direction a loop is made of.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-below-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [
              FIRST_LIBRARY,
              SECOND_LIBRARY,
            ],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            ...aPackageOfEachLibrary({ libraries: [SECOND_LIBRARY,], },),
            aLibraryManifest({ library: FIRST_LIBRARY, },),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of the first library that names the library the order puts below its own.\n\nuse monochromatic_second_library::reading::THING;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(2,);
        expect(reading.reason,).toContain(
          '1 name a library the order puts below their own (crate::0, super::0, self::0, a crate name::1)',
        );
        expect(reading.reason,).toContain(
          `first: package/${FIRST_LIBRARY}/${CORE_RUST_FOLDER}/src/reading${RUST_ENDING}: monochromatic_second_library::reading::THING`,
        );
      },
    },),

    it({
      name: 'round 5 reads a crate name the plan folds into the program as the program, never as a library',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library names a crate the plan folds into the program.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-folded-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [FOLDED_LIBRARY,],
          },),
          files: [
            theProgramsModule(),
            aLibraryManifest({ library: FIRST_LIBRARY, },),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of the first library that names a crate the plan folds into the program.\n\nuse monochromatic_safe_file_saving::reading::THING;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::1)',);
        expect(reading.reason,).toContain(
          '0 name a library the order puts below their own (crate::0, super::0, self::0, a crate name::0)',
        );
      },
    },),

    it({
      name: 'round 5 reads done when a lifted library\'s file names its own crate and a library the order puts above its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose second library names its own modules and the library above it.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-own-and-above-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [
              FIRST_LIBRARY,
              SECOND_LIBRARY,
            ],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            ...aPackageOfEachLibrary({ libraries: [FIRST_LIBRARY,], },),
            aLibraryManifest({ library: SECOND_LIBRARY, },),
            aPackageFile({
              library: SECOND_LIBRARY,
              under: `lib${RUST_ENDING}`,
              text: '//! The crate root of the second library, which declares the name its own file reads from it.\n\n/// One name the library reads from its crate root.\npub const SIBLING: u8 = 1;\n',
            },),
            aPackageFile({
              library: SECOND_LIBRARY,
              under: `module_above${RUST_ENDING}`,
              text: '//! The module of the second library that its own file reads.\n\n/// One name that module declares.\npub const THING: u8 = 1;\n',
            },),
            aPackageFile({
              library: SECOND_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of the second library that names its own modules and the library above it.\n\nuse crate::module_above::THING;\n\nuse super::SIBLING;\n\nuse monochromatic_first_library::reading::THING;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(4,);
        expect(reading.reason,).toContain('3 paths in library files (crate::1, super::1, self::0, a crate name::1)',);
        expect(reading.reason,).toContain(
          '1 name a library the order puts above their own, which the plan lets a library use (crate::0, super::0, self::0, a crate name::1)',
        );
        expect(reading.reason,).toContain(
          '2 name the file\'s own crate, which is not counted (crate::1, super::1, self::0, a crate name::0)',
        );
      },
    },),

    it({
      name: 'round 5 reads no file of a lifted package\'s uses folder, and follows no link in it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'round-five-standing-uses-', },);
        /**
         The fixture's root.
         */
        const root = await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aLibraryManifest({ library: FIRST_LIBRARY, },),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of the first library that names no other crate.\n',
            },),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `beside/more${RUST_ENDING}`,
              text: '//! A second file of the first library that names no other crate.\n',
            },),
          ],
        },);
        /**
         The folder the library's own sources stand in.
         */
        const sources = join(
          root,
          'package',
          FIRST_LIBRARY,
          CORE_RUST_FOLDER,
          'src',
        );
        await mkdir(
          join(
            sources,
            USES_FOLDER,
          ),
          { recursive: true, },
        );
        await symlink(
          join(
            sources,
            'beside',
          ),
          join(
            sources,
            USES_FOLDER,
            'beside',
          ),
        );
        /**
         The reading of the tree, whose walk meets the link into `beside` and follows it nowhere, so the second file is
         counted once.
         */
        const reading = await roundFive({
          root,
          sources: await readCrateSources({ root, },),
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(2,);
      },
    },),

    it({
      name: 'round 5 reads a folder whose manifest does not stand as no package, and counts no file of it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library holds a source that names the program, in a folder no manifest
         declares: nothing compiles such a folder, so its file is no library file.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-no-manifest-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aPackageFile({
              library: FIRST_LIBRARY,
              under: `reading${RUST_ENDING}`,
              text: '//! A file of a folder no manifest declares, which names the program crate.\n\nuse monochromatic_git_policy_cli::one_module::ONE;\n',
            },),
          ],
        },);
        expect(reading.read.count,).toBe(0,);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          `no library file stands in ${PLACES}, so no use of a library file was counted`,
        );
      },
    },),

    //endregion Every library standing in its own package

    //region No library file standing anywhere

    it({
      name: 'round 5 does not read done when no library file stands in either place',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one lifted library stands in no package, and whose crate holds no library file.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-none-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [],
          },),
          files: [theProgramsModule(),],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(0,);
        expect(reading.reason,).toContain(
          `no library file stands in ${PLACES}, so no use of a library file was counted`,
        );
      },
    },),

    //endregion No library file standing anywhere

    //region A library file still standing under the crate's sources

    it({
      name: 'round 5 does not read done when a library file still stands under the crate\'s src and names the program',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library has not left the crate, and whose one file names a program module from
         the crate root.
         */
        const reading = await readRoundFive({
          name: 'round-five-standing-in-the-crate-',
          rows: {
            one_module: inTheProgram({ module: 'one_module', },),
            reaching: inALibrary({
              library: FIRST_LIBRARY,
              module: 'reaching',
            },),
          },
          decision: decisionOf({
            lifted: [FIRST_LIBRARY,],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aCrateFile({
              under: `one_module/reaching${RUST_ENDING}`,
              text: '//! A file of the first library that reaches the program from the crate root.\n\n/// What the program\'s own module holds.\npub fn reaches() -> u8 {\n    return crate::one_module::ONE;\n}\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(1,);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain(`first: one_module/reaching${RUST_ENDING}: crate::one_module::ONE`,);
      },
    },),

    //endregion A library file still standing under the crate's sources
  ],
},);
