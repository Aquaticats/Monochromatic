/**
 The planted control of a library the plan's data gives no file: it does not read lifted, and the line says why.

 A manifest and a Rust source of its own are what a lift leaves in `package/<job>/core-rust`, and a tree can hold both for a
 library no row of the plan's data names. No file of such a library ever stands in the program crate, so the count of files
 still standing is empty however the lift is, and only a reading of the plan's own rows can refuse it. This file holds the
 tree that state makes, and the sentence the line prints for it, apart from
 `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`, whose fixture gives every library the rows its lift
 moved.

 Each case builds a fixture tree of its own (`AGENTS.md` rule `THR`) under the place every agent run keeps its scratch, and
 asks round 11 of the split command what it reads there.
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

import { roundEleven, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { PLACEMENT_DATA, } from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';
import {
  liftedLibraryReadingsOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
import { oneLibrarySentenceOf, } from './the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts';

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
 The library whose package and source the plan's data names no file for.
 */
const LIBRARY = 'a-library-the-plan-gives-no-file';

/**
 The module the plan's data places a file of the program at, which keeps the fixture's source folder from being empty.
 */
const PROGRAM_MODULE = 'a_program_module';

/**
 The folder the plan's data sends that module to, which is the folder its row names.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The module the plan's data names for the library once a case adds a row for it.
 */
const LIBRARY_MODULE = 'a_library_module';

/**
 The folder the row a case adds sends the library's module to.
 */
const LIBRARY_TARGET_FOLDER = 'reading_a_library';

/**
 The path a fixture's program file stands at, under the fixture's root.
 */
const PROGRAM_FILE_PATH = `package/git-policy/cli/src/${PROGRAM_FOLDER}/${PROGRAM_MODULE}.rs`;

/**
 The path of the list of lifted libraries, under the fixture's root.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The path of the file that names the shelf of every target folder, under the fixture's root.
 */
const GROUP_FILE_PATH = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The file that names the shelf of the one target folder the fixture's data names when it gives the library a row.

 A fixture whose data names no row for the library has no folder to name, and the fifth fact asks nothing of it.

 @param named - whether the plan's data gives the library a row of its own

 @returns the file's whole text

 @example
 ```ts
 const text = groupFileOf({ named: false });
 ```
 */
