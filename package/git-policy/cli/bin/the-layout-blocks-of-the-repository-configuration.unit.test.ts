/**
 The check that keeps a lifted package's layout block and the pair of allow lists it names one thing: every `layout-`
 block that covers a `package/<job>/core-rust` folder names that one folder, turns both layout rules on at `"error"`,
 names the two lists beside that crate, and both of those lists stand; and every package this project has covered is named
 once among them and has a block of that shape.

 Each case writes a configuration and the two lists of a fixture tree of its own under the place every agent run keeps its
 scratch (`AGENTS.md` rule `ATH`), and the case's own scope removes that tree (`AGENTS.md` rule `THR`). The one case that
 reads this repository's own configuration reads it where it stands, and the case that takes the test folders' block out
 takes it out of a copy of that configuration, so this repository's file is never written by a control.

 A package this project has not lifted yet is named in no case here as one the project has covered: a lift whose block has
 not landed is read as not done by the split command's rounds 3 and 9, and a rule over a package whose block another
 round owes would keep the tree red until that round lands.
 */
import {
  mkdir,
  mkdtempDisposable,
  readFile,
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
  configurationBlocksOf,
} from './a-jsonc-configuration-read-as-json.ts';
import {
  ALLOW_LIST_FOLDER,
  CORE_RUST_FOLDER,
  FILE_RULE,
  FILE_RULE_LIST_FILE,
  FOLDER_RULE,
  FOLDER_RULE_LIST_FILE,
  LAYOUT_BLOCK_PREFIX,
} from './the-layout-block-a-lifted-package-owes.ts';
import {
  COVERED_PACKAGES,
  CONFIGURATION_FILE,
  layoutBlocksReadingOf,
} from './the-layout-blocks-of-the-repository-configuration.ts';

/**
 This repository's own root, which holds the linter's configuration and the two lists a block names.

 The test's own folder is `package/git-policy/cli/bin`, so four folders up is the root.
 */
const REPOSITORY_ROOT: string = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The package the test folders' library stands in, which is the lift this round's block was written with.
 */
const TEST_FOLDERS: string = 'disposable-test-folders';

/**
 The package the version-bump library stands in, whose block and lists the repository's configuration already holds.
 */
const VERSION_BUMP: string = 'dependent-version-bump-check';

/**
 A package no lift has made, which a case plants a block for to show that a block of the shape stands green before the
 list of covered packages names its package.
 */
const A_PACKAGE_A_LIFT_HAS_NOT_MADE: string = 'a-package-the-plan-has-not-lifted';

/**
 The packages this project lifted after the test folders' library, which the plan lifts in this order
 (`package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json`): the four whose block and lists one round
 of their own writes, so a case drops each of their blocks from a copy of this repository's configuration in turn.

 Derived from `COVERED_PACKAGES` rather than written again, because the case asserts that no block covers each package
 this project has covered, and two lists of the same packages would let one fall behind the other.
 */
const THE_PACKAGES_LIFTED_AFTER_THE_TEST_FOLDERS: readonly string[] = COVERED_PACKAGES.filter(function isAnother(job) {
  return job !== TEST_FOLDERS;
},);

/**
 Milliseconds one case may take: a handful of files is written and read, and no program starts.
 */
const CASE_TIMEOUT_MS: number = 60_000;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent: string = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The sentence every fixture allow list holds, which is the rule its own reader states in this repository's lists.

 A list that holds the rule's own lines and nothing else is what a round that lifts a package starts from, because the
 round that lifts the files tolerates nothing at their new paths.
 */
const FIXTURE_LIST_RULE: string
  = '# A line that matches nothing is a finding, so a round that untangles a use deletes its line.';

/**
 One file of a fixture tree, with the text it holds.
 */
type FixtureFile = {
  /**
   The file's path, relative to the fixture's root.
   */
  readonly path: string;
  /**
   The whole text the file is written with.
   */
  readonly text: string;
};

