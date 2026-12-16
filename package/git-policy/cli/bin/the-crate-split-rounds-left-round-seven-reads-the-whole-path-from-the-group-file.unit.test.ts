/**
 The planted controls of round 7's whole path: where a program folder, a library's folder, a folded library's folder and
 an entry of one folder stand after the move, read from the file that names each target folder's shelf.

 Every case reads one fixture tree of this file's own, made in a temporary folder under the place every agent run keeps
 its scratch (`AGENTS.md` rule `THR`), and every one of them fails by its own name on the reading that stood before this
 one: that reading took the group of a program folder from the planning data's older map, took a library's file for a
 program file because it looked for the crate name rather than the folder the file stands under, gave a folded library's
 folder no place, and read a test target root where the manifest names it even when a row places it elsewhere.

 The fixture's placement data carries no older group map at all, so a reading that takes the group from that map reads the
 fixture not done and every case here fails on the assertion it makes about the whole path.
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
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

import type { RoundReading, } from './the-crate-split-rounds-left-reading.ts';
import { roundSeven, } from './the-crate-split-rounds-left-round-seven.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

//region What the fixture's tree holds

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The shelf the fixture's first group of program folders stands under.
 */
const FIRST_SHELF = 'reading_the_words_you_typed';

/**
 The shelf the fixture's second group of program folders stands under.
 */
const SECOND_SHELF = 'running_the_git_program';

/**
 The shelf the fixture plants a program folder under when it moves it out of its group.
 */
const OTHER_SHELF = 'running_every_check_in_order';

/**
 The folder a program file is placed in, which stands under the first shelf.
 */
const PROGRAM_FOLDER = 'reading_a_command';

/**
 The folder a second program file is placed in, which stands under the second shelf.
 */
const OTHER_PROGRAM_FOLDER = 'starting_a_program';

/**
 The folder of one file, which is an entry: it stands under its own name, with no group above it.
 */
const ENTRY_FOLDER = 'saving_a_file';

/**
 The folder the fixture places a test target root in, which stands under the first shelf.
 */
const TEST_TARGET_FOLDER = 'the_controls_of_a_test_target';

/**
 The library the fixture's decision lifts, whose files stand under its spelled folder until the lift.
 */
const LIFTED_LIBRARY = 'a-lifted-library';

/**
 The folder the lifted library's files stand under, spelled as a module name where the crate name carries hyphens.
 */
const LIFTED_SPELLED_FOLDER = 'a_lifted_library';

/**
 The target folder of the lifted library's one file.
 */
const LIFTED_TARGET_FOLDER = 'running_jobs_side_by_side';

/**
 The library the fixture's decision folds into the program, which has no folder of its own after the move.
 */
const FOLDED_LIBRARY = 'a-folded-library';

/**
 The folder the folded library's files would stand under before the move, which no folder is named for after it.
 */
const FOLDED_SPELLED_FOLDER = 'a_folded_library';

/**
 The target folder of the folded library's one file, which stands under the second shelf like any program folder.
 */
const FOLDED_TARGET_FOLDER = 'saving_files_so_a_crash_leaves_no_half_file';

/**
 The target folder a row of the fixture's data names and the fixture's group file holds no row for.
 */
const UNHELD_FOLDER = 'a_folder_no_shelf_names';

/**
 The module the fixture's data places in that unheld folder, which no case but the fourth plants.
 */
const UNHELD_MODULE = 'a_stray_module';

/**
 The path the fixture's manifest names its test target at, which is where the target stood before the move.
 */
const TEST_TARGET_OLD_PATH = 'native/controls/a_test_target_tests.rs';

/**
 The file of decided rows the fixture's test target root has one in, named for the folder it stood in.
 */
const FIXTURE_DECIDED_ROWS = 'package/git-policy/cli/layout-placement/decided/native__controls.json';

/**
 The module name of the fixture's test target root.
 */
const TEST_TARGET_MODULE = 'a_test_target_tests';

/**
 The sidecar the fixture's test target root declares, which follows it wherever it stands.
 */
const TEST_TARGET_SIDECAR = 'a_test_target_control_tests.rs';

