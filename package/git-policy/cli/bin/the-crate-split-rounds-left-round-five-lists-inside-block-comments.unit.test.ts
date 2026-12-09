/**
 The planted controls of the lists round 5 reads inside a block comment: what the reading makes of a list a block comment
 opens, of the `*` margin of a block comment's continuing lines, and of a block comment that holds another.

 Round 5's line says whether a library file of the crate uses a program file, and a list a comment opens is read inside that
 comment and no further, so a list the comment does not close must take nothing from the code after it. The reading held
 that rule for a line comment only, and a block comment's own close and `*` margin were read as the code's braces and globs.
 Each case reads a fixture tree of this test's own rather than this checkout, whose own count changes every day
 (`AGENTS.md` rule `THR`).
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
 The library the fixture lifts, which is the crate a library file is placed in.
 */
const LIBRARY = 'first-library';

/**
 The program crate of the fixture, which no library file may use.
 */
const PROGRAM = 'cli';

/**
 The one target folder the fixture names for the program, so its rows read as the plan's do.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The one target folder the fixture names for the library, so its rows read as the plan's do.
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
 The program's module, whose two names every case's comment quotes or whose module a glob names.
 */
const PROGRAM_MODULE = 'one_module';

/**
 The fixture's program module: a file the plan places in the program crate, whose two names a list may name.
 */
const PROGRAM_SOURCE = {
  under: `${PROGRAM_MODULE}.rs`,
  row: [
    PROGRAM,
    PROGRAM_FOLDER,
    PROGRAM_MODULE,
  ] as const,
  text: '//! A module the plan places in the program crate.\n\n/// A name a library file must not reach.\npub const ONE: u8 = 1;\n\n/// A second name, so a list holds two entries.\npub const TWO: u8 = 2;\n',
};

/**
 One library file of the fixture, with the text the case reads.

 @param text - the file's whole text

 @returns the fixture source, placed in the library

 @example
 ```ts
 const source = aLibraryFile({ text: 'use crate::one_module::ONE;' });
 ```
 */
function aLibraryFile({ text, }: {
  readonly text: string;
},) {
  return {
    under: 'reading_library.rs',
    row: [
      LIBRARY,
      LIBRARY_FOLDER,
      'reading_library',
    ] as const,
    text,
  };
}

/**
 A folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'round-five-comment-shapes-' });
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
 Make the fixture tree one case reads: the plan's data, the decision about the lifted library, and the two sources.

 @param where - the folder this tree is written under

 @param libraryText - the library file's whole text

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, libraryText: 'use crate::one_module::ONE;' });
 ```
 */
async function makeFixture({
  where,
  libraryText,
}: {
  readonly where: string;
  readonly libraryText: string;
},): Promise<string> {
  /**
   The library file the case reads.
   */
  const library = aLibraryFile({ text: libraryText, },);
  await Promise.all([
    writeFixtureFile({
      root: where,
      path: PLACEMENT_DATA_PATH,
      text: `${JSON.stringify(
        {
          after_the_reformat: {
            placements: {
              [PROGRAM_MODULE]: PROGRAM_SOURCE.row,
              [library.row[2]]: library.row,
            },
            folder_placement: {},
          },
        },
        undefined,
        2,
      )}\n`,
    },),
    writeFixtureFile({
      root: where,
      path: LIFTED_LIBRARIES_PATH,
      text: `${JSON.stringify(
        {
          'lifted, in the order of the lifts': [LIBRARY,],
          'folded into the program': [],
          decided: 'the fixture\'s own decision',
        },
        undefined,
        2,
      )}\n`,
    },),
    writeFixtureFile({
      root: where,
      path: `${SOURCE_FOLDER}/${PROGRAM_SOURCE.under}`,
      text: PROGRAM_SOURCE.text,
    },),
    writeFixtureFile({
      root: where,
      path: `${SOURCE_FOLDER}/${library.under}`,
      text: library.text,
    },),
  ],);
  return where;
}

/**
 Read round 5 of one fixture tree, in a scratch folder this case owns.

 @param name - what the case reads, in the scratch folder's own name

 @param libraryText - the library file's whole text

 @returns the round's reading

 @example
 ```ts
 const reading = await readRoundFive({ name: 'round-five-comment-shapes-', libraryText });
 ```
 */
async function readRoundFive({
  name,
  libraryText,
}: {
  readonly name: string;
  readonly libraryText: string;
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
    libraryText,
  },);
  return await roundFive({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

await describe({
  name: 'the planted controls of round 5\'s reading of a list inside a block comment',
  concurrency: 1,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region A list a comment opens is read inside that comment

    it({
      name: 'round 5 reads a list a block comment opens as that comment\'s own, and the real use after it as itself',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose block comment opens a list it never closes, with a real use after the comment.
         */
        const reading = await readRoundFive({
          name: 'round-five-comment-shapes-block-unclosed-',
          libraryText: '//! A file of the library whose block comment opens a list it never closes.\n'
            + '\n'
            + '/* What:     `use crate::one_module::{ONE,` is a list the comment never closes. */\n'
            + 'use crate::one_module::TWO;\n',
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('of which 1 are entries of a brace list',);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('crate::one_module::TWO',);
      },
    },),

    it({
      name: 'round 5 reads a whole use list a block comment writes over several lines, with a `*` margin, as its entries',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose block comment holds a whole use list over several lines, each with a `*` margin.
         */
        const reading = await readRoundFive({
          name: 'round-five-comment-shapes-block-margin-',
          libraryText: '//! A file of the library whose block comment holds a use list.\n'
            + '\n'
            + '/*\n'
            + ' * use crate::one_module::{\n'
            + ' *     ONE,\n'
            + ' *     TWO,\n'
            + ' * };\n'
            + ' */\n',
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'round 5 reads a block comment inside a list as ending at its own close, so a comment that holds another writes no entry',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a list of code, one entry of which carries a block comment
         that holds another.
         */
        const reading = await readRoundFive({
          name: 'round-five-comment-shapes-block-holds-another-',
          libraryText: '//! A file of the library whose list carries a comment that holds another.\n'
            + '\n'
            + 'use crate::one_module::{ONE, /* a note /* an inner note */ still the note */ TWO};\n',
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 paths in library files (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('of which 2 are entries of a brace list',);
        expect(reading.reason,).toContain('2 name the program (crate::2, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    //endregion A list a comment opens is read inside that comment

    //region The two shapes that stay as they are

    it({
      name: 'guard: round 5 reads a glob entry in code as the module the entry names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file imports every item of a program module in code.
         */
        const reading = await readRoundFive({
          name: 'round-five-comment-shapes-guard-glob-',
          libraryText: '//! A file of the library that imports every item of a program module.\n'
            + '\n'
            + 'use crate::one_module::*;\n',
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 paths in library files (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('1 name the program (crate::1, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    it({
      name: 'guard: round 5 reads a list a line comment opens as that comment\'s own, and the real use after it as itself',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a fixture whose library file writes a list inside a two-line comment and, after it, a real use.
         */
        const reading = await readRoundFive({
          name: 'round-five-comment-shapes-guard-line-',
          libraryText: '//! A file of the library whose comment quotes a list.\n'
            + '\n'
            + '// What:     `use crate::one_module::{ONE,\n'
            + '//           TWO};` imports two names.\n'
            + 'use crate::one_module::TWO;\n',
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('3 paths in library files (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('3 name the program (crate::3, super::0, self::0, a crate name::0)',);
        expect(reading.reason,).toContain('0 cannot be placed (crate::0, super::0, self::0, a crate name::0)',);
      },
    },),

    //endregion The two shapes that stay as they are
  ],
},);
