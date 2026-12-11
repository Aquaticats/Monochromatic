/**
 The record of the shelf each target folder stands under and of what it holds, checked against the four row sources it
 is written for.

 One case reads this checkout's record and the plan's data, and eleven cases read a fixture of this test's own with one
 fault planted in a copy of the record: a target folder the record has no row for, a row naming a folder no source
 holds, a group holding one folder only, a group one of whose children keeps the group's own name, a name that is no
 Rust module name, a target folder only a decided row names that the record leaves out, a target folder with no sentence
 of what it holds, one whose sentence is empty, one whose sentence is more than one, one whose sentence only repeats the
 folder's name, and one whose sentence is a placeholder naming nothing yet. `AGENTS.md` rule `THR` keeps the fixtures out
 of the real files, and rule `GFP` asks for a guard shown red: a run of this file with
 `THE_GROUP_OF_EACH_TARGET_FOLDER_PLANTED` naming one of the eleven faults plants it in the record the first case reads,
 so that case fails by the fault's own name.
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

import {
  THE_DECIDED_ROWS,
  THE_GROUP_FILE,
  THE_LIFTED_LIBRARIES,
  THE_PLACEMENT_DATA,
  TheGroupOfEachTargetFolderError,
  checkTheGroupOfThePlacementData,
  findingsOfTheGroup,
  readTheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';

/**
 The repository root this file stands in, five folders below the file itself.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const SCRATCH_PARENT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The eleven faults a run of this file may plant, each with the words the record must be refused with.

 The first case reads the planted record instead of this checkout's when the environment names one of these, which is how
 each refusal is shown red in a kept log rather than asserted in a green case alone.
 */
const PLANTED_FAULTS: ReadonlyMap<string, string> = new Map([
  ['a target folder with no row', 'has no row'],
  ['a row for a folder no source holds', 'names a target folder no row source holds'],
  ['a group holding one folder only', 'holds one folder only'],
  ['a group whose child keeps its shelf\'s name', 'holds a folder named for the group itself'],
  ['a name that is no Rust module name', 'is no Rust module name'],
  ['a target folder only a decided row names with no row', 'has no row'],
  ['a target folder with no sentence', 'holds no sentence saying what it holds'],
  ['a target folder whose sentence is empty', 'holds no sentence saying what it holds'],
  ['a target folder whose sentence is more than one', 'more than one sentence'],
  ['a target folder whose sentence only repeats its name', 'only repeat the folder\'s name'],
  ['a target folder whose sentence is a placeholder', 'in a placeholder sentence'],
],);

/**
 The environment name that plants one of the eleven faults in the record the first case reads.
 */
const PLANTED_FAULT_VARIABLE = 'THE_GROUP_OF_EACH_TARGET_FOLDER_PLANTED';

/**
 One shelf of a fixture's record, as the record writes it.
 */
type FixtureShelf = {
  kind: string;
  purpose: string;
  children: string[];
};

/**
 One target folder's row of a fixture's record, as the record writes it.
 */
type FixtureRow = {
  crate: string;
  folder: string;
  stands_under: string;
  why: string;
  what_it_holds?: string;
};

/**
 A fixture's record, of which a planted fault changes a shelf or a row by name.
 */
type FixtureRecord = {
  shelves: Record<string, FixtureShelf>;
  libraries: Record<string, unknown>;
  target_folders: Record<string, FixtureRow>;
};

/**
 One member an index of a fixture's record holds under a name a fault states.

 @param holder - the index to read

 @param key - the name the fault states

 @returns the member of that name

 @throws Error when the index holds no member of that name
 */
function requiredMember<Member>({ holder, key, }: {
  readonly holder: Readonly<Record<string, Member>>;
  readonly key: string;
},): Member {
  /**
   The member the index holds under that name.
   */
  const member = holder[key];
  if (member === undefined)
    throw new Error(`the fixture's record holds no ${key}`,);
  return member;
}

/**
 The record one fixture starts from: two shelves, one group of two folders and one entry of one folder, and a row for
 each of the three target folders the fixture's placement data names.
 */
