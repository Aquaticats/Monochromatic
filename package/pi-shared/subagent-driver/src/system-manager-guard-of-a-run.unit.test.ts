/**
 The guard of one run as a caller reaches it: the links first on the run's `PATH`, the shell they point at, and the entry that shell
 asks what a call comes to. Every call here is made through a link named for the program, because that name is what the guard reads as
 the program of the call.

 The two properties this test exists for are the two the `cargo-shadow` suite failed on inside a round of 2026-11-30: a word that is
 not UTF-8 reaches the tool as the bytes its caller wrote, and the tool's three standard descriptors are the ones its caller set.
 Both are asserted beside the same call made with nothing standing in front of the tool, so a difference is the guard's.

 Every tool and every link is a file this test writes under the harness's scratch root, so no test asks any service manager for
 anything.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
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
  type AProgramTheGuardStandsInFor,
  callAsWritten,
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  errorCodeOf,
  isAProgramThatEndsTheMachine,
  LINK_NAMES_OF_THE_GUARD,
  PROGRAMS_THAT_END_THE_MACHINE,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  SLICE_WORD_OF_A_RUNS_UNIT,
  STAND_IN_PROGRAMS,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
  UNITS_STARTED_VARIABLE,
  UNIT_PREFIX_VARIABLE,
  writeThePassesTheCallOnScript,
} from '../dist/final/node/index.mjs';

/**
 The built entry the shell runs to ask what a call comes to.

 A run's links point at the shell rather than at this file, and the shell names this file, so this test writes the shell the way
 arming a run writes it. The entry the links of a run armed before this change start directly is
 `the-old-stand-in-entry-answers-as-main-does.unit.test.ts`, which is where its answers are pinned.
 */
const GUARD_ENTRY = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'system-manager-guard-of-a-run.mjs',);

/**
 Hands one call's words to a program, taken from standard input as bytes: the words are read NUL-separated, so a word that is not
 UTF-8 reaches the program as the bytes it is, which Node's own `spawn` could not have given it.
 */
const HANDS_THE_BYTES_ON = `#!/bin/sh
# What: runs the program named first with the words read from standard input, NUL-separated, so the words are the bytes of that file
# and nothing between them can re-encode them.
exec xargs --null --no-run-if-empty "$1"
`;

/**
 Records the words it was handed as bytes, NUL-separated, so a test can tell a word that arrived unchanged from one that was
 re-encoded on the way.
 */
const RECORDS_ITS_WORDS_AS_BYTES = `#!/bin/sh
# What: writes every word it was handed, each as the bytes it is, NUL-separated, to the file its caller named.
for word in "$@"; do printf '%s\\0' "$word"; done > "$MONOCHROMATIC_TEST_WORDS_AS_BYTES"
exit 0
`;

/**
 Reports the file-status flags of its own three standard descriptors, so a test can tell what a caller set from what the program in
 front of it left behind. `O_NONBLOCK` is `04000` in these flags.
 */
const REPORTS_ITS_DESCRIPTORS = `#!/bin/sh
# What: writes the octal file-status flags of descriptors 0, 1 and 2, as procfs reports them, to the file its caller named.
for descriptor in 0 1 2; do
  printf '%s:%s ' "$descriptor" "$(grep --only-matching 'flags:[[:space:]]*[0-7]*' /proc/self/fdinfo/$descriptor | tr --delete '[:space:]')"
done > "$MONOCHROMATIC_TEST_DESCRIPTORS"
`;

/**
 Records every word it was handed, one a line, and ends with the status its caller named, so a test reads which words the real tool
 was given rather than which words the guard was given.
 */
const RECORDS_ITS_WORDS = `#!/bin/sh
# What: writes every word it was handed, one a line, to the file its caller named, and ends with the status that caller named.
for word in "$@"; do printf '%s\\n' "$word"; done > "$MONOCHROMATIC_TEST_RECORD"
exit "\${MONOCHROMATIC_TEST_TOOL_STATUS:-0}"
`;

/**
 The bit `O_NONBLOCK` sets in the flags procfs reports for one descriptor (`flags:` in `/proc/self/fdinfo/<n>`, octal), which is what
 a runtime leaves behind on a descriptor it hands to a stream of its own.
 */
