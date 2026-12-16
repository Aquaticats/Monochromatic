/**
 The planted controls of round 6's read over the lifted packages: a `pub use` in a file that is no folder's `mod.rs` is
 counted wherever it stands, before its library is lifted and after, and a `lib.rs` is one of those files.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, so a count taken over the crate's `src`
 alone falls by every re-export line that left with its file. Round 6 therefore walks each standing lifted package beside
 the crate, with the same rule, and counts every Rust source it read in both places.

 A `lib.rs` is a crate root and no folder's index file, and the plan gives it its own sentence: "no library `lib.rs`
 re-exports anything", and "every `lib.rs` in the target tree holds only `mod` lines and its top doc, with no
 re-exports" (`doc/planning/cli-git-source-layout-target-tree.md`). The project's own guard names an index file the same
 way, the library root `lib.rs` or a folder's `mod.rs`, and bans a re-export in either
 (`src/checking_the_source_tree_against_the_rules/no_file_outside_an_index_re_exports_a_name_tests.rs`). So the crate's own root and each lifted
 package's root are read, and a folder's `mod.rs` is the one file a `pub use` is left alone in.

 Each case builds a fixture tree of its own (`AGENTS.md` rule `THR`), because a tree another case edits cannot show what
 this one moved. The tree is the whole of the fixture: a case plants its fault on top of it, and nothing else differs
 between two readings.

 The controls are kept apart from `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one
 all thirteen rounds read done from and which the rounds of this split edit for their own readings, and from
 `the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module.unit.test.ts`, whose cases are the two lines
 that are no re-export of another file's name.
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

import { roundSix, } from './the-crate-split-rounds-left-code-readings.ts';
import type { RoundReading, } from './the-crate-split-rounds-left-reading.ts';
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
 A library the plan lifts, which the fixture's own decision names and whose package the fixture writes.
 */
const LIBRARY = 'dependent-version-bump-check';

/**
 The folder of the program crate whose sources the fixture writes, relative to the fixture's root.
 */
const CRATE_FOLDER = 'package/git-policy/cli';

/**
 The folder the program crate's sources stand in, relative to the fixture's root.
 */
const CRATE_SOURCE_FOLDER = `${CRATE_FOLDER}/src`;

/**
 The folder the fixture's lifted library stands in, relative to the fixture's root.
 */
const LIBRARY_FOLDER = `package/${LIBRARY}/core-rust`;

/**
 The folder the lifted library's own sources stand in, relative to the fixture's root.
 */
const LIBRARY_SOURCE_FOLDER = `${LIBRARY_FOLDER}/src`;

/**
 The manifest the fixture's lifted library publishes itself with, relative to the fixture's root.
 */
const LIBRARY_MANIFEST = `${LIBRARY_FOLDER}/Cargo.toml`;

/**
 The plan's decision about which libraries it lifts, relative to the fixture's root.
 */
const DECISION = `${CRATE_FOLDER}/layout-placement/the-libraries-the-split-lifts.json`;

/**
 The decision as the fixture holds it: one library is lifted, and no crate name folds into the program.
 */
const FIXTURE_DECISION = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [LIBRARY,],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The manifest the fixture's lifted library publishes itself with, which declares a package.
 */
const MANIFEST_OF_A_PACKAGE = `[package]
name = "${LIBRARY}"
version = "0.0.0"
`;

/**
 The manifest a case writes instead: a file named `Cargo.toml` that declares no package at all, which is no library the
 plan lifted.
 */
const MANIFEST_OF_NO_PACKAGE = `# The fixture's manifest of a package that was never declared.
name = "${LIBRARY}"
`;

/**
 The crate's library target, which is the crate's root: a `pub use` a case plants here is a finding, as one in any file
 that is no folder's `mod.rs` is.
 */
const CRATE_LIBRARY_ROOT = `//! The crate's library target.

/// One number this file names.
pub const ROOTED: u8 = 2;
`;

/**
 One module of the crate, which holds no re-export.
 */