const FIXTURE_RECORD = {
  shelves: {
    a_group_of_two_folders: {
      kind: 'group',
      purpose: 'Two fixture folders that do one job, and the folder a folded crate joins.',
      children: ['the_first_folder', 'the_folded_folder', 'the_second_folder',],
    },
    the_entry_folder: {
      kind: 'entry',
      purpose: 'One fixture folder that does a job of its own.',
      children: ['the_entry_folder',],
    },
    the_decided_folder: {
      kind: 'entry',
      purpose: 'One fixture folder that only a decided row sends a file to.',
      children: ['the_decided_folder',],
    },
  },
  libraries: {
    'a-fixture-library': {
      spelled_as: 'a_fixture_library',
      stands: 'lifted',
      holds_target_folders: true,
      why: 'The fixture lifts this library later and its one folder stands under its name until then.',
    },
    'a-folded-fixture': {
      spelled_as: 'a_folded_fixture',
      stands: 'folded into the program',
      holds_target_folders: true,
      why: 'The fixture folds this crate into the program and its one folder joins a shelf of the program.',
    },
  },
  target_folders: {
    'cli/the_first_folder': {
      crate: 'cli',
      folder: 'the_first_folder',
      stands_under: 'a_group_of_two_folders',
      why: 'The fixture places this folder in the group.',
      what_it_holds: 'One module of the fixture that does the first half of its job.',
    },
    'cli/the_second_folder': {
      crate: 'cli',
      folder: 'the_second_folder',
      stands_under: 'a_group_of_two_folders',
      why: 'The fixture places this folder in the group.',
      what_it_holds: 'One module of the fixture that does the other half of its job.',
    },
    'cli/the_entry_folder': {
      crate: 'cli',
      folder: 'the_entry_folder',
      stands_under: 'the_entry_folder',
      why: 'The fixture places this folder as an entry of one folder.',
      what_it_holds: 'One module of the fixture that does a job nothing else does.',
    },
    'cli/the_decided_folder': {
      crate: 'cli',
      folder: 'the_decided_folder',
      stands_under: 'the_decided_folder',
      why: 'The fixture holds this folder because a decided row sends a file to it.',
      what_it_holds: 'One module the fixture places by a decided row alone.',
    },
    'a-fixture-library/the_lifted_folder': {
      crate: 'a-fixture-library',
      folder: 'the_lifted_folder',
      stands_under: 'a_fixture_library',
      why: 'The fixture places this folder under the library it is lifted into.',
      what_it_holds: 'One module the fixture lifts out of the program into a library.',
    },
    'a-folded-fixture/the_folded_folder': {
      crate: 'a-folded-fixture',
      folder: 'the_folded_folder',
      stands_under: 'a_group_of_two_folders',
      why: 'The fixture places this folded crate\'s folder in a shelf of the program, because a folded crate is no folder of its own.',
      what_it_holds: 'One module of a crate the fixture folds into the program.',
    },
  },
};

/**
 The placement data one fixture writes, which names every target folder the fixture's record holds.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      the_first_module: ['cli', 'the_first_folder', 'the_first_module',],
      the_second_module: ['cli', 'the_second_folder', 'the_second_module',],
      the_entry_module: ['cli', 'the_entry_folder', 'the_entry_module',],
      the_lifted_module: ['a-fixture-library', 'the_lifted_folder', 'the_lifted_module',],
      the_folded_module: ['a-folded-fixture', 'the_folded_folder', 'the_folded_module',],
    },
    folder_placement: {},
    new_target_folders: {},
  },
};

/**
 The one decided row a fixture writes, which sends a file to a folder no rule of the fixture's placement data places.
 */
const FIXTURE_DECIDED = {
  'native/a_folder_of_decided_rows/the_decided_module.rs': {
    crate: 'cli',
    folder: 'the_decided_folder',
    file: 'the_decided_module',
    why: 'The fixture places this module by a decided row alone, so its folder is named by no rule of the data.',
  },
};

/**
 The lifts file one fixture writes.
 */
const FIXTURE_LIFTS = {
  'lifted, in the order of the lifts': ['a-fixture-library',],
  'folded into the program': ['a-folded-fixture',],
};

/**
 One fixture tree holding a placement data file, a lifted-libraries file, one decided row and a record.

 @param record - the record to write, which a case plants its fault in

 @returns the fixture's root and its one disposable folder

 @example
 ```ts
 const fixture = await makeFixture({ record: FIXTURE_RECORD });
 ```
 */
