/**
 The planted controls of rounds 3 and 9 over the lifted packages: a tolerated finding of either layout rule is counted
 wherever its file stands, and a standing package with no list of the rule keeps the line not done.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, and the plan decides that each lifted
 package gets the two layout rules with allow lists of its own, written by the round that lifts it
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the crate").
 So a list of the program's own that holds no file loop has not read round 3 done while a lifted package's list tolerates
 one, and a count that falls because a file left the program crate was never worked off.

 Each case makes a fixture tree of its own (`AGENTS.md` rule `THR`) under the place every agent run keeps its scratch, and
 the case's own scope removes it. The tree holds the program crate's two lists, the plan's own decision naming one lifted
 library, and that library's package as the case leaves it: a manifest with a list of the rule, a manifest with none, or
 no package at all.

 The controls stand apart from `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one all
 thirteen rounds read done from.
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

import {
  roundNine,
  roundThree,
  UNREAD_FOLDER_LISTS,
  UNREAD_LOOP_BREAKS,
} from './the-crate-split-rounds-left-file-readings.ts';

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one case may take: a fixture tree of a handful of files is read, and no program of the fixture is started.
 */
const CASE_TIMEOUT_MS = MILLISECONDS_PER_MINUTE;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The folder of the program crate whose lists the fixture writes, relative to the fixture's root.
 */
const CRATE_FOLDER = 'package/git-policy/cli';

/**
 The program's own file-loop allow list, relative to the fixture's root.
 */
const PROGRAM_FILE_RULE = `${CRATE_FOLDER}/layout-allow-list/file-rule.txt`;

/**
 The program's own folder-rule allow list, relative to the fixture's root.
 */
const PROGRAM_FOLDER_RULE = `${CRATE_FOLDER}/layout-allow-list/folder-rule.txt`;

/**
 The plan's decision about which libraries it lifts, relative to the fixture's root.
 */
const DECISION = `${CRATE_FOLDER}/layout-placement/the-libraries-the-split-lifts.json`;

/**
 A library the plan lifts, which the fixture's own decision names and whose package the fixture writes.
 */
const LIBRARY = 'disposable-test-folders';

/**
 The folder the fixture's lifted library stands in, relative to the fixture's root.
 */
const LIBRARY_FOLDER = `package/${LIBRARY}/core-rust`;

/**
 The manifest the fixture's lifted library publishes itself with, relative to the fixture's root.
 */
const LIBRARY_MANIFEST = `${LIBRARY_FOLDER}/Cargo.toml`;

/**
 The fixture's lifted package's file-loop allow list, relative to the fixture's root.
 */
const LIBRARY_FILE_RULE = `${LIBRARY_FOLDER}/layout-allow-list/file-rule.txt`;

/**
 The fixture's lifted package's folder-rule allow list, relative to the fixture's root.
 */
const LIBRARY_FOLDER_RULE = `${LIBRARY_FOLDER}/layout-allow-list/folder-rule.txt`;

/**
 One `file-uses` entry, which is the finding round 3 counts and which a package's list must not tolerate.

 The shape is the shape `package/git-policy/cli/layout-allow-list/file-rule.txt` states for its own lines: `file-uses
 <folder> <file> -> <file>`, the folder relative to the crate.
 */
const FILE_USES_ENTRY = 'file-uses src/one_module shared -> one_module';

/**
 One entry of the folder rule, which is the finding round 9 counts and which a package's list must not tolerate.

 The shape is the shape `package/git-policy/cli/layout-allow-list/folder-rule.txt` states for a `uses` line.
 */
const USES_ENTRY = 'uses src/one_module -> src/another_module';

/**
 The fixture's program file-loop allow list: a note and one entry of the rule's other finding, and no `file-uses` line.

 The real list holds `index-item` lines today, so a fixture with no entry at all would not be the shape round 3 reads.
 */
const PROGRAM_FILE_RULE_TEXT = `# The file loops the allow list tolerates.
index-item src/one_module.rs private-use-std::ffi::OsString
`;

/**
 The fixture's program folder-rule allow list: a note and one tolerated finding, which is the shape round 9 reads today.
 */
