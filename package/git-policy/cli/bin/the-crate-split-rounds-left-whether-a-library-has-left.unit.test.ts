/**
 The planted controls of rounds 10 and 11: a library reads lifted only when its files have left the program crate.

 One library's manifest is the thing a round writes before it moves anything, so a tree where every manifest stands is not a
 tree where every lift is done. Each case here builds a fixture tree of its own (`AGENTS.md` rule `THR`) in which every
 library has left the program crate, then breaks the one thing the case is about, and asks the rounds that print it.

 The controls are kept apart from `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one
 all thirteen rounds read done from and which the rounds of this split edit for their own readings.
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
import { roundThirteen, } from './the-crate-split-rounds-left-round-thirteen.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';
import { runCommand, } from './native-verification-process.ts';

/**
 Minutes one case may take: a fixture read is a walk of a handful of files.
 */
const CASE_MINUTES = 2;

/**
 Minutes the case that starts the whole command may take, which adds the repository linter and a walk of every round.
 */
const COMMAND_CASE_MINUTES = 5;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one case may take.
 */
const CASE_TIMEOUT_MS = CASE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Milliseconds the case that starts the command may take.
 */
const COMMAND_CASE_TIMEOUT_MS = COMMAND_CASE_MINUTES * MILLISECONDS_PER_MINUTE;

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
 A second library the plan lifts, whose file a case leaves standing in the program crate.
 */
const SECOND_LIBRARY = 'parallel-work-within-a-budget';

/**
 A third library the plan lifts, which a case leaves with its file standing while the first one has left.
 */
const THIRD_LIBRARY = 'dependent-version-bump-check';

/**
 The libraries the fixture's decision lifts, in the order it lifts them.
 */
const LIFTED: readonly string[] = [
  TEST_FOLDERS_LIBRARY,
  SECOND_LIBRARY,
  THIRD_LIBRARY,
];

/**
 The folder the fixture's program file stands in, which the placement data names.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The module of the fixture's program file.
 */
const PROGRAM_MODULE = 'a_program_module';

/**
 The folder the plan's placement data gives each library's file once the move has carried it into the program crate.
 */
const LIBRARY_TARGET_FOLDERS: Readonly<Record<string, string>> = {
  [TEST_FOLDERS_LIBRARY]: 'running_a_child',
  [SECOND_LIBRARY]: 'running_jobs_side_by_side',
  [THIRD_LIBRARY]: 'reading_a_version',
};

/**
 The module of each library's file, which is the key its placement row is written under.
 */
const LIBRARY_MODULES: Readonly<Record<string, string>> = {
  [TEST_FOLDERS_LIBRARY]: 'a_test_folders_module',
  [SECOND_LIBRARY]: 'a_jobs_module',
  [THIRD_LIBRARY]: 'a_version_module',
};

/**
 The path a fixture's program file stands at, under the fixture's root.
 */
const PROGRAM_FILE_PATH = `package/git-policy/cli/src/native/${PROGRAM_FOLDER}/${PROGRAM_MODULE}.rs`;

/**
 The path of the list of lifted libraries, under the fixture's root.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The path of the file that names the shelf of every target folder, under the fixture's root.
 */
const GROUP_FILE_PATH = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The file that names the shelf of each target folder the fixture's rows name, and the libraries it lifts.

 The fifth fact reads a target folder's place from this file as round 7 does, and a row whose folder it holds no row for is
 a tree it refuses to read a path out of.

 @returns the file's whole text

 @example
 ```ts
 const text = groupFile();
 ```
 */
