/**
 The two halves of the next free machine prefix that are read without going anywhere: the shapes a prefix, a series and a label
 have, the walk itself, and the reading of the prompts under the runs folder.

 The command that reads the checkout's tree is `next-free-machine-prefix.unit.test.ts`, which runs it as a program against a
 stand-in git.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  LABEL_REGEXP_TEXT,
  MachinePrefixUnreadableError,
  PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
  PROMPT_FILE_ENDING,
  firstFreePrefix,
  isAPrefix,
  isASeries,
  prefixesInTheRunsFolder,
  prefixesInTheTreeOfMain,
  prefixesOfAPrompt,
  prefixesOfTheWalk,
  prefixesOfTreeLabels,
} from '../dist/final/node/index.mjs';

/**
 How many prefixes one first letter walks: the second half runs `a` to `z`.
 */
const PREFIXES_PER_FIRST_LETTER = 26;

/**
 How many prefixes the session's habit series holds, every first letter once.
 */
const PREFIXES_IN_THE_HABIT_SERIES = PREFIXES_PER_FIRST_LETTER * 26;

/**
 The first prefix the session's helper hands out, which is the first letter of its own series with `a`.
 */
const FIRST_PREFIX_IN_HABIT_ORDER = 'ua';

/**
 The text a stand-in git prints for a grep it refuses an option of, copied from a real run on this machine
 (`keep/main-tree-labels-read-2026-12-04-r2.stderr.txt` beside this round's report holds the whole capture).
 */
const REAL_UNKNOWN_OPTION_LINE = "error: unknown option `no-filename'";

/**
 The prefix the habit series reaches after its last `z` block begins, and the one after it: on 2026-12-03 the session recorded
 that `zy` was the last prefix it handed out of that series (`doc/handover/cli-git-rust-implementation.md`).
 */
const PREFIX_HANDED_OUT_LAST = 'zy';

/**
 The prefix the habit series reaches directly after {@link PREFIX_HANDED_OUT_LAST}.
 */
const PREFIX_AFTER_IT = 'zz';

/**
 A prefix one named series reaches first, which no habit-order walk reaches first.
 */
const FIRST_PREFIX_OF_A_NAMED_SERIES = 'qa';

/**
 The folder a test throws away, holding the runs folder it fills.

 @param name - what the folder holds, so a reader of the scratch root knows which test left it

 @returns the folder, and the runs folder inside it

 @example
 ```ts
 await using fixture = await makeRunsFolder('two-prompts');
 ```
 */