const CRATE_MODULE = `//! A module of the crate.

/// One number this module names.
pub const ONE: u8 = 1;
`;

/**
 The lifted library's library target, which is that crate's root and holds no re-export until a case plants one.
 */
const PACKAGE_LIBRARY_ROOT = `//! The library the fixture's decision lifts.

/// One number this file names.
pub const HELD: u8 = 1;
`;

/**
 One module of the lifted library, which holds no re-export until a case plants one.
 */
const PACKAGE_MODULE = `//! A module of the lifted library.

/// One number this module names.
pub const LINE: u8 = 1;
`;

/**
 The text a case appends to a package's file when it plants a re-export of another file's name, which is what round 6
 counts until a round deletes it.
 */
const PLANTED_RE_EXPORT = `
/// The name this file publishes from the module another file holds.
pub use crate::elsewhere::held;
`;

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Every file the fixture tree holds, in the order they are written.

 The tree is the state after one lift: the crate keeps its own two sources and the library the decision names owns a
 package whose two sources stand under it. No other file of the tree differs between two readings.

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles();
 ```
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: DECISION,
      text: FIXTURE_DECISION,
    },
    {
      path: `${CRATE_SOURCE_FOLDER}/lib.rs`,
      text: CRATE_LIBRARY_ROOT,
    },
    {
      path: `${CRATE_SOURCE_FOLDER}/one_module.rs`,
      text: CRATE_MODULE,
    },
    {
      path: LIBRARY_MANIFEST,
      text: MANIFEST_OF_A_PACKAGE,
    },
    {
      path: `${LIBRARY_SOURCE_FOLDER}/lib.rs`,
      text: PACKAGE_LIBRARY_ROOT,
    },
    {
      path: `${LIBRARY_SOURCE_FOLDER}/one_module.rs`,
      text: PACKAGE_MODULE,
    },
  ];
}

/**
 How many Rust sources the fixture writes under one folder, read from the list of the fixture's own files.

 @param folder - the folder's path under the fixture's root, with no ending slash

 @returns how many `.rs` files the fixture writes under it

 @example
 ```ts
 const held = fixtureSourceCount({ folder: CRATE_SOURCE_FOLDER });
 ```
 */
function fixtureSourceCount({ folder, }: {
  readonly folder: string;
},): number {
  /**
   The prefix a file of that folder carries.
   */
  const under = `${folder}/`;
  return fixtureFiles()
    .filter(function isSourceOf(file) {
      return file.path.startsWith(under,) && file.path.endsWith('.rs',);
    },)
    .length;
}

/**
 How many Rust sources the fixture writes inside the program crate.
 */
const CRATE_SOURCES = fixtureSourceCount({ folder: CRATE_SOURCE_FOLDER, },);

/**
 How many Rust sources the fixture writes inside the lifted package.
 */
const PACKAGE_SOURCES = fixtureSourceCount({ folder: LIBRARY_SOURCE_FOLDER, },);

/**
 The words round 6's line ends every reason with: a `pub use` in a `lib.rs` is read, and one inside a folder's `mod.rs`
 is not.
 */
const RE_EXPORTS_UNREAD = '; it reads a pub use in a lib.rs, the crate\'s root or a lifted package\'s, and not one '
  + 'inside a mod.rs';

/**
 The sentence round 6 prints when neither place holds a re-export, with both places named.
 */
const NOTHING_FOUND_IN_TWO_PLACES = `no re-export stands outside a mod.rs, in ${String(CRATE_SOURCES,)} files of the `
  + `crate and ${String(PACKAGE_SOURCES,)} files of the lifted packages`;

/**
 The sentence round 6 prints when the crate holds no re-export and no lifted package was read, which is what the round
 read before it read the packages.
 */
const NOTHING_FOUND_IN_THE_CRATE_ALONE = 'no re-export stands outside a mod.rs';

/**
 The sentence round 6 prints about a package folder that stands and that no manifest declares, which is read as not
 there.
 */
const READ_AS_NOT_THERE = `a package folder that holds no manifest declaring a package is read as not there: ${
  LIBRARY_FOLDER
}`;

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
 Read round 6 of one fixture tree, as the command reads it.

 @param root - the fixture's root

 @returns the round's reading

 @example
 ```ts
 const reading = await readTheTree(root);
 ```
 */
async function readTheTree(root: string,): Promise<RoundReading> {
  /**
   The program crate's sources, which the reading is handed as the command hands them.
   */
  const sources = await readCrateSources({ root, },);
  return await roundSix({
    root,
    sources,
  },);
}

/**
 Read round 6 of a fixture tree the caller makes and this function removes, whether the reading returned or threw.

 @param name - what the tree is for, in the disposable folder's own name

 @param plant - the fault to plant in the tree before the reading

 @param read - the case's body, handed the tree to read

 @returns whatever the body returned

 @example
 ```ts
 const reading = await withFixtureTree({ name: 'split-round-six-lifted-', read: readTheTree });
 ```
 */
async function withFixtureTree<Answer>({
  name,
  plant,
  read,
}: {
  readonly name: string;
  readonly plant?: (root: string,) => Promise<void>;
  readonly read: (root: string,) => Promise<Answer>;
},): Promise<Answer> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder this tree lives in, which this case's own scope ends.
   */
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The tree's root, with the case's fault planted in it when it has one.
   */
  const root = join(
    scratch.path,
    'tree',
  );
  await Promise.all(fixtureFiles()
    .map(async function written(file) {
      await writeFixtureFile({
        root,
        path: file.path,
        text: file.text,
      },);
    },),);
  if (plant !== undefined)
    await plant(root,);
  return await read(root,);
}

await describe({
  name: '',
  timeout: CASE_TIMEOUT_MS,
  children: [
    describe({
      name: roundSix.name,
      children: [
        //region A re-export outside an index file, inside the lifted package

        it({
          name: 'reads not done when a lifted package\'s own module holds a pub use, and names that file and its package',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose lifted package's module re-exports another file's name.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-lifted-finding-',
              plant: async function reExporting(root) {
                await writeFixtureFile({
                  root,
                  path: `${LIBRARY_SOURCE_FOLDER}/one_module.rs`,
                  text: `${PACKAGE_MODULE}${PLANTED_RE_EXPORT}`,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(false,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toContain(`${LIBRARY_SOURCE_FOLDER}/one_module.rs`,);
            expect(reading.reason,).toContain(LIBRARY,);
            expect(reading.reason,).toContain('0 in 0 files of the crate and 1 in 1 files of the lifted packages',);
            expect(reading.read.count,).toBe(CRATE_SOURCES + PACKAGE_SOURCES,);
          },
        },),

        it({
          name: 'reads done with the line taken out, and its count is the crate\'s files plus the package\'s',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of the same tree without that line, which is the tree every case here starts from.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-lifted-clean-',
              read: readTheTree,
            },);
            expect(reading.done,).toBe(true,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toBe(`${NOTHING_FOUND_IN_TWO_PLACES}${RE_EXPORTS_UNREAD}`,);
            expect(reading.read.count,).toBe(CRATE_SOURCES + PACKAGE_SOURCES,);
          },
        },),

        //endregion A re-export outside an index file, inside the lifted package

        //region A lifted package's crate root, and the crate's own

        it({
          name: 'reads not done when a lifted library\'s lib.rs holds a pub use, and names that file and its package',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose lifted package's crate root re-exports another file's name, which the plan says
             no library `lib.rs` does.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-lifted-root-',
              plant: async function reExporting(root) {
                await writeFixtureFile({
                  root,
                  path: `${LIBRARY_SOURCE_FOLDER}/lib.rs`,
                  text: `${PACKAGE_LIBRARY_ROOT}${PLANTED_RE_EXPORT}`,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(false,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toContain(`${LIBRARY_SOURCE_FOLDER}/lib.rs`,);
            expect(reading.reason,).toContain(LIBRARY,);
            expect(reading.reason,).toContain('0 in 0 files of the crate and 1 in 1 files of the lifted packages',);
            expect(reading.read.count,).toBe(CRATE_SOURCES + PACKAGE_SOURCES,);
          },
        },),

        it({
          name: 'reads not done when the crate\'s own lib.rs holds a pub use, and names the file as lib.rs',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose crate root re-exports another file's name, which the plan's "`src/native/lib.rs`
             re-exports ... All go" states for the program's own root.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-crate-root-',
              plant: async function reExporting(root) {
                await writeFixtureFile({
                  root,
                  path: `${CRATE_SOURCE_FOLDER}/lib.rs`,
                  text: `${CRATE_LIBRARY_ROOT}${PLANTED_RE_EXPORT}`,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(false,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toContain('first in the crate: lib.rs',);
            expect(reading.reason,).toContain('1 in 1 files of the crate and 0 in 0 files of the lifted packages',);
            expect(reading.read.count,).toBe(CRATE_SOURCES + PACKAGE_SOURCES,);
          },
        },),

        it({
          name: 'reads done with a pub use inside a folder\'s mod.rs, which is the one index file it leaves alone',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree that gains a folder whose index file re-exports a name, which a folder's `mod.rs` may
             hold.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-folder-index-',
              plant: async function reExporting(root) {
                await writeFixtureFile({
                  root,
                  path: `${CRATE_SOURCE_FOLDER}/one_folder/mod.rs`,
                  text: `${CRATE_MODULE}${PLANTED_RE_EXPORT}`,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(true,);
            expect(reading.toolFailure,).toBeUndefined();
            /**
             The sentence this tree prints: the folder's `mod.rs` the case wrote is one more file of the crate, and its
             `pub use` is no finding.
             */
            const said = `no re-export stands outside a mod.rs, in ${String(CRATE_SOURCES + 1,)} files of the crate and `
              + `${String(PACKAGE_SOURCES,)} files of the lifted packages`;
            expect(reading.reason,).toBe(`${said}${RE_EXPORTS_UNREAD}`,);
            expect(reading.read.count,).toBe((CRATE_SOURCES + PACKAGE_SOURCES) + 1,);
          },
        },),

        //endregion A lifted package's crate root, and the crate's own

        //region A tree no lift has touched, and a folder no manifest declares

        it({
          name: 'reads what it read before a package existed, with the same count and the same sentence',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of the same tree with the library's whole package taken away, which is the tree the round read
             before any lift: one place, counted alone.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-no-package-',
              plant: async function noPackage(root) {
                await rm(join(
                  root,
                  LIBRARY_FOLDER,
                ), {
                  recursive: true,
                },);
              },
              read: readTheTree,
            },);
            expect(reading,).toEqual({
              number: 6,
              round: 'split-flat-re-exports',
              done: true,
              read: {
                count: CRATE_SOURCES,
                noun: 'source files',
              },
              reason: `${NOTHING_FOUND_IN_THE_CRATE_ALONE}${RE_EXPORTS_UNREAD}`,
            },);
          },
        },),

        it({
          name: 'reads a package folder whose manifest declares no package as not there, and counts the crate alone',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose lifted package stands with its sources and a manifest that declares nothing.
             */
            const reading = await withFixtureTree({
              name: 'split-round-six-no-declared-package-',
              plant: async function declaringNothing(root) {
                await writeFixtureFile({
                  root,
                  path: LIBRARY_MANIFEST,
                  text: MANIFEST_OF_NO_PACKAGE,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(true,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toBe(`${NOTHING_FOUND_IN_THE_CRATE_ALONE}; ${READ_AS_NOT_THERE}${RE_EXPORTS_UNREAD}`,);
            expect(reading.read.count,).toBe(CRATE_SOURCES,);
          },
        },),

        //endregion A tree no lift has touched, and a folder no manifest declares
      ],
    },),
  ],
},);