const NON_BLOCKING_FLAG = '04000';

/**
 Two bytes that no UTF-8 text can hold, made from their code points rather than written as escapes so that a reader sees which bytes
 they are: `0xFF` and `0xFE`, which begin no UTF-8 sequence of any length.
 */
const bytesNoUtf8TextCanHold = String.fromCodePoint(
  0xFF,
  0xFE,
);

/**
 A folder of one test's own, holding the links a run reaches, the real tools behind them, and the run folder the guard notes refusals
 in.
 */
type TestArms = {
  /**
   The folder the links are in, which is first on the `PATH` a call is given.
   */
  readonly links: string;

  /**
   The folder of links of the same names that point straight at the entry, with no shell in front of them: the shape a guard folder
   armed before 2026-11-30 holds, and the shape any of these names would have if the shell were left out of the folder.
   */
  readonly linksStraightAtTheEntry: string;

  /**
   The folder the real tools are written into.
   */
  readonly realTools: string;

  /**
   The folder a refused call is noted in.
   */
  readonly runFolder: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes the links of one test, the shell they point at, and one real tool behind each of them.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the folders and the links

 @example
 ```ts
 await using arms = await makeTestArms('passes-the-bytes-on');
 ```
 */
async function makeTestArms(name: string,): Promise<TestArms> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), `guard-of-a-run-${name}-`,),);
  /**
   The folder the links are in.
   */
  const links = join(folder, 'links',);
  /**
   The folder the real tools are written into.
   */
  const realTools = join(folder, 'real-tools',);
  /**
   The folder a refused call is noted in.
   */
  const runFolder = join(folder, 'run',);
  /**
   The folder of links that point straight at the entry, with no shell in front of them.
   */
  const linksStraightAtTheEntry = join(folder, 'links-straight-at-the-entry',);
  await Promise.all([links, realTools, runFolder, linksStraightAtTheEntry,].map(async function makeOne(directory,) {
    await mkdir(directory, { recursive: true, },);
  },));
  /**
   The shell every link points at, which is the program that becomes the real tool.
   */
  const passOn = await writeThePassesTheCallOnScript({
    folder: links,
    entry: GUARD_ENTRY,
  },);
  await Promise.all(
    LINK_NAMES_OF_THE_GUARD.map(async function makeOneLink(program,) {
      /**
       One real tool, which records what it was handed and ends with the status this test named. Only a manager client's name is
       ever handed to a tool, and a name that only ends the machine is written one too so that a wrong decision would show here.
       */
      const real = join(realTools, program,);
      await writeFile(real, RECORDS_ITS_WORDS,);
      await chmod(real, 0o700,);
      await symlink(passOn, join(links, program,),);
    },),
  );
  // One link of each name the arming makes, pointing straight at the entry: no shell stands between a caller and the entry here.
  await Promise.all(LINK_NAMES_OF_THE_GUARD.map(async function makeOneStraightLink(linkName,) {
    await symlink(GUARD_ENTRY, join(linksStraightAtTheEntry, linkName,),);
  },));
  return {
    links,
    linksStraightAtTheEntry,
    realTools,
    runFolder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The environment one call of a run's is given: this test's `PATH`, the variables the driver writes, and whatever the call itself is to
 read.

 @param arms - the folders of this test

 @param extra - the variables a fixture of this test reads, which a run's own calls never carry

 @returns the environment for one call

 @example
 ```ts
 const environment = environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_RECORD: record } });
 ```
 */
function environmentOfTheCall({ arms, extra, }: {
  readonly arms: TestArms;
  readonly extra?: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return {
    PATH: `${arms.links}:/usr/bin:/bin`,
    [REAL_SYSTEMCTL_VARIABLE]: join(arms.realTools, 'systemctl',),
    [REAL_SYSTEMD_RUN_VARIABLE]: join(arms.realTools, 'systemd-run',),
    [CALLS_REFUSED_VARIABLE]: join(arms.runFolder, CALLS_REFUSED_FILE_NAME,),
    ...extra,
  };
}

/**
 Runs one call the way a run's own command would: the link's path, and the environment the driver wrote for that run.

 @param request - the folders, the program, the words, and what the call reads

 @returns what the call printed on each stream and the status it ended with

 @example
 ```ts
 const run = runThroughTheLink({ arms, program: 'systemctl', words: ['--user', 'is-active', 'a.service'] });
 ```
 */
function runThroughTheLink({ arms, program, words, extra, }: {
  readonly arms: TestArms;
  readonly program: string;
  readonly words: readonly string[];
  readonly extra?: Readonly<Record<string, string>>;
},): { readonly printed: string; readonly status: number } {
  /**
   What the call printed and ended with.
   */
  const run = spawnSync(
    join(arms.links, program,),
    words,
    {
      encoding: 'utf8',
      env: environmentOfTheCall({ arms, ...(extra === undefined ? {} : { extra, }), }),
    },
  );
  return {
    printed: `${run.stdout}${run.stderr}`,
    status: run.status ?? Number.NaN,
  };
}

//region Every name a stand-in is reached by, in every way a guard folder reaches the entry

/**
 The required properties a `systemd-run --user` call carries in this test, so the call reaches the question the test asks about it.
 */
const THE_PROPERTY_WORDS: readonly string[] = [
  '--property=RuntimeMaxSec=60',
  '--property=MemoryMax=64M',
  '--property=CPUQuota=10%',
  '--property=TasksMax=16',
];

/**
 The call every stand-in is given, which a manager client must pass on untouched and a name that only ends the machine must refuse.
 */
const THE_CALL_EVERY_STAND_IN_IS_GIVEN: readonly string[] = ['--user', '--scope', '--', 'true',];

/**
 The call a `systemd-run --user` link is given, which carries the required properties and still names no slice.
 */
const CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES: readonly string[] = ['--user', '--scope', ...THE_PROPERTY_WORDS, '--', 'true',];

/**
 The same call without its `--user`, which every manager client must refuse.
 */
const THE_SAME_CALL_WITHOUT_ITS_USER: readonly string[] = THE_CALL_EVERY_STAND_IN_IS_GIVEN.slice(1,);

/**
 One call this test makes of a stand-in, and what the guard must answer it with.
 */
type ACallOfOneStandIn = {
  /**
   What the call is, in the words a reader of a failing test needs.
   */
  readonly what: string;

  /**
   The words after the program's own name.
   */
  readonly words: readonly string[];

  /**
   Whether the guard lets this call through, which only a call of a manager client can be.
   */
  readonly passes: boolean;

  /**
   Whether this call names a program whose whole purpose is to end the machine, whose refusal says so in its own words.
   */
  readonly endsTheMachine: boolean;
};

/**
 The calls one stand-in is given, which are the ones the guard's own lists say it answers.

 @param name - one name the arming makes a link for

 @returns the calls this test makes through that link

 @throws Error when the name is neither a manager client nor a name that ends the machine, because this test then cannot say what
 a call of it is

 @example
 ```ts
 const calls = theCallsOf({ name: 'systemd-run' });
 ```
 */
function theCallsOf({ name, }: { readonly name: AProgramTheGuardStandsInFor },): readonly ACallOfOneStandIn[] {
  if (isAProgramThatEndsTheMachine(name,)) {
    return [
      {
        what: 'the call every stand-in is given',
        words: THE_CALL_EVERY_STAND_IN_IS_GIVEN,
        passes: false,
        endsTheMachine: true,
      },
    ];
  }
  if (STAND_IN_PROGRAMS.some(function sameAsThisName(one,) {
    return one === name;
  },)) {
    return [
      {
        what: 'the call every stand-in is given',
        words: (name === 'systemd-run') ? CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES : THE_CALL_EVERY_STAND_IN_IS_GIVEN,
        passes: true,
        endsTheMachine: false,
      },
      {
        what: 'the same call without its `--user`',
        words: THE_SAME_CALL_WITHOUT_ITS_USER,
        passes: false,
        endsTheMachine: false,
      },
    ];
  }
  throw new Error(
    `this test cannot say what a call of \`${name}\` is: it is neither a manager client nor a name that ends the machine.`,
  );
}

/**
 The words a recording tool is handed for one call the guard lets through: the one word the guard puts in front of a slice-less
 `systemd-run --user` call, and then the call's own words in the order the call wrote them. A `systemctl` call is handed its own words
 and nothing else, which is the shape every call of the two lists above has.

 @param program - the manager client the call names

 @param words - the words after the program's own name

 @returns the words the tool is handed, in their order

 @example
 ```ts
 const handed = theWordsTheToolIsHanded({ program: 'systemd-run', words: ['--user', '--scope', '--', 'true'] });
 ```
 */
function theWordsTheToolIsHanded({ program, words, }: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): readonly string[] {
  return (program === 'systemd-run') ? [SLICE_WORD_OF_A_RUNS_UNIT, ...words,] : words;
}

/**
 One way a run's guard folder reaches the entry that answers a call.
 */
type AWayToTheEntry = {
  /**
   What a reader of a failing test calls this way.
   */
  readonly way: string;

  /**
   A word for this way that fits a folder's name, so a test's own scratch folder says which way it measured.
   */
  readonly id: string;

  /**
   Whether a shell of the guard's stands in front of the entry here, which is what runs a call the guard lets through: a link that
   points straight at the entry leaves the plan it answers for a caller who would read it as the tool's own output.
   */
  readonly runsTheTool: boolean;

  /**
   The folder holding the links a call of this way is made through.
   */
  readonly linksIn: (arms: TestArms,) => string;
};

/**
 The two ways a run's guard folder reaches its entry: the shell this run's own folder holds, and a link straight at the entry.

 A run armed today reaches its entry the first way. A run armed before the entry was copied into its own folder holds a link of the
 second kind, pointing at an entry file whose words are read where they stand, so both ways must answer a call the same way.
 */
const THE_SHELL_OF_A_RUNS_GUARD: AWayToTheEntry = {
  way: 'the link whose shell passes the call on',
  id: 'its-shell',
  runsTheTool: true,
  linksIn: function theShellsFolder(arms,) {
    return arms.links;
  },
};

const A_LINK_STRAIGHT_AT_THE_ENTRY: AWayToTheEntry = {
  way: 'a link straight at the entry, with no shell in front of it',
  id: 'straight-at-the-entry',
  runsTheTool: false,
  linksIn: function theStraightLinksFolder(arms,) {
    return arms.linksStraightAtTheEntry;
  },
};

const THE_TWO_WAYS_A_STAND_IN_IS_REACHED: readonly AWayToTheEntry[] = [
  THE_SHELL_OF_A_RUNS_GUARD,
  A_LINK_STRAIGHT_AT_THE_ENTRY,
];

/**
 What one call came to: the status it ended with, what it printed, the words a recording tool was handed, and the refusal the run
 folder noted.
 */
type AnAnswerOfOneCall = {
  /**
   What the call printed on both streams.
   */
  readonly printed: string;

  /**
   The status the call ended with.
   */
  readonly status: number;

  /**
   The words a recording tool was handed, as it wrote them, or nothing when no tool was reached.
   */
  readonly handedToTheTool?: string;

  /**
   The refusal the run folder noted, or nothing when the call was let through.
   */
  readonly noted?: {
    readonly program: string;
    readonly words: readonly string[];
  };
};

/**
 Makes one call through one of the two ways, and reads what it came to.

 @param request - the folders, the way, the link's name, and the words

 @returns what the call printed, the status it ended with, the words a tool was handed, and the refusal noted

 @example
 ```ts
 const answer = await theAnswerOfOneCall({ arms, way, name: 'systemd-run', words: ['--user', '--scope', '--', 'true'] });
 ```
 */
async function theAnswerOfOneCall({ arms, way, name, words, }: {
  readonly arms: TestArms;
  readonly way: AWayToTheEntry;
  readonly name: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): Promise<AnAnswerOfOneCall> {
  /**
   The file a recording tool writes its own words to, and the file a refusal is noted in, neither of which outlives one call here.
   */
  const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
  const refusalsFile = join(arms.runFolder, CALLS_REFUSED_FILE_NAME,);
  await rm(record, { force: true, },);
  await rm(refusalsFile, { force: true, },);
  /**
   What the call printed and ended with.
   */
  const run = spawnSync(
    join(way.linksIn(arms,), name,),
    words,
    {
      encoding: 'utf8',
      env: environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_RECORD: record, }, }),
    },
  );
  return {
    printed: `${run.stdout}${run.stderr}`,
    status: run.status ?? Number.NaN,
    ...await theWordsAToolWasHanded({ record, },),
    ...await theRefusalNoted({ refusalsFile, },),
  };
}