function groupFile(): string {
  return `${JSON.stringify(
    {
      target_folders: Object.fromEntries(LIFTED.map(function rowOf(library) {
        return [
          `${library}/${LIBRARY_TARGET_FOLDERS[library] ?? ''}`,
          {
            crate: library,
            folder: LIBRARY_TARGET_FOLDERS[library] ?? '',
            stands_under: library.split('-',)
              .join('_',),
            why: 'The fixture puts every folder of a lifted crate under no shelf above it.',
            what_it_holds: 'The fixture\'s file of one folder.',
          },
        ];
      },),),
      libraries: Object.fromEntries(LIFTED.map(function entryOf(library) {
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
 The path a library's file stands at while it is still inside the program crate, under the fixture's root.

 The move puts a library's files under `src/<crate>/<folder>/<file>.rs` in the program crate before the lift carries them
 out (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", step 7), which is the state a lift ends.

 @param library - the library whose file this is

 @returns the file's path under the fixture's root

 @example
 ```ts
 const path = libraryFilePathOf({ library: 'safe-file-saving' });
 ```
 */
function libraryFilePathOf({ library, }: {
  readonly library: string;
},): string {
  return `package/git-policy/cli/src/${library}/${LIBRARY_TARGET_FOLDERS[library] ?? ''}/${
    LIBRARY_MODULES[library] ?? ''
  }.rs`;
}

/**
 The path a library's file stands at inside its own package once the lift has written it there, under the fixture's root.

 A lift puts the file the move carried out of the crate at the path its placement names inside `package/<job>/core-rust`,
 which is the state the fifth fact reads (`doc/planning/cli-git-source-layout-target-tree.md`,
 "What the split's command reads once a library has left the crate").

 @param library - the library whose file this is

 @returns the file's path under the fixture's root

 @example
 ```ts
 const path = libraryPlacedFilePathOf({ library: 'safe-file-saving' });
 ```
 */
function libraryPlacedFilePathOf({ library, }: {
  readonly library: string;
},): string {
  return `package/${library}/core-rust/src/${LIBRARY_TARGET_FOLDERS[library] ?? ''}/${
    LIBRARY_MODULES[library] ?? ''
  }.rs`;
}

/**
 The text of a fixture's program file, which names no library's crate until a case plants one that does.
 */
const PROGRAM_FILE = `//! A program module of the fixture tree.

pub const ONE: u8 = 1;

pub fn thing() {}
`;

/**
 The text of a library's file while it still stands in the program crate.
 */
const LIBRARY_FILE = `//! A library module the move has not carried out of the program crate yet.

pub const HELD: u8 = 1;
`;

/**
 The plan's placement data as the fixture holds it: one row for the program's file and one for each library's file, and
 the folder map the reading requires.
 */
const FIXTURE_PLACEMENTS = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        [PROGRAM_MODULE]: ['cli', PROGRAM_FOLDER, PROGRAM_MODULE,],
        ...Object.fromEntries(LIFTED.map(function rowOf(library) {
          return [
            LIBRARY_MODULES[library] ?? '',
            [
              library,
              LIBRARY_TARGET_FOLDERS[library] ?? '',
              LIBRARY_MODULES[library] ?? '',
            ],
          ];
        },),),
      },
      folder_placement: {},
    },
  },
  undefined,
  2,
)}
`;

/**
 The list of lifted libraries as a fixture holds it.

 @param lifted - the libraries the decision names, in the order the plan lifts them

 @returns the file's whole text

 @example
 ```ts
 const text = liftedLibrariesFile({ lifted: ['safe-file-saving'] });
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
 The program's manifest as the fixture holds it: the four sections step 11 keeps, and a dependency table that names no
 library until a case plants one that does.
 */
const PROGRAM_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"

[[test]]
name = "a_test_target"
path = "src/a_test_target_tests.rs"

[package.metadata.binstall]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ target }-v{ version }.tar.gz"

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
 The one Rust source a library's package holds, which is the source of its own a lift brings with it.
 */
const LIBRARY_SOURCE = `//! A library the plan lifted out of the program crate.

pub const HELD: u8 = 1;
`;

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The files the fixture tree holds when every library has left the program crate.

 A case plants its fault on top of this list: it adds a file, removes one, or writes another text.

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles();
 ```
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: PROGRAM_MANIFEST,
    },
    {
      path: LIFTED_LIBRARIES_PATH,
      text: liftedLibrariesFile({ lifted: LIFTED, },),
    },
    {
      path: GROUP_FILE_PATH,
      text: groupFile(),
    },
    {
      path: PROGRAM_FILE_PATH,
      text: PROGRAM_FILE,
    },
    ...LIFTED.flatMap(function packageOf(library) {
      return [
        {
          path: `package/${library}/core-rust/Cargo.toml`,
          text: LIBRARY_MANIFEST,
        },
        {
          path: `package/${library}/core-rust/README.md`,
          text: LIBRARY_README,
        },
        {
          path: `package/${library}/core-rust/mise.toml`,
          text: LIBRARY_MISE,
        },
        {
          path: `package/${library}/core-rust/src/lib.rs`,
          text: LIBRARY_SOURCE,
        },
        {
          path: libraryPlacedFilePathOf({ library, },),
          text: LIBRARY_FILE,
        },
      ];
    },),
  ];
}

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-lift-left-' });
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

 @param plant - the fault to plant after the tree is written, when the case plants one

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path });
 ```
 */
