/**
 Round 8 of the crate split on a fixture tree: the three kinds of declaration the round excuses, and the copies that still
 count against it.

 The dangerous direction is a line that reads done while a copy stands, so each of the seven faults below is planted in a
 tree that reads done without it, and each asserts the clause the line prints rather than only that the line is red: a
 reading that answered "not done" for some other reason would pass a weaker case and excuse nothing.
 */
import {
  chmod,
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

import { roundEight, } from './the-crate-split-rounds-left-round-eight.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

//region The fixture tree

/**
 The package whose crate the reading walks.
 */
const PACKAGE = 'package/git-policy/cli';

/**
 The crate's source root, which the walk reads.
 */
const SOURCE_ROOT = `${PACKAGE}/src`;

/**
 The folder the crate's library root stands in, which the module paths of the published list are read from.
 */
const MODULE_ROOT = `${SOURCE_ROOT}/native`;

/**
 The folder the list of published names stands in, beside the control of the crate's published surface.
 */
const GUARD_FOLDER = `${MODULE_ROOT}/source_guard`;

/**
 The list of the names one release publishes, which a published one line takes a line of.
 */
const PUBLISHED_NAMES = `${GUARD_FOLDER}/items_nameable_from_outside_release.txt`;

/**
 The plan's placement data, which says which crate each file belongs to.
 */
const PLACEMENT_DATA = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The decision about which libraries the plan lifts, and which crate names it folds into the program.
 */
const LIFTED_LIBRARIES = `${PACKAGE}/layout-placement/the-libraries-the-split-lifts.json`;

/**
 The crate's library root, whose folder is where the module paths of the published list are read from.
 */
const LIBRARY_ROOT = `${MODULE_ROOT}/lib.rs`;

/**
 The library the plan lifts, which a file of this fixture stands in and which keeps its own copies.
 */
const LIFTED_LIBRARY = 'parallel-work-within-a-budget';

/**
 The crate the plan folds into the program, whose files are the program's files.
 */
const FOLDED_CRATE = 'text-time-and-log-line-formats';

/**
 The module the shared file's tests are declared in.
 */
const SHARED_MODULE = 'the_bytes_that_separate_lines_paths_and_words';

/**
 The folder the shared file stands in, which is the text operations' own.
 */
const SHARED_FOLDER = 'the_text_of_a_line';

/**
 The shared file, which the round's tests are calls of.
 */
const SHARED_SOURCE = `${MODULE_ROOT}/${SHARED_FOLDER}/${SHARED_MODULE}.rs`;

/**
 The module the fixture's first published name is declared in.
 */
const INDEX_MODULE = 'index_byte_search';

/**
 The file of the first published name, which keeps one line that calls the shared test.
 */
const INDEX_SOURCE = `${MODULE_ROOT}/reading_the_index/${INDEX_MODULE}.rs`;

/**
 The module the fixture's second published name is declared in.
 */
const MERGE_MODULE = 'merge_second_pass_conflicts';

/**
 The file of the second published name.
 */
const MERGE_SOURCE = `${MODULE_ROOT}/merging_a_second_pass/${MERGE_MODULE}.rs`;

/**
 The module the fixture's third published name is declared in.
 */
const WORKTREE_MODULE = 'worktree_add_plan_path_questions';

/**
 The file of the third published name.
 */
const WORKTREE_SOURCE = `${MODULE_ROOT}/planning_a_worktree_add/${WORKTREE_MODULE}.rs`;

/**
 The module of the site the placement gives the lifted library, which keeps its own line.
 */
const LIFTED_MODULE = 'holder_identity_parts';

/**
 The file of the lifted library's own copy.
 */
const LIFTED_SOURCE = `${MODULE_ROOT}/reading_holders/${LIFTED_MODULE}.rs`;

/**
 The module of a program file the faults plant copies in, which declares no byte test of its own.
 */
const PROGRAM_MODULE = 'one_module';

/**
 The program file the faults plant copies in.
 */
const PROGRAM_SOURCE = `${MODULE_ROOT}/reading_the_command/${PROGRAM_MODULE}.rs`;

/**
 The module of the folded crate's file, which the placement gives the program.
 */
const FOLDED_MODULE = 'text_of_a_line';

/**
 The folded crate's file, which a fault plants a copy in.
 */
const FOLDED_SOURCE = `${MODULE_ROOT}/formatting_a_line/${FOLDED_MODULE}.rs`;

/**
 The four tests the shared file declares, each with the body item 12 names.
 */
const SHARED_BODIES: readonly [string, string][] = [
  ['is_nul_byte', 'return *byte == 0;',],
  ['is_line_feed_byte', String.raw`return *byte == b'\n';`,],
  ['is_space_byte', "return *byte == b' ';",],
  ['is_slash', "return *byte == b'/';",],
];

/**
 The path one function of the shared file takes from the crate root, which a published one line writes.
 */
const SHARED_PATH = `crate::${SHARED_FOLDER}::${SHARED_MODULE}`;

/**
 The one line of code each published name's body is: a call of the shared file handing over its own argument.
 */
function callOfTheShared({ name, }: {
  readonly name: string;
},): string {
  return `return ${SHARED_PATH}::${name}(byte);`;
}

/**
 The text of the shared file: the four bodies, each a declaration of its own.
 */
const SHARED_TEXT = `//! The crate's byte tests, declared once.

${
  SHARED_BODIES.map(function declared([name, body]) {
    return `/// Whether a byte \`${name}\` asks about.\npub(crate) fn ${name}(byte: &u8) -> bool {\n    ${body}\n}\n`;
  },)
    .join('\n',)
}`;

/**
 The text of the file that holds one declaration of a name, with the body the fault gives it.
 */
function sourceOf({
  name,
  body,
  published,
}: {
  readonly name: string;
  readonly body: string;
  readonly published: boolean;
},): string {
  return `//! A file the fixture places in one crate.