/**
 The folder the fixture's new index file stands in, which is a folder the move has filled.
 */
const NEW_INDEX_FILE = 'mod.rs';

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 One row of the fixture's group file.

 @param crate - the crate the row's target folder belongs to
 @param folder - the target folder's own name
 @param standsUnder - the shelf the folder stands under, which is the folder's own name for an entry

 @returns the row as the project's own file writes it

 @example
 ```ts
 const row = groupRowOf({ crate: 'cli', folder: 'reading_a_command', standsUnder: 'reading_the_words_you_typed' });
 ```
 */
function groupRowOf({
  crate,
  folder,
  standsUnder,
}: {
  readonly crate: string;
  readonly folder: string;
  readonly standsUnder: string;
},): Record<string, string> {
  return {
    crate,
    folder,
    stands_under: standsUnder,
    why: `The fixture puts ${folder} under this shelf.`,
    what_it_holds: `The fixture's own files of ${folder.replaceAll(
      '_',
      ' ',
    )}.`,
  };
}

/**
 The fixture's placement data: a row for each module it places, and no older group map at all.

 The missing map is the point of this file: a reading that takes the group of a program folder from
 `after_adopted_crates.program_groups` reads every program file here as out of place, and the whole path this round adds
 is read from the group file alone.
 */
const FIXTURE_PLACEMENTS = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        one_module: ['cli', PROGRAM_FOLDER, 'one_module',],
        another_module: ['cli', OTHER_PROGRAM_FOLDER, 'another_module',],
        an_entry_module: ['cli', ENTRY_FOLDER, 'an_entry_module',],
        shared_jobs: [LIFTED_LIBRARY, LIFTED_TARGET_FOLDER, 'shared_jobs',],
        saving_private_files: [FOLDED_LIBRARY, FOLDED_TARGET_FOLDER, 'saving_private_files',],
        [UNHELD_MODULE]: ['cli', UNHELD_FOLDER, UNHELD_MODULE,],
      },
      folder_placement: {},
    },
  },
  undefined,
  2,
)}
`;

/**
 The fixture's decision about its libraries: one lifted, and one folded into the program.
 */
const FIXTURE_LIFTED_LIBRARIES = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [LIFTED_LIBRARY,],
    'folded into the program': [FOLDED_LIBRARY,],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The fixture's group file: a shelf for every target folder but the one the fourth case plants a file in.

 The lifted library's row stands under its spelled folder, which is that crate's own root; the folded library's row stands
 under a shelf of the program, because no folder is named for a folded crate after the move.
 */
const FIXTURE_GROUP_FILE = `${JSON.stringify(
  {
    target_folders: {
      [`cli/${PROGRAM_FOLDER}`]: groupRowOf({
        crate: 'cli',
        folder: PROGRAM_FOLDER,
        standsUnder: FIRST_SHELF,
      },),
      [`cli/${OTHER_PROGRAM_FOLDER}`]: groupRowOf({
        crate: 'cli',
        folder: OTHER_PROGRAM_FOLDER,
        standsUnder: SECOND_SHELF,
      },),
      [`cli/${ENTRY_FOLDER}`]: groupRowOf({
        crate: 'cli',
        folder: ENTRY_FOLDER,
        standsUnder: ENTRY_FOLDER,
      },),
      [`cli/${TEST_TARGET_FOLDER}`]: groupRowOf({
        crate: 'cli',
        folder: TEST_TARGET_FOLDER,
        standsUnder: FIRST_SHELF,
      },),
      [`${LIFTED_LIBRARY}/${LIFTED_TARGET_FOLDER}`]: groupRowOf({
        crate: LIFTED_LIBRARY,
        folder: LIFTED_TARGET_FOLDER,
        standsUnder: LIFTED_SPELLED_FOLDER,
      },),
      [`${FOLDED_LIBRARY}/${FOLDED_TARGET_FOLDER}`]: groupRowOf({
        crate: FOLDED_LIBRARY,
        folder: FOLDED_TARGET_FOLDER,
        standsUnder: SECOND_SHELF,
      },),
    },
    libraries: {
      [LIFTED_LIBRARY]: {
        spelled_as: LIFTED_SPELLED_FOLDER,
        stands: 'lifted',
        holds_target_folders: true,
        why: 'The fixture lifts this library, so its files stand under its spelled folder until the lift.',
      },
      [FOLDED_LIBRARY]: {
        spelled_as: FOLDED_SPELLED_FOLDER,
        stands: 'folded into the program',
        holds_target_folders: true,
        why: 'The fixture folds this library into the program, so no folder is named for it.',
      },
    },
    shelves: {
      [FIRST_SHELF]: {
        kind: 'group',
        purpose: 'The fixture\'s first group of program folders.',
        children: [PROGRAM_FOLDER, TEST_TARGET_FOLDER,],
      },
      [SECOND_SHELF]: {
        kind: 'group',
        purpose: 'The fixture\'s second group of program folders.',
        children: [OTHER_PROGRAM_FOLDER, FOLDED_TARGET_FOLDER,],
      },
      [ENTRY_FOLDER]: {
        kind: 'entry',
        purpose: 'The fixture\'s one folder that stands under its own name.',
        children: [ENTRY_FOLDER,],
      },
    },
  },
  undefined,
  2,
)}
`;

/**
 The fixture's program manifest, which names one test target at the path it stood at before the move.
 */
const FIXTURE_PROGRAM_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[test]]
name = "a_test_target"
path = "src/${TEST_TARGET_OLD_PATH}"

[dependencies]
serde = "1"
`;

