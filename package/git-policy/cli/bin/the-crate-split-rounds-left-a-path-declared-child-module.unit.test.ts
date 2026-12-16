/**
 The planted controls of a file another file declares with a `#[path]` line: the reading places it as a module of the file
 that declares it, so a `super::` path it writes names a module of that file's own module.

 In Rust a `#[path = "..."]` line inside a file makes the named file a module of **that** file, so `super::` written in the
 child names the declaring file's module, and `super::a_sibling::ITEM` names the module a sibling `#[path]` line declares
 there. A `mod` line of a folder's index file declares a module of the **folder**, and a sidecar follows its subject, so
 both of those read as they did before this round.

 Each case reads one fixture tree this file writes, made once in a temporary folder under the place every agent run keeps
 its scratch (`AGENTS.md` rule `THR`). The two cases of a `#[path]` child are red by name on the reading that stood before
 this one, and the two controls beside them are green on both, because the change must leave a folder's module and a
 sidecar's subject where they were.
 */
import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import { roundFive, } from './the-crate-split-rounds-left-round-five.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  moduleChainOf,
} from './the-crate-split-rounds-left-source-paths.ts';
import {
  readCrateSources,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The folder of the crate's sources inside the fixture tree, which is where a `#[path]` line is read from.
 */
const SOURCE_FOLDER = 'native/repair';

/**
 The library the order puts above the library the reader stands in, which a use of it is allowed to make.
 */
const LIBRARY_ABOVE = 'a-library-above';

/**
 The library the reader and the file that declares it stand in, which a use of it keeps that library standing alone.
 */
const LIBRARY_BELOW = 'a-library-below';

/**
 The target folder every row of the fixture sends a file to, so a case reads a crate and a module rather than a move.
 */
const TARGET_FOLDER = 'the_same_folder';

/**
 The module of the library below that declares two children with `#[path]` lines.
 */
const DECLARING_MODULE = 'a_declaring_module';

/**
 The module a `#[path]` line of the declaring module declares, which stands in the library above.
 */
const SIBLING_MODULE = 'a_sibling';

/**
 The file the `#[path]` line of the sibling module names, which carries the declaring module's name as a file of its folder.
 */
const SIBLING_FILE = `${DECLARING_MODULE}_${SIBLING_MODULE}`;

/**
 The module the other `#[path]` line of the declaring module declares, which is the file that writes the paths read here.
 */
const READER_MODULE = 'a_reader';

/**
 The file the `#[path]` line of the reader module names.
 */
const READER_FILE = `${DECLARING_MODULE}_${READER_MODULE}`;

/**
 The file name a folder's own index carries, which the plan replaces with a new index file rather than moving.
 */
const FOLDER_INDEX_FILE = 'mod.rs';

/**
 The module a `mod` line of the folder's index file declares, which is a module of the folder.
 */
const MODULE_OF_THE_FOLDER = 'a_module_of_the_folder';

/**
 The subject a sidecar follows, which declares the sidecar with a `#[path]` line of its own.
 */
const SUBJECT_OF_A_SIDECAR = 'a_subject_of_a_sidecar';

/**
 The sidecar that follows that subject.
 */
const SIDECAR_OF_THE_SUBJECT = `${SUBJECT_OF_A_SIDECAR}_tests`;

/**
 The plan's placement data as the fixture holds it: one row for each module a case reads, keyed by the module's own name
 the way the plan keys its rows.

 The sibling module's row is the one that says a `#[path]` child is placed by its own row: the split rule would join it to
 the declaring module and put it in the library below, and the row's library is the one above.
 */
const FIXTURE_PLACEMENTS = JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        [DECLARING_MODULE]: [
          LIBRARY_BELOW,
          TARGET_FOLDER,
          DECLARING_MODULE,
        ],
        [SIBLING_FILE]: [
          LIBRARY_ABOVE,
          TARGET_FOLDER,
          SIBLING_FILE,
        ],
        [READER_FILE]: [
          LIBRARY_BELOW,
          TARGET_FOLDER,
          READER_FILE,
        ],
        [MODULE_OF_THE_FOLDER]: [
          LIBRARY_BELOW,
          TARGET_FOLDER,
          MODULE_OF_THE_FOLDER,
        ],
        [SUBJECT_OF_A_SIDECAR]: [
          LIBRARY_BELOW,
          TARGET_FOLDER,
          SUBJECT_OF_A_SIDECAR,
        ],
      },
      folder_placement: {},
    },
  },
  undefined,
  2,
);

/**
 The fixture's decision about its libraries, which the order of the crates is read from.

 The library above stands before the library below, so a use of the first by a file of the second is a use the plan lets a
 library make, and a use of the second is a use of the file's own crate.
 */