const PROGRAM_FOLDER_RULE_TEXT = `# The folder, link and file-list findings the allow list tolerates.
uses src/one_module -> src/shared
`;

/**
 How many entries the fixture's program file-loop allow list holds, which its text states: one `index-item` line.
 */
const PROGRAM_FILE_RULE_ENTRIES = 1;

/**
 How many entries the fixture's program folder-rule allow list holds, which its text states: one `uses` line.
 */
const PROGRAM_FOLDER_RULE_ENTRIES = 1;

/**
 A note and no entry, which is an allow list a round reads done.
 */
const NOTES_ONLY = `# A list the round that empties it writes as a note and no entry.
`;

/**
 The manifest the fixture's lifted library publishes itself with, which declares a package.
 */
const MANIFEST_OF_A_PACKAGE = `[package]
name = "${LIBRARY}"
version = "0.0.0"
`;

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
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Every file the fixture tree holds before a case plants its own state.

 The tree is the program's two lists and the plan's decision, with no package at all: a case adds the lifted package with
 the lists it owes, or leaves it out, and nothing else differs between two readings.

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles();
 ```
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: PROGRAM_FILE_RULE,
      text: PROGRAM_FILE_RULE_TEXT,
    },
    {
      path: PROGRAM_FOLDER_RULE,
      text: PROGRAM_FOLDER_RULE_TEXT,
    },
    {
      path: DECISION,
      text: FIXTURE_DECISION,
    },
  ];
}

/**
 A file a case adds to the fixture tree.
 */
type PlantedFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Write one file of a tree, making the folders above it first.

 @param root - the tree's root

 @param path - the file's path under that root

 @param text - the file's whole text
 */
async function writeTreeFile({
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
 The state one case leaves the fixture tree in: the files it plants over the fixture, or beside it.
 */
type PlantedState = {
  /**
   The files the case writes over the fixture, or beside it.
   */
  readonly files: readonly PlantedFile[];
  /**
   The paths of the fixture the case takes away before it writes anything, each written out in full.
   */
  readonly removed?: readonly string[];
  /**
   The folders the case makes, which is how a state plants a directory where a file is expected.
   */
  readonly folders?: readonly string[];
};

/**
 Make the fixture tree, and leave it in the state the case is about.

 @param where - the folder this tree is written under

 @param state - the files the case plants

 @returns the tree's root

 @example
 ```ts
 const root = await makeTree({ where: scratch.path, state });
 ```
 */
async function makeTree({
  where,
  state,
}: {
  readonly where: string;
  readonly state: PlantedState;
},): Promise<string> {
  await Promise.all(fixtureFiles()
    .map(async function written(file) {
      await writeTreeFile({
        root: where,
        path: file.path,
        text: file.text,
      },);
    },),);
  await Promise.all((state.removed ?? []).map(async function taken(path) {
    await rm(join(
      where,
      path,
    ),);
  },),);
  await Promise.all((state.folders ?? []).map(async function made(path) {
    await mkdir(join(
      where,
      path,
    ), { recursive: true, },);
  },),);
  await Promise.all(state.files.map(async function planted(file) {
    await writeTreeFile({
      root: where,
      path: file.path,
      text: file.text,
    },);
  },),);
  return where;
}

/**
 Make a tree in the case's state, read it, and remove it however the reading ended.

 @param name - what the tree is for, in the disposable folder's own name

 @param state - the files the case plants

 @param read - the case's body, handed the tree's root

 @returns whatever the body returned

 @example
 ```ts
 const reading = await withTree({ name: 'split-round-three-tolerated-', state, read: readRoundThree });
 ```
 */
async function withTree<Answer>({
  name,
  state,
  read,
}: {
  readonly name: string;
  readonly state: PlantedState;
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
   The folder this tree lives in, which this call's own scope ends.
   */
  await using scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The tree's root, in the state the case is about.
   */
  const root = await makeTree({
    where: join(
      scratch.path,
      'tree',
    ),
    state,
  },);
  return await read(root,);
}

/**
 The files of a package that stands with one file loop in its file-loop list and one finding in its folder-rule list, which
 both rounds count.
 */
const FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING: readonly PlantedFile[] = [
  {
    path: LIBRARY_MANIFEST,
    text: MANIFEST_OF_A_PACKAGE,
  },
  {
    path: LIBRARY_FILE_RULE,
    text: `# The file loops this package's list tolerates.\n${FILE_USES_ENTRY}\n`,
  },
  {
    path: LIBRARY_FOLDER_RULE,
    text: `# The findings this package's folder-rule list tolerates.\n${USES_ENTRY}\n`,
  },
];

