/**
 The planted controls of round 5's reading of path beginnings: one fixture tree for each way a path of a library file can
 reach another crate, and what the reading makes of it.

 The round's count exists so that held work is released only when a library file uses no program file, and a count that read
 only `crate::` paths released it with a `super::` use standing (the read-only round of 2026-12-07 measured six of them). So
 every case here is a path a library file writes and the reading must count, and each is read from a fixture tree of this
 test's own rather than from this checkout, whose own count changes every day (`AGENTS.md` rule `THR`).

 The fixture holds the shape the plan's data has: a row for each module of a crate, naming the crate, the target folder and
 the file, and the decision about which libraries the plan lifts, in the order it lifts them. Each file stands where its
 module stands in the crate, so a path read from the module of the file that holds it names the module the tree says.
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
 The program crate of the fixture, which every library file may not use.
 */
const PROGRAM = 'cli';

/**
 The one target folder the fixture names for the program, so its rows read as the plan's do.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The one target folder the fixture names for a library, so its rows read as the plan's do.
 */
const LIBRARY_FOLDER = 'reading_a_library';

/**
 The path the fixture's placement data is written at, which every reading of round 5 opens.
 */
const PLACEMENT_DATA_PATH = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The path the fixture's decision about its lifted libraries is written at.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The path a source stands at inside the crate, which every file of the fixture is named by.
 */
const SOURCE_FOLDER = 'package/git-policy/cli/src';

/**
 The ending a Rust source's name carries.
 */
const RUST_ENDING = '.rs';

/**
 The plan's placement data as the fixture writes it: one row for each module a case places.

 @param rows - the crate, the target folder and the file name of each module, by the module's name

 @returns the placement data as its own file holds it

 @example
 ```ts
 const written = placementsOf({ rows: { one_module: ['cli', 'reading_the_command', 'one_module'] } });
 ```
 */