const FIXTURE_LIFTED_LIBRARIES = JSON.stringify(
  {
    'lifted, in the order of the lifts': [
      LIBRARY_ABOVE,
      LIBRARY_BELOW,
    ],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
);

/**
 The declaring module's text: the two `#[path]` lines that declare its children, and the item a child's bare `super::` path
 names.

 The `mod` line of each pair is written below its `#[path]` line, which is how every file of the crate writes the pair.
 */
const DECLARING_MODULE_TEXT = [
  '//! The module of the fixture tree that declares two children.',
  '',
  '/// The item a child names with a bare path to the module above it.',
  'pub const ITEM: u8 = 2;',
  '',
  `#[path = "${SIBLING_FILE}.rs"]`,
  `mod ${SIBLING_MODULE};`,
  '',
  `#[path = "${READER_FILE}.rs"]`,
  `mod ${READER_MODULE};`,
  '',
].join('\n',);

/**
 The reader's text: one path to a module a sibling `#[path]` line declares, and one bare path to the declaring module.

 The item the sibling module holds is the one the path names, so a reading that places the path names the library above; the
 bare path names the item of the declaring module, so a reading that places it names the library below.
 */
const READER_TEXT = [
  '//! The child that names a sibling module and the module above it.',
  '',
  '/// The two items this module reaches.',
  'pub fn reached() -> u8 {',
  `    super::${SIBLING_MODULE}::ITEM + super::ITEM`,
  '}',
  '',
].join('\n',);

/**
 The folder's index file's text, which declares a module of the folder itself.
 */
const FOLDER_INDEX_TEXT = [
  '//! The folder\'s own index file, which the plan replaces with a new index file rather than moving.',
  '',
  `mod ${MODULE_OF_THE_FOLDER};`,
  '',
].join('\n',);

/**
 The text of the module the folder's index file declares: one bare path to an item of the folder's module.

 The folder's module is the old index file, which no row places, so the path is one the reading cannot place: that is what
 this case reads, and it must read the same before and after this round.
 */
const MODULE_OF_THE_FOLDER_TEXT = [
  '//! The module the folder\'s index file declares.',
  '',
  '/// The item of the folder\'s module this module reaches.',
  'pub fn reached() -> u8 {',
  '    super::AN_ITEM_OF_THE_FOLDER',
  '}',
  '',
].join('\n',);

/**
 The text of the subject a sidecar follows, which declares the sidecar with a `#[path]` line of its own.
 */
const SUBJECT_TEXT = [
  '//! The subject a sidecar follows.',
  '',
  `#[path = "${SIDECAR_OF_THE_SUBJECT}.rs"]`,
  'mod tests;',
  '',
  '/// The item the subject holds.',
  'pub const ONE: u8 = 1;',
  '',
].join('\n',);

/**
 The text of the sidecar that follows that subject.
 */
const SIDECAR_TEXT = [
  '//! The sidecar that follows its subject.',
  '',
  '/// The item the sidecar holds.',
  'pub const TWO: u8 = 2;',
  '',
].join('\n',);

/**
 Every file the fixture tree holds, in the order they are written.
 */
function fixtureFiles(): readonly {
  readonly path: string;
  readonly text: string
}[] {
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
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${DECLARING_MODULE}.rs`,
      text: DECLARING_MODULE_TEXT,
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${SIBLING_FILE}.rs`,
      text: '//! The module a sibling line of the declaring module declares.\n\n/// The item a sibling module reaches.\npub const ITEM: u8 = 1;\n',
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${READER_FILE}.rs`,
      text: READER_TEXT,
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${FOLDER_INDEX_FILE}`,
      text: FOLDER_INDEX_TEXT,
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${MODULE_OF_THE_FOLDER}.rs`,
      text: MODULE_OF_THE_FOLDER_TEXT,
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${SUBJECT_OF_A_SIDECAR}.rs`,
      text: SUBJECT_TEXT,
    },
    {
      path: `package/git-policy/cli/src/${SOURCE_FOLDER}/${SIDECAR_OF_THE_SUBJECT}.rs`,
      text: SIDECAR_TEXT,
    },
  ];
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
 Make the fixture tree once, in a folder of its own.

 The folder is left to the account's own cleanup of `~/temp`, which expires a day after its last change (`AGENTS.md` rule
 `SXD`).

 @returns the tree's root
 */
async function makeFixture(): Promise<string> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The tree's root, named for what it holds.
   */
  const root = await mkdtemp(join(
    scratchParent,
    'split-left-a-path-declared-child-module-',
  ),);
  await Promise.all(fixtureFiles()
    .map(async function written(file) {
      await writeFixtureFile({
        root,
        path: file.path,
        text: file.text,
      },);
    },),);
  return root;
}

/**
 The fixture tree every case reads, made once so the cases pay for one tree.
 */
const fixtureRoot = await makeFixture();

/**
 What one case reads of the tree: its sources, the folder they start under, the placing of one file, and the subjects the
 tree declares.
 */
type CaseTree = {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly placements: Placements;
  readonly tree: ReturnType<typeof placementTreeOf>;
};

/**
 Read the fixture tree the way round 5 and round 7 read it.

 @returns the crate's sources, the placing of one file, and the tree's own facts
 */