/// Whether a byte ${name} asks about.
${published ? 'pub' : 'pub(crate)'} fn ${name}(byte: &u8) -> bool {
    ${body}
}
`;
}

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The placement rows the fixture's data holds: each module by its own name, with the crate, the folder and the file the
 plan gives it.
 */
function placementRows(): Record<string, readonly [string, string, string]> {
  const rows: Record<string, readonly [string, string, string]> = {};
  const placed: readonly [string, string, string, string][] = [
    [SHARED_MODULE, 'cli', SHARED_FOLDER, SHARED_MODULE,],
    [INDEX_MODULE, 'cli', 'reading_the_index', INDEX_MODULE,],
    [MERGE_MODULE, 'cli', 'merging_a_second_pass', MERGE_MODULE,],
    [WORKTREE_MODULE, 'cli', 'planning_a_worktree_add', WORKTREE_MODULE,],
    [PROGRAM_MODULE, 'cli', 'reading_the_command', PROGRAM_MODULE,],
    [LIFTED_MODULE, LIFTED_LIBRARY, 'reading_holders', LIFTED_MODULE,],
    [FOLDED_MODULE, FOLDED_CRATE, 'formatting_a_line', FOLDED_MODULE,],
  ];
  for (const [module, crate, folder, file] of placed)
    rows[module] = [crate, folder, file,];
  return rows;
}

/**
 The plan's placement data as this fixture holds it: the rows above and a source folder the move has already emptied, so
 the placing reads the table without reading a folder that stands.
 */
const PLACEMENTS = `${JSON.stringify(
  {
    after_the_reformat: {
      placements: placementRows(),
      folder_placement: {
        'native/already_moved': [{ target: 'cli/later', files: 1, },],
      },
    },
  },
  undefined,
  2,
)}
`;

/**
 The fixture's decision about its libraries: one library is lifted, and one crate name folds into the program.
 */
const LIFTED_LIBRARIES_TEXT = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [LIFTED_LIBRARY,],
    'folded into the program': [FOLDED_CRATE,],
    decided: 'the fixture\'s own decision',
  },
  undefined,
  2,
)}
`;