/**
 A scratch folder of one case's own, under the place every agent run keeps its scratch.

 A case binds the folder with `using`, so it is gone whether the case passes or throws.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, which the case keeps until its body ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'a-block-naming-two-packages-' });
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
 Write one fixture tree, making the folders above each file first.

 @param root - the fixture's root, which the case made

 @param files - every file the fixture holds, in the order they are written

 @example
 ```ts
 await writeTree({ root: scratch.path, files: fixtureFiles() });
 ```
 */
async function writeTree({
  root,
  files,
}: {
  readonly root: string;
  readonly files: readonly FixtureFile[];
},): Promise<void> {
  await Promise.all(files.map(async function writeOne(file) {
    /**
     The file's whole path under the fixture's root.
     */
    const path = join(root, file.path,);
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      file.text,
      'utf8',
    );
  },),);
}

/**
 The path of one rule's allow list beside a package's crate, relative to a fixture's root.

 @param job - the package's job name

 @param file - the name the list is written in

 @returns the path, in the spelling the linter's configuration writes it
 */
function listPathOf({ job, file, }: {
  readonly job: string;
  readonly file: string;
},): string {
  return `package/${job}/${CORE_RUST_FOLDER}/${ALLOW_LIST_FOLDER}/${file}`;
}

/**
 The glob one block writes for a package's crate, which is what a block of the shape names.

 @param job - the package's job name

 @returns the glob, relative to a fixture's root
 */
function crateGlobOf({ job, }: {
  readonly job: string;
},): string {
  return `package/${job}/${CORE_RUST_FOLDER}/**/*.rs`;
}

/**
 One fixture allow list's whole text, which is the rule's own lines and no tolerated finding.

 @param job - the package the list stands beside

 @param file - the name the list is written in, which the list's first line names

 @returns the list's text
 */
function listTextOf({ job, file }: {
  readonly job: string;
  readonly file: string;
},): string {
  return `# A fixture allow list beside ${job}'s crate, written in ${file}.\n${FIXTURE_LIST_RULE}\n`;
}

/**
 One block of a fixture configuration, for one package's crate.

 Every part a case plants a fault in is a parameter, so a case states the one thing it changes and nothing else.

 @param job - the package the block covers

 @param overrides - the parts of the block the case writes differently

 @returns the block, ready to be written into a configuration

 @example
 ```ts
 const block = blockOf({ job: TEST_FOLDERS, overrides: { name: 'layout-of-a-fixture' } });
 ```
 */
function blockOf({
  job,
  overrides = {},
}: {
  readonly job: string;
  readonly overrides?: Readonly<Record<string, unknown>>;
},): Record<string, unknown> {
  return {
    name: `${LAYOUT_BLOCK_PREFIX}${job}`,
    files: [crateGlobOf({ job, },),],
    rules: {
      [FOLDER_RULE]: {
        severity: 'error',
        allow: listPathOf({ job, file: FOLDER_RULE_LIST_FILE, },),
      },
      [FILE_RULE]: {
        severity: 'error',
        allow: listPathOf({ job, file: FILE_RULE_LIST_FILE, },),
      },
    },
    ...overrides,
  };
}

/**
 One fixture configuration's whole text, with a comment above the blocks as this repository's file writes one.

 @param blocks - the blocks the configuration holds

 @returns the configuration's text

 @example
 ```ts
 const text = configurationOf({ blocks: [blockOf({ job: TEST_FOLDERS })] });
 ```
 */
function configurationOf({ blocks, }: {
  readonly blocks: readonly unknown[];
},): string {
  return `// A fixture configuration of this test's own.\n${JSON.stringify(blocks, undefined, 2)}\n`;
}

/**
 The two allow lists one package owes, as the files a fixture writes for it.

 @param job - the package whose crate the lists stand beside

 @returns the two files, each holding the rule's own lines and no tolerated finding
 */
function listsOf({ job, }: {
  readonly job: string;
},): readonly FixtureFile[] {
  return [
    {
      path: listPathOf({ job, file: FOLDER_RULE_LIST_FILE, },),
      text: listTextOf({ job, file: FOLDER_RULE_LIST_FILE, },),
    },
    {
      path: listPathOf({ job, file: FILE_RULE_LIST_FILE, },),
      text: listTextOf({ job, file: FILE_RULE_LIST_FILE, },),
    },
  ];
}