function groupFileOf({ named, }: {
  readonly named: boolean;
},): string {
  return `${JSON.stringify(
    {
      target_folders: named
        ? {
          [`${LIBRARY}/${LIBRARY_TARGET_FOLDER}`]: {
            crate: LIBRARY,
            folder: LIBRARY_TARGET_FOLDER,
            stands_under: LIBRARY.split('-',)
              .join('_',),
            why: 'The fixture puts the folder of a lifted crate under no shelf above it.',
            what_it_holds: 'The fixture\'s one file of that folder.',
          },
        }
        : {},
      libraries: {
        [LIBRARY]: {
          spelled_as: LIBRARY.split('-',)
            .join('_',),
          stands: 'lifted',
          holds_target_folders: true,
          why: 'The fixture lifts this library.',
        },
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The text of a fixture's program file, which names no library's crate.
 */
const PROGRAM_FILE = `//! A program module of the fixture tree.

pub const ONE: u8 = 1;
`;

/**
 The program's manifest as the fixture holds it: the sections step 11 keeps, and a dependency table that names no library.
 */
const PROGRAM_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[dependencies]
serde = "1"

[profile.release]
opt-level = 3
`;

/**
 The manifest the library's package publishes itself with, which declares the package a lift leaves behind.
 */
const LIBRARY_MANIFEST = `[package]
name = "a-library-the-plan-gives-no-file"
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
 The one Rust source the library's package holds, which is the source of its own a lift brings with it.
 */
const LIBRARY_SOURCE = `//! A library the plan lifted out of the program crate.

pub const HELD: u8 = 1;
`;

/**
 The plan's placement data as the fixture holds it.

 @param named - whether the data gives the library a row of its own

 @returns the file's whole text

 @example
 ```ts
 const text = placementsFileOf({ named: false });
 ```
 */
function placementsFileOf({ named, }: {
  readonly named: boolean;
},): string {
  return `${JSON.stringify(
    {
      after_the_reformat: {
        placements: {
          [PROGRAM_MODULE]: [
            'cli',
            PROGRAM_FOLDER,
            PROGRAM_MODULE,
          ],
          ...(named
            ? {
              [LIBRARY_MODULE]: [
                LIBRARY,
                LIBRARY_TARGET_FOLDER,
                LIBRARY_MODULE,
              ],
            }
            : {}),
        },
        folder_placement: {},
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The list of lifted libraries as the fixture holds it.

 @returns the file's whole text

 @example
 ```ts
 const text = liftedLibrariesFile();
 ```
 */
function liftedLibrariesFile(): string {
  return `${JSON.stringify(
    {
      'lifted, in the order of the lifts': [LIBRARY,],
      'folded into the program': [],
      decided: 'the fixture\'s own decision',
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
 The files the fixture tree holds: a program module the plan's data places, a program's manifest, the list of lifted
 libraries, and the library's own manifest and source.

 @param named - whether the plan's data gives the library a row of its own

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles({ named: false });
 ```
 */
function fixtureFiles({ named, }: {
  readonly named: boolean;
},): readonly FixtureFile[] {
  return [
    {
      path: PLACEMENT_DATA,
      text: placementsFileOf({ named, },),
    },
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: PROGRAM_MANIFEST,
    },
    {
      path: LIFTED_LIBRARIES_PATH,
      text: liftedLibrariesFile(),
    },
    {
      path: GROUP_FILE_PATH,
      text: groupFileOf({ named, },),
    },
    {
      path: PROGRAM_FILE_PATH,
      text: PROGRAM_FILE,
    },
    {
      path: `package/${LIBRARY}/core-rust/Cargo.toml`,
      text: LIBRARY_MANIFEST,
    },
    {
      path: `package/${LIBRARY}/core-rust/README.md`,
      text: LIBRARY_README,
    },
    {
      path: `package/${LIBRARY}/core-rust/mise.toml`,
      text: LIBRARY_MISE,
    },
    {
      path: `package/${LIBRARY}/core-rust/src/lib.rs`,
      text: LIBRARY_SOURCE,
    },
    ...(named
      ? [{
        path: `package/${LIBRARY}/core-rust/src/${LIBRARY_TARGET_FOLDER}/${LIBRARY_MODULE}.rs`,
        text: LIBRARY_SOURCE,
      }]
      : []),
  ];
}

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-lift-no-row-' });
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
 Make the fixture tree.

 @param where - the folder this tree is written under

 @param named - whether the plan's data gives the library a row of its own

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, named: false });
 ```
 */
async function makeFixture({
  where,
  named,
}: {
  readonly where: string;
  readonly named: boolean;
},): Promise<string> {
  await Promise.all(fixtureFiles({ named, },)
    .map(async function written(file) {
      await writeFixtureFile({
        root: where,
        path: file.path,
        text: file.text,
      },);
    },),);
  return where;
}

/**
 The sentence the line prints for a library the plan's data names no row for: it names the plan's data, and says the plan
 gives the library no file.
 */
const NO_ROW_SENTENCE = `no row of ${PLACEMENT_DATA} names it, so the plan gives it no file`;

await describe({
  name: 'the planted control of a library the plan\'s data gives no file',
  children: [
    //region A library the plan's data gives no file

    it({
      name: 'a library the plan\'s data gives no file does not read lifted, and the line names the plan\'s data',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-no-row-', },);
        /**
         The fixture's root, whose plan's data names only the program's module.
         */
        const root = await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          named: false,
        },);
        /**
         The program crate's sources, read once for the reading.
         */
        const sources = await readCrateSources({ root, },);
        /**
         The library's reading, which the plan's data gives no file to.
         */
        const readings = await liftedLibraryReadingsOf({
          root,
          sources,
          libraries: [LIBRARY,],
        },);
        expect(readings,).toHaveLength(1,);
        const [reading,] = readings;
        expect(reading,).toBeDefined();
        if (reading === undefined)
          throw new Error(`no reading of ${LIBRARY} was taken`,);
        expect(reading.manifestStands,).toBe(true,);
        expect(reading.packageSources,).toBe(1,);
        expect(reading.stillStanding,).toHaveLength(0,);
        expect(reading.namedPlaces,).toBe(0,);
        expect(reading.lifted,).toBe(false,);
        expect(reading.why,).toHaveLength(1,);
        expect(reading.why,).toContain(NO_ROW_SENTENCE,);
        expect(oneLibrarySentenceOf({ reading, },),).toContain(`does not read lifted: ${NO_ROW_SENTENCE}`,);
        /**
         What round 11 prints for the same tree.
         */
        const eleven = await roundEleven({
          root,
          sources,
        },);
        expect(eleven.done,).toBe(false,);
        expect(eleven.reason,).toContain(`${LIBRARY} (${NO_ROW_SENTENCE})`,);
        expect(eleven.reason,).not.toContain(`${LIBRARY} reads lifted`,);
      },
    },),

    it({
      name: 'the same tree reads lifted once a row of the plan\'s data names the library',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-lift-row-named-', },);
        /**
         The fixture's root, whose plan's data gives the library one row.
         */
        const root = await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          named: true,
        },);
        /**
         The program crate's sources, read once for the reading.
         */
        const sources = await readCrateSources({ root, },);
        /**
         The library's reading, whose one row is a move no file of the tree stands at either end of.
         */
        const [reading,] = await liftedLibraryReadingsOf({
          root,
          sources,
          libraries: [LIBRARY,],
        },);
        expect(reading,).toBeDefined();
        if (reading === undefined)
          throw new Error(`no reading of ${LIBRARY} was taken`,);
        expect(reading.namedPlaces,).toBe(1,);
        expect(reading.stillStanding,).toHaveLength(0,);
        expect(reading.pathsNoFileStandsAt,).toHaveLength(0,);
        expect(reading.lifted,).toBe(true,);
        expect(reading.why,).toHaveLength(0,);
        /**
         What round 11 prints for the same tree.
         */
        const eleven = await roundEleven({
          root,
          sources,
        },);
        expect(eleven.done,).toBe(true,);
        expect(eleven.reason,).toContain(`${LIBRARY}: places 1, standing 0`,);
      },
    },),

    //endregion A library the plan's data gives no file
  ],
},);
