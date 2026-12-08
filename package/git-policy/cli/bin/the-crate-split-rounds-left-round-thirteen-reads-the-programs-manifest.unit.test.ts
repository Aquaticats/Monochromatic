/**
 Round 13 read as the plan's step 11 says: a line for every lifted library a file of the program names, and no line for a
 crate the libraries took.

 Each case builds a fixture tree of its own (`AGENTS.md` rule `THR`) in which every library the plan lifts stands as a
 package of its own, then plants the one thing the case is about in the program's manifest or in a file of one side, and
 asks both round 13 and round 11, because the two lines read the same manifest and must never disagree about one line.

 The controls are kept apart from `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one
 all thirteen rounds read done from, and from `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`, whose
 fixture is the one rounds 10 and 11 read their four facts from.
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

import { roundEleven, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { roundThirteen, } from './the-crate-split-rounds-left-round-thirteen.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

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
 The library whose crate a case lets a file of the program name.
 */
const NAMED_LIBRARY = 'parallel-work-within-a-budget';

/**
 The library whose own file a case lets name a crate of another kind, which that library then takes away.
 */
const TAKING_LIBRARY = 'disposable-test-folders';

/**
 The libraries the fixture's decision lifts, in the order it lifts them.
 */
const LIFTED: readonly string[] = [
  TAKING_LIBRARY,
  NAMED_LIBRARY,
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
  [TAKING_LIBRARY]: 'running_a_child',
  [NAMED_LIBRARY]: 'running_jobs_side_by_side',
};

/**
 The module of each library's file, which is the key its placement row is written under.
 */
