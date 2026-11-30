/**
 The stand-in as a program: what a run's own process sees when it runs `systemctl` or `systemd-run` through the links this package
 arms, which is the route a program the run wrote takes and the route a typed command takes.

 Every tool here is a stand-in of this test's own under the harness's scratch root, so no test asks any service manager for
 anything, and the `HOME` and `PATH` a call is given are folders of the test's own.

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
  errorCodeOf,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  STAND_IN_PROGRAMS,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
  type AProgramTheGuardStandsInFor,
  PROGRAMS_THAT_END_THE_MACHINE,
  writeThePassesTheCallOnScript,
} from '../dist/final/node/index.mjs';

/**
 The built entry of the stand-in, which the shell the links point at runs to ask what a call comes to.

 A link is what a run reaches, and the shell reads the program's name out of the link's own path, so this test makes its own links
 rather than reaching either file by a name of this package's.
 */
const STAND_IN_ENTRY = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'system-manager-guard-stand-in.mjs',);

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
 The bit `O_NONBLOCK` sets in the flags procfs reports for one descriptor (`flags:` in `/proc/self/fdinfo/<n>`, octal), which is what
 a runtime leaves behind on a descriptor it hands to a stream of its own.
 */
const NON_BLOCKING_FLAG = '04000';

/**
 Two bytes that no UTF-8 text can hold, made from their code points rather than written as escapes so that a reader sees which bytes
 they are: `0xFF` and `0xFE`, which begin no UTF-8 sequence of any length.
 */
const bytesNoUtf8TextCanHold = String.fromCodePoint(0xFF, 0xFE,);

/**
 A folder of one test's own, holding a `home`, the links a run reaches, and one recorded call per stand-in tool.
 */