/**
 The entry lines the fixture's list of published names holds: the three names the round leaves published, each one line
 that calls the shared test.
 */
const LISTED_NAMES: readonly string[] = [
  `reading_the_index::${INDEX_MODULE} fn is_slash`,
  `merging_a_second_pass::${MERGE_MODULE} fn is_nul_byte`,
  `planning_a_worktree_add::${WORKTREE_MODULE} fn is_slash`,
];

/**
 The fixture's list of published names, with each entry under a reason of its own.
 */
const PUBLISHED_NAMES_TEXT = `# The names this fixture's release publishes, one line each: \`<module path> <kind> <name>\`.

${
  LISTED_NAMES.map(function listed(entry) {
    return `${entry}\n`;
  },)
    .join('',)
}`;

/**
 Every file the fixture tree holds at the plan's end state, in the order they are written.

 The tree is the plan's end state for round 8: one shared file declaring the four bodies, three published names that each
 keep one line calling it, and one site the placement gives the lifted library, which keeps its own line.
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: LIBRARY_ROOT,
      text: '//! The crate\'s library root, whose folder the published names are read from.\n\npub mod nothing;\n',
    },
    {
      path: PLACEMENT_DATA,
      text: PLACEMENTS,
    },
    {
      path: LIFTED_LIBRARIES,
      text: LIFTED_LIBRARIES_TEXT,
    },
    {
      path: PUBLISHED_NAMES,
      text: PUBLISHED_NAMES_TEXT,
    },
    {
      path: SHARED_SOURCE,
      text: SHARED_TEXT,
    },
    {
      path: INDEX_SOURCE,
      text: sourceOf({
        name: 'is_slash',
        body: callOfTheShared({ name: 'is_slash', },),
        published: true,
      },),
    },
    {
      path: MERGE_SOURCE,
      text: sourceOf({
        name: 'is_nul_byte',
        body: callOfTheShared({ name: 'is_nul_byte', },),
        published: true,
      },),
    },
    {
      path: WORKTREE_SOURCE,
      text: sourceOf({
        name: 'is_slash',
        body: callOfTheShared({ name: 'is_slash', },),
        published: true,
      },),
    },
    {
      path: LIFTED_SOURCE,
      text: sourceOf({
        name: 'is_space',
        body: "return *byte == b' ';",
        published: false,
      },),
    },
    {
      path: PROGRAM_SOURCE,
      text: '//! A module the plan places in the program crate.\n\n/// One number the program names.\npub const ONE: u8 = 1;\n',
    },
    {
      path: FOLDED_SOURCE,
      text: '//! A module of the crate the plan folds into the program.\n\n/// One number it names.\npub const TWO: u8 = 2;\n',
    },
  ];
}

//endregion The fixture tree

//region One fixture per case

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Write one file of the fixture tree, making the folders above it first.

 @param root - the fixture's root

 @param path - the file's path under that root

 @param text - the file's whole text

 @param mode - the file's mode, which a case that reads an unreadable file states
 */
async function writeFixtureFile({
  root,
  path,
  text,
  mode,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
  readonly mode?: number;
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
    mode === undefined ? 'utf8' : {
      encoding: 'utf8',
      mode,
    },
  );
}

/**
 What one case does to a copy of the fixture before the reading is taken.
 */
type Plant = (root: string,) => Promise<void>;

/**
 Read round 8 of one copy of the fixture tree, with one fault planted in it when the case plants one.

 The copy lives in a disposable folder of its own, which this case's scope removes whether the case returned or threw.

 @param name - what the copy is for, in the disposable folder's own name

 @param plant - the fault to plant in the tree before the reading is taken, when the case plants one

 @returns round 8's reading of the tree

 @example
 ```ts
 const reading = await readingOf({ name: 'split-round-8-end-state-' });
 ```
 */