/**
 Reads the words a recording tool wrote, or says that no tool was reached.

 @param record - the file that tool writes to

 @returns the words as a field of the answer, present only when a tool was reached
 */
async function theWordsAToolWasHanded({ record, }: { readonly record: string },): Promise<{
  readonly handedToTheTool?: string;
}> {
  try {
    return { handedToTheTool: await readFile(record, 'utf8',), };
  }
  catch (error) {
    // A record that is not there is a call no tool was reached by, which is an answer here; anything else stops the call.
    if (errorCodeOf(error,) === 'ENOENT') {
      return {};
    }
    throw error;
  }
}

/**
 Reads the refusal the run folder noted, which is the guard's own account of the words it was given.

 @param refusalsFile - the file the guard notes refusals in

 @returns the last refusal noted, or nothing when the file is not there
 */
async function theRefusalNoted({ refusalsFile, }: { readonly refusalsFile: string },): Promise<Pick<AnAnswerOfOneCall, 'noted'>> {
  try {
    /**
     The lines of the file, whose last one is the refusal this call left.
     */
    const lines = (await readFile(refusalsFile, 'utf8',)).trimEnd().split('\n',);
    /**
     The refusal itself, as the guard wrote it.
     */
    const noted = lines.at(-1);
    return (noted === undefined)
      ? {}
      : {
        noted: JSON.parse(noted,) as { readonly program: string; readonly words: readonly string[] },
      };
  }
  catch (error) {
    // A file that is not there is a call that was let through, which is an answer here; anything else stops the call.
    if (errorCodeOf(error,) === 'ENOENT') {
      return {};
    }
    throw error;
  }
}