const LIBRARY_MODULES: Readonly<Record<string, string>> = {
  [TAKING_LIBRARY]: 'a_test_folders_module',
  [NAMED_LIBRARY]: 'a_jobs_module',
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
 The path of the plan's placement data, under the fixture's root.
 */
const PLACEMENT_DATA_PATH = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The path of the program's manifest, under the fixture's root.
 */
const PROGRAM_MANIFEST_PATH = 'package/git-policy/cli/Cargo.toml';

/**
 The crate path a file writes to name one library's crate.

 @param library - the library whose crate the file names

 @returns the text the file writes

 @example
 ```ts
 const path = cratePathOfLibrary({ library: 'parallel-work-within-a-budget' });
 ```
 */
function cratePathOfLibrary({ library, }: {
  readonly library: string;
},): string {
  return `monochromatic_${library.split('-',)
    .join('_',)}::`;
}

/**
 The text of a fixture's program file, which names no crate until a case plants one that does.
 */
const PROGRAM_FILE = `//! A program module of the fixture tree.

pub const ONE: u8 = 1;

pub fn thing() {}
`;

/**
 The text of a library's file, which stands in the library's own package and names no crate until a case plants one.
 */
const LIBRARY_FILE = `//! A library module the plan has carried out of the program crate.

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
 One dependency line of the fixture's manifest, which a case adds when the line is the thing it plants.

 @param library - the library the line names, `monochromatic-<job>`

 @returns the line's own text, with a line ending after it

 @example
 ```ts
 const line = dependencyLineOf({ library: 'parallel-work-within-a-budget' });
 ```
 */
function dependencyLineOf({ library, }: {
  readonly library: string;
},): string {
  return `monochromatic-${library} = { path = "../../${library}/core-rust", version = "=0.0.0" }\n`;
}

/**
 The lines the fixture's dependency table holds until a case adds one.
 */
const FIXTURE_DEPENDENCIES: readonly string[] = [
  'serde_json = { workspace = true }',
  'sysinfo = { workspace = true }',
];

/**
 The program's manifest as the fixture holds it: the three sections step 11 keeps and one dependency table.

 `sysinfo` is the crate a case lets the taking library name, so it stands here the way the plan's end state holds it: a line
 for a crate no file of the program writes. `serde_json` is the crate a case lets a program file name, which is a crate of
 neither side of the split.

 @param lines - the dependency lines the case plants in the table, after the two the fixture holds

 @returns the file's whole text

 @example
 ```ts
 const text = programManifest({ lines: [dependencyLineOf({ library: 'safe-file-saving' })] });
 ```
 */
function programManifest({ lines, }: {
  readonly lines: readonly string[];
},): string {
  return `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"

[[test]]
name = "a_test_target"
path = "src/a_test_target_tests.rs"

[dependencies]
${[
  ...FIXTURE_DEPENDENCIES,
  ...lines.map(function trimmed(line) {
    return line.trimEnd();
  },),
].join('\n',)}

[profile.release]
opt-level = 3
`;
}

/**
 The manifest one library's package publishes itself with.
 */
const LIBRARY_MANIFEST = `[package]
name = "a-library-the-plan-lifts"
version = "0.0.0"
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
 The files the fixture tree holds when every library the plan lifts stands as a package of its own.

 A case plants its fault on top of this list: it writes another text to a file of it.

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles();
 ```
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: PLACEMENT_DATA_PATH,
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: PROGRAM_MANIFEST_PATH,
      text: programManifest({ lines: [], },),
    },
    {
      path: LIFTED_LIBRARIES_PATH,
      text: liftedLibrariesFile({ lifted: LIFTED, },),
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
          path: `package/${library}/core-rust/src/lib.rs`,
          text: LIBRARY_SOURCE,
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
 await using scratch = await scratchFolder({ name: 'split-line-' });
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

 @param plant - the fault to plant after the tree is written

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, plant });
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
 What both lines answered for one fixture tree.

 @param root - the fixture's root

 @returns round 11's reading and round 13's, taken from one walk of the crate

 @example
 ```ts
 const answered = await readBothLines(root);
 ```
 */
async function readBothLines(root: string,): Promise<{
  readonly eleven: Awaited<ReturnType<typeof roundEleven>>;
  readonly thirteen: Awaited<ReturnType<typeof roundThirteen>>;
}> {
  /**
   The program crate's sources, read once for the two rounds that ask them.
   */
  const sources = await readCrateSources({ root, },);
  return {
    eleven: await roundEleven({
      root,
      sources,
    },),
    thirteen: await roundThirteen({ root, },),
  };
}

/**
 The program file's text with one library's crate path written in it, which is the state of a program that uses the
 library.

 @param library - the library whose crate the program file names

 @returns the file's whole text
 */
function programFileNaming({ library, }: {
  readonly library: string;
},): string {
  return `${PROGRAM_FILE}
pub fn held_elsewhere() -> u8 {
    return ${cratePathOfLibrary({ library, },)}HELD;
}
`;
}

/**
 The text of one library's file with a crate of another kind written in it, which is the state of a library that carries a
 dependency away from the program.

 @param crate - the crate whose path the library's file writes

 @returns the file's whole text
 */
function libraryFileNaming({ crate, }: {
  readonly crate: string;
},): string {
  return `//! A library module the plan has carried out of the program crate, using one crate of its own.

pub const HELD: u8 = 1;

pub fn memory() -> ${crate}::System {
    return ${crate}::System::new();
}
`;
}

/**
 The planters of the two lists no lift can be read from: one that is not there and one that is not JSON, each with the
 refusal the line prints for it.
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
  name: '',
  children: [
    //region A line for every library a file of the program names

    it({
      name: 'round 13 reads done when a program file names a lifted library\'s crate and the manifest holds its line',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-kept-', },);
        /**
         Both lines of a tree in which the program uses one library and the manifest holds the line for it.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: programFileNaming({ library: NAMED_LIBRARY, },),
            },);
            await writeFixtureFile({
              root,
              path: PROGRAM_MANIFEST_PATH,
              text: programManifest({ lines: [dependencyLineOf({ library: NAMED_LIBRARY, },)], },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.read.count,).toBe(1 + LIFTED.length,);
        expect(answered.thirteen.reason,).toContain(`${PROGRAM_MANIFEST_PATH} keeps its binary`,);
        expect(answered.thirteen.reason,).toContain('holds a line for every library',);
        expect(answered.eleven.done,).toBe(true,);
        expect(answered.eleven.reason,).toContain(`${PROGRAM_MANIFEST_PATH} names every library a file of the program names`,);
      },
    },),

    it({
      name: 'round 13 does not read done when a program file names a lifted library\'s crate and the manifest holds no '
        + 'line for it, and the line names the library',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-owed-', },);
        /**
         Both lines of a tree in which the program uses one library and the manifest holds no line for it.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: programFileNaming({ library: NAMED_LIBRARY, },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} holds no line for monochromatic-${NAMED_LIBRARY}, which 1 file of the program names it`,
        );
        expect(answered.eleven.done,).toBe(false,);
        expect(answered.eleven.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} names no monochromatic-${NAMED_LIBRARY}, which 1 files of the program name`,
        );
      },
    },),

    //endregion A line for every library a file of the program names

    //region No line for a crate the libraries took

    it({
      name: 'round 13 does not read done when a lifted library\'s file names sysinfo, no program file names it, and the '
        + 'manifest holds sysinfo, and the line names the crate the library took',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-taken-', },);
        /**
         Both lines of a tree in which the library that left the crate is the only file that writes `sysinfo`, and the
         program's manifest still holds a line for it.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: `package/${NAMED_LIBRARY}/core-rust/src/lib.rs`,
              text: libraryFileNaming({ crate: 'sysinfo', },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} still names sysinfo, which ${NAMED_LIBRARY} took: no file the program crate holds `
            + 'names it',
        );
        /**
         Round 11's subject is a library's lift, so a crate no library is named by is no line of its own: it reads every
         library lifted here, and the two lines disagree about no line.
         */
        expect(answered.eleven.done,).toBe(true,);
        expect(answered.eleven.reason,).toContain(`every one of the ${String(LIFTED.length,)} libraries reads lifted`,);
      },
    },),

    it({
      name: 'round 13 reads done when a program file names serde_json and the manifest holds it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-kept-other-', },);
        /**
         Both lines of a tree in which a program file writes a crate that belongs to neither side of the split, which is
         no line either line reads.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: `//! A program module of the fixture tree.\n\npub fn json() -> serde_json::Value {\n    return serde_json::Value::Null;\n}\n`,
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.eleven.done,).toBe(true,);
      },
    },),

    it({
      name: 'round 13 does not read done when a line names a lifted library no file of the program names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-unused-', },);
        /**
         Both lines of a tree whose manifest holds a line for a library no file of the program writes, which is the
         fault the whole-command test plants as round 13's own.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_MANIFEST_PATH,
              text: programManifest({ lines: [dependencyLineOf({ library: NAMED_LIBRARY, },)], },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} still names monochromatic-${NAMED_LIBRARY}, which no file of the program names`,
        );
      },
    },),

    //endregion No line for a crate the libraries took

    //region The list of libraries the plan lifts

    ...UNREADABLE_LISTS.map(function caseOf(broken) {
      return it({
        name: `round 13 does not read done when the list of lifted libraries ${broken.said}, and prints its refusal`,
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          await using scratch = await scratchFolder({ name: 'split-line-list-', },);
          /**
           Both lines of a tree whose list of lifted libraries cannot be read, which is a state no line can be read from.
           */
          const answered = await readBothLines(await makeFixture({
            where: join(
              scratch.path,
              'tree',
            ),
            plant: broken.plant,
          },),);
          expect(answered.thirteen.done,).toBe(false,);
          expect(answered.thirteen.reason,).toContain(
            `no lift is known, so an empty dependency list proves nothing: ${broken.refused}`,
          );
          expect(answered.eleven.done,).toBe(false,);
          expect(answered.eleven.reason,).toContain(`no lift is known: ${broken.refused}`,);
        },
      },);
    },),

    it({
      name: 'round 13 does not read done when the list of lifted libraries names no library, because an empty list '
        + 'proves nothing',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-list-empty-', },);
        /**
         Both lines of a tree whose list names no lifted library, which leaves a manifest with no line for a library
         proving nothing.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: LIFTED_LIBRARIES_PATH,
              text: liftedLibrariesFile({ lifted: [], },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(`${LIFTED_LIBRARIES_PATH} names no lifted library`,);
        expect(answered.eleven.done,).toBe(false,);
        expect(answered.eleven.reason,).toContain(`no lift is known: ${LIFTED_LIBRARIES_PATH} names no lifted library`,);
      },
    },),

    //endregion The list of libraries the plan lifts
  ],
},);