async function readingOf({
  name,
  plant,
}: {
  readonly name: string;
  readonly plant?: Plant;
},): ReturnType<typeof roundEight> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The fixture's root.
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
  /**
   The crate's sources, read once.
   */
  const sources: CrateSources = await readCrateSources({ root, },);
  return await roundEight({
    root,
    sources,
  },);
}

/**
 Plant one file of the fixture tree with the text a case gives it.

 @param args - the copy's root, the file's path and its whole text, and the mode a case needs

 @returns nothing, after the file is written
 */
async function plantFile({
  root,
  path,
  text,
  mode,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
  readonly mode?: number;
},): Promise<void> {
  await writeFixtureFile({
    root,
    path,
    text,
    ...(mode === undefined ? {} : { mode }),
  },);
}

//endregion One fixture per case

await describe({
  name: 'round 8 of the crate split, on a fixture tree',
  concurrency: 1,
  children: [
    //region The plan's end state

    it({
      name: 'the plan\'s end state reads done, and the line names every declaration it excuses',
      async fn() {
        /**
         Round 8's reading of an untouched copy of the fixture.
         */
        const reading = await readingOf({ name: 'split-round-8-end-state-', },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBeGreaterThan(0,);
        expect(reading.reason,).toContain(`4 byte tests stand in one shared file, ${SHARED_SOURCE}`,);
        expect(reading.reason,).toContain('3 published names keep one line that calls it',);
        for (const file of [
          INDEX_SOURCE,
          MERGE_SOURCE,
          WORKTREE_SOURCE,
        ])
          expect(reading.reason,).toContain(file,);
        expect(reading.reason,).toContain(
          `1 declaration stands in a file the placement gives a library the split lifts: ${LIFTED_SOURCE} is_space`,
        );
      },
    },),

    //endregion The plan's end state

    //region The kinds that still count

    it({
      name: 'a published name whose body is its own comparison counts against done',
      async fn() {
        /**
         Round 8's reading of a copy whose published name keeps a body of its own.
         */
        const reading = await readingOf({
          name: 'split-round-8-published-body-',
          plant: async function ownBody(root) {
            await plantFile({
              root,
              path: MERGE_SOURCE,
              text: sourceOf({
                name: 'is_nul_byte',
                body: 'return *byte == 0;',
                published: true,
              },),
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 published names keep one line that calls it',);
        expect(reading.reason,).toContain(
          `1 count against done, in 1 file: ${MERGE_SOURCE}`,
        );
      },
    },),

    it({
      name: 'a one-line call of a function the release does not publish counts against done',
      async fn() {
        /**
         Round 8's reading of a copy whose one-line call stands in a function the list does not hold.
         */
        const reading = await readingOf({
          name: 'split-round-8-unpublished-call-',
          plant: async function unpublished(root) {
            await plantFile({
              root,
              path: PROGRAM_SOURCE,
              text: sourceOf({
                name: 'is_space',
                body: callOfTheShared({ name: 'is_space_byte', },),
                published: false,
              },),
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('3 published names keep one line that calls it',);
        expect(reading.reason,).toContain(
          `1 count against done, in 1 file: ${PROGRAM_SOURCE}`,
        );
      },
    },),

    it({
      name: 'a copy in a file the placement gives the program counts against done',
      async fn() {
        /**
         Round 8's reading of a copy standing in a program file.
         */
        const reading = await readingOf({
          name: 'split-round-8-program-copy-',
          plant: async function programCopy(root) {
            await plantFile({
              root,
              path: PROGRAM_SOURCE,
              text: sourceOf({
                name: 'is_space',
                body: "return *byte == b' ';",
                published: false,
              },),
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          `1 count against done, in 1 file: ${PROGRAM_SOURCE}`,
        );
      },
    },),

    it({
      name: 'a copy in a file of a crate the data folds into the program counts against done',
      async fn() {
        /**
         Round 8's reading of a copy standing in a file the placement gives a crate the plan folds into the program.
         */
        const reading = await readingOf({
          name: 'split-round-8-folded-copy-',
          plant: async function foldedCopy(root) {
            await plantFile({
              root,
              path: FOLDED_SOURCE,
              text: sourceOf({
                name: 'is_newline',
                body: String.raw`return *byte == b'\n';`,
                published: false,
              },),
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          `1 declaration stands in a file the placement gives a library the split lifts: ${LIFTED_SOURCE} is_space`,
        );
        expect(reading.reason,).toContain(
          `1 count against done, in 1 file: ${FOLDED_SOURCE}`,
        );
      },
    },),

    it({
      name: 'a function of one of the names inside a comment and inside a text literal is a declaration, as it is today',
      async fn() {
        /**
         Round 8's reading of a copy written in a comment and another written in a text literal, which the count this
         round has always taken reads as declarations and which answers no call.
         */
        const reading = await readingOf({
          name: 'split-round-8-text-declaration-',
          plant: async function inText(root) {
            await plantFile({
              root,
              path: PROGRAM_SOURCE,
              text: '//! A module the plan places in the program crate.\n\n'
                + "// fn is_space(byte: &u8) -> bool { return *byte == b' '; }\n"
                + '/// One number the program names.\n'
                + "pub const NOTE: &str = \"fn is_newline(byte: &u8) -> bool { return *byte == b'\\\\n'; }\";\n"
                + 'pub const ONE: u8 = 1;\n',
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          `2 count against done, in 1 file: ${PROGRAM_SOURCE}`,
        );
      },
    },),

    it({
      name: 'two files that each declare the four bodies leave no one shared file, so the round is not done',
      async fn() {
        /**
         Round 8's reading of a copy whose program file declares the four bodies beside the shared file's own.
         */
        const reading = await readingOf({
          name: 'split-round-8-two-shared-files-',
          plant: async function secondShared(root) {
            await plantFile({
              root,
              path: PROGRAM_SOURCE,
              text: SHARED_TEXT,
            },);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('2 files declare the four bodies of a shared home',);
        expect(reading.reason,).toContain('so none of them is the one shared file',);
        expect(reading.reason,).toContain('no published name keeps one line that calls it',);
        expect(reading.reason,).toContain('11 count against done, in 5 files',);
        expect(reading.reason,).toContain(PROGRAM_SOURCE,);
      },
    },),

    //endregion The kinds that still count

    //region The list that names a published name

    it({
      name: 'a missing list of published names is not done, and the line carries the list\'s refusal',
      async fn() {
        /**
         Round 8's reading of a copy that holds no list of published names.
         */
        const reading = await readingOf({
          name: 'split-round-8-list-missing-',
          plant: async function noList(root) {
            await rm(join(
              root,
              PUBLISHED_NAMES,
            ),);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          'the list of published names could not be read: no list of published names stands in the crate\'s source_guard folder',
        );
        expect(reading.reason,).toContain('3 count against done, in 3 files',);
        for (const file of [
          INDEX_SOURCE,
          MERGE_SOURCE,
          WORKTREE_SOURCE,
        ])
          expect(reading.reason,).toContain(file,);
      },
    },),

    it({
      name: 'an unreadable list of published names is not done, and the line carries the list\'s refusal',
      async fn() {
        /**
         Round 8's reading of a copy whose list of published names cannot be read.
         */
        const reading = await readingOf({
          name: 'split-round-8-list-unreadable-',
          plant: async function unreadable(root) {
            await plantFile({
              root,
              path: PUBLISHED_NAMES,
              text: PUBLISHED_NAMES_TEXT,
              mode: 0o000,
            },);
            await chmod(join(
              root,
              PUBLISHED_NAMES,
            ), 0o000,);
          },
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(
          `the list of published names could not be read: ${PUBLISHED_NAMES} could not be read`,
        );
        expect(reading.reason,).toContain('3 count against done',);
      },
    },),

    //endregion The list that names a published name
  ],
},);
