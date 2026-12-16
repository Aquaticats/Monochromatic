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
 The path of the file that names the shelf of every target folder, under the fixture's root.
 */
const GROUP_FILE_PATH = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The file that names the shelf of each target folder the fixture's rows name, and the libraries it lifts.

 The fifth fact reads a target folder's place from this file as round 7 does, so a fixture whose rows name a folder it
 holds no row for is a tree the reading refuses a path out of.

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
 One dependency line of the fixture's manifest for a crate no lift is of, which a case adds when that line is the thing it
 plants.

 @param crate - the crate the line names, as a manifest spells it

 @returns the line's own text, with a line ending after it

 @example
 ```ts
 const line = dependencyLineOfACrate({ crate: 'bytes' });
 ```
 */
function dependencyLineOfACrate({ crate, }: {
  readonly crate: string;
},): string {
  return `${crate} = { workspace = true }\n`;
}

/**
 The lines the fixture's dependency table holds until a case adds one.
 */
const FIXTURE_DEPENDENCIES: readonly string[] = [
  'serde_json = { workspace = true }',
  'sysinfo = { workspace = true }',
];

/**
 The manifest's sections above its dependency tables, which every fixture holds.
 */
const MANIFEST_BEFORE_DEPENDENCIES = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"

[[test]]
name = "a_test_target"
path = "src/a_test_target_tests.rs"
`;

/**
 The binstall metadata step 11 keeps, which is a table of the manifest and no word a comment could stand in for.
 */
const MANIFEST_BINSTALL = `[package.metadata.binstall]
pkg-url = "{ repo }/releases/download/v{ version }/{ name }-{ target }-v{ version }.tar.gz"
`;

/**
 The manifest's sections below its dependency tables, which step 11 keeps: the binstall metadata and the release profile.
 */
const MANIFEST_AFTER_DEPENDENCIES = `
${MANIFEST_BINSTALL}
[profile.release]
opt-level = 3
`;

/**
 The program's manifest with the dependency tables a case writes, and the sections step 11 keeps around them.

 @param dependencyTables - the manifest's dependency tables, their own line endings at the end of each

 @returns the file's whole text

 @example
 ```ts
 const text = manifestWith({ dependencyTables: '[dependencies]\nsysinfo = "0.30"\n' });
 ```
 */
function manifestWith({ dependencyTables, }: {
  readonly dependencyTables: string;
},): string {
  return `${MANIFEST_BEFORE_DEPENDENCIES}\n${dependencyTables}${MANIFEST_AFTER_DEPENDENCIES}`;
}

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
  return manifestWith({ dependencyTables: `[dependencies]\n${[
    ...FIXTURE_DEPENDENCIES,
    ...lines.map(function trimmed(line) {
      return line.trimEnd();
    },),
  ].join('\n',)}\n` },);
}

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
 The files the fixture tree holds when every library the plan lifts stands as a package of its own.

 A case plants its fault on top of this list: it writes another text to a file of it.

 @param manifest - the program's manifest the case writes, and the fixture's own when the case names none

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles({});
 ```
 */