async function theCaseTree(): Promise<CaseTree> {
  /**
   The crate's sources, walked once for this case.
   */
  const sources = await readCrateSources({ root: fixtureRoot, },);
  /**
   The folder those sources start under.
   */
  const sourceRoot = sourceRootOf({ root: fixtureRoot, },);
  /**
   The plan's placement data, as the fixture writes it.
   */
  const data = await placementDataOf({ root: fixtureRoot, },);
  /**
   The tree's own facts: the modules standing in each folder, each declared file's declaring file, and every path.
   */
  const tree = placementTreeOf({
    sources,
    sourceRoot,
  },);
  return {
    sources,
    sourceRoot,
    tree,
    placements: placementsIn({
      data,
      tree,
    },),
  };
}

/**
 Round 5's reading of the fixture tree.

 @returns the reading, whose reason names the use of each path the reading placed
 */
async function roundFiveOfTheFixture(): Promise<Awaited<ReturnType<typeof roundFive>>> {
  return roundFive({
    root: fixtureRoot,
    sources: await readCrateSources({ root: fixtureRoot, },),
  },);
}

/**
 The name of the file the reader is, as the crate's paths spell it.
 */
const READER_PATH = `${SOURCE_FOLDER}/${READER_FILE}.rs`;

/**
 The name of the file the folder's index declares, as the crate's paths spell it.
 */
const MODULE_OF_THE_FOLDER_PATH = `${SOURCE_FOLDER}/${MODULE_OF_THE_FOLDER}.rs`;

/**
 The name of the sidecar, as the crate's paths spell it.
 */
const SIDECAR_PATH = `${SOURCE_FOLDER}/${SIDECAR_OF_THE_SUBJECT}.rs`;

await describe({
  name: 'the planted controls of a file another file declares with a path line',
  children: [
    //region A file a `#[path]` line declares

    it({
      name: 'a child\'s path to a module a sibling line declares names that module\'s library, not the folder above',
      async fn() {
        /**
         Round 5's reading of the tree.
         */
        const reading = await roundFiveOfTheFixture();
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          '1 name a library the order puts above their own, which the plan lets a library use '
            + '(crate::0, super::1, self::0, a crate name::0)',
        );
      },
    },),

    it({
      name: 'a child\'s bare path names the module of the file that declares it',
      async fn() {
        /**
         Round 5's reading of the tree.
         */
        const reading = await roundFiveOfTheFixture();
        expect(reading.reason,).toContain(
          '1 name the file\'s own crate, which is not counted (crate::0, super::1, self::0, a crate name::0)',
        );
        expect(reading.reason,).toContain(
          '1 cannot be placed (crate::0, super::1, self::0, a crate name::0)',
        );
      },
    },),

    //endregion A file a `#[path]` line declares

    //region A file a folder's index file declares

    it({
      name: 'a file a `mod` line of the folder\'s index file declares still stands inside the folder\'s module',
      async fn() {
        /**
         The tree, read once for this case.
         */
        const tree = await theCaseTree();
        /**
         The modules that file stands inside, which are the folder's and then its own: the index file declares it, and an
         index file is the folder's own module rather than a module a file of the folder declares.
         */
        const chain = moduleChainOf({
          pathUnderSource: MODULE_OF_THE_FOLDER_PATH,
          subjects: tree.tree.subjects,
        },);
        expect(chain,).toEqual([
          'native',
          'repair',
          MODULE_OF_THE_FOLDER,
        ],);
        /**
         The folder's own module, which the plan replaces with a new index file rather than moving, so no row places it.
         */
        expect(tree.placements.rowOf(`${SOURCE_FOLDER}/${FOLDER_INDEX_FILE}`,).row,).toBeUndefined();
      },
    },),

    //endregion A file a folder's index file declares

    //region A sidecar

    it({
      name: 'a sidecar still follows the subject whose `#[path]` line declares it',
      async fn() {
        /**
         The tree, read once for this case.
         */
        const tree = await theCaseTree();
        /**
         Where the sidecar goes.
         */
        const placed = tree.placements.rowOf(SIDECAR_PATH,);
        expect(placed.row,).toEqual({
          crate: LIBRARY_BELOW,
          folder: TARGET_FOLDER,
          file: SIDECAR_OF_THE_SUBJECT,
        },);
        expect(placed.rule,).toBe('the sidecar rule, following its subject',);
      },
    },),

    //endregion A sidecar

    //region The rows a `#[path]` child keeps

    it({
      name: 'a `#[path]` child is still placed by its own row, in the library that row names',
      async fn() {
        /**
         The tree, read once for this case.
         */
        const tree = await theCaseTree();
        /**
         Where the reader goes, which is the row keyed by its own module's name and not the row of the file that declares
         it.
         */
        const placed = tree.placements.rowOf(READER_PATH,);
        expect(placed.row,).toEqual({
          crate: LIBRARY_BELOW,
          folder: TARGET_FOLDER,
          file: READER_FILE,
        },);
        expect(placed.rule,).toBe('the planning row of its module',);
      },
    },),

    //endregion The rows a `#[path]` child keeps
  ],
},);
