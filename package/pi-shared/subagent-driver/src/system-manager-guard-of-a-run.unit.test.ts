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
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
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
  await Promise.all([links, realTools, runFolder,].map(async function makeOne(directory,) {
    await mkdir(directory, { recursive: true, },);
  },));
  /**
   The shell every link points at, which is the program that becomes the real tool.
   */
  const passOn = await writeThePassesTheCallOnScript({
    folder: links,
    entry: GUARD_ENTRY,
  },);
  await Promise.all([
    'systemctl',
    'systemd-run',
  ].map(async function makeOneLink(program,) {
    /**
     One real tool, which records what it was handed and ends with the status this test named.
     */
    const real = join(realTools, program,);
    await writeFile(real, RECORDS_ITS_WORDS,);
    await chmod(real, 0o700,);
    await symlink(passOn, join(links, program,),);
  },));
  return {
    links,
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
              words: ['--user', '--scope', '--', 'true',],
              extra: {
                MONOCHROMATIC_TEST_RECORD: record,
                MONOCHROMATIC_TEST_TOOL_STATUS: '3',
              },
            });
            expect(run.status,).toBe(3,);
            expect(await readFile(record, 'utf8',),).toBe('--user\n--scope\n--\ntrue\n',);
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
             A link this test adds, because a run's guard folder holds one for each of the four names.
             */
            const link = join(arms.links, 'reboot',);
            await symlink(join(arms.links, 'systemctl',), link,);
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
            const words = ['--user', '--scope', '--', 'printf', String.raw`%s\0`, `${bytesNoUtf8TextCanHold} not utf-8`, '',];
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
            expect(await readFile(recorded, 'latin1',),).toBe(asText,);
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
  ],
},);