function placementsOf({ rows, }: {
  readonly rows: Readonly<Record<string, readonly [string, string, string]>>;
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
 The fixture's decision about its libraries: two libraries lifted in an order, and no crate name folded into the program.

 @returns the decision as its own file holds it

 @example
 ```ts
 const decision = liftedLibraries();
 ```
 */
function liftedLibraries(): string {
  return `${JSON.stringify(
    {
      'lifted, in the order of the lifts': [
        FIRST_LIBRARY,
        SECOND_LIBRARY,
      ],
      'folded into the program': [],
      decided: 'the fixture\'s own decision',
    },
    undefined,
    2,
  )}\n`;
}

/**
 One source file of the fixture tree, with the module it is placed by.
 */
type FixtureSource = {
  /**
   The path the file stands at, under the crate's `src` folder.
   */
  readonly under: string;
  /**
   The row that places the file's module, when the file has one of its own.
   */
  readonly row?: readonly [string, string, string];
  readonly text: string;
};

/**
 A folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'round-five-paths-' });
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
 The module a file declares, which the plan's data keys its rows by.

 @param under - the file's path under the crate's `src` folder

 @returns the file's own name without the Rust ending

 @example
 ```ts
 const name = moduleNameOf({ under: 'one_module.rs' });
 ```
 */
function moduleNameOf({ under, }: {
  readonly under: string;
},): string {
  return (under.split('/',)
    .at(-1,)
    ?? '').slice(
    0,
    -RUST_ENDING.length,
    );
}

/**
 Make the fixture tree one case reads: the plan's data, the decision about the lifted libraries, and each source.

 @param where - the folder this tree is written under

 @param sources - the crate's source files, each with the row that places its module

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, sources: [{ under: 'one_module.rs', text: 'pub const ONE: u8 = 1;' }] });
 ```
 */
async function makeFixture({
  where,
  sources,
}: {
  readonly where: string;
  readonly sources: readonly FixtureSource[];
},): Promise<string> {
  /**
   The rows the fixture's placement data holds, by module name.
   */
  const rows: Record<string, readonly [string, string, string]> = {};
  for (const source of sources) {
    if (source.row === undefined)
      continue;
    rows[moduleNameOf({ under: source.under, },)] = source.row;
  }
  await Promise.all([
    writeFixtureFile({
      root: where,
      path: PLACEMENT_DATA_PATH,
      text: placementsOf({ rows, },),
    },),
    writeFixtureFile({
      root: where,
      path: LIFTED_LIBRARIES_PATH,
      text: liftedLibraries(),
    },),
    ...sources.map(async function written(source) {
      await writeFixtureFile({
        root: where,
        path: `${SOURCE_FOLDER}/${source.under}`,
        text: source.text,
      },);
    },),
  ],);
  return where;
}

/**
 Read round 5 of one fixture tree, in a scratch folder this case owns.

 @param name - what the case reads, in the scratch folder's own name

 @param sources - the crate's source files, each with the row that places its module

 @returns the round's reading

 @example
 ```ts
 const reading = await readRoundFive({ name: 'round-five-paths-', sources });
 ```
 */
async function readRoundFive({
  name,
  sources,
}: {
  readonly name: string;
  readonly sources: readonly FixtureSource[];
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
    sources,
  },);
  return await roundFive({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

/**
 One program module a case's entries reach, with the names a list writes.

 @param module - the module's name, which is its file's name without the Rust ending

 @returns the fixture source, placed in the program

 @example
 ```ts
 const source = aProgramModule({ module: 'lazy_runtime' });
 ```
 */
function aProgramModule({ module, }: {
  readonly module: string;
},): FixtureSource {
  return {
    under: `${module}.rs`,
    row: inTheProgram({ module, },),
    text: `//! A module the plan places in the program crate.\n\n/// A first name.\npub const ONE: u8 = 1;\n\n/// A second name.\npub const TWO: u8 = 2;\n`,
  };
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
},): readonly [string, string, string] {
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
 const row = inALibrary({ library: FIRST_LIBRARY, module: 'leaning' });
 ```
 */
function inALibrary({
  library,
  module,
}: {
  readonly library: string;
  readonly module: string;
},): readonly [string, string, string] {
  return [
    library,
    LIBRARY_FOLDER,
    module,
  ];
}

/**
 The program's module that a library file reaches through `super::`, whose two names a brace list names.
 */
const PROGRAM_SOURCE: FixtureSource = {
  under: 'one_module.rs',
  row: inTheProgram({ module: 'one_module', },),
  text: '//! A module the plan places in the program crate.\n\n/// A name a library file must not reach.\npub const ONE: u8 = 1;\n\n/// A second name, so a brace list holds two paths.\npub const TWO: u8 = 2;\n',
};

/**
 The first library's module that a case leans from, and the file under it that leans.

 The file stands inside the module, which is the module its `super::` path is read from.
 */
const FIRST_MODULE_SOURCE: FixtureSource = {
  under: 'first_module.rs',
  row: inALibrary({
    library: FIRST_LIBRARY,
    module: 'first_module',
  },),
  text: '//! A module the plan places in the first library.\n\n/// A name the file inside this module reaches.\npub const SIBLING: u8 = 1;\n',
};

/**
 The file inside the first library's module that leans on it, which a case's fixture always holds.

 Its `super::` path names the module above it, which the plan places in the same library, so it is a path that keeps the
 library standing alone.
 */
const LEANING_SOURCE: FixtureSource = {
  under: 'first_module/leaning.rs',
  row: inALibrary({
    library: FIRST_LIBRARY,
    module: 'leaning',
  },),
  text: '//! A file of the first library that leans on the module above it.\n\n/// What the module above this file holds.\npub fn leaning() -> u8 {\n    return super::SIBLING;\n}\n',
};

/**
 The first library's two files, which every case's fixture holds.
 */
const FIRST_LIBRARY_FILES: readonly FixtureSource[] = [
  FIRST_MODULE_SOURCE,
  LEANING_SOURCE,
];

await describe({
  name: 'the planted controls of round 5\'s reading of path beginnings',
  concurrency: 1,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region A path that stays inside the file's own crate

    it({
      name: 'round 5 reads a fixture done when the only path a library file writes is a super:: path of its own crate',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file leans on the module above it, which is that library's own.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-own-crate-',
          sources: FIRST_LIBRARY_FILES,
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(2,);
        expect(reading.reason,).toContain('1 paths in library files (crate::0, super::1, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 name the program (crate::0, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain(
          '1 name the file\'s own crate, which is not counted (crate::0, super::1, self::0, a crate name::0)',
        );
      },
    },),

    //endregion A path that stays inside the file's own crate

    //region A path that reaches the program

    it({
      name: 'round 5 does not read done when a library file reaches the program through a super:: path',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names the module above it, which the plan places in the program.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-super-program-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/reaching.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reaching',
              },),
              text: '//! A file of the first library that reaches the program above it.\n\n/// What the program\'s own module holds.\npub fn reaches() -> u8 {\n    return super::ONE;\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::1, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('first: one_module/reaching.rs: super::ONE',);
      },
    },),

    it({
      name: 'round 5 counts each entry of a super:: brace list as a path of its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names two items of the program in one brace list.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-super-brace-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/brace.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'brace',
              },),
              text: '//! A file of the first library whose one statement names two items of the program.\n\nuse super::{\n    ONE,\n    TWO,\n};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 name the program (crate::0, super::2, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('of which 2 are entries of a brace list',);
      },
    },),

    it({
      name: 'round 5 counts each entry of a crate:: brace list as a path of its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names two items of the program in one brace list from the crate
         root.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-crate-brace-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/root_brace.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'root_brace',
              },),
              text: '//! A file of the first library whose one statement names two items of the program from the crate root.\n\nuse crate::one_module::{\n    ONE,\n    TWO,\n};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts a glob entry of a brace list as the module it names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file imports every item of the program's module in one glob entry.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-glob-entry-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/whole.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'whole',
              },),
              text: '//! A file of the first library that imports every item of the program module above it.\n\nuse super::{*};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::1, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('of which 1 are entries of a brace list',);
      },
    },),

    it({
      name: 'round 5 does not read done when a library file reaches the program through a self:: path',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names a module of the program that stands inside it.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-self-program-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/leaning.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'leaning',
              },),
              text: '//! A file of the first library that reaches the program inside it.\n\n/// What the module inside this file holds.\npub fn leans() -> u8 {\n    return self::branch::ITEM;\n}\n',
            },
            {
              under: 'one_module/leaning/branch.rs',
              row: inTheProgram({ module: 'branch', },),
              text: '//! A module of the program that stands inside a module of a library.\n\n/// A name the library file above it must not reach.\npub const ITEM: u8 = 1;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::1, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 reads from a sidecar the module of the subject the file above it declares',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose sidecar stands in a library, follows a subject in that library, and reaches a
         module the program holds inside that subject.

         The sidecar's own name says nothing about its subject: the `#[path]` line of the file that declares it does, and a
         reading that guessed the subject from the sidecar's name would name a module nothing places.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-sidecar-',
          sources: [
            ...FIRST_LIBRARY_FILES,
            {
              under: 'first_module/controls_of_declaring_tests.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'controls_of_declaring_tests',
              },),
              text: '//! The controls of the file beside this one, whose module this sidecar reaches inside.\n\n/// What the module inside the subject holds.\npub fn reaches() -> u8 {\n    return super::inside::THING;\n}\n',
            },
            {
              under: 'first_module/declaring/inside.rs',
              row: inTheProgram({ module: 'inside', },),
              text: '//! A module of the program that stands inside a module of a library.\n\n/// A name the sidecar of the module above it must not reach.\npub const THING: u8 = 1;\n',
            },
            {
              under: 'first_module/declaring.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'declaring',
              },),
              text: '//! A file of the first library that declares a module inside it and the controls beside it.\n\npub mod inside;\n\n#[path = "controls_of_declaring_tests.rs"]\nmod tests;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::1, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts a path written inside a macro call',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file reaches the program as the argument of a macro.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-macro-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'one_module/called.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'called',
              },),
              text: '//! A file of the first library whose one statement reaches the program inside a macro call.\n\n/// What a macro call names.\npub fn called() {\n    write_a_line!(super::one_module::ONE, super::one_module::TWO);\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 name the program (crate::0, super::2, self::0, a crate name::0)',);
      },
    },),

    //endregion A path that reaches the program

    //region A path into another library, and a path the reading cannot place

    it({
      name: 'round 5 does not read done when a library file reaches a library the order puts below its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose first library names a module of the second library, in the direction a loop is
         made of.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-below-',
          sources: [
            PROGRAM_SOURCE,
            ...FIRST_LIBRARY_FILES,
            {
              under: 'first_module/second_inside.rs',
              row: inALibrary({
                library: SECOND_LIBRARY,
                module: 'second_inside',
              },),
              text: '//! A module the plan places in the second library.\n\n/// A name the first library must not reach.\npub const THING: u8 = 1;\n',
            },
            {
              under: 'first_module/reaching_down.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reaching_down',
              },),
              text: '//! A file of the first library that reaches the library the order puts below its own.\n\n/// What the second library holds.\npub fn reaches() -> u8 {\n    return super::second_inside::THING;\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          '1 name a library the order puts below their own (crate::0, super::1, self::0, a crate name::0)',
        );
      },
    },),

    it({
      name: 'round 5 reads a fixture done when a library file reaches a library the order puts above its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose second library names a module of the first library, which the order lets it do.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-above-',
          sources: [
            ...FIRST_LIBRARY_FILES,
            {
              under: 'second_module.rs',
              row: inALibrary({
                library: SECOND_LIBRARY,
                module: 'second_module',
              },),
              text: '//! A module the plan places in the second library.\n\n/// What the library above it holds, which the order lets this one reach.\npub fn reaches() -> u8 {\n    return super::first_module::SIBLING;\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.reason,).toContain(
          '1 name a library the order puts above their own, which the plan lets a library use (crate::0, super::1, self::0, a crate name::0)',
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a super:: path names a module the plan places nowhere',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file stands in a folder the plan gives no row, so the module above it is
         one nothing places.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-unplaced-',
          sources: [
            ...FIRST_LIBRARY_FILES,
            {
              under: 'rolling/loose.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'loose',
              },),
              text: '//! A file of the first library whose folder the plan gives no row.\n\n/// What the module above it holds, which no row places.\npub fn loose() -> u8 {\n    return super::NOTHING_NAMED;\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 cannot be placed (crate::0, super::1, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 cannot place a super:: path whose first name is a module the plan places nowhere',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file reaches into a module the tree holds and the plan gives no row.

         The path's first name is a module of the crate and not an item of the module above it, so a reading that
         answered with the module it started from would call the round done while a use it cannot place stands.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-unplaced-module-',
          sources: [
            ...FIRST_LIBRARY_FILES,
            {
              under: 'first_module/reaching_unplaced.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reaching_unplaced',
              },),
              text: '//! A file of the first library that reaches a module the plan gives no row.\n\n/// What the module no row places holds.\npub fn reaches() {\n    super::no_row::THING;\n}\n',
            },
            {
              under: 'first_module/no_row.rs',
              text: '//! A module the tree holds and no row places.\n\n/// A name the file above it must not reach.\npub const THING: u8 = 1;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 cannot be placed (crate::0, super::1, self::0, a crate name::0)',);
      },
    },),

    //endregion A path into another library, and a path the reading cannot place

    //region The shapes of a brace list, and a brace that is no list

    it({
      name: 'round 5 counts the entries a nested brace list writes, and no path of its heads',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names two items of the program in a list inside a list.

         The head before the brace is `crate::rolling`, a folder module no row places, and each entry is a name the plan
         places in the program. A reading that let the outer list count the head as an entry of its own would name
         `crate::rolling::rolling` and call the round not done for a path nothing places, which nothing wrote.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-nested-list-',
          sources: [
            {
              under: 'rolling/first.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'first',
              },),
              text: '//! A file of the first library that names two items in a list inside a list.\n\nuse crate::rolling::{named::{ONE, TWO}};\n',
            },
            {
              under: 'rolling/named.rs',
              row: inTheProgram({ module: 'named', },),
              text: '//! A module the plan places in the program.\n\n/// A first name.\npub const ONE: u8 = 1;\n\n/// A second name.\npub const TWO: u8 = 2;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 reads a brace that follows a name and no separator as no list of a use',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a struct literal inside a macro call, with no space between
         the type's name and its brace.

         The type is a name of the first library, so a reading that took the brace for a list would count the entries the
         literal's fields spell as paths of that library and lose the program's name inside them.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-no-list-',
          sources: [
            {
              under: 'one_module.rs',
              row: inTheProgram({ module: 'one_module', },),
              text: '//! A module the plan places in the program crate.\n\n/// A name the library file beside it must not reach.\npub const ONE: u8 = 1;\n',
            },
            {
              under: 'first_module.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'first_module',
              },),
              text: '//! A module the plan places in the first library.\n\n/// A record whose field holds a name of the program.\npub struct Holder {\n    /// The name it holds.\n    pub held: u8,\n}\n',
            },
            {
              under: 'first_module/literal.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'literal',
              },),
              text: '//! A file of the first library that writes a struct literal inside a macro call.\n\n/// What one call names.\npub fn reaches() {\n    with_a_macro(crate::first_module::Holder{held: crate::one_module::ONE});\n}\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
      },
    },),

    //endregion The shapes of a brace list, and a brace that is no list

    //region A list inside a list writes its entries and no path of its heads

    it({
      name: 'round 5 counts the three paths of a list inside a list inside a list, and no path of its heads',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a list three deep: three paths are written, under a head
         that is a folder module no row places.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-three-deep-',
          sources: [
            aProgramModule({ module: 'lazy_runtime', },),
            aProgramModule({ module: 'other', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that writes a list three deep.\n\nuse crate::{foundation::{lazy_runtime::{A, B}}, other};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('3 paths in library files (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('3 name the program (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts the one path of an inner list that ends in a trailing comma before the outer close',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes one entry, with a trailing comma inside the inner list and
         another after the outer one.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-trailing-commas-',
          sources: [
            aProgramModule({ module: 'lazy_runtime', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library whose one entry ends in two trailing commas.\n\nuse crate::{foundation::{lazy_runtime::X,},};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 paths in library files (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts three entries where the inner list ends in a trailing comma and the head is no path',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes two entries in an inner list that ends in a comma, and one
         after it.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-inner-trailing-',
          sources: [
            aProgramModule({ module: 'bravo', },),
            aProgramModule({ module: 'echo', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library whose inner list ends in a comma.\n\nuse crate::alpha::{bravo::{Charlie, Delta,}, echo};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('3 paths in library files (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('3 name the program (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts the five entries of a super:: list two deep, and no path of its heads',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes five entries, two of them in a list inside a list.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-super-two-deep-',
          sources: [
            aProgramModule({ module: 'Alpha', },),
            aProgramModule({ module: 'bravo', },),
            aProgramModule({ module: 'Golf', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that writes five entries under the module above it.\n\nuse super::{Alpha, bravo::{Charlie, delta::{Echo, Foxtrot}}, Golf};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('5 paths in library files (crate::0, super::5, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('5 name the program (crate::0, super::5, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts two entries of a self:: list inside a list laid out over lines, with no path of its head',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a list inside a list over five lines, the inner list ending in
         a comma.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-self-lines-',
          sources: [
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that writes a list inside a list over lines.\n\nuse self::{\n    bravo::{\n        Charlie,\n        Delta,\n    },\n};\n',
            },
            {
              under: 'reading_library/bravo.rs',
              row: inTheProgram({ module: 'bravo', },),
              text: '//! A module the plan places in the program, inside a module of a library.\n\n/// A name the list above names.\npub const Charlie: u8 = 1;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::0, super::0, self::2, a crate name::0)',);
        expect(reading.reason,).toContain('2 name the program (crate::0, super::0, self::2, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts the five entries of two lists inside a list, and no path of its heads',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes five entries under lists two and three deep.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-two-nests-',
          sources: [
            aProgramModule({ module: 'lazy_runtime', },),
            aProgramModule({ module: 'whiskey', },),
            aProgramModule({ module: 'other', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that writes two lists inside a list.\n\nuse crate::{foundation::{lazy_runtime::{inner::{X, Y}, Z}, whiskey}, other};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('5 paths in library files (crate::5, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('5 name the program (crate::5, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts an entry written self inside a list as the module the list names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file names one item and the module the list stands under.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-entry-self-',
          sources: [
            aProgramModule({ module: 'one_module', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that names an item and the module the list stands under.\n\nuse crate::one_module::{self, ONE};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 counts a glob entry of a list as the module the entry names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file imports every item of the program's module in a glob entry.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-glob-in-list-',
          sources: [
            aProgramModule({ module: 'one_module', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library that imports every item of a program module.\n\nuse crate::one_module::{*};\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 paths in library files (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 reads a list written in two comment lines as that list, and the code after as its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a list inside a two-line comment and, after it, a real use.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-comment-list-',
          sources: [
            aProgramModule({ module: 'one_module', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library whose comment quotes a list.\n\n// What:     `use crate::one_module::{ONE,\n//           TWO};` imports two names.\nuse crate::one_module::ONE;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('3 paths in library files (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('3 name the program (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 reads a list a comment never closes as no list, and the code after as its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file opens a list inside a comment and never closes it there, with a real
         use after the comment.
         */
        const reading = await readRoundFive({
          name: 'round-five-paths-comment-unclosed-',
          sources: [
            aProgramModule({ module: 'one_module', },),
            {
              under: 'reading_library.rs',
              row: inALibrary({
                library: FIRST_LIBRARY,
                module: 'reading_library',
              },),
              text: '//! A file of the first library whose comment opens a list it never closes.\n\n// What:     `use crate::foundation::{` is a list the comment never closes.\nuse crate::one_module::ONE;\n',
            },
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 paths in library files (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    //endregion A list inside a list writes its entries and no path of its heads
  ],
},);