type TestArms = {
  /**
   The `HOME` a call is given, which holds nothing of anyone's.
   */
  readonly home: string;

  /**
   The folder of links, first on the `PATH` a call is given.
   */
  readonly links: string;

  /**
   One file per tool, which the stand-in tool appends its own words to.
   */
  readonly recordings: string;

  /**
   The run folder, which holds the file a refused call is noted in.
   */
  readonly runFolder: string;

  /**
   The folders a call is given on its `PATH`, which hold the real tools' stand-ins.
   */
  readonly realTools: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder with a link for each tool, the real tools' stand-ins behind them, and a run folder to note refusals in.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the arms, which remove themselves when disposed

 @example
 ```ts
 await using arms = await makeTestArms('refuses-a-doubled-name');
 ```
 */
async function makeTestArms(name: string,): Promise<TestArms> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'stand-in-',),);
  /**
   The folder the real tools' stand-ins are written into.
   */
  const realTools = join(folder, 'real-tools',);
  /**
   The folder of links a run reaches, which stands first on the `PATH`.
   */
  const links = join(folder, 'links',);
  /**
   The `HOME` a call is given.
   */
  const home = join(folder, 'home',);
  /**
   The run folder, which a refusal is noted in.
   */
  const runFolder = join(folder, `run-${name}`,);
  /**
   Where each tool records the words it was handed.
   */
  const recordings = join(folder, 'recorded',);
  await mkdir(realTools, { recursive: true, },);
  await mkdir(links, { recursive: true, },);
  await mkdir(home, { recursive: true, },);
  await mkdir(runFolder, { recursive: true, },);
  await mkdir(recordings, { recursive: true, },);
  /**
   The shell every link points at, armed the way the driver arms a run's own folder: the process that becomes the real tool is the
   shell, so that a call keeps the words and the descriptors its caller gave it.
   */
  const passOnScript = await writeThePassesTheCallOnScript({
    folder: links,
    entry: STAND_IN_ENTRY,
  },);
  await Promise.all([
    ...STAND_IN_PROGRAMS,
    ...PROGRAMS_THAT_END_THE_MACHINE,
  ].map(async function makeOneTool(program,) {
    /**
     The stand-in for one real tool: a shell script, because this is the program the guard hands a call to and nothing about it is
     under test.
     */
    const real = join(realTools, program,);
    await writeFile(real, `#!/bin/sh\nprintf '%s\\n' "$*" >> '${recordings}/${program}.txt'\nexit 3\n`,);
    await chmod(real, 0o700,);
    await symlink(passOnScript, join(links, program,),);
  },),);
  return {
    home,
    links,
    recordings,
    runFolder,
    realTools,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The environment one call of a run's is given: this test's `HOME` and `PATH`, the variables the driver writes, and whatever the call
 itself is to read.

 @param arms - the folders of this test

 @param extra - the variables a fixture of this test reads, which a run's own calls never carry

 @returns the environment for one call

 @example
 ```ts
 const environment = environmentOfTheCall({ arms, extra: { MONOCHROMATIC_TEST_DESCRIPTORS: report } });
 ```
 */
function environmentOfTheCall({ arms, extra, }: {
  readonly arms: TestArms;
  readonly extra?: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return {
    HOME: arms.home,
    PATH: `${arms.links}:/usr/bin:/bin`,
    [REAL_SYSTEMCTL_VARIABLE]: join(arms.realTools, 'systemctl',),
    [REAL_SYSTEMD_RUN_VARIABLE]: join(arms.realTools, 'systemd-run',),
    [CALLS_REFUSED_VARIABLE]: join(arms.runFolder, CALLS_REFUSED_FILE_NAME,),
    ...extra,
  };
}

/**
 Runs one call the way a run's own command would: the link's path, this test's `HOME` and `PATH`, and the variables the driver writes.

 @param arms - the folders of this test

 @param program - the tool whose link is run

 @param words - the words after the program's own name

 @returns what the call printed, and the status it ended with

 @example
 ```ts
 const run = runThroughTheLink({ arms, program: 'systemd-run', words: ['--user', '--scope', '--', 'true'] });
 ```
 */
function runThroughTheLink({ arms, program, words, }: {
  readonly arms: TestArms;
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): { readonly printed: string; readonly status: number } {
  /**
   What the call printed and ended with.
   */
  const run = spawnSync(
    join(arms.links, program,),
    words,
    {
      encoding: 'utf8',
      env: environmentOfTheCall({ arms, }),
    },
  );
  return {
    printed: `${run.stdout}${run.stderr}`,
    // A call this test made was started, so it has a status; a null here is a bug in the test, not an answer.
    status: run.status ?? Number.NaN,
  };
}

/**
 Reads what one real tool's stand-in was handed.

 @param arms - the folders of this test

 @param program - the tool whose record is read

 @returns the recorded words, one call a line, or nothing when the tool was never reached

 @example
 ```ts
 const recorded = await recordedCalls({ arms, program: 'systemctl' });
 ```
 */
/**
 Reads what one tool's stand-in recorded.

 @param arms - the fixture's links and recordings

 @param program - the tool whose record is read

 @returns the calls the tool was handed, and nothing when it was never reached
 */
async function theRecordTheToolWrote({ arms, program, }: {
  readonly arms: TestArms;
  readonly program: AProgramTheGuardStandsInFor;
},): Promise<string> {
  try {
    return await readFile(join(arms.recordings, `${program}.txt`,), 'utf8',);
  }
  catch (error) {
    // A tool that was never reached wrote no record, which is the answer this reads; anything else stops the test.
    if (errorCodeOf(error,) !== 'ENOENT') {
      throw error;
    }
    return '';
  }
}

async function recordedCalls({ arms, program, }: {
  readonly arms: TestArms;
  readonly program: AProgramTheGuardStandsInFor;
},): Promise<readonly string[]> {
  /**
   The record the tool's stand-in wrote.
   */
  const written = await theRecordTheToolWrote({
    arms,
    program,
  },);
  return written.split('\n',).filter(function notEmpty(line,) {
    return line !== '';
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the stand-in as a program',
      children: [
        //region A call that reaches the system manager

        it({
          name: 'refuses the doubled program name with the status of a refusal, and hands nothing to the real tool',
          fn: async () => {
            await using arms = await makeTestArms('refuses-a-doubled-name',);
            /**
             What the call printed and ended with.
             */
            const run = runThroughTheLink({
              arms,
              program: 'systemd-run',
              words: ['systemd-run', '--user', '--scope', '--expand-environment=no', '--', 'podman', 'run', 'the-image',],
            },);
            expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
            expect(run.printed,).toContain('is refused',);
            expect(run.printed,).toContain('The program name is written once',);
            expect(await recordedCalls({ arms, program: 'systemd-run', },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'notes the refused call in the run folder, with the words it was given',
          fn: async () => {
            await using arms = await makeTestArms('notes-a-refusal',);
            runThroughTheLink({ arms, program: 'systemctl', words: ['kill', '--signal=KILL', 'a.service',], },);
            /**
             The lines the run folder holds.
             */
            const noted = (await readFile(join(arms.runFolder, CALLS_REFUSED_FILE_NAME,), 'utf8',)).split('\n',).filter(function notEmpty(line,) {
              return line !== '';
            },);
            expect(noted.length,).toBe(1,);
            /**
             What was noted about that call.
             */
            const line = JSON.parse(noted[0] as string,) as { at: string; program: string; words: string[] };
            expect(line.program,).toBe('systemctl',);
            expect(line.words,).toStrictEqual(['kill', '--signal=KILL', 'a.service',],);
            expect(
              Number.isNaN(Date.parse(line.at,)),
            ).toBe(false,);
          },
        },),
        it({
          name: 'answers a refusal even when it cannot be noted, and says the note was not written',
          fn: async () => {
            await using arms = await makeTestArms('an-unwritable-note',);
            /**
             The call, with the refusals file named inside a folder that is not there.
             */
            const run = spawnSync(
              join(arms.links, 'systemd-run',),
              ['--scope', '--', 'true',],
              {
                encoding: 'utf8',
                env: {
                  HOME: arms.home,
                  PATH: `${arms.links}:/usr/bin:/bin`,
                  [REAL_SYSTEMD_RUN_VARIABLE]: join(arms.realTools, 'systemd-run',),
                  [CALLS_REFUSED_VARIABLE]: join(arms.runFolder, 'not-a-folder', CALLS_REFUSED_FILE_NAME,),
                },
              },
            );
            expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
            expect(`${run.stdout}${run.stderr}`,).toContain('could not be noted',);
          },
        },),

        //endregion A call that reaches the system manager

        //region A call that would end the machine

        ...PROGRAMS_THAT_END_THE_MACHINE.map(function oneEndpoint(program,) {
          return it({
            name: `refuses \`${program}\` and hands nothing to the program of that name`,
            fn: async () => {
              await using arms = await makeTestArms(`refuses-${program}`,);
              /**
               What the call printed and ended with.
               */
              const run = runThroughTheLink({
                arms,
                program,
                words: ['now',],
              },);
              expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
              expect(run.printed,).toContain('is refused',);
              expect(run.printed,).toContain('no run may power this machine off, reboot it, halt it or put it to sleep',);
              // The program of that name stands in the same folder and records every call it is handed, so a record here means the
              // guard handed the call on.
              expect(await recordedCalls({ arms, program, },),).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'lets the typed name reach the program of that name when the folder of links is not in front of it',
          fn: async () => {
            await using arms = await makeTestArms('the-name-without-the-guard',);
            // The arm the control above is measured against: the same word, resolved along a PATH without this guard's folder,
            // reaches the program standing in for the real `reboot`. Nothing here runs the real tool, and no part of this test
            // asks any manager for anything.
            spawnSync(
              '/bin/sh',
              ['-c', `PATH='${arms.realTools}:/usr/bin:/bin' reboot now`,],
              {
                encoding: 'utf8',
                env: { HOME: arms.home, },
              },
            );
            expect(await recordedCalls({ arms, program: 'reboot', },),).toStrictEqual(['now',],);
          },
        },),
        it({
          name: 'refuses a systemd-run whose command word would end the machine, even with --user',
          fn: async () => {
            await using arms = await makeTestArms('refuses-a-doubled-reboot',);
            /**
             What the call printed and ended with.
             */
            const run = runThroughTheLink({
              arms,
              program: 'systemd-run',
              words: ['--user', '--scope', 'reboot',],
            },);
            expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
            expect(run.printed,).toContain('its command word `reboot`',);
            expect(await recordedCalls({ arms, program: 'systemd-run', },),).toStrictEqual([],);
          },
        },),

        //endregion A call that would end the machine

        //region A call that runs

        it({
          name: 'becomes the real tool for a --user call, with the words untouched and the tool\'s own status',
          fn: async () => {
            await using arms = await makeTestArms('runs-a-user-call',);
            /**
             What the call printed and ended with.
             */
            const run = runThroughTheLink({ arms, program: 'systemd-run', words: ['--user', '--scope', '--', 'mise', 'run', 'build',], },);
            expect(run.status,).toBe(3,);
            expect(await recordedCalls({ arms, program: 'systemd-run', },),).toStrictEqual(['--user --scope -- mise run build',],);
          },
        },),
        it({
          name: 'hands a read of a system unit the tool, with --no-ask-password in front',
          fn: async () => {
            await using arms = await makeTestArms('reads-a-system-unit',);
            runThroughTheLink({ arms, program: 'systemctl', words: ['status', 'a.service',], },);
            expect(await recordedCalls({ arms, program: 'systemctl', },),).toStrictEqual(['--no-ask-password status a.service',],);
          },
        },),
        it({
          name: 'keeps the process number of the call it passed through, which is what keeps its signals',
          fn: async () => {
            await using arms = await makeTestArms('keeps-its-own-number',);
            /**
             The stand-in tool the call reaches, which prints the number of the process it runs in.
             */
            const printing = join(arms.realTools, 'systemd-run',);
            await writeFile(printing, '#!/bin/sh\nprintf \'tool %s\\n\' "$$"\n',);
            await chmod(printing, 0o700,);
            /**
             The call, made through a shell so that the caller's own number is known beside it.
             */
            const run = spawnSync(
              '/bin/sh',
              ['-c', `printf 'caller %s\\n' "$$"; exec '${join(arms.links, 'systemd-run',)}' --user --version`,],
              {
                encoding: 'utf8',
                env: {
                  HOME: arms.home,
                  PATH: `/usr/bin:/bin`,
                  [REAL_SYSTEMD_RUN_VARIABLE]: printing,
                },
              },
            );
            /**
             The number the caller printed, and the number the tool printed.
             */
            const numbers = new Map((run.stdout).split('\n',).filter(function notEmpty(line,) {
              return line !== '';
            },).map(function numberIn(line,) {
              /**
               The word before the number, which says who printed it.
               */
              const [who, number] = line.split(' ',);
              return [who ?? '', number ?? '',] as const;
            },),);
            expect(numbers.get('caller',),).toBeDefined();
            expect(numbers.get('tool',),).toBe(numbers.get('caller',),);
          },
        },),
        it({
          name: 'finds the real tool along the PATH when the driver named none, skipping its own link',
          fn: async () => {
            await using arms = await makeTestArms('finds-the-real-tool',);
            /**
             The call, whose environment names no real tool at all.
             */
            const run = spawnSync(
              join(arms.links, 'systemctl',),
              ['--user', 'is-active', 'a.service',],
              {
                encoding: 'utf8',
                env: {
                  HOME: arms.home,
                  // The stand-in is a Node program, so the interpreter has to be on the PATH this call is given, and it is on
                  // a run's own PATH too.
                  PATH: `${arms.links}:${arms.realTools}:/usr/bin:/bin`,
                },
              },
            );
            expect(run.status,).toBe(3,);
            expect(await recordedCalls({ arms, program: 'systemctl', },),).toStrictEqual(['--user is-active a.service',],);
          },
        },),
        it({
          name: 'falls back to the folder a shell looks in when the PATH names no tool, and says which tool it is',
          fn: async () => {
            await using arms = await makeTestArms('falls-back-to-a-shell-folder',);
            /**
             A `PATH` holding this guard's links and nothing else of the tool's own, so the fallback has to find it.
             */
            const run = spawnSync(
              join(arms.links, 'systemctl',),
              ['--user', '--version',],
              {
                encoding: 'utf8',
                env: {
                  HOME: arms.home,
                  // The stand-in is a Node program, so its interpreter has to be on the PATH; the tool itself is not.
                  PATH: `${arms.links}:/usr/bin:/bin`,
                  [REAL_SYSTEMCTL_VARIABLE]: '',
                },
              },
            );
            // The tool this machine has answers `--version` itself, and the guard's own status is spent on refusals only.
            expect(run.status,).toBe(0,);
            expect((run.stdout),).toContain('systemd 262',);
          },
        },),
        //endregion A call that runs

        //region What a call keeps when it is passed on

        it({
          name: 'passes on a word that is not UTF-8 as the bytes it was given',
          fn: async () => {
            await using arms = await makeTestArms('passes-on-the-bytes',);
            /**
             The file the real tool records its own words to, as bytes.
             */
            const recorded = join(arms.recordings, 'the-words-as-bytes',);
            /**
             The same record, taken without the guard in front of the tool, so a difference is the guard's and not the record's.
             */
            const straight = join(arms.recordings, 'the-words-as-bytes-without-the-guard',);
            /**
             The program that hands a call's words on to the program its first argument names.
             */
            const handsOn = join(arms.recordings, 'hands-the-bytes-on',);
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
            const throughTheGuard = join(arms.recordings, 'descriptors-through-the-guard',);
            /**
             The same report, taken without the guard in front of the tool, which is the control this test is measured against.
             */
            const straight = join(arms.recordings, 'descriptors-without-the-guard',);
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
              return report.slice(0, report.indexOf(':',),);
            },),).toStrictEqual(['0', '1', '2',],);
            expect(seen,).toBe(unchanged,);
          },
        },),

        //endregion What a call keeps when it is passed on
      ],
    },),
  ],
},);
