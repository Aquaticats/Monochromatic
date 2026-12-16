/**
 The planted controls of where the split's reading places a file that stands one level up from the path the plan's data
 spells it with.

 The plan's rows are the record of a move and are not rewritten when the level above the crate's sources leaves the tree: a
 decided row is keyed `native/<folder>/<file>.rs`, a source folder's one target is keyed `native/<folder>`, and a file that
 stands at `<folder>/<file>.rs` under the source root is the file those keys name
 (`package/git-policy/cli/layout-placement/README.md`, "Where a file's placement comes from";
 `the-crate-split-rounds-left-level-a-data-path-carries.ts`).

 Every case reads one fixture tree of this file's own, made in a temporary folder under the place every agent run keeps its
 scratch (`AGENTS.md` rule `THR`). The tree stands one level up, as the tree stands once the level has left it, and the
 plan's data beside it still spells every path under the level.

 Two cases read a state a reading must not answer: the same path standing both under the level and one level up, where one
 key of the data would name two files.
 */
import {
  mkdir,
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

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { PlacementRow, } from './the-crate-split-rounds-left-data-shapes.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import { roundSeven, } from './the-crate-split-rounds-left-round-seven.ts';
import {
  type Placements,
  placementsIn,
  placementTreeOf,
} from './the-crate-split-rounds-left-placements.ts';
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
 The level the plan's data spells every path with, copied from the keys of `layout-placement/decided/native.json`, which
 spell `native/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_budget_trace.rs` and the paths beside it.
 */
const LEVEL = 'native';

/**
 The library the fixture's lifted list names, which no case's row sends a file to.
 */
const LIFTED_LIBRARY = 'a-lifted-library';

/**
 The folder and the file a decided row names by their path under the level, and the folder that row sends the file to.

 The file stands one level up, at `<folder>/<file>.rs`, so the row's key is the only place the level stands.
 */
const DECIDED_FOLDER = 'a_folder_a_row_names';
const DECIDED_FILE = 'a_file_a_row_names';
const DECIDED_TARGET = 'the_folder_the_row_sends_it_to';

/**
 The row the fixture's decided data holds for that file.
 */
const DECIDED_ROW = {
  crate: 'cli',
  folder: DECIDED_TARGET,
  file: DECIDED_FILE,
};

/**
 The folder the plan's data gives one target, its file, and the folder that target names.
 */
const ONE_TARGET_FOLDER = 'a_folder_with_one_target';
const ONE_TARGET_FILE = 'a_file_of_a_folder_with_one_target';
const ONE_TARGET = 'the_target_that_folder_has';

/**
 The placed module whose file stands one level up, the folder it stands in, and the file split from its name.
 */
const SPLIT_PARENT = 'a_placed_module';
const SPLIT_FOLDER = 'a_folder_whose_module_split';
const SPLIT_CHILD = `${SPLIT_PARENT}_the_words`;

/**
 The folder that target names, which is where the file split from that module goes.
 */
const SPLIT_TARGET = 'the_folder_the_split_module_goes_to';

/**
 The subject a decided row places, the sidecar that follows it, and the folder that row sends it to.
 */
const SUBJECT_FOLDER = 'a_folder_with_a_sidecar';
const SUBJECT = 'the_subject_of_a_sidecar';
const SIDECAR = `${SUBJECT}_tests`;
const SUBJECT_TARGET = 'where_the_subject_goes';

/**
 The file name and folder a decided row gives a file, and the path that row is keyed by.

 The tree holds the file at the path that row sends it to, which is the other end of the row.
 */
const MOVED_OLD_FOLDER = 'where_the_moved_file_came_from';
const MOVED_OLD_NAME = 'the_old_name_of_a_moved_file';
const MOVED_TARGET = 'the_folder_a_file_already_stands_in';
const MOVED_NEW_NAME = 'the_new_name_of_a_moved_file';

/**
 The folder and the file name a file stands under twice: once under the level, once one level up.

 A decided row is keyed by the level-bearing path, which then names two standing files.
 */
const TWICE_FOLDER = 'a_folder_a_file_stands_in_twice';
const TWICE_FILE = 'a_file_that_stands_twice';
const TWICE_TARGET = 'where_that_row_sends_it';

/**
 The plan's placement data as the fixture holds it: the row of the module that splits, and the one target of a folder.
 */
const FIXTURE_PLACEMENTS = JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        [SPLIT_PARENT]: [
          'cli',
          SPLIT_TARGET,
          SPLIT_PARENT,
        ],
      },
      folder_placement: {
        /**
         The one target the folder has, with the count the mover's own reading of this data keeps beside each target: a
         folder row without it is one the move refuses to read, and a reading of one file's place that is asked for the
         mover's rule needs the same data the move reads.
         */
        [`${LEVEL}/${ONE_TARGET_FOLDER}`]: [
          {
            target: `cli/${ONE_TARGET}`,
            files: 1,
          },
        ],
      },
    },
  },
  undefined,
  2,
);

