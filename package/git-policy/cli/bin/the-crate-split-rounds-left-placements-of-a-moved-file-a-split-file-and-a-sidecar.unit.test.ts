/**
 The planted controls of where the split's reading places a file: a file the move already renamed, a file split from a
 module of its own folder, a file split from a module that stands in another folder, and a sidecar that follows a subject
 a decided row places.

 Each case reads one fixture tree of this file's own, made in a temporary folder under the place every agent run keeps its
 scratch (`AGENTS.md` rule `THR`), and each is red by name on the reading that stood before this one.

 Two readings this round adds are imported where a case needs them, not at the top of the file: a case on code that has no
 such reading then fails by its own name and says what is missing, instead of taking the whole file down before any case
 runs. `placementsToldTheTreeOf` and `theFaultsOf` are those two doors, and each states the reading it could not find.
 */
import {
  mkdir,
  mkdtempDisposable,
  rm,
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

import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import type { PlacementData, } from './the-crate-split-rounds-left-data-shapes.ts';
import type { PlacementFaults, } from './the-crate-split-rounds-left-placement-faults.ts';
import { roundFive, } from './the-crate-split-rounds-left-round-five.ts';
import {
  type Placements,
  placementsIn,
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
 The library the fixture's lifted list names, whose folder a moved file's decided row sends it to.
 */
const LIFTED_LIBRARY = 'a-lifted-library';

/**
 The row the fixture's planning data holds for a module whose file the move renamed: the row is keyed by the module the
 file came from and sends a file to the folder the tree already holds it in.

 This is the shape the `policy/` folder's move left: seventeen release files stood at their row's destination under the
 file name the row gives them, and a reading that asks only the row's own key found no placement for any of them.
 */
const MOVED_BY_A_PLANNING_ROW = 'policy_events';

/**
 The file the row above sends, which the fixture's tree already holds at its destination.
 */
const MOVED_BY_A_PLANNING_ROW_FILE = 'events_of_a_policy_pass';

/**
 The folder the row above sends the file to, which is where the tree holds it.
 */
const MOVED_BY_A_PLANNING_ROW_FOLDER = 'running_policies';

/**
 The decided row of a module the move renamed: the row is keyed by the path the file came from and sends it to the folder
 the tree holds it in.
 */
const MOVED_BY_A_DECIDED_ROW_KEY = 'native/policy/old_name.rs';

/**
 The folder the decided row above sends the file to, which is where the tree holds it.
 */
const MOVED_BY_A_DECIDED_ROW_FOLDER = 'the_built_in';

/**
 The file name the decided row above gives the file, which is the name it has where it stands.
 */
const MOVED_BY_A_DECIDED_ROW_FILE = 'new_name';

/**
 The placed module the fixture keeps in a folder of its own, whose row a file split from it in another folder must not
 join.

 The plan places a ZFS module called `holder_scan` in `native/clone_holder_scan`, and the file the tree holds in
 `native/lock` whose name begins with that module's stood at that module's target for that reason.
 */
const PLACED_MODULE_IN_ANOTHER_FOLDER = 'holder_scan';

/**
 The file split from that module's name, which stands in a folder the module does not stand in.
 */
const SPLIT_ACROSS_FOLDERS = 'native/lock/holder_scan_evidence.rs';

/**
 The decided row of the file above, which is the last source the placement guide names and the one the reading must reach
 when the split rule does not join a module of the file's own folder.
 */
const SPLIT_ACROSS_FOLDERS_ROW = {
  crate: LIFTED_LIBRARY,
  folder: 'which_programs_are_running',
  file: 'holder_scan_evidence',
};

/**
 The placed module the fixture keeps in the same folder as the file split from it.
 */
const PLACED_MODULE_IN_ITS_OWN_FOLDER = 'a_placed_module';

/**
 The folder both of them stand in, which the split rule's target must be.
 */
const OWN_FOLDER = 'the_same_folder';

/**
 The file split from the placed module beside it, whose name begins with that module's.
 */
const SPLIT_IN_ITS_OWN_FOLDER = `${OWN_FOLDER}/${PLACED_MODULE_IN_ITS_OWN_FOLDER}_the_words`;

/**
 The subject a decided row places and no planning row does, which is the shape the two sidecars of 2026-12-07 followed.
 */
const SUBJECT_PLACED_BY_A_DECIDED_ROW = 'native/testing/run_progress.rs';

/**
 The row the fixture's decided data holds for that subject.
 */
const SUBJECT_PLACED_BY_A_DECIDED_ROW_ROW = {
  crate: 'disposable-test-folders',
  folder: 'watching_a_test_run',
  file: 'run_progress',
};

/**
 The sidecar that follows that subject.
 */
const SIDECAR_OF_A_PLACED_SUBJECT = 'native/testing/run_progress_tests.rs';

/**
 The subject the move renamed, whose own row is keyed by the path it came from.
 */
const MOVED_SUBJECT = 'native/testing/moved_subject.rs';

/**
 The row the fixture's decided data holds for that subject.
 */
const MOVED_SUBJECT_ROW = {
  crate: 'cli',
  folder: 'testing',
  file: 'moved_subject',
};

/**
 The sidecar that follows the moved subject.
 */
const SIDECAR_OF_A_MOVED_SUBJECT = 'native/testing/moved_subject_tests.rs';

/**
 The sidecar no file of its folder names, which has no subject to follow.
 */
const SIDECAR_WITHOUT_A_SUBJECT = 'native/testing/no_subject_here_tests.rs';

/**
 The planning row whose module the tree does not hold and whose destination no file stands at.
 */
const ROW_AT_NEITHER_END = 'a_module_no_file_holds';

/**
 The decided row whose path the tree does not hold and whose destination no file stands at.
 */
const DECIDED_ROW_AT_NEITHER_END_KEY = 'native/gone/a_file.rs';

/**
 The place two of the fixture's planning rows send a file to.
 */
const PLACE_TWO_ROWS_NAME = 'the_shared_place/the_file_both_names';

/**
 The file that stands at that place, which no single row can be said to place.
 */
const FILE_AT_THE_SHARED_PLACE = 'native/the_shared_place/the_file_both_names.rs';

/**
 The file a planning row of the fixture places by its own module's name, which every case reads beside the one it plants.
 */
const PLACED_BY_ITS_OWN_MODULE = 'native/watching_a_program/a_module_of_a_library.rs';

/**
 The plan's placement data as the fixture holds it: the rows each case is about, and the two rows that name one place.
 */
const FIXTURE_PLACEMENTS = JSON.stringify(
  {
    after_the_reformat: {
      placements: {
        [MOVED_BY_A_PLANNING_ROW]: [
          'cli',
          MOVED_BY_A_PLANNING_ROW_FOLDER,
          MOVED_BY_A_PLANNING_ROW_FILE,
        ],
        [PLACED_MODULE_IN_ANOTHER_FOLDER]: [
          'cli',
          'finding_who_holds_a_zfs_clone_folder',
          PLACED_MODULE_IN_ANOTHER_FOLDER,
        ],
        [PLACED_MODULE_IN_ITS_OWN_FOLDER]: [
          'cli',
          OWN_FOLDER,
          PLACED_MODULE_IN_ITS_OWN_FOLDER,
        ],
        a_module_of_a_library: [
          LIFTED_LIBRARY,
          'watching_a_program',
          'a_module_of_a_library',
        ],
        [ROW_AT_NEITHER_END]: [
          'cli',
          'a_folder_no_file_stands_in',
          ROW_AT_NEITHER_END,
        ],
        first_row_to_one_place: [
          'cli',
          'the_shared_place',
          'the_file_both_names',
        ],
        second_row_to_one_place: [
          'cli',
          'the_shared_place',
          'the_file_both_names',
        ],
      },
      folder_placement: {},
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
 One decided row, written as `layout-placement/decided/` writes it.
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
  'native__lock.json': {
    [SPLIT_ACROSS_FOLDERS]: decidedRowOf(SPLIT_ACROSS_FOLDERS_ROW,),
  },
  'native__policy.json': {
    [MOVED_BY_A_DECIDED_ROW_KEY]: decidedRowOf({
      crate: 'cli',
      folder: MOVED_BY_A_DECIDED_ROW_FOLDER,
      file: MOVED_BY_A_DECIDED_ROW_FILE,
    },),
  },
  'native__gone.json': {
    [DECIDED_ROW_AT_NEITHER_END_KEY]: decidedRowOf({
      crate: 'cli',
      folder: 'a_folder_no_file_stands_in',
      file: 'a_file',
    },),
  },
  'native__testing.json': {
    [SUBJECT_PLACED_BY_A_DECIDED_ROW]: decidedRowOf(SUBJECT_PLACED_BY_A_DECIDED_ROW_ROW,),
    [MOVED_SUBJECT]: decidedRowOf(MOVED_SUBJECT_ROW,),
  },
};

/**
 The decided rows the fixture holds, keyed by their paths, as one object a case can read.
 */
const FIXTURE_DECIDED_ROWS: Readonly<Record<string, object>> = {
  ...FIXTURE_DECIDED['native__lock.json' as keyof typeof FIXTURE_DECIDED],
  ...FIXTURE_DECIDED['native__policy.json' as keyof typeof FIXTURE_DECIDED],
  ...FIXTURE_DECIDED['native__gone.json' as keyof typeof FIXTURE_DECIDED],
  ...FIXTURE_DECIDED['native__testing.json' as keyof typeof FIXTURE_DECIDED],
};

/**
 A Rust module the fixture holds, with the one line a reading of a `#[path]` attribute could mistake for a declaration.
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
      path: `package/git-policy/cli/src/${MOVED_BY_A_PLANNING_ROW_FOLDER}/${MOVED_BY_A_PLANNING_ROW_FILE}.rs`,
      text: moduleText({},),
    },
    {
      path: 'package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/scanning_for_holders_and_reading_the_answer_back/holder_scan.rs',
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SPLIT_ACROSS_FOLDERS}`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${OWN_FOLDER}/${PLACED_MODULE_IN_ITS_OWN_FOLDER}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SPLIT_IN_ITS_OWN_FOLDER}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${MOVED_BY_A_DECIDED_ROW_FOLDER}/${MOVED_BY_A_DECIDED_ROW_FILE}.rs`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SUBJECT_PLACED_BY_A_DECIDED_ROW}`,
      text: moduleText({ declares: 'run_progress_tests.rs', },),
    },
    {
      path: `package/git-policy/cli/src/${SIDECAR_OF_A_PLACED_SUBJECT}`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${MOVED_SUBJECT}`,
      text: moduleText({ declares: 'moved_subject_tests.rs', },),
    },
    {
      path: `package/git-policy/cli/src/${SIDECAR_OF_A_MOVED_SUBJECT}`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${SIDECAR_WITHOUT_A_SUBJECT}`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${FILE_AT_THE_SHARED_PLACE}`,
      text: moduleText({},),
    },
    {
      path: `package/git-policy/cli/src/${PLACED_BY_ITS_OWN_MODULE}`,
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
 What one case reads: the placing of one file, in a tree this file made for it.
 */
type CaseTree = {
  readonly root: string;
  readonly sources: CrateSources;
  readonly sourceRoot: string;
  readonly placements: Placements;
};

/**
 Make the fixture tree once, in a folder of its own.

 @returns the tree's root, in a folder this file's own scope removes when it ends
 */
async function makeFixture(): Promise<string> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    'split-left-placement-cases-',
  ),);
  /**
   The tree's root, which the caller reads before this scope's folder is removed: every case copies what it needs.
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
  /**
   The copy every case reads, made before the scope's folder goes.

   The folder stands at one path for every run, so it is emptied first: a fixture of an earlier version left `testing/`
   files beside this version's `native/testing/` ones, and the mover refuses a sidecar two files declare by name, which a
   run then met as a fault of the reading rather than of the tree it read.
   */
  const kept = join(
    scratchParent,
    'split-left-placement-tree',
  );
  await rm(kept, { recursive: true, force: true, },);
  await mkdir(kept, { recursive: true, },);
  await Promise.all(fixtureFiles()
    .map(async function copied(file) {
      await writeFixtureFile({
        root: kept,
        path: file.path,
        text: file.text,
      },);
    },),);
  return kept;
}

/**
 The fixture tree every case reads, made once so the cases pay for one tree.

 The folder it stands in is left to the account's own cleanup of `~/temp`, which expires a day after its last change
 (`AGENTS.md` rule `SXD`).
 */
const fixtureRoot = await makeFixture();

/**
 The placing of one file, told the tree the placement guide asks a reading for.

 @param root - the fixture's root

 @param pathUnderSource - the file's path under the crate's `src` folder

 @returns where the plan puts the file and the rule that placed it
 */
async function placedIn({
  root,
  pathUnderSource,
}: {
  readonly root: string;
  readonly pathUnderSource: string;
},): Promise<CaseTree & {
  readonly row?: {
    readonly crate: string;
    readonly folder: string;
    readonly file: string
  };
  readonly rule?: string
}> {
  /**
   The crate's sources, walked once for this case.
   */
  const sources = await readCrateSources({ root, },);
  /**
   The folder those sources start under.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   The plan's placement data, as the fixture writes it.
   */
  const data = await placementDataOf({ root, },);
  /**
   The reading of one file's place, read from the module the round changes.

   The module is read here rather than at the top of the file so that this file runs on a reading that has no tree: a case
   then fails by its own name on the placement it expected and got, which is what a planted case is for, instead of
   taking the whole file down before any case runs.
   */
  const reading = await import('./the-crate-split-rounds-left-placements.ts',);
  /**
   The placing of one file, told the tree when the reading can be told it, and read without one otherwise.
   */
  const placements: Placements = reading.placementTreeOf === undefined
    ? placementsIn({ data, },)
    : placementsIn({
      data,
      tree: reading.placementTreeOf({
        sources,
        sourceRoot,
      },),
    },);
  /**
   What this file's own place is.
   */
  const answer = placements.rowOf(pathUnderSource,);
  return {
    root,
    sources,
    sourceRoot,
    placements,
    ...(answer.row === undefined ? {} : { row: answer.row, }),
    ...(answer.rule === undefined ? {} : { rule: answer.rule, }),
  };
}

/**
 Make a copy of the fixture tree whose list of lifted libraries holds no JSON.

 The copy stands in a folder of its own under the same place as the fixture, and this file's scope leaves it to the
 account's cleanup of `~/temp`, which expires a day after its last change (`AGENTS.md` rule `SXD`).

 @returns the copy's root

 @example
 ```ts
 const root = await aTreeWithABrokenListOfLiftedLibraries();
 ```
 */
async function aTreeWithABrokenListOfLiftedLibraries(): Promise<string> {
  /**
   The copy's root, named for what it holds.
   */
  const root = join(
    scratchParent,
    'split-left-placement-tree-with-a-broken-list-of-lifted-libraries',
  );
  await Promise.all(fixtureFiles()
    .map(async function written(file) {
      await writeFixtureFile({
        root,
        path: file.path,
        text: file.text,
      },);
    },),);
  await writeFixtureFile({
    root,
    path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
    text: '# a list of lifted libraries that no reading can parse\n',
  },);
  return root;
}

/**
 The reading of the faults of the plan's data, which a case on an older reading cannot import.

 @returns the function that reads the faults, and no function at all when the module exports none

 @throws Error when the module could not be loaded
 */
async function theFaultsFunction(): Promise<{
  readonly faultsOf?: (options: {
    readonly data: PlacementData;
    readonly pathsUnderSource: readonly string[];
  }) => PlacementFaults
}> {
  try {
    return await import('./the-crate-split-rounds-left-placement-faults.ts',);
  }
  catch (error) {
    throw new Error(
      'the reading of a placement cannot name a fault of the plan\'s data: the module that reads the faults could not '
        + `be loaded, and it answered \`${caughtValueText(error,)}\``,
      { cause: error, },
    );
  }
}

/**
 The two faults of the plan's data, read from the fixture.

 @returns the rows at neither end and the places two rows name, and nothing when the reading is absent

 @throws Error when the reading this round adds is not in the module it is read from
 */
async function theFaultsOf(): Promise<{
  readonly rowsAtNeitherEnd: readonly {
    readonly kind: string;
    readonly key: string
  }[];
  readonly placesTwoRowsName: readonly {
    readonly place: string;
    readonly rows: readonly string[]
  }[];
}> {
  /**
   The reading of the faults, which a case on an older reading cannot import.
   */
  const { faultsOf, } = await theFaultsFunction();
  if (faultsOf === undefined) {
    throw new Error(
      'the reading of a placement cannot name a fault of the plan\'s data: '
        + 'the-crate-split-rounds-left-placement-faults.ts exports no faultsOf',
    );
  }
  /**
   The crate's sources of the fixture tree.
   */
  const sources = await readCrateSources({ root: fixtureRoot, },);
  /**
   The folder those sources start under.
   */
  const sourceRoot = sourceRootOf({ root: fixtureRoot, },);
  return faultsOf({
    data: await placementDataOf({ root: fixtureRoot, },),
    pathsUnderSource: sources.sources
      .map(function under(file) {
        return file.slice(sourceRoot.length + 1,);
      },),
  },);
}

await describe({
  name: 'the planted controls of a moved file, a split file and a sidecar',
  children: [
    //region A file the move already renamed

    it({
      name: 'a file standing where a planning row sends it is placed by that row',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: `${MOVED_BY_A_PLANNING_ROW_FOLDER}/${MOVED_BY_A_PLANNING_ROW_FILE}.rs`,
        },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: MOVED_BY_A_PLANNING_ROW_FOLDER,
          file: MOVED_BY_A_PLANNING_ROW_FILE,
        },);
        expect(answer.rule,).toBe('the planning row whose file stands where this one stands',);
      },
    },),

    it({
      name: 'a file standing where a decided row sends it is placed by that row',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: `${MOVED_BY_A_DECIDED_ROW_FOLDER}/${MOVED_BY_A_DECIDED_ROW_FILE}.rs`,
        },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: MOVED_BY_A_DECIDED_ROW_FOLDER,
          file: MOVED_BY_A_DECIDED_ROW_FILE,
        },);
        expect(answer.rule,).toBe('the decided row whose file stands where this one stands',);
      },
    },),

    //endregion A file the move already renamed

    //region A file split from a module

    it({
      name: 'the split rule joins a placed module standing in the file\'s own source folder',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: `${SPLIT_IN_ITS_OWN_FOLDER}.rs`,
        },);
        expect(answer.row,).toEqual({
          crate: 'cli',
          folder: OWN_FOLDER,
          file: `${PLACED_MODULE_IN_ITS_OWN_FOLDER}_the_words`,
        },);
        expect(answer.rule,).toBe(`the split rule, joining ${PLACED_MODULE_IN_ITS_OWN_FOLDER}`,);
      },
    },),

    it({
      name: 'the split rule does not join a placed module standing in another source folder, so the file\'s decided '
        + 'row places it',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: SPLIT_ACROSS_FOLDERS,
        },);
        expect(answer.row,).toEqual(SPLIT_ACROSS_FOLDERS_ROW,);
        expect(answer.rule,).toBe('the decided row at its path',);
      },
    },),

    //endregion A file split from a module

    //region A sidecar

    it({
      name: 'a sidecar follows a subject that a decided row places and no planning row does',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: SIDECAR_OF_A_PLACED_SUBJECT,
        },);
        expect(answer.row,).toEqual({
          crate: SUBJECT_PLACED_BY_A_DECIDED_ROW_ROW.crate,
          folder: SUBJECT_PLACED_BY_A_DECIDED_ROW_ROW.folder,
          file: `${SUBJECT_PLACED_BY_A_DECIDED_ROW_ROW.file}_tests`,
        },);
        expect(answer.rule,).toBe('the sidecar rule, following its subject',);
      },
    },),

    it({
      name: 'a sidecar follows a subject that stands where its own row sends it',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: SIDECAR_OF_A_MOVED_SUBJECT,
        },);
        expect(answer.row,).toEqual({
          crate: MOVED_SUBJECT_ROW.crate,
          folder: MOVED_SUBJECT_ROW.folder,
          file: `${MOVED_SUBJECT_ROW.file}_tests`,
        },);
        expect(answer.rule,).toBe('the sidecar rule, following its subject',);
      },
    },),

    it({
      name: 'a sidecar whose subject no file of its folder names has no placement',
      async fn() {
        /**
         The one file the case is about.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: SIDECAR_WITHOUT_A_SUBJECT,
        },);
        expect(answer.row,).toBeUndefined();
        expect(answer.rule,).toBeUndefined();
      },
    },),

    //endregion A sidecar

    //region The rows of the plan's data

    it({
      name: 'a file its own module\'s row places keeps that row',
      async fn() {
        /**
         The one file the case is about, which every case above reads beside.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: PLACED_BY_ITS_OWN_MODULE,
        },);
        expect(answer.row,).toEqual({
          crate: LIFTED_LIBRARY,
          folder: 'watching_a_program',
          file: 'a_module_of_a_library',
        },);
        expect(answer.rule,).toBe('the planning row of its module',);
      },
    },),

    it({
      name: 'a row whose file stands at neither end is named apart from the rows that place a file',
      async fn() {
        /**
         The faults the reading names.
         */
        const faults = await theFaultsOf();
        /**
         The keys of the rows at neither end, which the case is about.
         */
        const keys = faults.rowsAtNeitherEnd
          .map(function keyOf(one) {
            return `${one.kind}:${one.key}`;
          },);
        expect(keys,).toContain(`planning:${ROW_AT_NEITHER_END}`,);
        expect(keys,).toContain(`decided:${DECIDED_ROW_AT_NEITHER_END_KEY}`,);
        expect(keys,).not.toContain('planning:a_module_of_a_library',);
        expect(keys,).not.toContain(`planning:${PLACED_MODULE_IN_ITS_OWN_FOLDER}`,);
      },
    },),

    it({
      name: 'two rows that send two files to one place leave the file unplaced and are named as a fault of the data',
      async fn() {
        /**
         The faults the reading names.
         */
        const faults = await theFaultsOf();
        /**
         The fault of the one place two rows name.
         */
        const shared = faults.placesTwoRowsName
          .find(function isTheSharedPlace(one) {
            return one.place === PLACE_TWO_ROWS_NAME;
          },);
        expect(shared,).toBeDefined();
        expect(shared?.rows,).toEqual([
          'planning:first_row_to_one_place',
          'planning:second_row_to_one_place',
        ],);
        /**
         The one file that stands at that place, which no single row can be said to place.
         */
        const answer = await placedIn({
          root: fixtureRoot,
          pathUnderSource: FILE_AT_THE_SHARED_PLACE,
        },);
        expect(answer.row,).toBeUndefined();
      },
    },),

    //endregion The rows of the plan's data

    //region The list of lifted libraries

    it({
      name: 'round 5 names the list of lifted libraries it could not read, and counts no library file',
      async fn() {
        /**
         A copy of the fixture tree whose list of lifted libraries is not JSON.
         */
        const root = await aTreeWithABrokenListOfLiftedLibraries();
        /**
         Round 5's reading of that tree.
         */
        const reading = await roundFive({
          root,
          sources: await readCrateSources({ root, },),
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(0,);
        expect(reading.reason,).toContain('the-libraries-the-split-lifts.json',);
        expect(reading.reason,).toContain('is not valid JSON',);
      },
    },),

    //endregion The list of lifted libraries
  ],
},);
