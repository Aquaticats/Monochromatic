/**
 The planted controls of the fifth fact rounds 10 and 11 read: a lifted file stands at the path its placement names
 inside its package.

 The four facts the reading held before it answer whether a library's files have left the program crate. A lift that wrote
 its files at another path inside its package answers all four, so the tree reads lifted while it stands short of the
 plan, and nothing else reads that path. This file pins the fact that does: one case builds a tree where every placed file
 stands where its row names it and asks both lines, and every other case writes one file one folder over, keeps a copy of
 a library's file in the program crate, or names a library the plan's data gives no row.

 Each case builds a fixture tree of its own (`AGENTS.md` rule `THR`) under the place every agent run keeps its scratch, and
 asks the rounds the command prints from.
 */
import {
  mkdir,
  mkdtempDisposable,
  rm,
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

import { roundTen, } from './the-crate-split-rounds-left-file-readings.ts';
import { roundEleven, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { PLACEMENT_DATA, } from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';
import { liftedLibraryReadingsOf, } from './the-crate-split-rounds-left-whether-a-library-has-left.ts';

/**
 Minutes one case may take: a fixture read is a walk of a handful of files.
 */
const CASE_MINUTES = 2;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one case may take.
 */
const CASE_TIMEOUT_MS = CASE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The library of test helpers step 9 lifts, which round 10 asks about beside round 11's five.
 */
const TEST_FOLDERS_LIBRARY = 'disposable-test-folders';

/**
 A second library the plan lifts, whose placed file a case keeps while its file still stands in the program crate.
 */
const SECOND_LIBRARY = 'parallel-work-within-a-budget';

/**
 The library whose planning row names no file, so its target file name is the name its key's last segment carries.
 */
const PLANNING_KEY_LIBRARY = 'a-library-whose-planning-row-names-no-file';

/**
 The library whose decided row names no file, so its target file name is read from a key that already carries the Rust
 ending.
 */
const DECIDED_KEY_LIBRARY = 'a-library-whose-decided-row-names-no-file';

/**
 The library the plan's data gives no row at all, which reads not lifted on the row's absence alone.
 */
const NO_ROW_LIBRARY = 'a-library-the-plan-gives-no-row';

/**
 The libraries the fixture's decision lifts, in the order it lifts them: every one of them a row of the placing names.
 */
const LIFTED: readonly string[] = [
  TEST_FOLDERS_LIBRARY,
  SECOND_LIBRARY,
  PLANNING_KEY_LIBRARY,
  DECIDED_KEY_LIBRARY,
];

/**
 The libraries the case of a library the placing gives no row lifts: the four above and the one no row names.
 */
const LIFTED_WITH_NO_ROW: readonly string[] = [
  ...LIFTED,
  NO_ROW_LIBRARY,
];

/**
 How many files the placing gives each library of the end-state fixture: its row files, the test-folders library's sidecar
 and the split-rule file the second library's folder index declares.
 */
const FILES_THE_PLACING_GIVES: Readonly<Record<string, number>> = {
  [TEST_FOLDERS_LIBRARY]: 2,
  [SECOND_LIBRARY]: 2,
  [PLANNING_KEY_LIBRARY]: 1,
  [DECIDED_KEY_LIBRARY]: 1,
};

/**
 The folder the fixture's program file stands in, which the placement data names.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The module of the fixture's program file.
 */
const PROGRAM_MODULE = 'a_program_module';

/**
 The folder the plan's placement data gives the test-folders library's file inside its package.
 */
const TEST_FOLDERS_TARGET_FOLDER = 'running_a_child';

/**
 The module of the test-folders library's file, which is the key its planning row is written under.
 */
const TEST_FOLDERS_MODULE = 'a_test_folders_module';

/**
 The module of the fixture's sidecar test file, which the test-folders library's subject declares with a `#[path]` line.
 */
const TEST_FOLDERS_SIDECAR_MODULE = 'a_test_folders_module_tests';

/**
 The module of the file the split rule gives the second library, whose name begins with the module its row places.
 */
const SECOND_SPLIT_MODULE = 'a_jobs_module_step';

/**
 The folder the plan's placement data gives the second library's file inside its package.
 */
const SECOND_TARGET_FOLDER = 'running_jobs_side_by_side';

/**
 The module of the second library's file, which is the key its planning row is written under.
 */
const SECOND_MODULE = 'a_jobs_module';

/**
 The folder the plan's placement data gives the planning-key library's row, which names no file of its own.
 */
const PLANNING_KEY_TARGET_FOLDER = 'reading_a_version';

/**
 The key the planning-key library's row is written under, whose last segment names the file the row keeps.
 */
const PLANNING_KEY_MODULE = 'a_row_named_by_its_key';

/**
 The folder the decided row of the decided-key library names, which names no file of its own.
 */
const DECIDED_KEY_TARGET_FOLDER = 'repairing_a_package';

/**
 The module the decided-key library's file carries, which its decided row's key already spells with the Rust ending.
 */
const DECIDED_KEY_MODULE = 'a_decided_row_named_by_its_key';

/**
 The folder a case writes a placed file into when it plants it one folder over from the path its row names.
 */
const ONE_FOLDER_OVER = 'a_folder_one_over';

/**
 The path a fixture's program file stands at, under the fixture's root.
 */
const PROGRAM_FILE_PATH = `package/git-policy/cli/src/${PROGRAM_FOLDER}/${PROGRAM_MODULE}.rs`;

/**
 The folder the decided rows of the fixture's tree sit in, relative to the package.
 */
const DECIDED_FOLDER = 'package/git-policy/cli/layout-placement/decided';

/**
 The path of the list of lifted libraries, under the fixture's root.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The path of the file that names the shelf of every target folder, under the fixture's root.
 */
const GROUP_FILE_PATH = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The text of a fixture's program file, which names no library's crate until a case plants one that does.
 */
const PROGRAM_FILE = `//! A program module of the fixture tree.

pub const ONE: u8 = 1;
`;

/**
 The page step 10 asks a lift to write beside its manifest, whose first paragraph is the library's job line.
 */
const LIBRARY_README = `# A library the plan lifts

The job this library does, in one paragraph.
`;

/**
 The task file step 10 asks a lift to write beside its manifest, like a sibling package's.
 */
const LIBRARY_MISE = `[tasks.lint]
description = "cargo check (no codegen)"
run = "cargo check"
`;

/**
 The one Rust source a library's package holds besides the files the lift placed in it.
 */
const LIBRARY_SOURCE = `//! A library the plan lifted out of the program crate.

pub const HELD: u8 = 1;
`;

/**
 The text a placed file of a library holds, which a case writes where its row names it or one folder over.
 */
const PLACED_FILE = `//! A file of a library the plan lifted out of the program crate.

pub const PLACED: u8 = 1;
`;

/**
 The text the test-folders library's subject file holds once a case plants a sidecar: the `#[path]` line is the only place
 that names it (`doc/planning/cli-git-source-layout-target-tree.md`, "Sidecar tests follow their subject").
 */
const SUBJECT_WITH_SIDECAR = `//! A file of a library the plan lifted out of the program crate.

pub const PLACED: u8 = 1;

#[cfg(test)]
#[path = "${TEST_FOLDERS_SIDECAR_MODULE}.rs"]
mod ${TEST_FOLDERS_SIDECAR_MODULE};
`;

/**
 The text the second library's folder index holds, which declares the file the split rule gives the library.
 */
const INDEX_WITH_SPLIT_MODULE = `//! The folder's index, which declares the files the move put beside it.

pub mod ${SECOND_SPLIT_MODULE};
`;

/**
 The text a library's file holds while it still stands in the program crate, which is the state a lift that has not moved
 it leaves behind.
 */
const STANDING_FILE = `//! A library module the move has not carried out of the program crate yet.

pub const HELD: u8 = 1;
`;

/**
 The program's manifest as the fixture holds it: the sections step 11 keeps, and a dependency table that names no library.
 */
const PROGRAM_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"

[dependencies]
serde = "1"

[profile.release]
opt-level = 3
`;

/**
 The manifest one library's package publishes itself with.
 */
const LIBRARY_MANIFEST = `[package]
name = "a-library-the-plan-lifts"
version = "0.0.0"
`;

/**
 The path a library's placed file stands at inside its package, under the fixture's root.

 @param library - the library whose file this is

 @param folder - the folder the row names inside the package

 @param module - the file's name without the Rust ending

 @returns the file's path under the fixture's root

 @example
 ```ts
 const path = placedFilePathOf({ library: 'disposable-test-folders', folder: 'running_a_child', module: 'a_module' });
 ```
 */
function placedFilePathOf({
  library,
  folder,
  module,
}: {
  readonly library: string;
  readonly folder: string;
  readonly module: string;
},): string {
  return `package/${library}/core-rust/src/${folder}/${module}.rs`;
}

/**
 The path a library's file stands at while the move has not carried it out of the program crate, under the fixture's root.

 @param library - the library whose file this is

 @param folder - the folder the row names inside the library

 @param module - the file's name without the Rust ending

 @returns the file's path under the fixture's root

 @example
 ```ts
 const path = standingFilePathOf({ library: 'disposable-test-folders', folder: 'running_a_child', module: 'a_module' });
 ```
 */
function standingFilePathOf({
  library,
  folder,
  module,
}: {
  readonly library: string;
  readonly folder: string;
  readonly module: string;
},): string {
  return `package/git-policy/cli/src/${library}/${folder}/${module}.rs`;
}

/**
 The placement rows the fixture's data holds: one for the program's module, one for each library the placing gives a file,
 and none for the library a case leaves without a row.

 @returns each module's row, in the order the data is written

 @example
 ```ts
 const rows = placementRows();
 ```
 */
function placementRows(): Readonly<Record<string, readonly [string, string, string]>> {
  return {
    [PROGRAM_MODULE]: [
      'cli',
      PROGRAM_FOLDER,
      PROGRAM_MODULE,
    ],
    [TEST_FOLDERS_MODULE]: [
      TEST_FOLDERS_LIBRARY,
      TEST_FOLDERS_TARGET_FOLDER,
      TEST_FOLDERS_MODULE,
    ],
    [SECOND_MODULE]: [
      SECOND_LIBRARY,
      SECOND_TARGET_FOLDER,
      SECOND_MODULE,
    ],
    [PLANNING_KEY_MODULE]: [
      PLANNING_KEY_LIBRARY,
      PLANNING_KEY_TARGET_FOLDER,
      '',
    ],
  };
}

/**
 The plan's placement data as the fixture holds it.

 @returns the file's whole text

 @example
 ```ts
 const text = placementsFile();
 ```
 */
function placementsFile(): string {
  return `${JSON.stringify(
    {
      after_the_reformat: {
        placements: placementRows(),
        folder_placement: {},
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The decided rows the fixture's tree holds: one row of the decided-key library, which names no file of its own.

 @returns the file's whole text

 @example
 ```ts
 const text = decidedRowsFile();
 ```
 */
function decidedRowsFile(): string {
  return `${JSON.stringify(
    {
      [`native/${DECIDED_KEY_TARGET_FOLDER}/${DECIDED_KEY_MODULE}.rs`]: {
        crate: DECIDED_KEY_LIBRARY,
        folder: DECIDED_KEY_TARGET_FOLDER,
        file: '',
        why: 'the fixture\'s own row, which keeps the file name its key carries',
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The list of lifted libraries as the fixture holds it.

 @param lifted - the libraries the decision names, in the order the plan lifts them

 @returns the file's whole text

 @example
 ```ts
 const text = liftedLibrariesFile({ lifted: LIFTED });
 ```
 */
function liftedLibrariesFile({ lifted, }: {
  readonly lifted: readonly string[];
},): string {
  return `${JSON.stringify(
    {
      'lifted, in the order of the lifts': [...lifted,],
      'folded into the program': [],
      decided: 'the fixture\'s own decision',
    },
    undefined,
    2,
  )}\n`;
}

/**
 The file that names the shelf of every target folder the fixture's rows name, and the libraries the fixture lifts.

 The fifth fact reads a target folder's place from this file as round 7 does, and a row whose folder it holds no row for is
 the state it refuses. Every folder a row of the fixture names has its row here, and the test-folders library has its
 entry too, because its folder stands directly under its crate once the lift has carried it there.

 @param lifted - the libraries the fixture's decision lifts

 @returns the file's whole text

 @example
 ```ts
 const text = fixtureGroupFile({ lifted: LIFTED });
 ```
 */
function fixtureGroupFile({ lifted, }: {
  readonly lifted: readonly string[];
},): string {
  /**
   The target folders the fixture's rows name, one row each.
   */
  const folders: readonly { readonly library: string; readonly folder: string }[] = [
    {
      library: TEST_FOLDERS_LIBRARY,
      folder: TEST_FOLDERS_TARGET_FOLDER,
    },
    {
      library: SECOND_LIBRARY,
      folder: SECOND_TARGET_FOLDER,
    },
    {
      library: PLANNING_KEY_LIBRARY,
      folder: PLANNING_KEY_TARGET_FOLDER,
    },
    {
      library: DECIDED_KEY_LIBRARY,
      folder: DECIDED_KEY_TARGET_FOLDER,
    },
  ];
  return `${JSON.stringify(
    {
      target_folders: Object.fromEntries(folders.map(function rowOf(target) {
        return [
          `${target.library}/${target.folder}`,
          {
            crate: target.library,
            folder: target.folder,
            stands_under: target.library.split('-',)
              .join('_',),
            why: 'The fixture puts every folder of a lifted crate under no shelf above it.',
            what_it_holds: 'The fixture\'s files of one folder.',
          },
        ];
      },),),
      libraries: Object.fromEntries(lifted.map(function entryOf(library) {
        return [
          library,
          {
            spelled_as: library.split('-',)
              .join('_',),
            stands: 'lifted',
            holds_target_folders: true,
            why: 'The fixture lifts this library.',
          },
        ];
      },),),
    },
    undefined,
    2,
  )}\n`;
}

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The files the fixture tree holds when every file the placing gives a library stands at the path its row names.

 A case plants its fault on top of this list: it writes a placed file one folder over or writes a library's file back into
 the program crate.

 @param lifted - the libraries the fixture's decision lifts

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles({ lifted: LIFTED });
 ```
 */
function fixtureFiles({ lifted, }: {
  readonly lifted: readonly string[];
},): readonly FixtureFile[] {
  return [
    {
      path: PLACEMENT_DATA,
      text: placementsFile(),
    },
    {
      path: `${DECIDED_FOLDER}/native__a_library_whose_decided_row_names_no_file.json`,
      text: decidedRowsFile(),
    },
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: PROGRAM_MANIFEST,
    },
    {
      path: LIFTED_LIBRARIES_PATH,
      text: liftedLibrariesFile({ lifted, },),
    },
    {
      path: PROGRAM_FILE_PATH,
      text: PROGRAM_FILE,
    },
    {
      path: GROUP_FILE_PATH,
      text: fixtureGroupFile({ lifted, },),
    },
    {
      path: placedFilePathOf({
        library: TEST_FOLDERS_LIBRARY,
        folder: TEST_FOLDERS_TARGET_FOLDER,
        module: TEST_FOLDERS_MODULE,
      },),
      text: SUBJECT_WITH_SIDECAR,
    },
    {
      path: placedFilePathOf({
        library: TEST_FOLDERS_LIBRARY,
        folder: TEST_FOLDERS_TARGET_FOLDER,
        module: TEST_FOLDERS_SIDECAR_MODULE,
      },),
      text: PLACED_FILE,
    },
    {
      path: placedFilePathOf({
        library: SECOND_LIBRARY,
        folder: SECOND_TARGET_FOLDER,
        module: SECOND_MODULE,
      },),
      text: PLACED_FILE,
    },
    {
      path: placedFilePathOf({
        library: SECOND_LIBRARY,
        folder: SECOND_TARGET_FOLDER,
        module: 'mod',
      },),
      text: INDEX_WITH_SPLIT_MODULE,
    },
    {
      path: placedFilePathOf({
        library: SECOND_LIBRARY,
        folder: SECOND_TARGET_FOLDER,
        module: SECOND_SPLIT_MODULE,
      },),
      text: PLACED_FILE,
    },
    {
      path: placedFilePathOf({
        library: PLANNING_KEY_LIBRARY,
        folder: PLANNING_KEY_TARGET_FOLDER,
        module: PLANNING_KEY_MODULE,
      },),
      text: PLACED_FILE,
    },
    {
      path: placedFilePathOf({
        library: DECIDED_KEY_LIBRARY,
        folder: DECIDED_KEY_TARGET_FOLDER,
        module: DECIDED_KEY_MODULE,
      },),
      text: PLACED_FILE,
    },
    ...lifted.map(function packageOf(library) {
      return {
        path: `package/${library}/core-rust/Cargo.toml`,
        text: LIBRARY_MANIFEST,
      };
    },),
    ...lifted.map(function pageOf(library) {
      return {
        path: `package/${library}/core-rust/README.md`,
        text: LIBRARY_README,
      };
    },),
    ...lifted.map(function tasksOf(library) {
      return {
        path: `package/${library}/core-rust/mise.toml`,
        text: LIBRARY_MISE,
      };
    },),
    ...lifted.map(function sourceOf(library) {
      return {
        path: `package/${library}/core-rust/src/lib.rs`,
        text: LIBRARY_SOURCE,
      };
    },),
  ];
}

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-lift-path-' });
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
 Make the fixture tree, and plant the case's own fault in it.

 @param where - the folder this tree is written under

 @param lifted - the libraries the fixture's decision lifts

 @param plant - the fault to plant after the tree is written, when the case plants one

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, lifted: LIFTED });
 ```
 */
async function makeFixture({
  where,
  lifted,
  plant,
}: {
  readonly where: string;
  readonly lifted: readonly string[];
  readonly plant?: (root: string,) => Promise<void>;
},): Promise<string> {
  await Promise.all(fixtureFiles({ lifted, },)
    .map(async function written(file) {
      await writeFixtureFile({
        root: where,
        path: file.path,
        text: file.text,
      },);
    },),);
  if (plant !== undefined)
    await plant(where,);
  return where;
}

/**
 Read rounds 10 and 11 of one fixture tree, and the readings of every library round 11 asks about.

 @param root - the fixture's root

 @param lifted - the libraries round 11 asks about

 @returns the two rounds' readings and the libraries' own readings

 @example
 ```ts
 const rounds = await readRounds(root, LIFTED);
 ```
 */
async function readRounds(root: string, lifted: readonly string[],): Promise<{
  readonly ten: Awaited<ReturnType<typeof roundTen>>;
  readonly eleven: Awaited<ReturnType<typeof roundEleven>>;
  readonly readings: Awaited<ReturnType<typeof liftedLibraryReadingsOf>>;
}> {
  /**
   The program crate's sources, read once for the rounds that ask them.
   */
  const sources = await readCrateSources({ root, },);
  return {
    ten: await roundTen({
      root,
      sources,
    },),
    eleven: await roundEleven({
      root,
      sources,
    },),
    readings: await liftedLibraryReadingsOf({
      root,
      sources,
      libraries: lifted,
    },),
  };
}

/**
 The reading of one library, found by its job name.

 @param readings - the readings round 11 asked for

 @param library - the library whose reading is wanted

 @returns that library's reading

 @throws Error when no reading of that library was taken

 @example
 ```ts
 const reading = readingOf({ readings, library: 'disposable-test-folders' });
 ```
 */
function readingOf({
  readings,
  library,
}: {
  readonly readings: Awaited<ReturnType<typeof liftedLibraryReadingsOf>>;
  readonly library: string;
},) {
  /**
   The reading of that library.
   */
  const found = readings.find(function named(reading) {
    return reading.library === library;
  },);
  if (found === undefined)
    throw new Error(`no reading of ${library} was taken`,);
  return found;
}

/**
 Plant one library's placed file one folder over from the folder its row names, which is the file the lift wrote and not a
 second copy beside it.

 @param library - the library whose file is written elsewhere

 @param folder - the folder the row names, which the file is moved out of

 @param module - the file's name without the Rust ending

 @returns the planter, which the fixture maker calls with the tree's root

 @example
 ```ts
 await makeFixture({ where, lifted: LIFTED, plant: misplacedFileOf({ library: 'disposable-test-folders', folder: 'running_a_child', module: 'a_module' }) });
 ```
 */
function misplacedFileOf({
  library,
  folder,
  module,
}: {
  readonly library: string;
  readonly folder: string;
  readonly module: string;
},): (root: string,) => Promise<void> {
  return async function plant(root) {
    await rm(join(
      root,
      placedFilePathOf({
        library,
        folder,
        module,
      },),
    ),);
    await writeFixtureFile({
      root,
      path: placedFilePathOf({
        library,
        folder: ONE_FOLDER_OVER,
        module,
      },),
      text: PLACED_FILE,
    },);
  };
}

/**
 Plant one library's file back into the program crate, which is the state a lift that has not moved it leaves behind.

 @param library - the library whose file stands in the program crate

 @param folder - the folder the row names inside the library

 @param module - the file's name without the Rust ending

 @returns the planter, which the fixture maker calls with the tree's root

 @example
 ```ts
 await makeFixture({ where, plant: standingFileOf({ library: 'parallel-work-within-a-budget', folder: 'a_folder', module: 'a_module' }) });
 ```
 */
function standingFileOf({
  library,
  folder,
  module,
}: {
  readonly library: string;
  readonly folder: string;
  readonly module: string;
},): (root: string,) => Promise<void> {
  return async function plant(root) {
    await writeFixtureFile({
      root,
      path: standingFilePathOf({
        library,
        folder,
        module,
      },),
      text: STANDING_FILE,
    },);
  };
}

await describe({
  name: 'the planted controls of the fifth fact rounds 10 and 11 read, where a lifted file stands',
  children: [
    //region A lift whose files stand where their placement names them

    it({
      name: 'every placed file standing at the path its row names reads lifted, and both lines read done',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-stands-', },);
        /**
         The rounds of a tree whose every placed file stands at the path its row names inside its package.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
        },), LIFTED,);
        expect(rounds.eleven.done,).toBe(true,);
        expect(rounds.eleven.reason,).toContain(
          `every one of the ${String(LIFTED.length,)} libraries reads lifted`,
        );
        expect(rounds.ten.done,).toBe(true,);
        expect(rounds.ten.reason,).toContain(`${TEST_FOLDERS_LIBRARY} reads lifted`,);
        for (const library of LIFTED) {
          /**
           This library's reading.
           */
          const reading = readingOf({
            readings: rounds.readings,
            library,
          },);
          expect(reading.lifted,).toBe(true,);
          expect(reading.filesExpected,).toBe(FILES_THE_PLACING_GIVES[library],);
          expect(reading.pathsNoFileStandsAt,).toHaveLength(0,);
        }
      },
    },),

    //endregion A lift whose files stand where their placement names them

    //region The faults that keep a placed file from counting

    it({
      name: 'a placed file written one folder over keeps both lines not done and names the path it expected',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-one-over-', },);
        /**
         The path the test-folders library's row names inside its package, which the misplaced file does not stand at.
         */
        const expected = placedFilePathOf({
          library: TEST_FOLDERS_LIBRARY,
          folder: TEST_FOLDERS_TARGET_FOLDER,
          module: TEST_FOLDERS_MODULE,
        },);
        /**
         The rounds of a tree whose test-folders file stands one folder over from the folder its row names.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: misplacedFileOf({
            library: TEST_FOLDERS_LIBRARY,
            folder: TEST_FOLDERS_TARGET_FOLDER,
            module: TEST_FOLDERS_MODULE,
          },),
        },), LIFTED,);
        /**
         The sentence the line owes a reader for that fault.
         */
        const sentence = `no file stands at 1 of the 1 paths the placing names for ${TEST_FOLDERS_LIBRARY} inside its `
          + `package, first ${expected}`;
        expect(rounds.ten.done,).toBe(false,);
        expect(rounds.ten.reason,).toContain(sentence,);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(sentence,);
        /**
         The test-folders library's reading, whose one placed path no file stands at.
         */
        const reading = readingOf({
          readings: rounds.readings,
          library: TEST_FOLDERS_LIBRARY,
        },);
        expect(reading.lifted,).toBe(false,);
        expect(reading.pathsNoFileStandsAt,).toEqual([expected,],);
        /**
         The libraries whose files stand where their rows name them, which this fault does not touch.
         */
        for (const library of [
          SECOND_LIBRARY,
          PLANNING_KEY_LIBRARY,
          DECIDED_KEY_LIBRARY,
        ]) {
          expect(rounds.eleven.reason,).not.toContain(
            `placing names for ${library} `,
          );
        }
      },
    },),

    it({
      name: 'a file at its right path and a copy still in the crate are counted apart',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-apart-', },);
        /**
         The path the test-folders library's row names inside its package, which this case's second fault leaves empty.
         */
        const expected = placedFilePathOf({
          library: TEST_FOLDERS_LIBRARY,
          folder: TEST_FOLDERS_TARGET_FOLDER,
          module: TEST_FOLDERS_MODULE,
        },);
        /**
         The rounds of a tree whose second library holds its placed file and a copy of it still in the program crate,
         while the test-folders library's placed file stands one folder over.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: async function plant(root) {
            await Promise.all([
              standingFileOf({
                library: SECOND_LIBRARY,
                folder: SECOND_TARGET_FOLDER,
                module: SECOND_MODULE,
              },)(root,),
              misplacedFileOf({
                library: TEST_FOLDERS_LIBRARY,
                folder: TEST_FOLDERS_TARGET_FOLDER,
                module: TEST_FOLDERS_MODULE,
              },)(root,),
            ],);
          },
        },), LIFTED,);
        /**
         The second library's reading, whose placed file stands at its right path and whose copy still stands in the
         program crate.
         */
        const second = readingOf({
          readings: rounds.readings,
          library: SECOND_LIBRARY,
        },);
        /**
         The test-folders library's reading, whose placed file stands one folder over.
         */
        const testFolders = readingOf({
          readings: rounds.readings,
          library: TEST_FOLDERS_LIBRARY,
        },);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `${SECOND_LIBRARY} (files the placing gives it that still stand in package/git-policy/cli/src: 1, first `
            + `${SECOND_LIBRARY}/${SECOND_TARGET_FOLDER}/${SECOND_MODULE}.rs)`,
        );
        expect(rounds.eleven.reason,).toContain(
          `no file stands at 1 of the 1 paths the placing names for ${TEST_FOLDERS_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        expect(rounds.eleven.reason,).not.toContain(
          `placing names for ${SECOND_LIBRARY} `,
        );
        expect(second.pathsNoFileStandsAt,).toHaveLength(0,);
        expect(second.stillStanding,).toEqual([`${SECOND_LIBRARY}/${SECOND_TARGET_FOLDER}/${SECOND_MODULE}.rs`,],);
        expect(testFolders.stillStanding,).toHaveLength(0,);
        expect(testFolders.pathsNoFileStandsAt,).toEqual([expected,],);
      },
    },),

    it({
      name: 'a library the placing gives no row reads as it reads today',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-no-row-', },);
        /**
         The rounds of a tree whose every library but one stands at its placed paths, and whose last library no row of
         the placing names.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED_WITH_NO_ROW,
        },), LIFTED_WITH_NO_ROW,);
        /**
         The library the placing gives no row.
         */
        const reading = readingOf({
          readings: rounds.readings,
          library: NO_ROW_LIBRARY,
        },);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `1 of ${String(LIFTED_WITH_NO_ROW.length,)} libraries do not read lifted`,
        );
        expect(reading.manifestStands,).toBe(true,);
        expect(reading.packageSources,).toBe(1,);
        expect(reading.namedPlaces,).toBe(0,);
        expect(reading.lifted,).toBe(false,);
        expect(reading.pathsNoFileStandsAt,).toHaveLength(0,);
        expect(reading.why,).toHaveLength(1,);
        expect(reading.why,).toContain(`no row of ${PLACEMENT_DATA} names it, so the plan gives it no file`,);
        expect(rounds.eleven.reason,).not.toContain('no file stands at',);
      },
    },),

    it({
      name: 'a row that names no file keeps the name its key\'s last segment carries',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-key-named-', },);
        /**
         The path the planning-key library's row names by the last segment of its key, which this case's fault leaves
         empty.
         */
        const expected = placedFilePathOf({
          library: PLANNING_KEY_LIBRARY,
          folder: PLANNING_KEY_TARGET_FOLDER,
          module: PLANNING_KEY_MODULE,
        },);
        /**
         The rounds of a tree whose planning-key library's file stands one folder over, while the decided-key library's
         file stands at the name its own key's last segment carries.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: misplacedFileOf({
            library: PLANNING_KEY_LIBRARY,
            folder: PLANNING_KEY_TARGET_FOLDER,
            module: PLANNING_KEY_MODULE,
          },),
        },), LIFTED,);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `no file stands at 1 of the 1 paths the placing names for ${PLANNING_KEY_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        expect(rounds.eleven.reason,).not.toContain(
          `placing names for ${DECIDED_KEY_LIBRARY} `,
        );
        /**
         The decided-key library's reading, whose file stands where its decided row's key's last segment names it.
         */
        const decided = readingOf({
          readings: rounds.readings,
          library: DECIDED_KEY_LIBRARY,
        },);
        expect(decided.namedPlaces,).toBe(1,);
        expect(decided.lifted,).toBe(true,);
        expect(decided.pathsNoFileStandsAt,).toHaveLength(0,);
        /**
         The planning-key library's reading, whose file stands one folder over from the name its key carries.
         */
        const planning = readingOf({
          readings: rounds.readings,
          library: PLANNING_KEY_LIBRARY,
        },);
        expect(planning.pathsNoFileStandsAt,).toEqual([expected,],);
      },
    },),

    //endregion The faults that keep a placed file from counting

    //region The files the placing gives by a rule rather than a row

    it({
      name: 'a sidecar test file the lift lost keeps both lines not done and names the path beside its subject',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-sidecar-lost-', },);
        /**
         The path the subject's `#[path]` line names, which the lost sidecar does not stand at.
         */
        const expected = placedFilePathOf({
          library: TEST_FOLDERS_LIBRARY,
          folder: TEST_FOLDERS_TARGET_FOLDER,
          module: TEST_FOLDERS_SIDECAR_MODULE,
        },);
        /**
         The rounds of a tree whose subject stands at its path and whose sidecar the lift lost.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: async function plant(root) {
            await rm(join(
              root,
              expected,
            ),);
          },
        },), LIFTED,);
        expect(rounds.ten.done,).toBe(false,);
        expect(rounds.ten.reason,).toContain(
          `no file stands at 1 of the 2 paths the placing names for ${TEST_FOLDERS_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `no file stands at 1 of the 2 paths the placing names for ${TEST_FOLDERS_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        /**
         The test-folders library's reading, whose only missing path is the sidecar's.
         */
        const reading = readingOf({
          readings: rounds.readings,
          library: TEST_FOLDERS_LIBRARY,
        },);
        expect(reading.lifted,).toBe(false,);
        expect(reading.pathsNoFileStandsAt,).toEqual([expected,],);
      },
    },),

    it({
      name: 'a sidecar test file the lift wrote into another folder of the package keeps both lines not done',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-sidecar-elsewhere-', },);
        /**
         The path the subject's `#[path]` line names, which this case's plant does not write.
         */
        const expected = placedFilePathOf({
          library: TEST_FOLDERS_LIBRARY,
          folder: TEST_FOLDERS_TARGET_FOLDER,
          module: TEST_FOLDERS_SIDECAR_MODULE,
        },);
        /**
         The rounds of a tree whose sidecar stands one folder over from the path its subject names.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: async function plant(root) {
            await rm(join(
              root,
              expected,
            ),);
            await writeFixtureFile({
              root,
              path: placedFilePathOf({
                library: TEST_FOLDERS_LIBRARY,
                folder: ONE_FOLDER_OVER,
                module: TEST_FOLDERS_SIDECAR_MODULE,
              },),
              text: PLACED_FILE,
            },);
          },
        },), LIFTED,);
        expect(rounds.ten.done,).toBe(false,);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `no file stands at 1 of the 2 paths the placing names for ${TEST_FOLDERS_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        /**
         The test-folders library's reading, whose only missing path is the one its subject names.
         */
        const reading = readingOf({
          readings: rounds.readings,
          library: TEST_FOLDERS_LIBRARY,
        },);
        expect(reading.pathsNoFileStandsAt,).toEqual([expected,],);
      },
    },),

    it({
      name: 'a file the split rule gives the library keeps the line not done when its package lost it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-split-lost-', },);
        /**
         The path the split rule names, beside the module its row places.
         */
        const expected = placedFilePathOf({
          library: SECOND_LIBRARY,
          folder: SECOND_TARGET_FOLDER,
          module: SECOND_SPLIT_MODULE,
        },);
        /**
         The rounds of a tree whose folder index declares the split-rule file the lift lost.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
          plant: async function plant(root) {
            await rm(join(
              root,
              expected,
            ),);
          },
        },), LIFTED,);
        expect(rounds.eleven.done,).toBe(false,);
        expect(rounds.eleven.reason,).toContain(
          `no file stands at 1 of the 2 paths the placing names for ${SECOND_LIBRARY} inside its `
            + `package, first ${expected}`,
        );
        /**
         The second library's reading, whose only missing path is the split-rule file's.
         */
        const reading = readingOf({
          readings: rounds.readings,
          library: SECOND_LIBRARY,
        },);
        expect(reading.pathsNoFileStandsAt,).toEqual([expected,],);
      },
    },),

    it({
      name: 'every file the placing gives, rows and rule-placed files alike, standing at its path reads lifted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-path-every-file-', },);
        /**
         The rounds of the end-state tree, whose rows, sidecar and split-rule file all stand at their paths.
         */
        const rounds = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          lifted: LIFTED,
        },), LIFTED,);
        expect(rounds.ten.done,).toBe(true,);
        expect(rounds.eleven.done,).toBe(true,);
        for (const library of LIFTED) {
          /**
           This library's reading.
           */
          const reading = readingOf({
            readings: rounds.readings,
            library,
          },);
          expect(reading.lifted,).toBe(true,);
          expect(reading.filesExpected,).toBe(FILES_THE_PLACING_GIVES[library],);
          expect(reading.pathsNoFileStandsAt,).toHaveLength(0,);
        }
      },
    },),

    //endregion The files the placing gives by a rule rather than a row
  ],
},);
