/**
 The shell a run's guard leaves in front of the real tool: the text the driver writes, and what that text does with each answer a
 guard can give it.

 Every guard and every tool here is a file this test writes under the harness's scratch root, so no test asks any service manager for
 anything and no test needs Node.

 A call is made the way a run makes one, through a link named for the program, because that name is what a shell reads as its own: the
 words a call passes on begin with it.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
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
  errorCodeOf,
  PASSES_THE_CALL_ON_SCRIPT_NAME,
  passesTheCallOnScript,
  writeThePassesTheCallOnScript,
} from '../dist/final/node/index.mjs';

/**
 The status this guard ends a refusal with, copied from the guard's own constant so that a test reads the number the shell passes on
 rather than one of its own.
 */
const REFUSAL_STATUS = 77;

/**
 The status the shell ends with when the guard named no tool it could become, which is the shell's own answer and not a refusal's.
 */
const CANNOT_BE_RUN_STATUS = 1;

/**
 A guard that answers with the plan a shell reads: the real tool's path, and then the one word to put in front of a call's words.
 */
const ANSWERS_A_PLAN = `#!/bin/sh
# What: writes the plan this test is measuring, which its caller names in its own environment.
printf '%s\\n%s' "$MONOCHROMATIC_TEST_REAL_TOOL" "$MONOCHROMATIC_TEST_IN_FRONT"
`;

/**
 A guard that refuses the call, with a sentence and the refusal's status.
 */
const REFUSES = `#!/bin/sh
# What: writes the sentence a refusal carries and ends with the refusal's status.
printf '%s' "$MONOCHROMATIC_TEST_SENTENCE"
exit \${MONOCHROMATIC_TEST_REFUSAL_STATUS}
`;

/**
 A guard that answers with two words to put in front of a call's own words, one per line after the real tool's path.
 */
const ANSWERS_TWO_WORDS = `#!/bin/sh
# What: writes the plan with two prefix words this test is measuring.
printf '%s\\n%s\\n%s' "$MONOCHROMATIC_TEST_REAL_TOOL" "$MONOCHROMATIC_TEST_FIRST_IN_FRONT" "$MONOCHROMATIC_TEST_SECOND_IN_FRONT"
`;

/**
 A guard that ends without saying anything, either with no trouble at all or with a status of its own.
 */
const SAYS_NOTHING_AND_ENDS = `#!/bin/sh
# What: ends with the status its caller named, having written nothing.
exit \${MONOCHROMATIC_TEST_STATUS}
`;

/**
 A word a shell would expand if it reached it as text, written here so that this file's own text does not: a dollar sign and then a
 name in braces.
 */
const A_WORD_A_SHELL_WOULD_EXPAND = [
  '$',
  '{HOME}',
].join('',);

/**
 A tool that records the words it was handed, one a line, and ends with a status of its own so that a test can tell whose status
 came out of the shell.
 */
const RECORDS_ITS_WORDS = `#!/bin/sh
# What: writes every word it was handed, one a line, to the file its caller named, and ends with a status of its own.
for word in "$@"; do printf '%s\\n' "$word"; done > "$MONOCHROMATIC_TEST_RECORD"
exit 3
`;

/**
 A folder of this test's own, holding the shell, the link a call is made through, and whatever else one test writes.
 */
