/**
 The ceiling a session gives the starter of held batches, and what that pass does with it: a run given `--ceiling-rounds=<n>` hands it
 to the gate it asks, unchanged, on every question; a run given none hands nothing, so the gate keeps its own default; and a value
 that is no whole number above zero is refused at the pass's start, before any gate is asked.

 Every folder here is the test's own under its temporary folder: the queue, the started folder, the runs folder, a home of its own,
 a `PATH` of its own, a stand-in `systemctl` that lists no unit, and a stand-in gate that writes every word it was given to a file of
 its own, one line per question, so the words are read rather than guessed at. Nothing here starts a batch, a unit or a run.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The name of the file the stand-in gate writes the words of each question into, which is this test's own name for it and no path any
 program of this package writes.
 */
const THE_GATES_WORDS_FILE_NAME = 'the-words-the-pass-was-given.txt';

/**
 Values a caller may write for a count of rounds that no session means, each of which the pass refuses before it asks its gate: a
 count that is zero, one that is negative, one that is a fraction, and one that is no number at all.
 */
const VALUES_THAT_ARE_NO_WHOLE_NUMBER_ABOVE_ZERO = ['0', '-3', '2.5', 'twenty',] as const;

/**
 A folder the test throws away: the two queue folders, the runs folder, a home of its own, a `PATH` of its own, the stand-in gate, and
 the file that gate writes what the pass gave it.
 */