/**
 The fixture's decision about its libraries, which every reading of a placement is handed.
 */
const FIXTURE_LIFTED_LIBRARIES = JSON.stringify(
  {
    'lifted, in the order of the lifts': [LIFTED_LIBRARY,],
    'folded into the program': [],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
);

/**
 The program's manifest, which round 7 reads for the test targets it names.

 The paths are the level-less ones, as the manifest spells them once the level has left the crate, and no `[[test]]`
 section stands here: a case that needs a test target names one.
 */
const FIXTURE_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"
edition = "2024"

[lib]
name = "git_policy_cli"
path = "src/lib.rs"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"
`;

/**
 One decided row, written as `layout-placement/decided/` writes it.

 @param row - the crate, target folder and file name the row names

 @returns the row as one object of the four strings a decided row holds
 */
function decidedRowOf(row: {
  readonly crate: string;
  readonly folder: string;
  readonly file: string;
},): object {
  return {
    ...row,
    why: 'The fixture decides this row, and no case reads the sentence.',
  };
}

/**
 The fixture's decided rows, one file for each source folder they name.
 */
const FIXTURE_DECIDED: Readonly<Record<string, object>> = {
  [`${LEVEL}__${DECIDED_FOLDER}.json`]: {
    [`${LEVEL}/${DECIDED_FOLDER}/${DECIDED_FILE}.rs`]: decidedRowOf(DECIDED_ROW,),
  },
  [`${LEVEL}__${SUBJECT_FOLDER}.json`]: {
    [`${LEVEL}/${SUBJECT_FOLDER}/${SUBJECT}.rs`]: decidedRowOf({
      crate: 'cli',
      folder: SUBJECT_TARGET,
      file: SUBJECT,
    },),
  },
  [`${LEVEL}__${MOVED_OLD_FOLDER}.json`]: {
    [`${LEVEL}/${MOVED_OLD_FOLDER}/${MOVED_OLD_NAME}.rs`]: decidedRowOf({
      crate: 'cli',
      folder: MOVED_TARGET,
      file: MOVED_NEW_NAME,
    },),
  },
  [`${LEVEL}__${TWICE_FOLDER}.json`]: {
    [`${LEVEL}/${TWICE_FOLDER}/${TWICE_FILE}.rs`]: decidedRowOf({
      crate: 'cli',
      folder: TWICE_TARGET,
      file: TWICE_FILE,
    },),
  },
};

/**
 A Rust module the fixture holds, with the one line a reading of a `#[path]` attribute could mistake for a declaration.

 @param declares - the file name the module declares as its sidecar, and the empty text for a module that names none

 @returns the module's whole text
 */
function moduleText({ declares, }: {
  readonly declares?: string;
},): string {
  /**
   The line a subject writes to name its sidecar, and an empty text when it names none.
   */
  const declaration = declares === undefined ? '' : `#[path = "${declares}"]\n`;
  return `//! A module of the fixture tree.\n\n${declaration}pub const ONE: u8 = 1;\n`;
}

/**
 Every file the fixture tree holds, in the order they are written.

 @returns each file's path under the fixture's root, and its text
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
      path: 'package/git-policy/cli/Cargo.toml',
      text: FIXTURE_MANIFEST,
    },
    ...Object.entries(FIXTURE_DECIDED,)
      .map(function decidedFile(one) {
        return {
          path: `package/git-policy/cli/layout-placement/decided/${one[0]}`,
          text: JSON.stringify(
            one[1],
            undefined,
            2,
          ),
        };
      },),
    {
      path: `package/git-policy/cli/src/${DECIDED_FOLDER}/${DECIDED_FILE}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${ONE_TARGET_FOLDER}/${ONE_TARGET_FILE}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SPLIT_FOLDER}/${SPLIT_PARENT}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SPLIT_FOLDER}/${SPLIT_CHILD}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SUBJECT_FOLDER}/${SUBJECT}.rs`,
      text: moduleText({ declares: `${SIDECAR}.rs`, },),
    },
    {
      path: `package/git-policy/cli/src/${SUBJECT_FOLDER}/${SIDECAR}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${MOVED_TARGET}/${MOVED_NEW_NAME}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${TWICE_FOLDER}/${TWICE_FILE}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${LEVEL}/${TWICE_FOLDER}/${TWICE_FILE}.rs`,
      text: moduleText({},),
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
 Make the fixture tree, in a folder of its own under the place a run keeps its scratch.

 The folder is left to the account's own cleanup of `~/temp`, which expires a day after its last change
 (`AGENTS.md` rule `SXD`), because every case reads the same tree and a scope that removed it would take it from the
 cases beside it.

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
   The tree's root, named for what it holds and for the process that made it, so two runs of this file never read one
   tree.
   */
  const root = join(
    scratchParent,
    `split-left-placements-one-level-up-tree-${String(process.pid,)}`,
  );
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
 What placing one file answers: where the plan puts it, and which of the data's sources placed it.
 */
type PlacingOfAFile = {
  readonly row?: PlacementRow;
  readonly rule?: string;
};

/**
 The placing of one file, told the tree the placement guide asks a reading for.

 @param pathUnderSource - the file's path under the crate's `src` folder

 @returns where the plan puts the file and the rule that placed it

 @throws Error when the tree holds the same file under the level as well, which no placing can answer
 */
async function placedIn({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): Promise<PlacingOfAFile> {
  /**
   The crate's sources, walked once for this case.
   */
  const sources: CrateSources = await readCrateSources({ root: fixtureRoot, },);
  /**
   The folder those sources start under.
   */
  const sourceRoot = sourceRootOf({ root: fixtureRoot, },);
  /**
   The plan's placement data, as the fixture writes it.
   */
  const data = await placementDataOf({ root: fixtureRoot, },);
  /**
   The placing of one file, told the tree this fixture holds.
   */
  const placements: Placements = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  return placements.rowOf(pathUnderSource,);
}

/**
 What placing one file refused with, which is the empty text when it placed the file.

 @param pathUnderSource - the file's path under the crate's `src` folder

 @returns the refusal's words, and the empty text for a file the reading placed
 */
async function refusalOfAFile({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): Promise<string> {
  try {
    await placedIn({ pathUnderSource, },);
    return '';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

await describe({
  name: 'the planted controls of a file one level up from the path the plan spells',
  children: [
    //region A path a row or a rule of the data spells

    it({
      name: 'a decided row keyed under the level places the file standing one level up at that key',
      async fn() {
        /**
         The one file the case is about, which the row is keyed by with the level in front of its path.
         */
        const answer = await placedIn({ pathUnderSource: `${DECIDED_FOLDER}/${DECIDED_FILE}.rs`, },);
        expect(answer.row,).toEqual(DECIDED_ROW,);
        expect(answer.rule,).toBe('the decided row at its path',);
      },
    },),

    it({
      name: 'the one target a folder is keyed with under the level places the file standing one level up',
      async fn() {
        /**
         The one file the case is about, in the folder whose target the data spells with the level.
         */
        const answer = await placedIn({ pathUnderSource: `${ONE_TARGET_FOLDER}/${ONE_TARGET_FILE}.rs`, },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: ONE_TARGET,
          file: ONE_TARGET_FILE,
        },);
        expect(answer.rule,).toBe('the one target of its source folder',);
      },
    },),

    it({
      name: 'the split rule joins a placed module standing one level up in the file\'s own source folder',
      async fn() {
        /**
         The one file the case is about, whose name begins the placed module's and whose folder the tree spells without
         the level.
         */
        const answer = await placedIn({ pathUnderSource: `${SPLIT_FOLDER}/${SPLIT_CHILD}.rs`, },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: SPLIT_TARGET,
          file: SPLIT_CHILD,
        },);
        expect(answer.rule,).toBe(`the split rule, joining ${SPLIT_PARENT}`,);
      },
    },),

    it({
      name: 'a sidecar standing one level up follows a subject a decided row places by its path under the level',
      async fn() {
        /**
         The one file the case is about, whose subject the data spells with the level in front of its path.
         */
        const answer = await placedIn({ pathUnderSource: `${SUBJECT_FOLDER}/${SIDECAR}.rs`, },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: SUBJECT_TARGET,
          file: SIDECAR,
        },);
        expect(answer.rule,).toBe('the sidecar rule, following its subject',);
      },
    },),

    //endregion A path a row or a rule of the data spells

    //region The other end of a row

    it({
      name: 'a file standing one level up at the whole path its row sends it to is placed by that row',
      async fn() {
        /**
         The one file the case is about, which stands at the folder and under the name its row gives it.
         */
        const answer = await placedIn({ pathUnderSource: `${MOVED_TARGET}/${MOVED_NEW_NAME}.rs`, },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: MOVED_TARGET,
          file: MOVED_NEW_NAME,
        },);
        expect(answer.rule,).toBe('the decided row whose file stands where this one stands',);
      },
    },),

    it({
      name: 'a file standing under the level itself is placed by its own row as it was before the level left',
      async fn() {
        /**
         The one file the case is about, which stands where its own row's key says.
         */
        const answer = await placedIn({ pathUnderSource: `${LEVEL}/${TWICE_FOLDER}/${TWICE_FILE}.rs`, },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: TWICE_TARGET,
          file: TWICE_FILE,
        },);
        expect(answer.rule,).toBe('the decided row at its path',);
      },
    },),

    //endregion The other end of a row

    //region A path that stands twice

    it({
      name: 'one path standing both under the level and one level up is refused by name, and nothing is placed',
      async fn() {
        /**
         What the reading answered, which is nothing when it refused instead.
         */
        const refusal = await refusalOfAFile({ pathUnderSource: `${TWICE_FOLDER}/${TWICE_FILE}.rs`, },);
        expect(refusal,).toContain(`${LEVEL}/${TWICE_FOLDER}/${TWICE_FILE}.rs`,);
        expect(refusal,).toContain(`${TWICE_FOLDER}/${TWICE_FILE}.rs`,);
      },
    },),

    //endregion A path that stands twice

    //region The line of the round that reads a placement

    it({
      name: 'round 7 reads not done on a tree where one path stands twice, and names that path',
      async fn() {
        /**
         Round 7's reading of the fixture tree, which holds the same path both under the level and one level up.
         */
        const reading = await roundSeven({
          root: fixtureRoot,
          sources: await readCrateSources({ root: fixtureRoot, },),
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('stand both under the level',);
        expect(reading.reason,).toContain(`${TWICE_FOLDER}/${TWICE_FILE}.rs`,);
      },
    },),

    //endregion The line of the round that reads a placement
  ],
},);
