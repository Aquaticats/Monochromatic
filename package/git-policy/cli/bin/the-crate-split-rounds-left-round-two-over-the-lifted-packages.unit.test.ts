/**
 The planted controls of round 2's read over the lifted packages: a file over the code-line budget is counted wherever it
 stands, before its library is lifted and after.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, so a count taken over the crate's `src`
 alone falls by every file that left it. Round 2 therefore hands the linter the crate's sources and the crate folder of
 each lifted package that stands, in one invocation, and counts every Rust source the linter walked.

 Each case builds a fixture tree of its own (`AGENTS.md` rule `THR`), because a tree another test's case edits cannot show
 what this one moved. The oversized file stands in the fixture's lifted package, which is the place a file leaves the
 crate for, and the fixture's linter configuration enables the one rule round 2 counts.

 The controls are kept apart from `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one
 all thirteen rounds read done from and which the rounds of this split edit for their own readings.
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

import { roundTwo, } from './the-crate-split-rounds-left-linter-reading.ts';
import type { RoundReading, } from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

/**
 Every case here starts the repository linter, so this file runs one case at a time rather than starting a linter per case
 at once.
 */
const ONE_AT_A_TIME = 1;

/**
 Minutes one case may take: a fixture read is the linter plus a walk of a handful of files.
 */
const CASE_MINUTES = 5;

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
 The folder holding the program crate's sources, relative to the fixture's root.
 */
const CRATE_SOURCE_FOLDER = `${CRATE_FOLDER}/src`;

/**
 The folder the fixture's lifted library stands in, relative to the fixture's root.
 */
const LIBRARY_FOLDER = `package/${LIBRARY}/core-rust`;

/**
 The manifest the fixture's lifted library publishes itself with, relative to the fixture's root.
 */
const LIBRARY_MANIFEST = `${LIBRARY_FOLDER}/Cargo.toml`;

/**
 The Rust source the fixture's lifted library holds, which is under the budget and which a lifted package adds to the
 count of every source the linter walked.
 */
const LIBRARY_SOURCE = `${LIBRARY_FOLDER}/src/lib.rs`;

/**
 The name of the Rust source of the fixture's lifted library that a case grows past the budget.
 */
const OVER_BUDGET_NAME = 'an_oversized_module.rs';

/**
 The path of that source, relative to the fixture's root.
 */
const OVER_BUDGET_SOURCE = `${LIBRARY_FOLDER}/src/${OVER_BUDGET_NAME}`;

/**
 The plan's decision about which libraries it lifts, relative to the fixture's root.
 */
const DECISION = `${CRATE_FOLDER}/layout-placement/the-libraries-the-split-lifts.json`;

/**
 The code lines the repository linter's `rust/max-lines` allows one file, which the fixture's own configuration declares
 and which `monochromatic-lint.config.jsonc` gives the same value.
 */
const CODE_LINE_BUDGET = 300;

/**
 The linter configuration a fixture is read with.

 Only `rust/max-lines` is enabled, because that rule is the one round 2 counts; a fixture that enabled the repository's
 whole rule set would report every finding of every rule and hide which reading a case moved.
 */
const FIXTURE_CONFIGURATION = `[
  {
    "name": "rust",
    "files": ["**/*.rs"],
    "rules": {
      "rust/max-lines": { "severity": "error", "max": ${String(CODE_LINE_BUDGET,)} }
    }
  }
]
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
 One module of the fixture's program crate, which is under the budget.
 */
const CRATE_SOURCE = `//! A module the fixture writes inside the program crate.

/// One number this module names.
pub const ONE: u8 = 1;
`;

/**
 The one module of the fixture's lifted library that stays under the budget, in every case.
 */
const LIFTED_SOURCE = `//! A module of the library the fixture's decision lifts.