function fixtureFiles({ manifest, }: {
  readonly manifest?: string;
},): readonly FixtureFile[] {
  return [
    {
      path: PLACEMENT_DATA_PATH,
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: PROGRAM_MANIFEST_PATH,
      text: manifest ?? programManifest({ lines: [], },),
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
          path: `package/${library}/core-rust/src/${LIBRARY_TARGET_FOLDERS[library] ?? ''}/${
            LIBRARY_MODULES[library] ?? ''
          }.rs`,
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

 @param manifest - the program's manifest the case writes, and the fixture's own when the case names none

 @param plant - the fault to plant after the tree is written

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, plant });
 ```
 */
async function makeFixture({
  where,
  manifest,
  plant,
}: {
  readonly where: string;
  readonly manifest?: string;
  readonly plant?: (root: string,) => Promise<void>;
},): Promise<string> {
  await Promise.all(fixtureFiles(manifest === undefined ? {} : { manifest, },).map(async function written(file) {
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
 One file's text with one crate written in a comment alone, which is no use of that crate.

 A comment names nothing: the reader of a manifest ignores one for that reason, and the readers of a Rust file that ask
 which crate it writes read the file's code with its comments and its literals blanked.

 @param file - the file's own text, which the comment is written after

 @param written - the crate path the comment spells, as a file writes it, `sysinfo::` or a library's own path

 @returns the file's whole text

 @example
 ```ts
 const text = fileNamingInAComment({ file: PROGRAM_FILE, written: 'sysinfo::' });
 ```
 */
function fileNamingInAComment({ file, written, }: {
  readonly file: string;
  readonly written: string;
},): string {
  return `${file}
// The reader of this module used to ask ${written}System for the memory of the machine, and it is gone now.
`;
}

/**
 One file's text with a module's path written in its code, whose name ends a crate's name, which is no use of that crate.

 The reader's search is no substring match on a word: `path_bytes::` holds the letters of `bytes::`, and a file that writes
 only the module's path uses no crate called `bytes`.

 @param file - the file's own text, which the module's path is written after

 @param written - the module's path as the file writes it, `path_bytes::` or `path_monochromatic_<job>::`

 @returns the file's whole text

 @example
 ```ts
 const text = fileNamingAModuleLikeACrate({ file: PROGRAM_FILE, written: 'path_bytes::' });
 ```
 */
function fileNamingAModuleLikeACrate({ file, written, }: {
  readonly file: string;
  readonly written: string;
},): string {
  return `${file}
pub fn nearby() -> u8 {
    return ${written}HELD;
}
`;
}

/**
 One shape a manifest writes a dependency line in, with the tables that write it.

 A shape is the whole dependency area of the manifest, so a case reads exactly the tables it names.
 */
type DependencyShape = {
  /**
   How a case names the shape.
   */
  readonly said: string;
  /**
   The manifest's dependency tables, their own line ending at the end of each.
   */
  readonly tables: string;
};

/**
 The shapes in which a crate a lifted library took still stands in the program's manifest, which round 13 must read not
 done and name the crate for.

 Each shape holds `serde_json`, which neither side of the split names, so the only line of the crate a case reads is the one
 the shape writes.
 */
const TAKEN_SHAPES: readonly DependencyShape[] = [
  {
    said: 'a table of its own, `[dependencies.sysinfo]`',
    tables: '[dependencies]\nserde_json = "1"\n\n[dependencies.sysinfo]\nversion = "0.30"\nfeatures = ["system"]\n',
  },
  {
    said: 'a table of its own under `[dev-dependencies]`, `[dev-dependencies.sysinfo]`',
    tables: '[dependencies]\nserde_json = "1"\n\n[dev-dependencies.sysinfo]\nversion = "0.30"\n',
  },
  {
    said: 'a table of its own under `[build-dependencies]`, `[build-dependencies.sysinfo]`',
    tables: '[dependencies]\nserde_json = "1"\n\n[build-dependencies.sysinfo]\nversion = "0.30"\n',
  },
  {
    said: "a table of its own under a target, `[target.'cfg(unix)'.dependencies.sysinfo]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dependencies.sysinfo]\nversion = \"0.30\"\n",
  },
  {
    said: 'a dotted key, `sysinfo.workspace = true`',
    tables: '[dependencies]\nserde_json = "1"\nsysinfo.workspace = true\n',
  },
  {
    said: 'a dotted key with another field, `sysinfo.version = "0.30"`',
    tables: '[dependencies]\nserde_json = "1"\nsysinfo.version = "0.30"\n',
  },
  {
    said: 'a quoted key, `"sysinfo" = "0.30"`',
    tables: '[dependencies]\nserde_json = "1"\n"sysinfo" = "0.30"\n',
  },
  {
    said: "a bare key under a target's `[target.'cfg(unix)'.dev-dependencies]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dev-dependencies]\nsysinfo = \"0.30\"\n",
  },
  {
    said: "a bare key under a target's `[target.'cfg(unix)'.build-dependencies]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.build-dependencies]\nsysinfo = \"0.30\"\n",
  },
  {
    said: "a table of its own under a target's `[target.'cfg(unix)'.dev-dependencies]`, "
      + "`[target.'cfg(unix)'.dev-dependencies.sysinfo]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dev-dependencies.sysinfo]\nversion = \"0.30\"\n",
  },
  {
    said: "a table of its own under a target's `[target.'cfg(unix)'.build-dependencies]`, "
      + "`[target.'cfg(unix)'.build-dependencies.sysinfo]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.build-dependencies.sysinfo]\nversion = \"0.30\"\n",
  },
  {
    said: "a dotted key under a target's `[target.'cfg(unix)'.dev-dependencies]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.dev-dependencies]\nsysinfo.workspace = true\n",
  },
  {
    said: "a quoted key under a target's `[target.'cfg(unix)'.build-dependencies]`",
    tables: "[dependencies]\nserde_json = \"1\"\n\n[target.'cfg(unix)'.build-dependencies]\n\"sysinfo\" = \"0.30\"\n",
  },
];