/**
 The fixture's module in a program folder that stands under the first shelf, which names its sidecar the way the plan
 says a sidecar is named: "The `#[path = "..."]` line in the subject is the only place that names it."
 */
const FIXTURE_PROGRAM_MODULE = `//! A module the plan places in a folder under the first shelf.

/// One number the program names.
pub const ONE: u8 = 1;

#[path = "one_module_tests.rs"]
mod one_module_tests;
`;

/**
 The fixture's sidecar beside that module, which follows the subject that names it.
 */
const FIXTURE_PROGRAM_SIDECAR = `//! The controls of the one module.

/// One control of the program module.
pub fn it_reads_one() {}
`;

/**
 The fixture's test target root, which the manifest names at its old path and a decided row places under the first shelf.
 */
const FIXTURE_TEST_TARGET = `//! The program's test target, which a decided row places under a shelf of the program.

#[path = "${TEST_TARGET_SIDECAR}"]
mod a_test_target_control_tests;
`;

/**
 The sidecar the fixture's test target root declares, which follows the target wherever the target stands.
 */
const FIXTURE_TEST_TARGET_SIDECAR = `//! The controls of the test target.

/// One control of the target.
pub fn it_runs_a_command() {}
`;

/**
 A module of one line, which every folder of the fixture holds one of.
 */
function moduleText({ name, }: {
  readonly name: string;
},): string {
  return `//! The fixture's ${name} module.\n\npub const NAMED: u8 = 1;\n`;
}