/**
 One state of the plan's list of the lifted libraries that a reading cannot use.
 */
type UnusableLiftedList = {
  /**
   The state, in the case's own name and in its fixture folder's name.
   */
  readonly what: string;
  /**
   The state, in one word the folder's name can carry.
   */
  readonly name: string;
  /**
   The tree the case reads: the package that tolerates a loop and a finding, and the list as the state leaves it.
   */
  readonly state: PlantedState;
  /**
   The reader's own words for what is wrong with the list, which the line names.
   */
  readonly said: string;
};

/**
 The plan's list in the state each of these leaves it, with what the reader answers for that state.
 */
const UNUSABLE_LIFTED_LISTS: readonly UnusableLiftedList[] = [
  {
    what: 'is missing',
    name: 'missing',
    state: {
      files: FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING,
      removed: [DECISION,],
    },
    said: `no list of lifted libraries stands at ${DECISION}`,
  },
  {
    what: 'is not JSON',
    name: 'not-json',
    state: {
      files: [
        ...FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING,
        {
          path: DECISION,
          text: '{"lifted, in the order of the lifts": [}\n',
        },
      ],
    },
    said: `${DECISION} is not valid JSON`,
  },
  {
    what: 'names no lifted library',
    name: 'empty-list',
    state: {
      files: [
        ...FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING,
        {
          path: DECISION,
          text: `${JSON.stringify(
            {
              'lifted, in the order of the lifts': [],
              'folded into the program': [],
            },
            undefined,
            2,
          )}\n`,
        },
      ],
    },
    said: `${DECISION} names no lifted library`,
  },
  {
    what: 'is a JSON array with no list in it',
    name: 'array',
    state: {
      files: [
        ...FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING,
        {
          path: DECISION,
          text: '[]\n',
        },
      ],
    },
    said: `${DECISION} names no lifted library`,
  },
  {
    what: 'is a directory',
    name: 'directory',
    state: {
      files: FILES_OF_A_PACKAGE_WITH_A_LOOP_AND_A_FINDING,
      removed: [DECISION,],
      folders: [DECISION,],
    },
    said: `no list of lifted libraries stands at ${DECISION}`,
  },
];