/**
 The shapes in which a lifted library's own line stands in the program's manifest, which both lines must read as the line
 it is.

 @param library - the library whose line the shape writes

 @returns one shape per way the line is written, each holding `serde_json` beside it
 */
function libraryShapesOf({ library, }: {
  readonly library: string;
},): readonly DependencyShape[] {
  return [
    {
      said: 'a table of its own',
      tables: `[dependencies]\nserde_json = "1"\n\n[dependencies.monochromatic-${library}]\npath = "../../${library}/core-rust"\nversion = "=0.0.0"\n`,
    },
    {
      said: 'a dotted key',
      tables: `[dependencies]\nserde_json = "1"\nmonochromatic-${library}.path = "../../${library}/core-rust"\n`,
    },
    {
      said: 'a quoted key',
      tables: `[dependencies]\nserde_json = "1"\n"monochromatic-${library}" = { path = "../../${library}/core-rust", version = "=0.0.0" }\n`,
    },
  ];
}

/**
 Plant one lifted library's own file so that it writes a crate's path, which is what makes that library the crate's taker.

 @param library - the library whose package holds the file

 @param crate - the crate whose path the file writes

 @returns the planter, which the fixture maker calls with the tree's root

 @example
 ```ts
 await makeFixture({ where, plant: libraryFileNamingCrate({ library: 'disposable-test-folders', crate: 'sysinfo' }) });
 ```
 */