/**
 Every file the fixture tree holds, in the order they are written.

 The list is the whole of the tree: a case that plants a fault adds a file, changes one of these, or removes one, and
 nothing else differs between the two readings.
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: FIXTURE_PLACEMENTS,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
      text: FIXTURE_GROUP_FILE,
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      text: FIXTURE_LIFTED_LIBRARIES,
    },
    {
      path: FIXTURE_DECIDED_ROWS,
      text: `${JSON.stringify(
        {
          [TEST_TARGET_OLD_PATH]: {
            crate: 'cli',
            folder: TEST_TARGET_FOLDER,
            file: TEST_TARGET_MODULE,
            why: 'The fixture puts its test target under a shelf of the program.',
          },
        },
        undefined,
        2,
      )}\n`,
    },
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: FIXTURE_PROGRAM_MANIFEST,
    },
    {
      path: `package/git-policy/cli/src/${FIRST_SHELF}/${PROGRAM_FOLDER}/one_module.rs`,
      text: FIXTURE_PROGRAM_MODULE,
    },
    {
      path: `package/git-policy/cli/src/${FIRST_SHELF}/${PROGRAM_FOLDER}/one_module_tests.rs`,
      text: FIXTURE_PROGRAM_SIDECAR,
    },
    {
      path: `package/git-policy/cli/src/${FIRST_SHELF}/${PROGRAM_FOLDER}/${NEW_INDEX_FILE}`,
      text: '//! The index file of this folder, which the move wrote here.\n\npub mod one_module;\n',
    },
    {
      path: `package/git-policy/cli/src/${SECOND_SHELF}/${OTHER_PROGRAM_FOLDER}/another_module.rs`,
      text: moduleText({ name: 'another', },),
    },
    {
      path: `package/git-policy/cli/src/${ENTRY_FOLDER}/an_entry_module.rs`,
      text: moduleText({ name: 'entry', },),
    },
    {
      path: `package/git-policy/cli/src/${LIFTED_SPELLED_FOLDER}/${LIFTED_TARGET_FOLDER}/shared_jobs.rs`,
      text: moduleText({ name: 'shared jobs', },),
    },
    {
      path: `package/git-policy/cli/src/${SECOND_SHELF}/${FOLDED_TARGET_FOLDER}/saving_private_files.rs`,
      text: moduleText({ name: 'saving private files', },),
    },
    {
      path: `package/git-policy/cli/src/${FIRST_SHELF}/${TEST_TARGET_FOLDER}/${TEST_TARGET_MODULE}.rs`,
      text: FIXTURE_TEST_TARGET,
    },
    {
      path: `package/git-policy/cli/src/${FIRST_SHELF}/${TEST_TARGET_FOLDER}/${TEST_TARGET_SIDECAR}`,
      text: FIXTURE_TEST_TARGET_SIDECAR,
    },
  ];
}

//endregion What the fixture's tree holds

//region Reading one copy of it

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'round-seven-whole-path-' });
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

 @example
 ```ts
 await writeFixtureFile({ root, path: 'package/git-policy/cli/Cargo.toml', text: manifest });
 ```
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
 Make the fixture tree every case reads, at the path it is given.

 @param where - the folder this tree is written under

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path });
 ```
 */