type TestFolder = {
  readonly path: string;
  readonly waiting: string;
  readonly started: string;
  readonly runs: string;
  readonly home: string;
  readonly bins: string;
  readonly gate: string;
  readonly theGatesWords: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes the stand-in `systemctl` this test's `PATH` carries, which lists no unit: the pass asks it how many rounds are running, and a
 machine of this test starts none.

 @param file - the program's path
 
 @example
 ```ts
 await writeSystemctlThatListsNoUnit({ file: '/t/bin/systemctl', });
 ```
 */
async function writeSystemctlThatListsNoUnit({ file, }: { readonly file: string },): Promise<void> {
  await writeFile(file, '#!/usr/bin/env bash\nexit 0\n',);
  await chmod(file, 0o700,);
}

/**
 Makes one folder for the test, with a stand-in gate that writes the words of every question it is asked and answers `no` with one line
 that says why.

 The gate answers `no` so that no pass here starts a batch: what these controls read is the words the gate was given, and a pass that
 started a batch would ask the same question of a launcher this test does not write.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-held-batch-ceiling-',),);
  /**
   The folder of held batches.
   */
  const waiting = join(path, 'waiting',);
  /**
   The folder a started batch's file moves to.
   */
  const started = join(path, 'started',);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The home of the test's own.
   */
  const home = join(path, 'home',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await Promise.all([waiting, started, runs, home, bins,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await writeSystemctlThatListsNoUnit({ file: join(bins, 'systemctl',), },);
  /**
   The file the stand-in gate writes the words of each question into.
   */
  const theGatesWords = join(path, THE_GATES_WORDS_FILE_NAME,);
  /**
   The stand-in gate, which appends the words of this question as one line and then answers `no`.
   */
  const gate = join(path, 'gate-that-records-its-words.ts',);
  /**
   The program the gate runs, which is the words of a gate that records what it was asked and holds the queue.
   */
  const gateProgram = [
    `import { appendFile } from 'node:fs/promises';`,
    `await appendFile(${JSON.stringify(theGatesWords,)}, process.argv.slice(2).join(' ') + '\\n');`,
    `console.log('no');`,
    `console.log('the pool cut 0 run(s) in the last 15 minutes');`,
  ].join('\n',);
  await writeFile(gate, `${gateProgram}\n`,);
  return {
    path,
    waiting,
    started,
    runs,
    home,
    bins,
    gate,
    theGatesWords,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the pass as a program over this test's folders, with the stand-in `systemctl` ahead of the programs this machine has.

 A program is run synchronously here, which is what this package's tests of a program do: a pass that refuses its command line ends
 before it asks anything, and a test that read both streams of an asynchronous child could read an absence where a stream held a
 refusal.

 @param folder - the folder it works in

 @param words - the words the test adds to the command line, such as `--ceiling-rounds=25`

 @param passes - how many passes it makes, which is how many questions it puts to its gate

 @returns the status it ended with, and both streams

 @example
 ```ts
 const ran = await runThePass({ folder, words: ['--ceiling-rounds=25',], },);
 ```
 */
async function runThePass({
  folder,
  words = [],
  passes = 1,
}: {
  readonly folder: TestFolder;
  readonly words?: readonly string[];
  readonly passes?: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   What the pass did.
   */
  const done = spawnSync(process.execPath, [
    new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
    `--waiting-folder=${folder.waiting}`,
    `--started-folder=${folder.started}`,
    `--gate=${folder.gate}`,
    `--launcher=${join(folder.path, 'a-launcher-this-test-never-starts.ts',)}`,
    `--runs-folder=${folder.runs}`,
    `--checkout-folder=${folder.path}`,
    `--passes=${String(passes,)}`,
    '--pass-seconds=1',
    '--deadline-seconds=60',
    ...words,
  ], {
    cwd: folder.path,
    env: {
      PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
      HOME: folder.home,
      DBUS_SESSION_BUS_ADDRESS: '',
    },
    encoding: 'utf8',
    timeout: 60_000,
  },);
  return {
    status: done.status ?? 1,
    stdout: done.stdout,
    stderr: done.stderr,
  };
}

/**
 Reads the lines of the file the stand-in gate wrote.

 @param written - what that file holds

 @returns one entry per question, in the order the pass asked them

 @example
 ```ts
 const questions = linesOf('--runs-folder=/runs\n--runs-folder=/runs\n',);
 ```
 */
function linesOf(written: string,): readonly string[] {
  return written
    .split('\n',)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
}

/**
 Reads the words the stand-in gate was given, one entry per question, in the order the pass asked them.

 @param folder - the folder whose gate recorded them

 @returns one string per question, holding the words of that question, or nothing when the gate was asked nothing

 @throws the error a read of the file failed with that is no absence, so a broken fixture is never read as a gate asked nothing

 @example
 ```ts
 const questions = await theQuestionsTheGateWasAsked({ folder, },);
 ```
 */
async function theQuestionsTheGateWasAsked({ folder, }: { readonly folder: TestFolder },): Promise<readonly string[]> {
  try {
    return linesOf(await readFile(folder.theGatesWords, 'utf8',),);
  }
  catch (caught) {
    // A gate asked nothing wrote no file, which is what the control of a refusal reads: an absence is read here as no question at
    // all, and every other failure of the read is thrown, so a fixture that broke is never read as a pass that asked nothing.
    if (String(caught,).includes('ENOENT',)) {
      return [];
    }
    throw caught;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: 'start-held-batches-at-the-writers-pace --ceiling-rounds',
      children: [
        it({
          name: 'a pass given --ceiling-rounds=<n> asks its gate with that option and that value on every question',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the pass printed over three passes, each of which puts one question to the gate.
             */
            const ran = await runThePass({
              folder,
              words: ['--ceiling-rounds=25',],
              passes: 3,
            },);
            expect(ran.status,).toBe(0,);
            /**
             The words of each question the gate was asked.
             */
            const questions = await theQuestionsTheGateWasAsked({ folder, },);
            // One question per pass, so each pass asked its gate rather than the queue holding on a state that asked nothing.
            expect(questions,).toHaveLength(3,);
            for (const question of questions) {
              expect(question.split(' ',),).toContain('--ceiling-rounds=25',);
            }
            // The pass holds the queue, which is what the stand-in gate's answer says to do, and it hands that answer's line on.
            expect(ran.stdout,).toContain('(the pool cut 0 run(s) in the last 15 minutes)',);
          },
        },),
        it({
          name: 'a pass given no --ceiling-rounds asks its gate without that option, so the gate keeps its own default',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the pass printed with no ceiling named.
             */
            const ran = await runThePass({ folder, },);
            expect(ran.status,).toBe(0,);
            /**
             The words of each question the gate was asked.
             */
            const questions = await theQuestionsTheGateWasAsked({ folder, },);
            expect(questions,).toHaveLength(1,);
            for (const question of questions) {
              expect(question.split(' ',)
                .filter(function isAboutTheCeiling(word,) {
                  return word.startsWith('--ceiling-rounds',);
                },),).toEqual([],);
            }
          },
        },),
        it({
          name: 'a value that is no whole number above zero is refused at the pass\'s start, naming the option and the value, before any gate is asked',
          fn: async () => {
            await using folder = await makeFolder();
            /* oxlint-disable eslint/no-await-in-loop -- one refused line after another, each its own process, which is what a test
               of four refusals is. See doc/lint/sequential-awaits.md. */
            for (const value of VALUES_THAT_ARE_NO_WHOLE_NUMBER_ABOVE_ZERO) {
              /**
               What the pass answered a ceiling that names no count of rounds.
               */
              const ran = await runThePass({
                folder,
                words: [`--ceiling-rounds=${value}`,],
              },);
              expect(ran.status,).not.toBe(0,);
              expect(ran.stderr,).toContain(`--ceiling-rounds must be a whole number above zero; it was "${value}".`,);
              // The refusal stands before the pass asks anything: a gate given a count it could not use would answer for a ceiling
              // this run never meant.
              expect(ran.stdout,).toBe('',);
            }
            /* oxlint-enable eslint/no-await-in-loop */
            /**
             The questions the stand-in gate was given, which is none when the pass refused the count before it asked.
             */
            const questions = await theQuestionsTheGateWasAsked({ folder, },);
            expect(questions,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