function libraryFileNamingCrate({
  library,
  crate,
}: {
  readonly library: string;
  readonly crate: string;
},): (root: string,) => Promise<void> {
  return async function plant(root) {
    await writeFixtureFile({
      root,
      path: `package/${library}/core-rust/src/lib.rs`,
      text: libraryFileNaming({ crate, },),
    },);
  };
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
  name: 'round 13 over the program\'s manifest, and round 11 beside it',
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

    //region A comment names nothing

    it({
      name: 'round 13 does not read done when a program file names the crate a lifted library took only in a comment, '
        + 'and the line names the crate the library took',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-comment-kept-', },);
        /**
         Both lines of a tree whose only mention of `sysinfo` on the program's side stands in a comment, while the
         library that left the crate writes `sysinfo::` in its code and the manifest holds the line.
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
              text: fileNamingInAComment({
                file: PROGRAM_FILE,
                written: 'sysinfo::',
              },),
            },);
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
      },
    },),

    it({
      name: 'round 13 reads done when a program file\'s comment alone names a lifted library\'s crate and the manifest '
        + 'holds no line for it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-comment-owed-', },);
        /**
         Both lines of a tree whose only mention of the library's crate stands in a comment of the program's file, which
         is no use of the crate and so no line for the manifest to hold.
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
              text: fileNamingInAComment({
                file: PROGRAM_FILE,
                written: cratePathOfLibrary({ library: NAMED_LIBRARY, },),
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).toContain('holds a line for every library one of the',);
        expect(answered.thirteen.reason,).not.toContain(`holds no line for monochromatic-${NAMED_LIBRARY}`,);
      },
    },),

    it({
      name: 'round 13 reads done when a lifted library\'s file names a crate only in a comment, and no line is named as '
        + 'one the library took',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-comment-taker-', },);
        /**
         Both lines of a tree whose only mention of `sysinfo` on the library's side stands in a comment of the library's
         own file, while no file of the program names the crate and the manifest holds the line.

         This is the control of the mirror the first two controls leave open: the search that decides which crates a
         lifted library took reads the file's code too, so a comment of a library's file names no crate the library took.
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
              text: fileNamingInAComment({
                file: LIBRARY_FILE,
                written: 'sysinfo::',
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).toContain('holds a line for every library one of the',);
        expect(answered.thirteen.reason,).not.toContain('sysinfo',);
      },
    },),

    it({
      name: 'round 13 does not read done when a program file names a lifted library\'s crate only in a comment, and the '
        + 'line names the library as one no file of the program names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-comment-library-line-', },);
        /**
         Both lines of a tree whose manifest holds the library's own line while the only mention of its crate stands in a
         comment of the program's file.

         This is the control of the first branch of the search that reads a manifest line for a library a file of the
         program names: a comment names no crate, so the line is one no file of the program names.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: programManifest({ lines: [dependencyLineOf({ library: NAMED_LIBRARY, },)], },),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: fileNamingInAComment({
                file: PROGRAM_FILE,
                written: cratePathOfLibrary({ library: NAMED_LIBRARY, },),
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} still names monochromatic-${NAMED_LIBRARY}, which no file of the program names`,
        );
      },
    },),

    //endregion A comment names nothing

    //region A crate's name begins a word

    it({
      name: 'round 13 does not read done when a program file\'s code names path_bytes only and the manifest holds the '
        + 'bytes line a lifted library took, and the line names the crate the library took',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-boundary-bytes-line-', },);
        /**
         Both lines of a tree whose program file writes only a module called `path_bytes`, while the library that left the
         crate writes `bytes::` in its code and the manifest holds the `bytes` line.

         A file that writes `path_bytes::` uses no crate called `bytes`, so the line is one the program crate no longer
         names and the reading names it as one to lose.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: programManifest({ lines: [dependencyLineOfACrate({ crate: 'bytes', },),], },),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: fileNamingAModuleLikeACrate({
                file: PROGRAM_FILE,
                written: 'path_bytes::',
              },),
            },);
            await writeFixtureFile({
              root,
              path: `package/${TAKING_LIBRARY}/core-rust/src/lib.rs`,
              text: libraryFileNaming({ crate: 'bytes', },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} still names bytes, which ${TAKING_LIBRARY} took: no file the program crate holds `
            + 'names it',
        );
      },
    },),

    it({
      name: 'round 13 reads done when a lifted library\'s file\'s code names path_bytes only and the manifest holds the '
        + 'bytes line, and no line is named as one the library took',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-boundary-bytes-taker-', },);
        /**
         Both lines of a tree whose lifted library writes only a module called `path_bytes` and whose manifest holds the
         `bytes` line, which no file of the program names.

         This is the mirror of the case above on the search that decides which crates a library took: a library that writes
         `path_bytes::` has taken no crate called `bytes`, so the line is no line of this reading.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: programManifest({ lines: [dependencyLineOfACrate({ crate: 'bytes', },),], },),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: `package/${TAKING_LIBRARY}/core-rust/src/lib.rs`,
              text: fileNamingAModuleLikeACrate({
                file: LIBRARY_FILE,
                written: 'path_bytes::',
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).not.toContain('bytes',);
      },
    },),

    it({
      name: 'round 13 reads done when a program file\'s code names a module called path_monochromatic_<job> and nothing '
        + 'else of the library\'s crate, and the manifest holds no line for it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-boundary-owed-', },);
        /**
         Both lines of a tree whose program file writes only a module called `path_monochromatic_<job>`, which names no
         library's crate, so the manifest owes no line for it.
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
              text: fileNamingAModuleLikeACrate({
                file: PROGRAM_FILE,
                written: `path_${cratePathOfLibrary({ library: NAMED_LIBRARY, },)}`,
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).not.toContain(`holds no line for monochromatic-${NAMED_LIBRARY}`,);
      },
    },),

    it({
      name: 'round 13 does not read done when a program file\'s code names a module called path_monochromatic_<job> and '
        + 'nothing else of the library\'s crate, and the line names the library as one no file of the program names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-boundary-library-line-', },);
        /**
         Both lines of a tree whose manifest holds the library's own line while the program file writes only a module
         called `path_monochromatic_<job>`.

         This is the mirror of the case above on the search that reads a manifest line for a library a file of the program
         names: that module is no use of the library's crate, so the line is one no file of the program names.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: programManifest({ lines: [dependencyLineOf({ library: NAMED_LIBRARY, },)], },),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_FILE_PATH,
              text: fileNamingAModuleLikeACrate({
                file: PROGRAM_FILE,
                written: `path_${cratePathOfLibrary({ library: NAMED_LIBRARY, },)}`,
              },),
            },);
          },
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason,).toContain(
          `${PROGRAM_MANIFEST_PATH} still names monochromatic-${NAMED_LIBRARY}, which no file of the program names`,
        );
      },
    },),

    //endregion A crate's name begins a word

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

    //region The shapes a dependency line is written in

    ...TAKEN_SHAPES.map(function caseOf(shape) {
      return it({
        name: `round 13 does not read done when a crate a lifted library took stands as ${shape.said}, and the line names `
          + 'the crate',
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          await using scratch = await scratchFolder({ name: 'split-shape-taken-', },);
          /**
           Both lines of a tree whose manifest writes the crate in that shape while only a library's file names it.
           */
          const answered = await readBothLines(await makeFixture({
            where: join(
              scratch.path,
              'tree',
            ),
            manifest: manifestWith({ dependencyTables: shape.tables, },),
            plant: libraryFileNamingCrate({
              library: NAMED_LIBRARY,
              crate: 'sysinfo',
            },),
          },),);
          expect(answered.thirteen.done,).toBe(false,);
          expect(answered.thirteen.reason,).toContain('still names sysinfo',);
          expect(answered.eleven.done,).toBe(true,);
        },
      },);
    },),

    ...libraryShapesOf({ library: NAMED_LIBRARY, },).map(function caseOf(shape) {
      return it({
        name: `round 13 reads done when a program file names a lifted library's crate and the manifest holds its line as ${
          shape.said
        }`,
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          await using scratch = await scratchFolder({ name: 'split-shape-kept-', },);
          /**
           Both lines of a tree whose manifest writes the library's line in that shape while a program file names its
           crate.
           */
          const answered = await readBothLines(await makeFixture({
            where: join(
              scratch.path,
              'tree',
            ),
            manifest: manifestWith({ dependencyTables: shape.tables, },),
            plant: async function plant(root) {
              await writeFixtureFile({
                root,
                path: PROGRAM_FILE_PATH,
                text: programFileNaming({ library: NAMED_LIBRARY, },),
              },);
            },
          },),);
          expect(answered.thirteen.done,).toBe(true,);
          expect(answered.eleven.done,).toBe(true,);
        },
      },);
    },),

    it({
      name: 'round 13 reads done when a commented-out table header and a header after a `#` are the only places the '
        + 'crate stands',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-shape-commented-', },);
        /**
         Both lines of a tree whose manifest spells the crate in a commented line and in a trailing comment, and nowhere
         else.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: manifestWith({
            dependencyTables: '[dependencies]\nserde_json = "1" # [dependencies.sysinfo]\n# [dependencies.sysinfo]\n',
          },),
          plant: libraryFileNamingCrate({
            library: NAMED_LIBRARY,
            crate: 'sysinfo',
          },),
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).not.toContain('sysinfo',);
        expect(answered.eleven.done,).toBe(true,);
      },
    },),

    it({
      name: 'round 13 reads not done once when the crate stands in a deeper table, `[dependencies.sysinfo.features]`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-shape-deeper-', },);
        /**
         Both lines of a tree whose manifest writes the crate as a table of its own and again as a table below it.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: manifestWith({
            dependencyTables: '[dependencies]\nserde_json = "1"\n\n[dependencies.sysinfo]\nversion = "0.30"\n\n'
              + '[dependencies.sysinfo.features]\ndefault = []\n',
          },),
          plant: libraryFileNamingCrate({
            library: NAMED_LIBRARY,
            crate: 'sysinfo',
          },),
        },),);
        expect(answered.thirteen.done,).toBe(false,);
        expect(answered.thirteen.reason.split('sysinfo',),).toHaveLength(2,);
        expect(answered.eleven.done,).toBe(true,);
      },
    },),

    it({
      name: 'round 13 reads done when the crate stands only in a `[workspace.dependencies]` table and in a '
        + '`[package.metadata]` table',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-shape-elsewhere-', },);
        /**
         Both lines of a tree whose manifest names the crate only in tables that are no dependency of the program.
         */
        const answered = await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          manifest: manifestWith({
            dependencyTables: '[dependencies]\nserde_json = "1"\n\n[workspace.dependencies.sysinfo]\nversion = "0.30"\n\n'
              + '[package.metadata.a_reader.dependencies.sysinfo]\nversion = "0.30"\n',
          },),
          plant: libraryFileNamingCrate({
            library: NAMED_LIBRARY,
            crate: 'sysinfo',
          },),
        },),);
        expect(answered.thirteen.done,).toBe(true,);
        expect(answered.thirteen.reason,).not.toContain('sysinfo',);
        expect(answered.eleven.done,).toBe(true,);
      },
    },),

    //endregion The shapes a dependency line is written in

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

    //region The binstall metadata step 11 keeps

    it({
      name: 'round 13 does not read done when the program\'s manifest lost the binstall metadata step 11 keeps',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-binstall-gone-', },);
        /**
         The line of a tree whose manifest holds every section but the binstall metadata.
         */
        const answered = (await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          plant: async function plant(root) {
            await writeFixtureFile({
              root,
              path: PROGRAM_MANIFEST_PATH,
              text: `${MANIFEST_BEFORE_DEPENDENCIES}\n[dependencies]\n${FIXTURE_DEPENDENCIES.join('\n',)}\n`
                + `\n[profile.release]\nopt-level = 3\n`,
            },);
          },
        },),)).thirteen;
        expect(answered.done,).toBe(false,);
        expect(answered.reason,).toContain(`${PROGRAM_MANIFEST_PATH} no longer holds [package.metadata.binstall]`,);
        expect(answered.reason,).toContain('it does not read that the test target it finds is the one the built program',);
      },
    },),

    it({
      name: 'round 13 reads done when the manifest names every section step 11 keeps, and says what it did not read',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-line-binstall-stands-', },);
        /**
         The line of the fixture's own tree, whose manifest holds each section and each dependency line its files owe.
         */
        const answered = (await readBothLines(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
        },),)).thirteen;
        expect(answered.done,).toBe(true,);
        expect(answered.reason,).toContain('the binstall metadata');
        expect(answered.reason.trim().endsWith(
          'it does not read that the test target it finds is the one the built program\'s tests run in, nor what the '
            + 'sections it finds hold',
        ),).toBe(true,);
      },
    },),

    //endregion The binstall metadata step 11 keeps
  ],
},);