/// One number this module names.
pub const HELD: u8 = 1;
`;

/**
 A stand-in for the repository linter that could read nothing: it writes nothing on standard output, one line on standard
 error, and exits 2, which is a tool that answered nothing rather than a tree with no file over the budget.

 A stand-in written by hand says it is a stand-in where it is defined, and no claim about the real linter rests on it.
 */
const STAND_IN_LINTER_THAT_ANSWERS_NOTHING = `#!/bin/sh
# The stand-in the fixture runs instead of the repository linter: it says the configuration could not be read and exits 2.
printf '%s\\n' 'stand-in linter: the configuration could not be read' >&2
exit 2
`;

/**
 The path the fixture's stand-in linter is written to, relative to the fixture's root.
 */
const STAND_IN_LINTER = 'stand-in-linter.sh';

/**
 Lines of code one over the budget the linter's rule names, which the rule must report wherever they stand.

 One line per count and no comment among them, so the linter counts every line as code.

 @returns the text of a file the rule must report

 @example
 ```ts
 const text = overTheBudget();
 ```
 */
function overTheBudget(): string {
  /**
   The lines the file holds, one over the budget.
   */
  const lines: string[] = [];
  for (let index = 1; index <= (CODE_LINE_BUDGET + 1); index += 1)
    lines.push(`pub const BUDGET_${String(index,)}: u8 = ${String(index % 251,)};`,);
  return `${lines.join('\n',)}\n`;
}

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Every file the fixture tree holds.

 The list is the whole of the tree: a case plants its fault on top of it, and nothing else differs between two readings.
 The tree has one file over the budget, inside the lifted package, which is the state case 1 is about.

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles();
 ```
 */