async function makeFixture({ record, }: {
  readonly record: unknown;
},): Promise<{ readonly root: string; }> {
  const folder = await mkdtempDisposable(join(
    SCRATCH_PARENT,
    'the-group-of-each-target-folder-',
  ),);
  /**
   Each folder a record file of the fixture is written into, once each.
   */
  const folders = new Set([THE_GROUP_FILE, THE_LIFTED_LIBRARIES, THE_PLACEMENT_DATA, `${THE_DECIDED_ROWS}/native.json`,]
    .map(function folderOf(path) {
      return dirname(path,);
    },),);
  await Promise.all([...folders,].map(async function makeFolder(one) {
    await mkdir(
      join(
        folder.path,
        one,
      ),
      { recursive: true, },
    );
  },),);
  await writeFile(
    join(
      folder.path,
      THE_GROUP_FILE,
    ),
    `${JSON.stringify(record, null, 2,)}\n`,
  );
  await writeFile(
    join(
      folder.path,
      THE_LIFTED_LIBRARIES,
    ),
    `${JSON.stringify(FIXTURE_LIFTS, null, 2,)}\n`,
  );
  await writeFile(
    join(
      folder.path,
      THE_PLACEMENT_DATA,
    ),
    `${JSON.stringify(FIXTURE_DATA, null, 2,)}\n`,
  );
  await writeFile(
    join(
      folder.path,
      THE_DECIDED_ROWS,
      'native.json',
    ),
    `${JSON.stringify(FIXTURE_DECIDED, null, 2,)}\n`,
  );
  return { root: folder.path, };
}

/**
 The fixture's record with the row of its second folder written again, which the faults about a sentence use.

 The row is rebuilt from the fixture's own constant rather than changed in a clone, so no member of a value the JSON
 read typed as `any` is read or written here.

 @param sentence - the sentence the row is to hold

 @returns the record a fixture writes

 @example
 ```ts
 const record = withTheSecondFoldersSentence({ sentence: '' });
 ```
 */
function withTheSecondFoldersSentence({ sentence, }: {
  readonly sentence: string;
},): Record<string, unknown> {
  /**
   The row of the second folder as the fixture writes it.
   */
  const row = FIXTURE_RECORD.target_folders['cli/the_second_folder'];
  return {
    ...FIXTURE_RECORD,
    target_folders: {
      ...FIXTURE_RECORD.target_folders,
      'cli/the_second_folder': {
        crate: row.crate,
        folder: row.folder,
        stands_under: row.stands_under,
        why: row.why,
        what_it_holds: sentence,
      },
    },
  };
}

/**
 The fixture's record with the sentence of its second folder left out.

 @returns the record a fixture writes

 @example
 ```ts
 const record = withoutTheSecondFoldersSentence();
 ```
 */
function withoutTheSecondFoldersSentence(): Record<string, unknown> {
  /**
   The row of the second folder as the fixture writes it.
   */
  const row = FIXTURE_RECORD.target_folders['cli/the_second_folder'];
  return {
    ...FIXTURE_RECORD,
    target_folders: {
      ...FIXTURE_RECORD.target_folders,
      'cli/the_second_folder': {
        crate: row.crate,
        folder: row.folder,
        stands_under: row.stands_under,
        why: row.why,
      },
    },
  };
}

/**
 A copy of the record with one fault planted in it.

 @param fault - the fault's name, one of the eleven this file plants

 @returns the record to write into a fixture

 @throws Error when the name is no fault this file plants

 @example
 ```ts
 const planted = plantedRecord({ fault: 'a group holding one folder only' });
 ```
 */