type TestFolder = {
  /**
   The folder itself, which is the shell's folder the way a run's guard folder is.
   */
  readonly folder: string;

  /**
   The shell, written by the code under test.
   */
  readonly script: string;

  /**
   The link a call is made through, named for the program a run would name.
   */
  readonly program: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of this test's own, writes the shell into it, and makes the link a call is made through.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the folder, the shell's path and the link

 @example
 ```ts
 await using made = await makeTheShell('answers-a-plan');
 ```
 */
async function makeTheShell(name: string,): Promise<TestFolder> {
  /**
   The folder this test owns, which holds the shell and its links the way a run's guard folder holds its own.
   */
  const folder = await mkdtemp(join(scratchRoot(), `passes-on-${name}-`,),);
  await mkdir(folder, { recursive: true, },);
  /**
   The shell, written for no guard at all: a test that needs one writes the shell again, and the link keeps pointing at it.
   */
  const script = await writeThePassesTheCallOnScript({
    folder,
    entry: join(folder, 'a-guard-that-is-not-here',),
  },);
  /**
   The link a call is made through.
   */
  const program = join(folder, 'systemd-run',);
  await symlink(script, program,);
  return {
    folder,
    script,
    program,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one file of this test's own and makes it a program.

 @param path - the path to write

 @param text - the program's whole text

 @returns the path, once it can be run
 */
async function writeAProgram({ path, text, }: { readonly path: string; readonly text: string },): Promise<string> {
  await writeFile(path, text,);
  await chmod(path, 0o700,);
  return path;
}

/**
 Writes the shell of one test again, for the guard that test measures, and leaves the link where it was.

 @param made - the folder of this test

 @param entry - the guard the shell is to ask

 @returns the link a call is made through, which becomes that guard's answer
 */
async function shellForGuard({ made, entry, }: { readonly made: TestFolder; readonly entry: string },): Promise<string> {
  await writeThePassesTheCallOnScript({
    folder: made.folder,
    entry,
  },);
  return made.program;
}

/**
 Runs one call through the link of a test's own, with the environment that call is given.

 @param request - the link, the words, and the environment

 @returns what the call printed on each stream and the status it ended with

 @example
 ```ts
 const run = runThroughTheLink({ program, words: ['--user'], environment: { PATH: '/usr/bin:/bin' } });
 ```
 */
function runThroughTheLink({ program, words, environment, }: {
  readonly program: string;
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
},): { readonly printed: string; readonly status: number } {
  /**
   What the call printed and ended with.
   */
  const run = spawnSync(
    program,
    words,
    {
      encoding: 'utf8',
      env: environment,
    },
  );
  return {
    printed: `${run.stdout}${run.stderr}`,
    status: run.status ?? Number.NaN,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: passesTheCallOnScript.name,
      children: [
        it({
          name: 'names the guard\'s entry as one shell word, even where that path holds a space and a quote',
          fn: async () => {
            /**
             A path no shell would read back unchanged were it quoted any other way.
             */
            const entry = '/a folder/it\'s here/system-manager-guard-stand-in.mjs';
            /**
             The script as the driver would write it.
             */
            const script = passesTheCallOnScript({ entry, },);
            expect(script,).toContain(`'/a folder/it'\\''s here/system-manager-guard-stand-in.mjs'`,);
            // The first line is what the kernel reads to know this file is a shell's to run.
            expect(script.split('\n',)[0],).toBe('#!/bin/sh',);
          },
        },),
        it({
          name: 'writes the script as a program this account may run, and only this account',
          fn: async () => {
            await using made = await makeTheShell('a-program-of-its-own',);
            expect((await stat(made.script,)).mode & 0o777,).toBe(0o700,);
            expect(await readFile(made.script, 'utf8',),).toBe(passesTheCallOnScript({ entry: join(made.folder, 'a-guard-that-is-not-here',), },),);
          },
        },),
        it({
          name: 'writes the script again over one that is already there, so a run folder started twice needs no removal first',
          fn: async () => {
            await using made = await makeTheShell('written-twice',);
            /**
             The second write, for another guard.
             */
            const again = await writeThePassesTheCallOnScript({ folder: made.folder, entry: join(made.folder, 'the-second-guard',), },);
            expect(again,).toBe(made.script,);
            expect((await stat(again,)).mode & 0o777,).toBe(0o700,);
            expect(await readFile(again, 'utf8',),).toContain(join(made.folder, 'the-second-guard',),);
          },
        },),
        it({
          name: 'is named inside the folder of links, after what it does to one call',
          fn: async () => {
            await using made = await makeTheShell('the-name-it-has',);
            expect(made.script,).toBe(join(made.folder, PASSES_THE_CALL_ON_SCRIPT_NAME,),);
          },
        },),
      ],
    },),
    describe({
      name: 'the shell a link stands for',
      children: [
        it({
          name: 'runs the tool the guard named, with the word it put in front of the call\'s own words, and keeps its status',
          fn: async () => {
            await using made = await makeTheShell('runs-the-tool',);
            /**
             The record the tool writes its own words to.
             */
            const record = join(made.folder, 'the-words-the-tool-was-handed',);
            /**
             The tool the guard names.
             */
            const tool = await writeAProgram({ path: join(made.folder, 'a-real-tool',), text: RECORDS_ITS_WORDS, },);
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: ANSWERS_A_PLAN, },);
            const program = await shellForGuard({ made, entry, },);
            /**
             What the call printed and ended with.
             */
            const run = runThroughTheLink({
              program,
              words: ['--user', '--scope', '--', 'true',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_REAL_TOOL: tool,
                MONOCHROMATIC_TEST_IN_FRONT: '--no-ask-password',
                MONOCHROMATIC_TEST_RECORD: record,
              },
            });
            expect(run.status,).toBe(3,);
            // The guard's word stands in front of the call's own words, and the call's words are its own.
            expect(await readFile(record, 'utf8',),).toBe('--no-ask-password\n--user\n--scope\n--\ntrue\n',);
          },
        },),
        it({
          name: 'runs the tool with every word the guard put in front of the call\'s own words, one per line',
          fn: async () => {
            await using made = await makeTheShell('runs-the-tool-with-two-words',);
            /**
             The record the tool writes its own words to.
             */
            const record = join(made.folder, 'the-words-the-tool-was-handed',);
            /**
             The tool the guard names.
             */
            const tool = await writeAProgram({ path: join(made.folder, 'a-real-tool',), text: RECORDS_ITS_WORDS, },);
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard-with-two-words',), text: ANSWERS_TWO_WORDS, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['--user', '--scope', '--', 'true',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_REAL_TOOL: tool,
                MONOCHROMATIC_TEST_FIRST_IN_FRONT: '--slice=agent.slice',
                MONOCHROMATIC_TEST_SECOND_IN_FRONT: '--unit=pi-demo-1',
                MONOCHROMATIC_TEST_RECORD: record,
              },
            });
            expect(run.status,).toBe(3,);
            expect(await readFile(record, 'utf8',),).toBe('--slice=agent.slice\n--unit=pi-demo-1\n--user\n--scope\n--\ntrue\n',);
          },
        },),
        it({
          name: 'runs the tool with the call\'s own words when the guard puts none in front of them',
          fn: async () => {
            await using made = await makeTheShell('puts-nothing-in-front',);
            /**
             The record the tool writes its own words to.
             */
            const record = join(made.folder, 'the-words-the-tool-was-handed',);
            /**
             The tool the guard names.
             */
            const tool = await writeAProgram({ path: join(made.folder, 'a-real-tool',), text: RECORDS_ITS_WORDS, },);
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: ANSWERS_A_PLAN, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['--user', '--version',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_REAL_TOOL: tool,
                MONOCHROMATIC_TEST_IN_FRONT: '',
                MONOCHROMATIC_TEST_RECORD: record,
              },
            });
            expect(run.status,).toBe(3,);
            expect(await readFile(record, 'utf8',),).toBe('--user\n--version\n',);
          },
        },),
        it({
          name: 'reads a word holding a line feed, a dollar sign and a quote as the one word it was given',
          fn: async () => {
            await using made = await makeTheShell('keeps-the-words',);
            /**
             The record the tool writes its own words to.
             */
            const record = join(made.folder, 'the-words-the-tool-was-handed',);
            /**
             The tool the guard names.
             */
            const tool = await writeAProgram({ path: join(made.folder, 'a-real-tool',), text: RECORDS_ITS_WORDS, },);
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: ANSWERS_A_PLAN, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['line\nfeed', `$HOME $$ ${A_WORD_A_SHELL_WOULD_EXPAND}`, 'it\'s "quoted"', '',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_REAL_TOOL: tool,
                MONOCHROMATIC_TEST_IN_FRONT: '',
                MONOCHROMATIC_TEST_RECORD: record,
              },
            });
            expect(run.status,).toBe(3,);
            expect(await readFile(record, 'utf8',),).toBe(`line\nfeed\n$HOME $$ ${A_WORD_A_SHELL_WOULD_EXPAND}\nit's "quoted"\n\n`,);
          },
        },),
        it({
          name: 'prints the guard\'s sentence and ends with the refusal\'s status, running nothing',
          fn: async () => {
            await using made = await makeTheShell('refuses',);
            /**
             The record a tool would write, which a refused call must never reach.
             */
            const record = join(made.folder, 'the-words-the-tool-was-handed',);
            /**
             The sentence the refusal carries.
             */
            const sentence = '`systemctl kill x.service` is refused, and nothing was sent.';
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: REFUSES, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['kill', 'x.service',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_SENTENCE: sentence,
                MONOCHROMATIC_TEST_REFUSAL_STATUS: String(REFUSAL_STATUS,),
                MONOCHROMATIC_TEST_RECORD: record,
              },
            });
            expect(run.status,).toBe(REFUSAL_STATUS,);
            expect(run.printed,).toBe(`${sentence}\n`,);
            /**
             Whether the tool was reached at all, which a refused call must never do.
             */
            let reached = 'the tool was not reached';
            try {
              reached = await readFile(record, 'utf8',);
            }
            catch (error) {
              // A record that is not there is what a refused call leaves behind, which is this test's answer; anything else stops it.
              if (errorCodeOf(error,) !== 'ENOENT') {
                throw error;
              }
            }
            expect(reached,).toBe('the tool was not reached',);
          },
        },),
        it({
          name: 'says so itself when the guard answers a plan and names no tool, and ends with a status that is not a refusal\'s',
          fn: async () => {
            await using made = await makeTheShell('names-no-tool',);
            /**
             The guard that ends with no trouble and says nothing.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: SAYS_NOTHING_AND_ENDS, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: [],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_STATUS: '0',
              },
            });
            expect(run.status,).toBe(CANNOT_BE_RUN_STATUS,);
            expect(run.printed,).toContain('with status 0 and named no tool to become',);
          },
        },),
        it({
          name: 'says so itself, with the guard\'s own status, when the guard says nothing at all',
          fn: async () => {
            await using made = await makeTheShell('says-nothing',);
            /**
             The status a guard of the test's own ends with, which is no status of the guard's own.
             */
            const statusOfTheGuard = 4;
            /**
             The guard that ends with that status and says nothing.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: SAYS_NOTHING_AND_ENDS, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['--user',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_STATUS: String(statusOfTheGuard,),
              },
            });
            expect(run.status,).toBe(statusOfTheGuard,);
            expect(run.printed,).toContain('said nothing about why',);
          },
        },),
        it({
          name: 'says so itself when the tool the guard named is not a program this account may run',
          fn: async () => {
            await using made = await makeTheShell('a-tool-that-is-not-there',);
            /**
             The guard the shell asks.
             */
            const entry = await writeAProgram({ path: join(made.folder, 'a-guard',), text: ANSWERS_A_PLAN, },);
            const program = await shellForGuard({ made, entry, },);
            const run = runThroughTheLink({
              program,
              words: ['--user',],
              environment: {
                PATH: '/usr/bin:/bin',
                MONOCHROMATIC_TEST_REAL_TOOL: join(made.folder, 'a-tool-that-was-never-written',),
                MONOCHROMATIC_TEST_IN_FRONT: '',
              },
            });
            expect(run.status,).toBe(CANNOT_BE_RUN_STATUS,);
            expect(run.printed,).toContain('could not become it',);
          },
        },),
      ],
    },),
  ],
},);