function fixtureFiles(): readonly FixtureFile[] {
  return [
    {
      path: 'monochromatic-lint.config.jsonc',
      text: FIXTURE_CONFIGURATION,
    },
    {
      path: DECISION,
      text: FIXTURE_DECISION,
    },
    {
      path: `${CRATE_SOURCE_FOLDER}/one_module.rs`,
      text: CRATE_SOURCE,
    },
    {
      path: LIBRARY_MANIFEST,
      text: MANIFEST_OF_A_PACKAGE,
    },
    {
      path: LIBRARY_SOURCE,
      text: LIFTED_SOURCE,
    },
    {
      path: OVER_BUDGET_SOURCE,
      text: overTheBudget(),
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
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-round-two-lifted-' });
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

 @param mode - the file's permission bits, which a stand-in program needs to be runnable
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
 Make the fixture tree, and plant the case's own fault in it.

 @param where - the folder this tree is written under

 @param plant - the fault to plant after the tree is written, when the case plants one

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path });
 ```
 */
async function makeFixture({
  where,
  plant,
}: {
  readonly where: string;
  readonly plant?: (root: string,) => Promise<void>;
},): Promise<string> {
  await Promise.all(fixtureFiles().map(async function written(file) {
    await writeFixtureFile({
      root: where,
      path: file.path,
      text: file.text,
    },);
  },),);
  if (plant !== undefined)
    await plant(where,);
  return where;
}

/**
 One fixture tree a case reads, named by its root and by the program to run instead of the repository linter.
 */
type CaseTree = {
  /**
   The tree's root, which every path is resolved against.
   */
  readonly root: string;
  /**
   The stand-in program a case runs instead of the repository linter, absent when the case runs the real one.
   */
  readonly lintProgram?: string;
};

/**
 Read round 2 of one fixture tree, as the command reads it.

 @param tree - the tree's root, and the program to run instead of the repository linter

 @returns the round's reading

 @example
 ```ts
 const reading = await readTheTree({ root });
 ```
 */
async function readTheTree({ root, lintProgram, }: CaseTree,): Promise<RoundReading> {
  /**
   The program crate's sources, which the reading is handed as the command hands them.
   */
  const sources = await readCrateSources({ root, },);
  return await roundTwo(lintProgram === undefined ? {
    root,
    sources,
  } : {
    root,
    sources,
    lintProgram,
  },);
}

/**
 Read round 2 of a fixture tree the caller makes and this function removes, whether the reading returned or threw.

 @param name - what the tree is for, in the disposable folder's own name

 @param plant - the fault to plant in the tree before the reading

 @param lintProgram - the stand-in program a case runs instead of the repository linter, found inside the tree

 @param read - the case's body, handed the tree to read

 @returns whatever the body returned

 @example
 ```ts
 const reading = await withFixtureTree({ name: 'split-round-two-lifted-', read: readTheTree });
 ```
 */
async function withFixtureTree<Answer>({
  name,
  plant,
  lintProgram,
  read,
}: {
  readonly name: string;
  readonly plant?: (root: string,) => Promise<void>;
  readonly lintProgram?: (root: string,) => string;
  readonly read: (tree: CaseTree,) => Promise<Answer>;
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
  const root = await makeFixture({
    where: join(
      scratch.path,
      'tree',
    ),
    ...plant === undefined ? {} : { plant, },
  },);
  return await read(lintProgram === undefined ? { root, } : {
    root,
    lintProgram: lintProgram(root,),
  },);
}

/**
 Plant the stand-in linter that answered nothing, which a case runs instead of the repository linter.

 @param root - the tree's root

 @example
 ```ts
 await withFixtureTree({ name: 'split-round-two-silent-', plant: standInThatAnswersNothing, read: readTheTree });
 ```
 */
async function standInThatAnswersNothing(root: string,): Promise<void> {
  await writeFixtureFile({
    root,
    path: STAND_IN_LINTER,
    text: STAND_IN_LINTER_THAT_ANSWERS_NOTHING,
    mode: 0o755,
  },);
}

/**
 Answer the path of that stand-in inside one tree, which a case hands the reading as the program to run.

 @param root - the tree's root

 @returns the stand-in's absolute path

 @example
 ```ts
 const lintProgram = standInPathIn(root);
 ```
 */
function standInPathIn(root: string,): string {
  return join(
    root,
    STAND_IN_LINTER,
  );
}

/**
 How many Rust sources the fixture writes inside the program crate.
 */
const CRATE_SOURCES = fixtureSourceCount({ folder: CRATE_SOURCE_FOLDER, },);

/**
 How many Rust sources the fixture writes inside the lifted package.
 */
const LIFTED_SOURCES = fixtureSourceCount({ folder: `${LIBRARY_FOLDER}/src`, },);

await describe({
  name: '',
  concurrency: ONE_AT_A_TIME,
  timeout: CASE_TIMEOUT_MS,
  children: [
    describe({
      name: roundTwo.name,
      children: [
        //region The file over the budget, inside the lifted package

        it({
          name: 'does not read done when a lifted package holds a file over the code-line budget, and names that file',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose lifted package holds one file over the budget.
             */
            const reading = await withFixtureTree({
              name: 'split-round-two-lifted-',
              read: readTheTree,
            },);
            expect(reading.done,).toBe(false,);
            expect(reading.toolFailure,).toBeUndefined();
            expect(reading.reason,).toContain(OVER_BUDGET_NAME,);
            expect(reading.read.count,).toBe(CRATE_SOURCES + LIFTED_SOURCES,);
          },
        },),

        it({
          name: 'reads done with a count over both folders when the lifted package holds no file over the budget',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of the same tree without the file over the budget.
             */
            const reading = await withFixtureTree({
              name: 'split-round-two-under-budget-',
              plant: async function without(root) {
                await rm(join(
                  root,
                  OVER_BUDGET_SOURCE,
                ),);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(true,);
            expect(reading.reason,).toContain('reports no file over the budget',);
            expect(reading.read.count,).toBe((CRATE_SOURCES + LIFTED_SOURCES) - 1,);
          },
        },),

        //endregion The file over the budget, inside the lifted package

        //region A package whose manifest declares no package

        it({
          name: 'reads a package whose manifest declares no package as not there, and counts the crate alone',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of the tree whose lifted package declares no package, with the same file over the budget
             inside it.
             */
            const reading = await withFixtureTree({
              name: 'split-round-two-no-package-',
              plant: async function noPackage(root) {
                await writeFixtureFile({
                  root,
                  path: LIBRARY_MANIFEST,
                  text: MANIFEST_OF_NO_PACKAGE,
                },);
              },
              read: readTheTree,
            },);
            expect(reading.done,).toBe(true,);
            expect(reading.reason,).toContain('reports no file over the budget',);
            expect(reading.read.count,).toBe(CRATE_SOURCES,);
          },
        },),

        //endregion A package whose manifest declares no package

        //region A linter that answered nothing

        it({
          name: 'keeps the tool failure of a linter that exited 2 writing nothing, and names the folders it was handed',
          timeout: CASE_TIMEOUT_MS,
          async fn() {
            /**
             The reading of a tree whose linter answered nothing at all.
             */
            const reading = await withFixtureTree({
              name: 'split-round-two-linter-silent-',
              plant: standInThatAnswersNothing,
              lintProgram: standInPathIn,
              read: readTheTree,
            },);
            expect(reading.done,).toBe(false,);
            expect(reading.toolFailure,).toContain('ended with status 2 and no processing failure',);
            expect(reading.toolFailure,).toContain('the configuration could not be read',);
            expect(reading.reason,).toContain(CRATE_SOURCE_FOLDER,);
            expect(reading.reason,).toContain(LIBRARY_FOLDER,);
          },
        },),

        //endregion A linter that answered nothing
      ],
    },),
  ],
},);