async function makeRunsFolder(name: string,): Promise<{
  readonly runs: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder, named for what the test fills it with.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    `pi-machine-prefix-${name}-`,
  ),);
  /**
   The runs folder the prompts lie in.
   */
  const runs = join(
    folder,
    'pi-runs',
  );
  await mkdir(runs,);
  return {
    runs,
    async [Symbol.asyncDispose]() {
      // A folder a test refused the way of is given its owner bits back first, or the removal cannot list what is inside.
      await giveBackTheOwnerBits(folder,);
      await giveBackTheOwnerBits(runs,);
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Gives a folder a test refused the way of its owner bits back, so removing the folder can list what is inside it.

 @param path - the folder to give the owner bits back to

 @example
 ```ts
 await giveBackTheOwnerBits(fixture.runs,);
 ```
 */
async function giveBackTheOwnerBits(path: string,): Promise<void> {
  try {
    await chmod(path, 0o700,);
  }
  catch (error) {
    // A folder that is gone or already listable needs nothing given back, and a test's own folder is thrown away next either way.
    console.debug(`the owner bits of ${path} were not given back: ${String(error,)}`,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: prefixesOfAPrompt.name,
      children: [
        it({
          name: 'reads the three forms a prompt names a prefix in',
          fn: async () => {
            /**
             One prompt, naming a prefix in each of the three ways a prompt writes one.
             */
            const named = prefixesOfAPrompt(
              'A machine of this round begins `up-`.\nThe gate machine begin `ue-`.\nEvery listing carries prefix `xb-`.\n',
            );
            expect([...named,],).toStrictEqual([
              'up',
              'ue',
              'xb',
            ],);
          },
        },),
        it({
          name: 'reads a prefix once however many times the prompt names it',
          fn: async () => {
            expect([...prefixesOfAPrompt('begins `up-`, prefix `up-`, begin `up-`',),],).toStrictEqual(['up',],);
          },
        },),
        it({
          name: 'reads no prefix from a prompt that names none',
          fn: async () => {
            expect([...prefixesOfAPrompt('A round of this repository rents no machine.',),],).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads no prefix from a word that only looks like one of the three',
          fn: async () => {
            // The session's helper reads the three words and a code span after each, so a prefix written into prose without the
            // code span is no way a prompt names one, and this reads it the way the helper does.
            expect([...prefixesOfAPrompt('a machine of the prefix up- stands',),],).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: prefixesOfTreeLabels.name,
      children: [
        it({
          name: 'reads a label of a round\'s shape and an option that names a prefix',
          fn: async () => {
            // The two shapes are scanned one after the other, so the prefixes are compared in a fixed order rather than in the
            // order the shapes are read in.
            expect([...prefixesOfTreeLabels('xb-r1\n--prefix yc-\n',),].toSorted(),).toStrictEqual([
              'xb',
              'yc',
            ],);
          },
        },),
        it({
          name: 'reads a label whose number runs to more than one digit',
          fn: async () => {
            expect([...prefixesOfTreeLabels('vf-r10\n',),],).toStrictEqual(['vf',],);
          },
        },),
        it({
          name: 'reads no prefix from a tree that holds none',
          fn: async () => {
            expect([...prefixesOfTreeLabels('',),],).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads no prefix from a word that looks like one but is no label',
          fn: async () => {
            // The width is what makes a prefix a prefix: a three-letter word before the hyphen is no label of a round, and this
            // reads none out of it.
            expect([...prefixesOfTreeLabels('the word xxr-r1 and ab-rr1\n',),],).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: isAPrefix.name,
      children: [
        it({
          name: 'accepts two letters a to z',
          fn: async () => {
            for (const prefix of [
              'ua',
              'zb',
              'xb',
              'zz',
            ]) {
              // Each value is named by the loop, so a failure names the prefix that broke it.
              expect(isAPrefix(prefix,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'refuses anything that is not exactly two letters a to z',
          fn: async () => {
            for (const value of [
              '',
              'u',
              'uab',
              'uA',
              'Ua',
              'u1',
              'u-',
            ]) {
              expect(isAPrefix(value,),).toBe(false,);
            }
          },
        },),
      ],
    },),
    describe({
      name: isASeries.name,
      children: [
        it({
          name: 'accepts one or more letters a to z',
          fn: async () => {
            for (const series of [
              PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
              'u',
              'qa',
            ]) {
              expect(isASeries(series,),).toBe(true,);
            }
          },
        },),
        it({
          name: 'refuses an empty series and anything holding a character that is no letter a to z',
          fn: async () => {
            for (const series of [
              '',
              'u-',
              'U',
              'u a',
              '1',
            ]) {
              expect(isASeries(series,),).toBe(false,);
            }
          },
        },),
      ],
    },),
    describe({
      name: firstFreePrefix.name,
      children: [
        it({
          name: 'walks the series it was given, and the default the session\'s helper walks',
          fn: async () => {
            /**
             The prefixes the default walk reaches, in the order it reaches them.
             */
            const habitWalk = prefixesOfTheWalk(PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,);
            // The session's helper walks `u` to `z` and then `a` to `t`, each with `a` to `z`, so the first prefix it hands out
            // is `ua` and not `aa`.
            expect(habitWalk[0],).toBe(FIRST_PREFIX_IN_HABIT_ORDER,);
            expect(habitWalk,).toHaveLength(PREFIXES_IN_THE_HABIT_SERIES,);
            // The session recorded that `zy` was the last prefix it handed out of that series, so the walk after it must reach
            // `zz`: a default of `a` to `z` would have reached `aa` there and handed out a prefix two rounds had.
            expect(habitWalk[habitWalk.indexOf(PREFIX_HANDED_OUT_LAST,) + 1],).toBe(PREFIX_AFTER_IT,);
            /**
             Every prefix up to and including the one the session handed out last, which the walk must skip.
             */
            const named = new Set(habitWalk.slice(
              0,
              habitWalk.indexOf(PREFIX_HANDED_OUT_LAST,) + 1,
            ),);
            expect(firstFreePrefix({
              series: PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
              used: named,
            },),).toStrictEqual({
              prefix: PREFIX_AFTER_IT,
              skipped: named.size,
            },);
            // A series the caller names reaches its own first prefix, not the habit walk's.
            expect(firstFreePrefix({
              series: FIRST_PREFIX_OF_A_NAMED_SERIES,
              used: new Set<string>(),
            },),).toStrictEqual({
              prefix: FIRST_PREFIX_OF_A_NAMED_SERIES,
              skipped: 0,
            },);
          },
        },),
        it({
          name: 'hands out no prefix when every prefix of the series is named',
          fn: async () => {
            /**
             Every prefix the walk of one first letter reaches.
             */
            const all = new Set(prefixesOfTheWalk('u',),);
            expect(all.size,).toBe(PREFIXES_PER_FIRST_LETTER,);
            expect(firstFreePrefix({
              series: 'u',
              used: all,
            },),).toStrictEqual({
              skipped: PREFIXES_PER_FIRST_LETTER,
            },);
          },
        },),
      ],
    },),
    describe({
      name: prefixesInTheRunsFolder.name,
      children: [
        it({
          name: `reads every prompt file and the prefix each one names, and leaves a run folder of a prompt's name alone`,
          fn: async () => {
            await using fixture = await makeRunsFolder('two-prompts',);
            await writeFile(
              join(fixture.runs, `a-round${PROMPT_FILE_ENDING}`,),
              'A machine of this round begins `up-`.\n',
            );
            await writeFile(
              join(fixture.runs, `another-round${PROMPT_FILE_ENDING}`,),
              'The gate machine begin `ue-`.\n',
            );
            // A run folder whose name ends the way a prompt's does is no prompt: it is a folder, and the prompt files are what
            // this reads.
            await mkdir(join(fixture.runs, `a-run-folder${PROMPT_FILE_ENDING}`,),);
            await writeFile(join(fixture.runs, 'a-batch-list.json',), '[]',);
            /**
             What the folder answered.
             */
            const read = await prefixesInTheRunsFolder(fixture.runs,);
            expect(read.prompts,).toBe(2,);
            expect([...read.prefixes,].toSorted(),).toStrictEqual([
              'ue',
              'up',
            ],);
          },
        },),
        it({
          name: 'refuses a runs folder that is not there, because a folder nobody read is never a folder holding no prompt',
          fn: async () => {
            await using fixture = await makeRunsFolder('no-runs-folder',);
            /**
             A path no folder stands at, under the folder this test throws away. A mistyped `--runs-folder` reads as this, and
             every prefix a prompt under the real folder names would look free, so it is a stop rather than an empty answer.
             */
            const absent = join(
              fixture.runs,
              'pi-runs',
            );
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheRunsFolder(absent,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain(absent,);
            expect((caught as Error).message,).toContain('ENOENT',);
          },
        },),
        it({
          name: 'refuses a runs folder the operating system denied the way into',
          fn: async () => {
            await using fixture = await makeRunsFolder('a-denied-folder',);
            await chmod(fixture.runs, 0o000,);
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheRunsFolder(fixture.runs,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            // A folder that denies the way is never "no prompt names that prefix": the stop names the folder and says what the
            // operating system answered about it.
            expect((caught as Error).message,).toContain(fixture.runs,);
            expect((caught as Error).message,).toContain('EACCES',);
          },
        },),
        it({
          name: 'refuses a prompt the operating system denied the way into',
          fn: async () => {
            await using fixture = await makeRunsFolder('a-denied-prompt',);
            /**
             The prompt file, whose way is refused rather than its content being unreadable.
             */
            const prompt = join(fixture.runs, `a-round${PROMPT_FILE_ENDING}`,);
            await writeFile(prompt, 'begins `up-`\n',);
            await chmod(prompt, 0o000,);
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheRunsFolder(fixture.runs,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain(prompt,);
          },
        },),
        it({
          name: 'reads a prompt as naming no prefix when it is gone by the time it is opened',
          fn: async () => {
            await using fixture = await makeRunsFolder('a-vanishing-prompt',);
            // A prompt that is there when the folder is listed and gone when it is opened is no stop: it is not there, which is
            // what this reads as naming no prefix. A link to a path that is not there is that state, held still for the test.
            await symlink(
              join(
                fixture.runs,
                'the-prompt-that-was-removed',
              ),
              join(fixture.runs, `a-round${PROMPT_FILE_ENDING}`,),
            );
            expect(await prefixesInTheRunsFolder(fixture.runs,),).toStrictEqual({
              prompts: 0,
              prefixes: new Set<string>(),
            },);
          },
        },),
      ],
    },),
    describe({
      name: prefixesInTheTreeOfMain.name,
      children: [
        it({
          name: 'asks git in the checkout folder for the whole tree of origin/main, with no pathspec',
          fn: async () => {
            /**
             Every question the stand-in git was asked, as its words and the folder it was asked in.
             */
            const asked: { readonly words: readonly string[]; readonly folder?: string }[] = [];
            /**
             What the tree read answered.
             */
            const read = await prefixesInTheTreeOfMain({
              run: async function standIn(request,) {
                asked.push({
                  words: request.words,
                  ...(request.folder === undefined ? {} : { folder: request.folder, }),
                },);
                return {
                  status: 0,
                  stdout: 'origin/main:README.md:the machine xb-r1 and --prefix yc-\n',
                  stderr: '',
                };
              },
              checkoutFolder: '/repo',
            },);
            expect([...read.prefixes,].toSorted(),).toStrictEqual([
              'xb',
              'yc',
            ],);
            expect(asked,).toHaveLength(2,);
            expect(asked[0]?.words,).toStrictEqual([
              'rev-parse',
              '--verify',
              '--quiet',
              'origin/main',
            ],);
            // The read gives no pathspec, which is what keeps git's `1` for a tree with no label apart from its `1` for a path it
            // cannot use, and it stands on `origin/main` rather than on the worktree of whichever round runs it.
            expect(asked[1]?.words,).toStrictEqual([
              'grep',
              '--extended-regexp',
              LABEL_REGEXP_TEXT,
              'origin/main',
            ],);
            expect(asked[1]?.folder,).toBe('/repo',);
          },
        },),
        it({
          name: 'reads no label from a tree git answered 1 about, which is the good case as much as 0 is',
          fn: async () => {
            /**
             What the tree read answered for a branch that is there and a tree with no label, which git answers `1` about.
             */
            const read = await prefixesInTheTreeOfMain({
              run: async function standIn(request,) {
                return {
                  status: request.words[0] === 'grep' ? 1 : 0,
                  stdout: '',
                  stderr: '',
                };
              },
              checkoutFolder: '/repo',
            },);
            expect(read.prefixes.size,).toBe(0,);
          },
        },),
        it({
          name: 'refuses a tree read that ended with a status that is neither 0 nor 1',
          fn: async () => {
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheTreeOfMain({
                run: async function standIn() {
                  return {
                    status: 2,
                    stdout: '',
                    stderr: '',
                  };
                },
                checkoutFolder: '/repo',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain('status 2',);
          },
        },),
        it({
          name: 'refuses a tree read that complained although it exited 128, which is no tree with no label',
          fn: async () => {
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheTreeOfMain({
                run: async function standIn() {
                  return {
                    status: 128,
                    stdout: '',
                    stderr: REAL_UNKNOWN_OPTION_LINE,
                  };
                },
                checkoutFolder: '/repo',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain(REAL_UNKNOWN_OPTION_LINE,);
          },
        },),
        it({
          name: 'refuses a read git never ran to an exit for',
          fn: async () => {
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheTreeOfMain({
                run: async function standIn() {
                  return {
                    status: -1,
                    stdout: '',
                    stderr: '',
                    problem: 'spawn git ENOENT',
                  };
                },
                checkoutFolder: '/repo',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain('spawn git ENOENT',);
          },
        },),
        it({
          name: 'refuses a checkout whose branch could not be verified',
          fn: async () => {
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheTreeOfMain({
                run: async function standIn() {
                  return {
                    status: 1,
                    stdout: '',
                    stderr: '',
                  };
                },
                checkoutFolder: '/repo',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain('origin/main',);
            expect((caught as Error).message,).toContain('git fetch origin',);
          },
        },),
        it({
          name: 'refuses a branch check that complained although it exited zero',
          fn: async () => {
            /**
             What was thrown, when anything was.
             */
            let caught: unknown;
            try {
              await prefixesInTheTreeOfMain({
                run: async function standIn() {
                  return {
                    status: 0,
                    stdout: '',
                    stderr: 'fatal: a warning about the checkout',
                  };
                },
                checkoutFolder: '/repo',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MachinePrefixUnreadableError,);
            expect((caught as Error).message,).toContain('fatal: a warning about the checkout',);
          },
        },),
      ],
    },),
  ],
},);