await describe({
  name: 'the planted controls of rounds 3 and 9 over the lifted packages',
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region The program's lists beside the lifted package's

    it({
      name: 'round 3 reads not done when a lifted package\'s file-loop list tolerates a use, and names the package and '
        + 'that entry',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A package that stands with one `file-uses` entry of its own, and the program's own list unchanged.
         */
        const state: PlantedState = {
          files: [
            {
              path: LIBRARY_MANIFEST,
              text: MANIFEST_OF_A_PACKAGE,
            },
            {
              path: LIBRARY_FILE_RULE,
              text: `# The file loops this package's list tolerates.\n${FILE_USES_ENTRY}\n`,
            },
            {
              path: LIBRARY_FOLDER_RULE,
              text: NOTES_ONLY,
            },
          ],
        };
        /**
         Round 3's reading of that tree.
         */
        const reading = await withTree({
          name: 'split-round-three-tolerated-',
          state,
          read: async function read(root) {
            return await roundThree({ root, },);
          },
        },);
        expect(reading.toolFailure,).toBeUndefined();
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain(LIBRARY,);
        expect(reading.reason,).toContain(FILE_USES_ENTRY,);
        expect(reading.read.count,).toBe(2,);
        expect(reading.read.noun,).toBe('file',);
      },
    },),

    it({
      name: 'round 9 reads not done when a lifted package\'s folder-rule list tolerates a finding, and names the package',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A package that stands with one entry of the folder rule, and a file-loop list of its own that holds none.
         */
        const state: PlantedState = {
          files: [
            {
              path: LIBRARY_MANIFEST,
              text: MANIFEST_OF_A_PACKAGE,
            },
            {
              path: LIBRARY_FILE_RULE,
              text: NOTES_ONLY,
            },
            {
              path: LIBRARY_FOLDER_RULE,
              text: `# The findings this package's folder-rule list tolerates.\n${USES_ENTRY}\n`,
            },
          ],
        };
        /**
         Round 3's and round 9's readings of that tree, which each read their own rule's lists.
         */
        const [three, nine,] = await withTree({
          name: 'split-round-nine-tolerated-',
          state,
          read: async function read(root) {
            return await Promise.all([
              roundThree({ root, },),
              roundNine({ root, },),
            ],);
          },
        },);
        expect(nine.toolFailure,).toBeUndefined();
        expect(nine.done,).toBe(false,);
        expect(nine.reason,).toContain(LIBRARY,);
        expect(nine.read.count,).toBe(2,);
        expect(three.done,).toBe(true,);
      },
    },),

    //endregion The program's lists beside the lifted package's

    //region A standing package with no list of the rule

    it({
      name: 'both lines read not done when a package stands with no list of their rule, and name the list they could not '
        + 'read',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A manifest that declares a package, and neither of the two lists the package owes.
         */
        const state: PlantedState = {
          files: [
            {
              path: LIBRARY_MANIFEST,
              text: MANIFEST_OF_A_PACKAGE,
            },
          ],
        };
        /**
         Both rounds' readings of that tree.
         */
        const [three, nine,] = await withTree({
          name: 'split-rounds-three-and-nine-no-list-',
          state,
          read: async function read(root) {
            return await Promise.all([
              roundThree({ root, },),
              roundNine({ root, },),
            ],);
          },
        },);
        expect(three.toolFailure,).toBeUndefined();
        expect(three.done,).toBe(false,);
        expect(three.reason,).toContain(LIBRARY,);
        expect(three.reason,).toContain(LIBRARY_FILE_RULE,);
        expect(three.read.count,).toBe(1,);
        expect(nine.toolFailure,).toBeUndefined();
        expect(nine.done,).toBe(false,);
        expect(nine.reason,).toContain(LIBRARY,);
        expect(nine.reason,).toContain(LIBRARY_FOLDER_RULE,);
        expect(nine.read.count,).toBe(1,);
      },
    },),

    //endregion A standing package with no list of the rule

    //region Both of a lifted package's lists standing and empty

    it({
      name: 'both lines read done with both lists empty, and name the program\'s list and the package\'s',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         Both rounds' readings of a tree whose every list stands and holds no entry.
         */
        const [three, nine,] = await withTree({
          name: 'split-rounds-three-and-nine-empty-',
          state: {
            files: [
              {
                path: PROGRAM_FILE_RULE,
                text: NOTES_ONLY,
              },
              {
                path: PROGRAM_FOLDER_RULE,
                text: NOTES_ONLY,
              },
              {
                path: LIBRARY_MANIFEST,
                text: MANIFEST_OF_A_PACKAGE,
              },
              {
                path: LIBRARY_FILE_RULE,
                text: NOTES_ONLY,
              },
              {
                path: LIBRARY_FOLDER_RULE,
                text: NOTES_ONLY,
              },
            ],
          },
          read: async function read(root) {
            return await Promise.all([
              roundThree({ root, },),
              roundNine({ root, },),
            ],);
          },
        },);
        expect(three.toolFailure,).toBeUndefined();
        expect(three.done,).toBe(true,);
        expect(three.read.count,).toBe(2,);
        expect(three.reason,).toContain(PROGRAM_FILE_RULE,);
        expect(three.reason,).toContain(LIBRARY_FILE_RULE,);
        expect(nine.toolFailure,).toBeUndefined();
        expect(nine.done,).toBe(true,);
        expect(nine.read.count,).toBe(2,);
        expect(nine.reason,).toContain(PROGRAM_FOLDER_RULE,);
        expect(nine.reason,).toContain(LIBRARY_FOLDER_RULE,);
      },
    },),

    //endregion Both of a lifted package's lists standing and empty

    //region A tree with no standing package

    it({
      name: 'both lines read what the command read before when no package stands, in the same words and the same count',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A tree the plan's decision names a lifted library for, and no package at all.
         */
        const [three, nine,] = await withTree({
          name: 'split-rounds-three-and-nine-no-package-',
          state: {
            files: [],
          },
          read: async function read(root) {
            return await Promise.all([
              roundThree({ root, },),
              roundNine({ root, },),
            ],);
          },
        },);
        expect(three.done,).toBe(true,);
        expect(three.read.count,).toBe(1,);
        expect(three.reason,).toBe(
          `${PROGRAM_FILE_RULE} was read and holds ${
            String(PROGRAM_FILE_RULE_ENTRIES,)
          } entries, none of them a file loop; ${UNREAD_LOOP_BREAKS}`,
        );
        expect(nine.done,).toBe(false,);
        expect(nine.read.count,).toBe(1,);
        expect(nine.reason,).toBe(
          `${String(PROGRAM_FOLDER_RULE_ENTRIES,)} findings are still tolerated in ${PROGRAM_FOLDER_RULE}; ${
            UNREAD_FOLDER_LISTS
          }`,
        );
      },
    },),

    //endregion A tree with no standing package

    //region The plan's list of the lifted libraries cannot be used

    it({
      name: 'both lines read not done when no package stands and the plan\'s list is missing, and name the list',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         A tree with no package at all whose plan's list is taken away: a line that cannot learn which packages to read has
         not read them, so it cannot read done even when no package stands in the tree it was pointed at.
         */
        const [three, nine,] = await withTree({
          name: 'split-rounds-three-and-nine-no-package-no-list-',
          state: {
            files: [],
            removed: [DECISION,],
          },
          read: async function read(root) {
            return await Promise.all([
              roundThree({ root, },),
              roundNine({ root, },),
            ],);
          },
        },);
        expect(three.toolFailure,).toBeUndefined();
        expect(three.done,).toBe(false,);
        expect(three.reason,).toContain('no lift is known: ',);
        expect(three.reason,).toContain(`no list of lifted libraries stands at ${DECISION}`,);
        expect(three.read.count,).toBe(1,);
        expect(nine.toolFailure,).toBeUndefined();
        expect(nine.done,).toBe(false,);
        expect(nine.reason,).toContain('no lift is known: ',);
        expect(nine.reason,).toContain(`no list of lifted libraries stands at ${DECISION}`,);
        expect(nine.read.count,).toBe(1,);
      },
    },),

    ...UNUSABLE_LIFTED_LISTS.map(function caseOf(state) {
      return it({
        name: `both lines read not done when the plan's list ${state.what} and a lifted package tolerates a loop and a `
          + 'finding, and name the list',
        timeout: CASE_TIMEOUT_MS,
        async fn() {
          /**
           Both rounds' readings of a tree whose package holds one file loop and one folder finding and whose plan's list
           cannot be used.
           */
          const [three, nine,] = await withTree({
            name: `split-rounds-three-and-nine-unusable-${state.name}-`,
            state: state.state,
            read: async function read(root) {
              return await Promise.all([
                roundThree({ root, },),
                roundNine({ root, },),
              ],);
            },
          },);
          expect(three.toolFailure,).toBeUndefined();
          expect(three.done,).toBe(false,);
          expect(three.reason,).toContain('no lift is known: ',);
          expect(three.reason,).toContain(state.said,);
          expect(three.read.count,).toBe(1,);
          expect(nine.toolFailure,).toBeUndefined();
          expect(nine.done,).toBe(false,);
          expect(nine.reason,).toContain('no lift is known: ',);
          expect(nine.reason,).toContain(state.said,);
          expect(nine.read.count,).toBe(1,);
        },
      },);
    },),

    //endregion The plan's list of the lifted libraries cannot be used
  ],
},);