//endregion Every name a stand-in is reached by, in every way a guard folder reaches the entry

await describe({
  name: '',
  children: [
    describe({
      name: 'the guard of a run',
      children: [
        //region A call that is let through

        it({
          name: 'hands the real tool the call\'s own words, and keeps the status the tool ended with',
          fn: async () => {
            await using arms = await makeTestArms('hands-the-words-on',);
            /**
             The file the real tool records its own words to.
             */
            const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
            /**
             What the call printed and ended with.
             */
            const run = runThroughTheLink({
              arms,
              program: 'systemd-run',
              words: CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,
              extra: {
                MONOCHROMATIC_TEST_RECORD: record,
                MONOCHROMATIC_TEST_TOOL_STATUS: '3',
              },
            });
            expect(run.status,).toBe(3,);
            // The one word this guard puts in front of a call's own words, and then those words in the order the call wrote them.
            expect(await readFile(record, 'utf8',),).toBe(`${[SLICE_WORD_OF_A_RUNS_UNIT, ...CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,].join('\n',)}\n`,);
          },
        },),
        it({
          name: 'puts a slice-less --user call in the run\'s slice through the shell of its guard, as the one word that shell carries',
          fn: async () => {
            await using arms = await makeTestArms('a-slice-less-user-call',);
            /**
             What the call came to, made through the link whose shell passes the call on.
             */
            const answer = await theAnswerOfOneCall({
              arms,
              way: THE_SHELL_OF_A_RUNS_GUARD,
              name: 'systemd-run',
              words: CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,
            });
            expect(answer.status,).toBe(0,);
            expect(answer.handedToTheTool,).toBe(`${[SLICE_WORD_OF_A_RUNS_UNIT, ...CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,].join('\n',)}\n`,);
          },
        },),
        it({
          name: 'puts the slice word and a generated unit word in front of a call whose run has a unit prefix, and records the unit',
          fn: async () => {
            await using arms = await makeTestArms('two-words-in-front',);
            /**
             The file the real tool records its own words to.
             */
            const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
            /**
             The manifest file the guard writes the unit's name to.
             */
            const manifest = join(arms.runFolder, 'system-manager-units.jsonl',);
            const run = runThroughTheLink({
              arms,
              program: 'systemd-run',
              words: CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,
              extra: {
                MONOCHROMATIC_TEST_RECORD: record,
                MONOCHROMATIC_TEST_TOOL_STATUS: '3',
                [UNIT_PREFIX_VARIABLE]: 'pi-demo-1',
                [UNITS_STARTED_VARIABLE]: manifest,
              },
            });
            expect(run.status,).toBe(3,);
            const lines = (await readFile(record, 'utf8',)).trimEnd().split('\n',);
            expect(lines[0],).toBe(SLICE_WORD_OF_A_RUNS_UNIT,);
            expect(lines[1]?.startsWith('--unit=pi-demo-1-',),).toBe(true,);
            const unitName = (lines[1] ?? '').slice('--unit='.length,);
            expect(lines.slice(2,),).toStrictEqual([...CALL_OF_A_SYSTEMD_RUN_WITH_ITS_PROPERTIES,],);
            const noted = JSON.parse((await readFile(manifest, 'utf8',)).trim(),) as { readonly unit: string };
            expect(noted.unit,).toBe(`${unitName}.scope`,);
          },
        },),
        it({
          name: 'lets the incident\'s own call through: a systemctl that names --user reaches the real tool with every word it was given',
          fn: async () => {
            await using arms = await makeTestArms('the-incidents-call',);
            /**
             The file the real tool records its own words to.
             */
            const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
            /**
             The call the twenty-four rounds of 2026-11-30 logged 1,717 refusals for, which reads as `systemd-run` with its first
             word stripped when the entry is started without a shell in front of it.
             */
            const words = ['--user', 'show', 'app.slice', '--property=ControlGroup', '--property=Job',];
            const run = runThroughTheLink({
              arms,
              program: 'systemctl',
              words,
              extra: { MONOCHROMATIC_TEST_RECORD: record, },
            });
            expect(run.status,).toBe(0,);
            expect(await readFile(record, 'utf8',),).toBe(`${words.join('\n',)}\n`,);
            // Nothing was refused, so the run's own refusal log was never written.
            expect(spawnSync('test', ['-e', join(arms.runFolder, CALLS_REFUSED_FILE_NAME,),],).status,).toBe(1,);
          },
        },),
        it({
          name: 'puts --no-ask-password in front of a call that only reads the system manager',
          fn: async () => {
            await using arms = await makeTestArms('a-read-of-the-system-manager',);
            /**
             The file the real tool records its own words to.
             */
            const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
            const run = runThroughTheLink({
              arms,
              program: 'systemctl',
              words: ['is-active', 'an-ordinary-unit.service',],
              extra: { MONOCHROMATIC_TEST_RECORD: record, },
            });
            expect(run.status,).toBe(0,);
            expect(await readFile(record, 'utf8',),).toBe('--no-ask-password\nis-active\nan-ordinary-unit.service\n',);
          },
        },),

        //endregion A call that is let through

        //region A call that is refused

        it({
          name: 'prints the guard\'s own sentence and ends with the refusal\'s status, running nothing',
          fn: async () => {
            await using arms = await makeTestArms('refuses',);
            /**
             The file a real tool would record its words to, which a refused call must never reach.
             */
            const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
            const run = runThroughTheLink({
              arms,
              program: 'systemctl',
              words: ['kill', 'an-ordinary-unit.service',],
              extra: { MONOCHROMATIC_TEST_RECORD: record, },
            });
            expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
            expect(run.printed,).toContain('is refused, and nothing was sent',);
            expect(run.printed,).toContain('This refusal comes from this run\'s own guard',);
            expect(spawnSync('test', ['-e', record,],).status,).toBe(1,);
          },
        },),
        it({
          name: 'notes the refused call in the run\'s own log, with the program and the words the run wrote',
          fn: async () => {
            await using arms = await makeTestArms('notes-the-refusal',);
            const words = ['kill', 'an-ordinary-unit.service',];
            runThroughTheLink({
              arms,
              program: 'systemctl',
              words,
            });
            /**
             The one line the refusal was noted as.
             */
            const noted = JSON.parse((await readFile(join(arms.runFolder, CALLS_REFUSED_FILE_NAME,), 'utf8',)).trim(),) as {
              readonly at: string;
              readonly program: string;
              readonly words: readonly string[];
            };
            expect(noted.program,).toBe('systemctl',);
            expect(noted.words,).toStrictEqual(words,);
            expect(Date.parse(noted.at,),).not.toBeNaN();
          },
        },),
        it({
          name: 'refuses a name that only ends the machine, whatever words it is given',
          fn: async () => {
            await using arms = await makeTestArms('a-name-that-ends-the-machine',);
            /**
             One of the links the arming makes for a name whose whole purpose is to end the machine.
             */
            const link = join(arms.links, PROGRAMS_THAT_END_THE_MACHINE[0] ?? '',);
            /**
             What the call printed and ended with.
             */
            const run = spawnSync(
              link,
              ['now',],
              {
                encoding: 'utf8',
                env: environmentOfTheCall({ arms, },),
              },
            );
            expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
            expect(`${run.stdout}${run.stderr}`,).toContain('no run may power this machine off',);
          },
        },),

        //endregion A call that is refused

        //region What a call keeps when it is passed on

        it({
          name: 'passes on a word that is not UTF-8 as the bytes it was given',
          fn: async () => {
            await using arms = await makeTestArms('passes-on-the-bytes',);
            /**
             The file the real tool records its own words to, as bytes.
             */
            const recorded = join(arms.runFolder, 'the-words-as-bytes',);
            /**
             The same record, taken without the guard in front of the tool, so a difference is the guard's and not the record's.
             */
            const straight = join(arms.runFolder, 'the-words-as-bytes-without-the-guard',);
            /**
             The program that hands a call's words on to the program its first argument names.
             */
            const handsOn = join(arms.runFolder, 'hands-the-bytes-on',);
            await writeFile(join(arms.realTools, 'systemd-run',), RECORDS_ITS_WORDS_AS_BYTES,);
            await chmod(join(arms.realTools, 'systemd-run',), 0o700,);
            await writeFile(handsOn, HANDS_THE_BYTES_ON,);
            await chmod(handsOn, 0o700,);
            /**
             The words of one call, as a program of the run's would write them: one holds bytes no UTF-8 text can carry and one is
             empty, which `xargs --null` keeps apart and hands on as they are.
             */
            const words = ['--user', '--scope', ...THE_PROPERTY_WORDS, '--', 'printf', String.raw`%s\0`, `${bytesNoUtf8TextCanHold} not utf-8`, '',];
            /**
             Those words NUL-separated, as one string whose characters are the bytes.
             */
            const asText = `${words.join('\0',)}\0`;
            spawnSync(
              handsOn,
              [join(arms.links, 'systemd-run',),],
              {
                input: Buffer.from(asText, 'latin1',),
                env: environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_WORDS_AS_BYTES: recorded, }, }),
              },
            );
            spawnSync(
              handsOn,
              [join(arms.realTools, 'systemd-run',),],
              {
                input: Buffer.from(asText, 'latin1',),
                env: environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_WORDS_AS_BYTES: straight, }, }),
              },
            );
            expect(await readFile(straight, 'latin1',),).toBe(asText,);
            // The one word this guard puts in front of a slice-less `systemd-run --user` call, then the call's own words as the bytes
            // the caller wrote, which is what this control is about: the guard added a word and re-encoded none of them.
            expect(await readFile(recorded, 'latin1',),).toBe(`${SLICE_WORD_OF_A_RUNS_UNIT}\0${asText}`,);
          },
        },),
        it({
          name: 'leaves the three standard descriptors as its caller set them',
          fn: async () => {
            await using arms = await makeTestArms('keeps-the-descriptors',);
            /**
             What the tool reports of its own descriptors through the link.
             */
            const throughTheGuard = join(arms.runFolder, 'descriptors-through-the-guard',);
            /**
             The same report, taken without the guard in front of the tool, which is the control this test is measured against.
             */
            const straight = join(arms.runFolder, 'descriptors-without-the-guard',);
            await writeFile(join(arms.realTools, 'systemd-run',), REPORTS_ITS_DESCRIPTORS,);
            await chmod(join(arms.realTools, 'systemd-run',), 0o700,);
            spawnSync(
              join(arms.links, 'systemd-run',),
              ['--user', '--version',],
              { env: environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_DESCRIPTORS: throughTheGuard, }, }), },
            );
            spawnSync(
              join(arms.realTools, 'systemd-run',),
              [],
              { env: environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_DESCRIPTORS: straight, }, }), },
            );
            /**
             What the tool saw through the guard, and what it sees with nothing standing in front of it.
             */
            const seen = await readFile(throughTheGuard, 'utf8',);
            const unchanged = await readFile(straight, 'utf8',);
            // A standard descriptor a runtime of its own has handed to a stream comes back non-blocking, and that is what a program
            // this guard becomes may not see: a read of it answers `EAGAIN` instead of waiting for its caller.
            expect(unchanged,).not.toContain(NON_BLOCKING_FLAG,);
            expect(seen,).not.toContain(NON_BLOCKING_FLAG,);
            /**
             The three reports the tool wrote, one per descriptor, which is what makes the comparison above a comparison of the same
             three descriptors in both arms.
             */
            const reports = unchanged.trimEnd().split(' ',);
            expect(reports.length,).toBe(3,);
            expect(reports.map(function descriptorOf(report,) {
              return report.slice(
                0,
                report.indexOf(':',),
              );
            },),).toStrictEqual(['0', '1', '2',],);
            expect(seen,).toBe(unchanged,);
          },
        },),

        //endregion What a call keeps when it is passed on
      ],
    },),
    describe({
      name: 'every name a stand-in is reached by',
      children: THE_TWO_WAYS_A_STAND_IN_IS_REACHED.flatMap(function bothWays(way,) {
        return LINK_NAMES_OF_THE_GUARD.flatMap(function everyCallOfOneName(name,) {
          return theCallsOf({ name, },).map(function oneCall(call,) {
            /**
             What the call came to, in the words a failing test's name reads as its own claim.
             */
            const cameTo = call.passes
              ? ((way.runsTheTool)
                ? 'reaches the tool with every word it was given'
                : 'is read whole and answered as one this program cannot run without the shell')
              : 'is refused with every word it was given named';
            return it({
              name: `${name} through ${way.way}: ${call.what} ${cameTo}`,
              fn: async () => {
                await using arms = await makeTestArms(`the-words-of-${name}-through-${way.id}`,);
                /**
                 What this call came to through this way.
                 */
                const answer = await theAnswerOfOneCall({ arms, way, name, words: call.words, },);
                if (call.passes) {
                  if (way.runsTheTool) {
                    expect(answer.status,).toBe(0,);
                    // The tool was handed the call's own words, in their order, with the guard's word in front of them where it puts
                    // one; nothing was refused.
                    expect(answer.handedToTheTool,).toBe(`${theWordsTheToolIsHanded({ program: name, words: call.words, },).join('\n',)}\n`,);
                    expect(answer.noted,).toBeUndefined();
                    return;
                  }
                  // No shell stands ready to run this call here, so the entry says it was not run, naming the call it read whole.
                  expect(answer.status,).not.toBe(0,);
                  expect(answer.status,).not.toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
                  expect(answer.printed,).toContain(`\`${callAsWritten({
                    program: name,
                    words: call.words,
                  },)}\` was not run`,);
                  expect(answer.handedToTheTool,).toBeUndefined();
                  expect(answer.noted,).toBeUndefined();
                  return;
                }
                expect(answer.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
                // A refused call reaches no tool, and its refusal names the link's own program and the words it was given.
                expect(answer.handedToTheTool,).toBeUndefined();
                expect(answer.noted?.program,).toBe(name,);
                expect(answer.noted?.words,).toStrictEqual(call.words,);
                if (call.endsTheMachine) {
                  expect(answer.printed,).toContain('no run may power this machine off',);
                }
              },
            },);
          },);
        },);
      },),
    },),
  ],
},);