async function makeFixture({
  where,
  plant,
}: {
  readonly where: string;
  readonly plant?: (root: string,) => Promise<void>;
},): Promise<string> {
  await Promise.all(fixtureFiles().map(async function written(file) {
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
 Read rounds 10, 11 and 13 of one fixture tree.

 @param root - the fixture's root

 @returns the rounds' readings

 @example
 ```ts
 const readings = await readRounds(root);
 ```
 */
async function readRounds(root: string,): Promise<{
  readonly ten: Awaited<ReturnType<typeof roundTen>>;
  readonly eleven: Awaited<ReturnType<typeof roundEleven>>;
  readonly thirteen: Awaited<ReturnType<typeof roundThirteen>>;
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
    thirteen: await roundThirteen({ root, },),
  };
}

/**
 The command's own program, which a case starts as a person would.
 */
const commandProgram = join(
  import.meta.dirname,
  'the-crate-split-rounds-left-read-from-the-tree.ts',
);

/**
 Plant a file of one library's that still stands in the program crate, which is the state a manifest written ahead of the
 move leaves behind.

 @param library - the library whose file stands there

 @returns the planter, which the fixture maker calls with the tree's root

 @example
 ```ts
 await makeFixture({ where, plant: standingFileOf({ library: 'safe-file-saving' }) });
 ```
 */
function standingFileOf({ library, }: {
  readonly library: string;
},): (root: string,) => Promise<void> {
  return async function plant(root) {
    await writeFixtureFile({
      root,
      path: libraryFilePathOf({ library, },),
      text: LIBRARY_FILE,
    },);
  };
}

/**
 Remove the manifest one library's package publishes itself with.

 @param library - the library whose package folder is emptied of it

 @returns the planter, which the fixture maker calls with the tree's root

 @example
 ```ts
 await makeFixture({ where, plant: noManifestOf({ library: 'safe-file-saving' }) });
 ```
 */
function noManifestOf({ library, }: {
  readonly library: string;
},): (root: string,) => Promise<void> {
  return async function plant(root) {
    await rm(join(
      root,
      'package',
      library,
      'core-rust',
      'Cargo.toml',
    ),);
  };
}

/**
 The two lists of lifted libraries no lift can be read from: one that is not there and one that is not JSON, each with the
 refusal a round's line prints for it.
 */
const UNREADABLE_LISTS: readonly {
  readonly said: string;
  readonly refused: string;
  readonly plant: (root: string,) => Promise<void>
}[] = [
  {
    said: 'is missing',
    refused: `no list of lifted libraries stands at ${LIFTED_LIBRARIES_PATH}`,
    async plant(root) {
      await rm(join(
        root,
        LIFTED_LIBRARIES_PATH,
      ),);
    },
  },
  {
    said: 'is not JSON',
    refused: `${LIFTED_LIBRARIES_PATH} is not valid JSON`,
    async plant(root) {
      await writeFixtureFile({
        root,
        path: LIFTED_LIBRARIES_PATH,
        text: '{"lifted, in the order of the lifts": [}\n',
      },);
    },
  },
];

await describe({
  name: 'the planted controls of rounds 10 and 11, whether a library has left',
  children: [
    //region A library whose files have left the program crate

    it({
      name: 'every library the plan lifts reads lifted in a tree where its files have left the program crate',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-left-', },);
        /**
         The rounds of a tree in which every library's package stands and no file of a library is left in the program.
         */
        const readings = await readRounds(await makeFixture({ where: join(
          scratch.path,
          'tree',
        ), },),);
        expect(readings.eleven.done,).toBe(true,);
        expect(readings.eleven.read.count,).toBe(LIFTED.length,);
        expect(readings.eleven.reason,).toContain(`every one of the ${String(LIFTED.length,)} libraries reads lifted`,);
        for (const library of LIFTED) {
          expect(readings.eleven.reason,).toContain(`${library}: places 1, standing 0`,);
        }
        expect(readings.ten.done,).toBe(true,);
        expect(readings.ten.reason,).toContain(`${TEST_FOLDERS_LIBRARY} reads lifted`,);
      },
    },),

    it({
      name: 'round 13 reads done beside round 11 when every library has left the program crate',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-both-lines-', },);
        /**
         The rounds of a tree in which every library has left, so round 13's empty dependency list is proof and not an
         artefact of a tree no lift has touched.
         */
        const readings = await readRounds(await makeFixture({ where: join(
          scratch.path,
          'tree',
        ), },),);
        expect(readings.eleven.done,).toBe(true,);
        expect(readings.thirteen.done,).toBe(true,);
      },
    },),

    //endregion A library whose files have left the program crate

    //region The faults that keep a library from reading lifted

    it({
      name: 'a manifest that stands while the library keeps its file in the program crate does not read lifted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-manifest-ahead-', },);
        /**
         The rounds of a tree whose second library holds a manifest and source and still keeps its file inside the
         program crate, which is what a manifest written before the move looks like.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: standingFileOf({ library: SECOND_LIBRARY, },),
        },),);
        expect(readings.eleven.done,).toBe(false,);
        expect(readings.eleven.reason,).toContain(`1 of ${String(LIFTED.length,)} libraries do not read lifted`,);
        expect(readings.eleven.reason,).toContain(`${SECOND_LIBRARY} (`,);
        expect(readings.eleven.reason,).toContain(
          'files the placing gives it that still stand in package/git-policy/cli/src: 1, first',
        );
        expect(readings.eleven.reason,).toContain(`${SECOND_LIBRARY}: places 1, standing 1`,);
        /**
         The libraries whose files have left, which this fault does not touch.
         */
        for (const library of [
          TEST_FOLDERS_LIBRARY,
          THIRD_LIBRARY,
        ])
          expect(readings.eleven.reason,).not.toContain(`${library} (`,);
      },
    },),

    it({
      name: 'round 10 does not read done while the test-folders library keeps its file in the program crate',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-test-folders-', },);
        /**
         The rounds of a tree whose test-folders library holds a manifest and source and still keeps its file inside the
         program crate.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: standingFileOf({ library: TEST_FOLDERS_LIBRARY, },),
        },),);
        expect(readings.ten.done,).toBe(false,);
        expect(readings.ten.reason,).toContain(`${TEST_FOLDERS_LIBRARY} does not read lifted`,);
        expect(readings.ten.reason,).toContain(
          'files the placing gives it that still stand in package/git-policy/cli/src: 1, first',
        );
        expect(readings.eleven.done,).toBe(false,);
      },
    },),

    it({
      name: 'a library whose files have left with no manifest does not read lifted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-no-manifest-', },);
        /**
         The rounds of a tree whose second library's file has left the program crate and whose package holds no manifest.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: noManifestOf({ library: SECOND_LIBRARY, },),
        },),);
        expect(readings.eleven.done,).toBe(false,);
        expect(readings.eleven.reason,).toContain(
          `no manifest stands at package/${SECOND_LIBRARY}/core-rust/Cargo.toml`,
        );
        expect(readings.eleven.reason,).toContain(`${SECOND_LIBRARY}: places 1, standing 0`,);
        expect(readings.ten.done,).toBe(true,);
      },
    },),

    it({
      name: 'a package that holds no source of its own does not read lifted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-no-source-', },);
        /**
         The rounds of a tree whose third library holds a manifest and no Rust source, which a manifest written alone
         leaves behind.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await rm(join(
              root,
              'package',
              THIRD_LIBRARY,
              'core-rust',
              'src',
            ), {
              recursive: true,
            },);
          },
        },),);
        expect(readings.eleven.done,).toBe(false,);
        expect(readings.eleven.reason,).toContain(
          `its package at package/${THIRD_LIBRARY}/core-rust holds no Rust source of its own`,
        );
      },
    },),

    it({
      name: 'a library whose crate a file of the program names does not read lifted while the manifest names it not',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-unnamed-dependency-', },);
        /**
         The crate path a program file writes to name the second library's crate.
         */
        const cratePath = `monochromatic_${SECOND_LIBRARY.split('-',)
          .join('_',)}::`;
        /**
         The rounds of a tree whose program file names that crate while the program's manifest has no dependency on it,
         which is a program that cannot build.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: `${PROGRAM_FILE}\npub fn held_elsewhere() -> u8 {\n    return ${cratePath}HELD;\n}\n`,
            },);
          },
        },),);
        expect(readings.eleven.done,).toBe(false,);
        expect(readings.eleven.reason,).toContain(
          `package/git-policy/cli/Cargo.toml names no monochromatic-${SECOND_LIBRARY}, which 1 files of the program name`,
        );
      },
    },),

    it({
      name: 'one library lifted while the others keep their files in the program crate reads not done and names them',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-one-of-three-', },);
        /**
         The rounds of a tree in which only the test-folders library has left the program crate.
         */
        const readings = await readRounds(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await Promise.all([
              SECOND_LIBRARY,
              THIRD_LIBRARY,
            ].map(async function planted(library) {
              await writeFixtureFile({
                root,
                path: libraryFilePathOf({ library, },),
                text: LIBRARY_FILE,
              },);
            },),);
          },
        },),);
        expect(readings.eleven.done,).toBe(false,);
        expect(readings.eleven.reason,).toContain(`2 of ${String(LIFTED.length,)} libraries do not read lifted`,);
        for (const library of [
          SECOND_LIBRARY,
          THIRD_LIBRARY,
        ])
          expect(readings.eleven.reason,).toContain(`${library} (`,);
        expect(readings.eleven.reason,).not.toContain(`${TEST_FOLDERS_LIBRARY} (`,);
        expect(readings.ten.done,).toBe(true,);
      },
    },),

    //endregion The faults that keep a library from reading lifted

    //region The list of libraries the plan lifts

    ...UNREADABLE_LISTS.map(function caseOf(broken) {
      return it({
        name: `rounds 10 and 11 do not read done when the list of lifted libraries ${broken.said}`,
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          await using scratch = await scratchFolder({ name: 'split-lift-list-', },);
          /**
           The rounds of a tree whose list of lifted libraries cannot be read, which is a state no lift can be read from.
           */
          const readings = await readRounds(await makeFixture({
            where: join(
              scratch.path,
              'tree',
            ),
            plant: broken.plant,
          },),);
          expect(readings.ten.done,).toBe(false,);
          expect(readings.ten.reason,).toContain(`no lift is known: ${broken.refused}`,);
          expect(readings.eleven.done,).toBe(false,);
          expect(readings.eleven.reason,).toContain(`no lift is known: ${broken.refused}`,);
        },
      },);
    },),

    it({
      name: 'the command prints thirteen lines and exits nonzero when the list of lifted libraries is missing',
      timeout: COMMAND_CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-command-', },);
        /**
         The fault that removes the list, which this case runs the whole command through.
         */
        const [missing,] = UNREADABLE_LISTS;
        expect(missing,).toBeDefined();
        if (missing === undefined)
          throw new Error('the fault that removes the list of lifted libraries is not in the list',);
        /**
         The fixture's root, whose list of lifted libraries this case removes.
         */
        const root = await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: missing.plant,
        },);
        /**
         What the command answered for it.
         */
        const outcome = await runCommand({
          command: process.execPath,
          args: [commandProgram, '--repository', root,],
          capture: true,
          allowFailure: true,
          deadlineMilliseconds: COMMAND_CASE_TIMEOUT_MS,
        },);
        /**
         Its output's lines, blank ones left out.
         */
        const lines = outcome.stdout.split('\n',)
          .map(function trimmed(line) {
            return line.trim();
          },)
          .filter(function isLine(line) {
            return line !== '';
          },);
        expect(outcome.status,).not.toBe(0,);
        expect(lines,).toHaveLength(14,);
        for (let round = 1; round <= 13; round += 1)
          expect(lines[round - 1],).toContain(`round ${String(round,)} `,);
        expect(lines[9],).toContain('round 10 split-test-folders-library: not done',);
        expect(lines[10],).toContain('round 11 split-lift-<library>: not done',);
        expect(lines[10],).toContain('no list of lifted libraries stands at',);
      },
    },),

    //endregion The list of libraries the plan lifts
  ],
},);