async function makeFixture({ where, }: {
  readonly where: string;
},): Promise<string> {
  await Promise.all(fixtureFiles()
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
 Read round 7 of one copy of the fixture tree.

 @param root - the copy's root

 @returns the reading of the round

 @example
 ```ts
 const reading = await readRoundSeven(root);
 ```
 */
async function readRoundSeven(root: string,): Promise<RoundReading> {
  return await roundSeven({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

//endregion Reading one copy of it

/**
 The folder the fixture every case copies is made in, which this file's own scope ends after the last case has run.
 */
await using baselineScratch = await scratchFolder({ name: 'round-seven-whole-path-baseline-', },);

/**
 The fixture every case copies, made once so seven cases pay for one tree.
 */
const baseline = await makeFixture({ where: join(
  baselineScratch.path,
  'tree',
), },);

/**
 Read round 7 of a fresh copy of the baseline, with one fault planted in it when the case has one.

 The copy is removed when the case's own body returns, whether it returned an answer or threw, so a case leaves no folder
 of its own behind.

 @param name - what the copy is for, in the disposable folder's own name

 @param plant - the fault to plant in the copy before the body reads it, when the case plants one

 @param read - the case's body, handed the copy's root

 @returns whatever the body returned

 @example
 ```ts
 const reading = await withPlantedTree({ name: 'round-seven-whole-path-', read: readRoundSeven });
 ```
 */
async function withPlantedTree<Answer>({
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
   The folder this copy lives in, which this case's own scope ends.
   */
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The copy's root.
   */
  const root = join(
    scratch.path,
    'tree',
  );
  await cp(
    baseline,
    root,
    {
      recursive: true,
      verbatimSymlinks: true,
    },
  );
  if (plant !== undefined)
    await plant(root,);
  return await read(root,);
}

/**
 Move one file of a copy of the fixture tree to another path of that copy.

 @param root - the copy's root

 @param from - the file's path under that root

 @param to - where the case puts it, under that root

 @example
 ```ts
 await moveAFile({ root, from: placedPath, to: otherPath });
 ```
 */
async function moveAFile({
  root,
  from,
  to,
}: {
  readonly root: string;
  readonly from: string;
  readonly to: string;
},): Promise<void> {
  /**
   The text the file holds before the case moves it.
   */
  const text = await readFile(
    join(
      root,
      from,
    ),
    'utf8',
  );
  await writeFixtureFile({
    root,
    path: to,
    text,
  },);
  await rm(join(
    root,
    from,
  ),);
}

await describe({
  name: 'the planted controls of round 7\'s whole path, read from the file that names each shelf',
  children: [
    //region A program folder

    it({
      name: 'a program file under the shelf the group file gives its folder reads in place, and under another shelf or '
        + 'directly under the crate\'s src it reads out of place',
      async fn() {
        /**
         The path the fixture's tree holds the program file at.
         */
        const placed = `package/git-policy/cli/src/${FIRST_SHELF}/${PROGRAM_FOLDER}/one_module.rs`;
        /**
         The reading of an untouched copy, whose program file stands under its shelf.
         */
        const untouched = await withPlantedTree({
          name: 'round-seven-whole-path-under-its-shelf-',
          read: readRoundSeven,
        },);
        expect(untouched.done,).toBe(true,);
        expect(untouched.reason,).not.toContain('one_module.rs',);
        /**
         The reading of a copy whose program file stands under another shelf.
         */
        const anotherShelf = await withPlantedTree({
          name: 'round-seven-whole-path-another-shelf-',
          plant: async function moved(root) {
            await moveAFile({
              root,
              from: placed,
              to: `package/git-policy/cli/src/${OTHER_SHELF}/${PROGRAM_FOLDER}/one_module.rs`,
            },);
          },
          read: readRoundSeven,
        },);
        expect(anotherShelf.done,).toBe(false,);
        expect(anotherShelf.reason,).toContain(`${OTHER_SHELF}/${PROGRAM_FOLDER}/one_module.rs`,);
        /**
         The reading of a copy whose program file stands directly under the crate's `src`.
         */
        const atTheCrateRoot = await withPlantedTree({
          name: 'round-seven-whole-path-directly-under-src-',
          plant: async function flattened(root) {
            await moveAFile({
              root,
              from: placed,
              to: `package/git-policy/cli/src/${PROGRAM_FOLDER}/one_module.rs`,
            },);
          },
          read: readRoundSeven,
        },);
        expect(atTheCrateRoot.done,).toBe(false,);
        expect(atTheCrateRoot.reason,).toContain(`${PROGRAM_FOLDER}/one_module.rs`,);
      },
    },),

    //endregion A program folder

    //region A library's folder

    it({
      name: 'a lifted library\'s file under the folder the group file spells reads as that library\'s, and the same file '
        + 'under a folder named for its target reads out of place',
      async fn() {
        /**
         The path the fixture's tree holds the lifted library's file at.
         */
        const placed = `package/git-policy/cli/src/${LIFTED_SPELLED_FOLDER}/${LIFTED_TARGET_FOLDER}/shared_jobs.rs`;
        /**
         The reading of an untouched copy, whose library file stands under the spelled folder.
         */
        const untouched = await withPlantedTree({
          name: 'round-seven-whole-path-spelled-folder-',
          read: readRoundSeven,
        },);
        expect(untouched.done,).toBe(true,);
        expect(untouched.reason,).toContain('every one of the 5 release files stands at the whole path its placement names',);
        /**
         The reading of a copy whose library file stands under a folder named for its own target, with no spelled folder
         above it.
         */
        const withoutTheSpelledFolder = await withPlantedTree({
          name: 'round-seven-whole-path-no-spelled-folder-',
          plant: async function moved(root) {
            await moveAFile({
              root,
              from: placed,
              to: `package/git-policy/cli/src/${LIFTED_TARGET_FOLDER}/shared_jobs.rs`,
            },);
          },
          read: readRoundSeven,
        },);
        expect(withoutTheSpelledFolder.done,).toBe(false,);
        expect(withoutTheSpelledFolder.reason,).toContain(`${LIFTED_TARGET_FOLDER}/shared_jobs.rs`,);
      },
    },),

    //endregion A library's folder

    //region A folded library's folder

    it({
      name: 'a folded library\'s folder under the shelf the group file gives it reads in place, and under a folder named '
        + 'for the library it reads out of place',
      async fn() {
        /**
         The path the fixture's tree holds the folded library's file at.
         */
        const placed = `package/git-policy/cli/src/${SECOND_SHELF}/${FOLDED_TARGET_FOLDER}/saving_private_files.rs`;
        /**
         The reading of an untouched copy, whose folded library's file stands under its shelf.
         */
        const untouched = await withPlantedTree({
          name: 'round-seven-whole-path-folded-under-its-shelf-',
          read: readRoundSeven,
        },);
        expect(untouched.done,).toBe(true,);
        /**
         The reading of a copy whose folded library's file stands under a folder named for the library, which is the
         interim place the plan gives a folded library's folder: none.
         */
        const namedForTheLibrary = await withPlantedTree({
          name: 'round-seven-whole-path-folded-under-its-name-',
          plant: async function moved(root) {
            await moveAFile({
              root,
              from: placed,
              to: `package/git-policy/cli/src/${FOLDED_SPELLED_FOLDER}/${FOLDED_TARGET_FOLDER}/saving_private_files.rs`,
            },);
          },
          read: readRoundSeven,
        },);
        expect(namedForTheLibrary.done,).toBe(false,);
        expect(namedForTheLibrary.reason,).toContain(`${FOLDED_SPELLED_FOLDER}/${FOLDED_TARGET_FOLDER}/saving_private_files.rs`,);
      },
    },),

    //endregion A folded library's folder

    //region A target folder the group file holds no row for

    it({
      name: 'a target folder the group file holds no row for keeps the line not done, by the folder\'s name',
      async fn() {
        /**
         The reading of a copy holding a file whose row sends it to a folder the group file does not name.
         */
        const reading = await withPlantedTree({
          name: 'round-seven-whole-path-unheld-folder-',
          plant: async function planted(root) {
            await writeFixtureFile({
              root,
              path: `package/git-policy/cli/src/${UNHELD_MODULE}.rs`,
              text: moduleText({ name: 'stray', },),
            },);
          },
          read: readRoundSeven,
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(`have no row in package/git-policy/cli/layout-placement/`
          + `the-group-of-each-target-folder.json: cli/${UNHELD_FOLDER}`,);
      },
    },),

    //endregion A target folder the group file holds no row for

    //region The group file itself

    it({
      name: 'a group file that is missing, and one that is not valid JSON, each make the line read not done with the '
        + 'reason',
      async fn() {
        /**
         The reading of a copy whose group file was removed.
         */
        const missing = await withPlantedTree({
          name: 'round-seven-whole-path-group-file-missing-',
          plant: async function removed(root) {
            await rm(join(
              root,
              'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
            ),);
          },
          read: readRoundSeven,
        },);
        expect(missing.done,).toBe(false,);
        expect(missing.reason,).toContain('no target folder\'s shelf could be read',);
        expect(missing.reason,).toContain('no file names the shelf of each target folder at '
          + 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',);
        /**
         The reading of a copy whose group file is not JSON.
         */
        const broken = await withPlantedTree({
          name: 'round-seven-whole-path-group-file-broken-',
          plant: async function brokenFile(root) {
            await writeFixtureFile({
              root,
              path: 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
              text: '{"target_folders": [}\n',
            },);
          },
          read: readRoundSeven,
        },);
        expect(broken.done,).toBe(false,);
        expect(broken.reason,).toContain('is not valid JSON',);
        expect(broken.reason,).toContain('the-group-of-each-target-folder.json',);
      },
    },),

    //endregion The group file itself

    //region A test target's file

    it({
      name: 'a test target\'s file that a decided row places, left at the path it stood at before the move, reads out of '
        + 'place',
      async fn() {
        /**
         The path the fixture's tree holds the test target root at.
         */
        const placed = `package/git-policy/cli/src/${FIRST_SHELF}/${TEST_TARGET_FOLDER}/${TEST_TARGET_MODULE}.rs`;
        /**
         The reading of an untouched copy, whose test target root stands where its decided row sends it.
         */
        const untouched = await withPlantedTree({
          name: 'round-seven-whole-path-target-at-its-row-',
          read: readRoundSeven,
        },);
        expect(untouched.done,).toBe(true,);
        /**
         The reading of a copy whose test target root stands at the path the manifest names, which is where it stood
         before the move.
         */
        const atItsOldPlace = await withPlantedTree({
          name: 'round-seven-whole-path-target-at-its-old-place-',
          plant: async function moved(root) {
            await moveAFile({
              root,
              from: placed,
              to: `package/git-policy/cli/src/${TEST_TARGET_OLD_PATH}`,
            },);
          },
          read: readRoundSeven,
        },);
        expect(atItsOldPlace.done,).toBe(false,);
        expect(atItsOldPlace.reason,).toContain('1 name no subject a file of their folder names',);
        expect(atItsOldPlace.reason,).toContain('1 stand at another folder than the one their placement names',);
      },
    },),

    //endregion A test target's file

    //region The whole fixture

    it({
      name: 'a fixture tree in which every file stands where its row and the group file say reads done, and one file '
        + 'moved back makes it not done',
      async fn() {
        /**
         The reading of an untouched copy, every one of whose files stands where its row and the group file say.
         */
        const untouched = await withPlantedTree({
          name: 'round-seven-whole-path-every-file-in-place-',
          read: readRoundSeven,
        },);
        expect(untouched.done,).toBe(true,);
        expect(untouched.read.count,).toBe(5,);
        expect(untouched.reason,).toContain('every one of the 5 release files stands at the whole path its placement names',);
        expect(untouched.reason,).toContain('no release file stands under the level native/',);
        /**
         The reading of a copy whose one program file stands where it stood before the move.
         */
        const oneMovedBack = await withPlantedTree({
          name: 'round-seven-whole-path-one-file-moved-back-',
          plant: async function moved(root) {
            await moveAFile({
              root,
              from: `package/git-policy/cli/src/${SECOND_SHELF}/${OTHER_PROGRAM_FOLDER}/another_module.rs`,
              to: 'package/git-policy/cli/src/native/start/another_module.rs',
            },);
          },
          read: readRoundSeven,
        },);
        expect(oneMovedBack.done,).toBe(false,);
        expect(oneMovedBack.reason,).toContain('1 of 5 release files stand at another path than the whole path their '
          + 'placement names: native/start/another_module.rs',);
        expect(oneMovedBack.reason,).toContain('1 of them stand under the level native/',);
      },
    },),

    //endregion The whole fixture

    //region The crate's root, and the level the data spells

    it({
      name: 'a row that spells the level `native/` above the crate\'s root files keeps the line not done while one of them '
        + 'stands there, and the line says how many files stand under that level',
      async fn() {
        /**
         The reading of a copy whose data spells the level above the crate's root module and whose tree has no level.
         */
        const reading = await withPlantedTree({
          name: 'round-seven-whole-path-a-root-file-under-the-level-',
          plant: async function planted(root) {
            await writeFixtureFile({
              root,
              path: 'package/git-policy/cli/layout-placement/decided/native__root.json',
              text: `${JSON.stringify(
                {
                  'native/lib.rs': {
                    crate: 'cli',
                    folder: '',
                    file: 'lib',
                    why: 'The fixture\'s crate root module keeps the row it was written with, level and all.',
                  },
                },
                undefined,
                2,
              )}\n`,
            },);
            await writeFixtureFile({
              root,
              path: 'package/git-policy/cli/src/native/lib.rs',
              text: '//! The crate root module, left under the level the row spells.\n\npub const ROOT: u8 = 1;\n',
            },);
          },
          read: readRoundSeven,
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 of 6 release files stand at another path than the whole path their '
          + 'placement names: native/lib.rs',);
        expect(reading.reason,).toContain('1 of them stand under the level native/ the plan\'s data spells its paths '
          + 'with, and were compared with the path one level up',);
      },
    },),

    //endregion The crate's root, and the level the data spells
  ],
},);