function plantedRecord({ fault, }: { readonly fault: string; },): Record<string, unknown> {
  /**
   The record as this file writes one, which each fault then changes in one place.
   */
  const record: FixtureRecord = structuredClone(FIXTURE_RECORD,);
  if (fault === 'a target folder with no row') {
    delete record.target_folders['cli/the_second_folder'];
    return record;
  }
  if (fault === 'a row for a folder no source holds') {
    record.target_folders['cli/a_folder_the_data_does_not_hold'] = {
      crate: 'cli',
      folder: 'a_folder_the_data_does_not_hold',
      stands_under: 'a_group_of_two_folders',
      why: 'The fixture names a folder no row source of the fixture holds.',
    };
    return record;
  }
  if (fault === 'a group holding one folder only') {
    /**
     The group the fault leaves holding one folder.
     */
    const group = requiredMember({ holder: record.shelves, key: 'a_group_of_two_folders', },);
    group.children = ['the_first_folder',];
    delete record.target_folders['cli/the_second_folder'];
    delete record.target_folders['a-folded-fixture/the_folded_folder'];
    return record;
  }
  if (fault === 'a group whose child keeps its shelf\'s name') {
    /**
     The shelves as the fixture writes them, one of which this fault renames for one of its own children: that is the
     shape a shelf takes when the folder that keeps its contents keeps its name too, and the rows that stood under the
     group stand under its new name, so the data's own keys do not move.
     */
    const { shelves, } = record;
    shelves.the_second_folder = requiredMember({ holder: shelves, key: 'a_group_of_two_folders', },);
    delete shelves.a_group_of_two_folders;
    /**
     The rows as the fixture writes them, which the fault leaves everywhere but the shelf each one stands under.
     */
    const rows = record.target_folders as Record<string, { stands_under: string }>;
    for (const row of Object.values(rows,)) {
      if (row.stands_under === 'a_group_of_two_folders')
        row.stands_under = 'the_second_folder';
    }
    return record;
  }
  if (fault === 'a target folder only a decided row names with no row') {
    delete record.target_folders['cli/the_decided_folder'];
    delete record.shelves.the_decided_folder;
    return record;
  }
  if (fault === 'a target folder with no sentence') {
    return withoutTheSecondFoldersSentence();
  }
  if (fault === 'a target folder whose sentence is empty') {
    return withTheSecondFoldersSentence({ sentence: '', },);
  }
  if (fault === 'a target folder whose sentence is more than one') {
    return withTheSecondFoldersSentence({
      sentence: 'One module of the fixture that does half its job. Another one follows it.',
    },);
  }
  if (fault === 'a target folder whose sentence only repeats its name') {
    return withTheSecondFoldersSentence({ sentence: 'The second folder.', },);
  }
  if (fault === 'a target folder whose sentence is a placeholder') {
    /**
     The sentence a patch of the placement data writes for a folder whose name is not decided yet: it is one sentence,
     it is not empty, and every word of it carries a subject, so the four rules a sentence met before this fault keep
     it. The rehearsal of one shelf wrote it for every folder of its patch, under this fixture's folder name.
     */
    return withTheSecondFoldersSentence({
      sentence: 'To be named: the files that leave the second folder for a folder of their own above it, 9 of them.',
    },);
  }
  if (fault === 'a name that is no Rust module name') {
    /**
     The row whose folder the fault renames, which moves to the key of the hyphenated name.
     */
    const renamed = requiredMember({ holder: record.target_folders, key: 'cli/the_second_folder', },);
    renamed.folder = 'the-second-folder';
    record.target_folders['cli/the-second-folder'] = renamed;
    delete record.target_folders['cli/the_second_folder'];
    /**
     The group the fault says holds the renamed folder.
     */
    const group = requiredMember({ holder: record.shelves, key: 'a_group_of_two_folders', },);
    group.children = ['the_first_folder', 'the-second-folder', 'the_folded_folder',];
    return record;
  }
  throw new Error(`this file plants no fault named ${fault}`,);
}

/**
 The record the first case reads: this checkout's, or the one a planted fault changed.

 @returns the repository root the record is read from

 @example
 ```ts
 const root = await rootOfTheFirstCase();
 ```
 */
async function rootOfTheFirstCase(): Promise<string> {
  const fault = process.env[PLANTED_FAULT_VARIABLE];
  if (fault === undefined)
    return REPOSITORY_ROOT;
  const fixture = await makeFixture({ record: plantedRecord({ fault, },), },);
  return fixture.root;
}

await describe({
  name: 'the group of each target folder, and what it holds',
  children: [
    //region The record this checkout holds

    it({
      name: 'holds every target folder of the placement data, and names no fault',
      fn: async () => {
        const root = await rootOfTheFirstCase();
        const read = await readTheGroupOfEachTargetFolder({ root, },);
        expect(read.placement.targets.size,).toBeGreaterThan(0,);
        const findings = findingsOfTheGroup(read,);
        checkTheGroupOfThePlacementData(read,);
        expect(findings,).toHaveLength(0,);
      },
    },),

    //endregion The record this checkout holds

    //region The nine faults a record can hold

    ...[...PLANTED_FAULTS,].map(function onePlantedFault([fault, words,]) {
      return it({
        name: `refuses ${fault}`,
        fn: async () => {
          const fixture = await makeFixture({ record: plantedRecord({ fault, },), },);
          const read = await readTheGroupOfEachTargetFolder({ root: fixture.root, },);
          let caught: unknown;
          try {
            checkTheGroupOfThePlacementData(read,);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(TheGroupOfEachTargetFolderError,);
          expect((caught as Error).message,).toContain(words,);
        },
      },);
    },),

    it({
      name: 'names the folder a group of one leaves out',
      fn: async () => {
        const fixture = await makeFixture({ record: plantedRecord({ fault: 'a target folder with no row', },), },);
        const read = await readTheGroupOfEachTargetFolder({ root: fixture.root, },);
        expect(findingsOfTheGroup(read,),).toContain(
          'the target folder cli/the_second_folder has no row',
        );
      },
    },),

    it({
      name: 'reads an untouched fixture as whole',
      fn: async () => {
        const fixture = await makeFixture({ record: FIXTURE_RECORD, },);
        const read = await readTheGroupOfEachTargetFolder({ root: fixture.root, },);
        expect(findingsOfTheGroup(read,),).toEqual([]);
      },
    },),

    //endregion The nine faults a record can hold
  ],
},);