/**
 Every covered package's two allow lists, as the files a fixture writes for them.

 A fixture that copies this repository's configuration holds a block for every covered package, and each of those blocks
 names its two lists from the copy's root, so such a fixture owes all of them: one block whose list stands nowhere is a
 fault of its own.

 @returns the files, two for each package this project has covered

 @example
 ```ts
 const files = listsOfOfEveryCoveredPackage();
 ```
 */
function listsOfOfEveryCoveredPackage(): readonly FixtureFile[] {
  return COVERED_PACKAGES.flatMap(function listsFor(job) {
    return listsOf({ job, },);
  },);
}

/**
 Every message one reading's faults hold, which is what a case asserts on so a failure prints them.

 @param faults - the reading's faults

 @returns the messages, in the order the reading answered them
 */
function messagesOf({ faults, }: {
  readonly faults: readonly { readonly message: string }[];
},): readonly string[] {
  return faults.map(function message(fault) {
    return fault.message;
  },);
}

await describe({
  name: '',
  children: [
    //region This repository's own configuration

    describe({
      name: layoutBlocksReadingOf.name,
      children: [
        it({
          name: 'reads one block of this shape for each package this project has covered and answers no fault',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            /**
             The reading of this repository's own configuration.
             */
            const reading = await layoutBlocksReadingOf({ root: REPOSITORY_ROOT, },);
            /**
             The packages the blocks of this shape cover, in the order the configuration writes them.
             */
            const covered = reading.covered
              .map(function jobOf(block) {
                return block.job;
              },)
              .toSorted();
            // What: the reading reached a block for every package the project has covered.
            // Why: a reading that found no block at all would answer no fault too, which is the false green this asserts against.
            expect(covered,).toStrictEqual([...COVERED_PACKAGES,].toSorted(),);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([],);
            /**
             Every block of this shape the reading found, which each must carry the prefix this reading reads.
             */
            const names = reading.covered.map(function nameOf(block) {
              return block.block;
            },);
            for (const name of names) {
              expect(name.startsWith(LAYOUT_BLOCK_PREFIX,),).toBe(true,);
            }
          },
        },),

        it({
          name: 'answers no fault for a block of the shape for a package no lift has made yet',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-block-before-its-round-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: [
                      blockOf({ job: TEST_FOLDERS, },),
                      blockOf({ job: A_PACKAGE_A_LIFT_HAS_NOT_MADE, },),
                    ],
                  },),
                },
                ...listsOf({ job: TEST_FOLDERS, },),
                ...listsOf({ job: A_PACKAGE_A_LIFT_HAS_NOT_MADE, },),
              ],
            },);
            /**
             The reading, with the list of covered packages naming only the package this round's block was written with.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([],);
            /**
             Every package the reading found a block for, which holds the one no lift has made yet.
             */
            const covered = reading.covered.map(function jobOf(block) {
              return block.job;
            },);
            expect(covered,).toStrictEqual([TEST_FOLDERS, A_PACKAGE_A_LIFT_HAS_NOT_MADE,],);
          },
        },),

        //endregion This repository's own configuration

        //region A block that leaves out what a lifted package owes

        it({
          name: 'names the block whose files globs cover two packages',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-block-naming-two-packages-', },);
            /**
             The block, naming the crates of two packages in one glob list.
             */
            const block = blockOf({
              job: TEST_FOLDERS,
              overrides: { files: [crateGlobOf({ job: TEST_FOLDERS, },), crateGlobOf({ job: VERSION_BUMP, },),], },
            },);
            await writeTree({
              root: scratch.path,
              files: [
                { path: CONFIGURATION_FILE, text: configurationOf({ blocks: [block,], },), },
                ...listsOf({ job: TEST_FOLDERS, },),
                ...listsOf({ job: VERSION_BUMP, },),
              ],
            },);
            /**
             The reading, whose one fault is that the block names two packages.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The block "${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}" names 2 package folders under `
                + `package/<job>/${CORE_RUST_FOLDER} (${TEST_FOLDERS}, ${VERSION_BUMP}), and a layout block of a lifted `
                + 'package names exactly one.',
            ],);
            expect(reading.covered,).toStrictEqual([],);
          },
        },),

        it({
          name: 'names the block whose files name a glob other than the crate\'s own',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-block-naming-another-glob-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: [
                      blockOf({
                        job: TEST_FOLDERS,
                        overrides: { files: [`package/${TEST_FOLDERS}/${CORE_RUST_FOLDER}/src/**/*.rs`,], },
                      },),
                    ],
                  },),
                },
                ...listsOf({ job: TEST_FOLDERS, },),
              ],
            },);
            /**
             The reading, whose one fault is the glob the block writes.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The block "${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}" does not name the one glob `
                + `${crateGlobOf({ job: TEST_FOLDERS, },)} that covers ${TEST_FOLDERS}'s crate: its "files" names 1 glob `
                + `(package/${TEST_FOLDERS}/${CORE_RUST_FOLDER}/src/**/*.rs), and a layout block of a lifted package `
                + 'writes that one.',
            ],);
          },
        },),

        it({
          name: 'names the block that turns one rule on at a severity other than an error',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-rule-on-at-a-warning-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: [
                      blockOf({
                        job: TEST_FOLDERS,
                        overrides: {
                          rules: {
                            [FOLDER_RULE]: {
                              severity: 'error',
                              allow: listPathOf({ job: TEST_FOLDERS, file: FOLDER_RULE_LIST_FILE, },),
                            },
                            [FILE_RULE]: {
                              severity: 'warn',
                              allow: listPathOf({ job: TEST_FOLDERS, file: FILE_RULE_LIST_FILE, },),
                            },
                          },
                        },
                      },),
                    ],
                  },),
                },
                ...listsOf({ job: TEST_FOLDERS, },),
              ],
            },);
            /**
             The reading, whose one fault is the rule turned on at a warning.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The block "${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}" turns ${FILE_RULE} on at "warn" for ${TEST_FOLDERS}, `
                + 'and a layout block of a lifted package turns it on at "error", so the rule is not enforced for that '
                + 'package\'s files.',
            ],);
          },
        },),

        it({
          name: 'names the block that turns one rule on with no severity',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-rule-on-with-no-severity-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: [
                      blockOf({
                        job: TEST_FOLDERS,
                        overrides: {
                          rules: {
                            [FOLDER_RULE]: {
                              allow: listPathOf({ job: TEST_FOLDERS, file: FOLDER_RULE_LIST_FILE, },),
                            },
                            [FILE_RULE]: {
                              severity: 'error',
                              allow: listPathOf({ job: TEST_FOLDERS, file: FILE_RULE_LIST_FILE, },),
                            },
                          },
                        },
                      },),
                    ],
                  },),
                },
                ...listsOf({ job: TEST_FOLDERS, },),
              ],
            },);
            /**
             The reading, whose one fault is the rule the block writes with no severity.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The block "${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}" turns ${FOLDER_RULE} on at no severity for `
                + `${TEST_FOLDERS}, and a layout block of a lifted package turns it on at "error", so the rule is not `
                + 'enforced for that package\'s files.',
            ],);
          },
        },),

        it({
          name: 'names the block whose allow list names another package\'s list',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-list-of-another-package-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: [
                      blockOf({
                        job: TEST_FOLDERS,
                        overrides: {
                          rules: {
                            [FOLDER_RULE]: {
                              severity: 'error',
                              allow: listPathOf({ job: TEST_FOLDERS, file: FOLDER_RULE_LIST_FILE, },),
                            },
                            [FILE_RULE]: {
                              severity: 'error',
                              allow: listPathOf({ job: VERSION_BUMP, file: FILE_RULE_LIST_FILE, },),
                            },
                          },
                        },
                      },),
                    ],
                  },),
                },
                ...listsOf({ job: TEST_FOLDERS, },),
                ...listsOf({ job: VERSION_BUMP, },),
              ],
            },);
            /**
             The reading, whose one fault is the list the block names for the file rule.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The block "${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}" names `
                + `"${listPathOf({ job: VERSION_BUMP, file: FILE_RULE_LIST_FILE, },)}" for ${FILE_RULE}, and the list `
                + `beside ${TEST_FOLDERS}'s crate stands at `
                + `${listPathOf({ job: TEST_FOLDERS, file: FILE_RULE_LIST_FILE, },)}.`,
            ],);
          },
        },),

        it({
          name: 'names the block whose allow list stands nowhere, which is the pair the check holds',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-list-that-does-not-stand-', },);
            /**
             The block, of exactly the shape a lifted package owes.
             */
            const block = blockOf({ job: TEST_FOLDERS, },);
            await writeTree({
              root: scratch.path,
              files: [
                { path: CONFIGURATION_FILE, text: configurationOf({ blocks: [block,], },), },
                // What: the folder rule's list alone, which leaves the file rule's list absent.
                // Why: the linter refuses a list it cannot read, so a block whose one list is missing is the pair this check holds.
                ...listsOf({ job: TEST_FOLDERS, },).filter(function isTheFolderRule(file) {
                  return file.path.endsWith(FOLDER_RULE_LIST_FILE,);
                },),
              ],
            },);
            /**
             The reading, whose one fault is the file rule's list that stands nowhere.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS,],
            },);
            // What: one fault, naming the block and the package whose list stands nowhere.
            // Why: the fault also quotes what the operating system answered, which is this machine's file system.
            expect(reading.faults,).toHaveLength(1,);
            expect(reading.faults[0]?.block,).toBe(`${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}`,);
            expect(reading.faults[0]?.message,).toContain(
              `names ${FILE_RULE}'s allow list of ${TEST_FOLDERS} at `
                + `${listPathOf({ job: TEST_FOLDERS, file: FILE_RULE_LIST_FILE, },)}, and no file stands there, so the `
                + 'linter refuses the list and names no file the block covers.',
            );
          },
        },),

        //endregion A block that leaves out what a lifted package owes

        //region The packages this project has covered

        it({
          name: 'names the package whose block a copy of this repository\'s configuration leaves out',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'the-configuration-without-the-block-', },);
            /**
             This repository's configuration, as it stands.
             */
            const text = await readFile(
              join(REPOSITORY_ROOT, CONFIGURATION_FILE,),
              'utf8',
            );
            /**
             The configuration's blocks, with the test folders' block taken out and every other block kept.
             */
            const kept = configurationBlocksOf({ text, },)
              .filter(function isAnotherBlock(block) {
                return (block as { readonly name?: string; }).name !== `${LAYOUT_BLOCK_PREFIX}${TEST_FOLDERS}`;
              },);
            await writeTree({
              root: scratch.path,
              files: [
                { path: CONFIGURATION_FILE, text: configurationOf({ blocks: kept, },), },
                ...listsOfOfEveryCoveredPackage(),
              ],
            },);
            /**
             The reading, which answers one fault for the package no block covers.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: COVERED_PACKAGES,
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The package ${TEST_FOLDERS} is named among the packages this project has covered, and no block of `
                + `${CONFIGURATION_FILE} of the shape "${LAYOUT_BLOCK_PREFIX}<job>" covers `
                + `${crateGlobOf({ job: TEST_FOLDERS, },)} with the two allow lists beside its crate.`,
            ],);
          },
        },),

        it({
          name: 'names each of the packages lifted after the test folders when a copy of the configuration leaves its '
            + 'block out',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            /**
             This repository's configuration, as it stands, which every arm of this case copies.
             */
            const text = await readFile(
              join(REPOSITORY_ROOT, CONFIGURATION_FILE,),
              'utf8',
            );
            /**
             One arm per package: a copy of the configuration without that package's block, and the one fault it draws.
             */
            const arms = await Promise.all(THE_PACKAGES_LIFTED_AFTER_THE_TEST_FOLDERS.map(async function armOf(job) {
              await using scratch = await scratchFolder({ name: `the-configuration-without-the-${job}-block-`, },);
              /**
               The configuration's blocks, with this package's block taken out and every other block kept.
               */
              const kept = configurationBlocksOf({ text, },)
                .filter(function isAnotherBlock(block) {
                  return (block as { readonly name?: string; }).name !== `${LAYOUT_BLOCK_PREFIX}${job}`;
                },);
              await writeTree({
                root: scratch.path,
                files: [
                  { path: CONFIGURATION_FILE, text: configurationOf({ blocks: kept, },), },
                  ...listsOfOfEveryCoveredPackage(),
                ],
              },);
              /**
               The reading, which answers one fault, for the package whose block the copy leaves out.
               */
              const reading = await layoutBlocksReadingOf({ root: scratch.path, },);
              return {
                job,
                faults: messagesOf({ faults: reading.faults, },),
              };
            },),);
            for (const arm of arms) {
              expect(arm.faults,).toStrictEqual([
                `The package ${arm.job} is named among the packages this project has covered, and no block of `
                  + `${CONFIGURATION_FILE} of the shape "${LAYOUT_BLOCK_PREFIX}<job>" covers `
                  + `${crateGlobOf({ job: arm.job, },)} with the two allow lists beside its crate.`,
              ],);
            }
          },
        },),

        it({
          name: 'answers no fault for a fixture holding every covered package\'s block and its two lists',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-fixture-of-every-covered-package-', },);
            await writeTree({
              root: scratch.path,
              files: [
                {
                  path: CONFIGURATION_FILE,
                  text: configurationOf({
                    blocks: COVERED_PACKAGES.map(function blockFor(job) {
                      return blockOf({ job, },);
                    },),
                  },),
                },
                ...listsOfOfEveryCoveredPackage(),
              ],
            },);
            /**
             The reading of a tree that holds a block and both lists of every package this project has covered.
             */
            const reading = await layoutBlocksReadingOf({ root: scratch.path, },);
            // What: no fault, and one block for each covered package.
            // Why: a reading that reached no block at all would answer no fault too, which is the false green this asserts against.
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([],);
            expect(
              reading.covered.map(function jobOf(block) {
                return block.job;
              },)
                .toSorted(),
            ).toStrictEqual([...COVERED_PACKAGES,].toSorted(),);
          },
        },),

        it({
          name: 'names a package the list of covered packages repeats',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-package-named-twice-', },);
            await writeTree({
              root: scratch.path,
              files: [
                { path: CONFIGURATION_FILE, text: configurationOf({ blocks: [blockOf({ job: TEST_FOLDERS, },),], },), },
                ...listsOf({ job: TEST_FOLDERS, },),
              ],
            },);
            /**
             The reading, whose one fault is the repeated name.
             */
            const reading = await layoutBlocksReadingOf({
              root: scratch.path,
              covered: [TEST_FOLDERS, TEST_FOLDERS,],
            },);
            expect(messagesOf({ faults: reading.faults, },),).toStrictEqual([
              `The package ${TEST_FOLDERS} is named more than once among the packages this project has covered, and `
                + 'each package is named once there.',
            ],);
          },
        },),

        //endregion The packages this project has covered

        //region A configuration the reading cannot use

        it({
          name: 'names the configuration whose text is not JSON with comments',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-configuration-no-reader-takes-', },);
            await writeTree({
              root: scratch.path,
              files: [{ path: CONFIGURATION_FILE, text: 'not a configuration\n', },],
            },);
            /**
             The reading, whose one fault is the file itself.
             */
            const reading = await layoutBlocksReadingOf({ root: scratch.path, },);
            expect(reading.faults,).toHaveLength(1,);
            expect(reading.faults[0]?.block,).toBe(CONFIGURATION_FILE,);
            expect(reading.faults[0]?.message,).toContain('cannot be read as JSON with comments',);
          },
        },),

        it({
          name: 'names the configuration that stands nowhere',
          timeout: CASE_TIMEOUT_MS,
          fn: async () => {
            await using scratch = await scratchFolder({ name: 'a-tree-with-no-configuration-', },);
            /**
             The reading of a tree that holds no configuration at all, whose one fault names the file.
             */
            const reading = await layoutBlocksReadingOf({ root: scratch.path, },);
            expect(reading.faults,).toHaveLength(1,);
            expect(reading.faults[0]?.block,).toBe(CONFIGURATION_FILE,);
            expect(reading.faults[0]?.message,).toContain('cannot be read from',);
            expect(reading.covered,).toStrictEqual([],);
          },
        },),

        //endregion A configuration the reading cannot use
      ],
    },),
  ],
},);
