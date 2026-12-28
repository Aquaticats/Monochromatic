/**
 `hold-the-write-and-sync-probe` started as a session and the session's unit start it: the command itself, from its own file, as the
 package's task runs it, and the one line it prints to be held with, pasted into a shell.

 What stands in: `hyperfine`, `systemctl`, `systemd-run` and the compiled probe, each a shell program of the test's own, put in
 front of the system's on a `PATH` the command is given alone. `findmnt` is the machine's own, asked about folders of the test's
 own. Every folder is under the test's scratch root, and the home is the test's own, so no unit is asked for and nothing of this
 account is read or written.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  DEFAULT_BOUND_MILLISECONDS,
  FAILED_LEVEL_EXIT_STATUS,
  type CommandOutput,
  USAGE,
  shellWordOf,
  writeProgram,
} from '../dist/final/node/index.mjs';
import {
  entriesUnder,
  runWithOnlyTheseVariables,
} from './a-command-run-with-only-the-variables-it-is-given-fixture.ts';

//region Constants

/**
 The command's own file, which the package's task and the line it prints both run.
 */
const COMMAND = join(import.meta.dirname, 'hold-the-write-and-sync-probe.ts',);

/**
 The level every hold here is given.
 */
const LEVEL = '20';

/**
 The name of the readings file, which the session names and owns.
 */
const READINGS_NAME = 'probe-readings.jsonl';

/**
 The folder the command keeps each round's hyperfine JSON in, beside the readings file.
 */
const JSON_FOLDER = 'hyperfine-json-of-each-round';

/**
 What the arm that syncs takes on the stand-in, in milliseconds, when nothing is slow.
 */
const SYNC_MILLISECONDS = 2;

/**
 What the control arm takes on the stand-in, in milliseconds.
 */
const CONTROL_MILLISECONDS = 1;

/**
 A sync that takes longer than the bound a level fails on, in milliseconds.
 */
const OVER_THE_BOUND_MILLISECONDS = DEFAULT_BOUND_MILLISECONDS + 1;

/**
 How many datasets a round measures, and how many arms each, which is how many JSON files a round leaves.
 */
const DATASETS_OF_A_ROUND = 2;

/**
 The arms of one dataset: the one that syncs and its control.
 */
const ARMS_OF_A_DATASET = 2;

/**
 Seconds one start of the command may take before the test ends it.
 */
const COMMAND_SECONDS = 60;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 What `systemctl --user show` wrote and ended with on this machine on 2026-12-25 with neither `DBUS_SESSION_BUS_ADDRESS` nor
 `XDG_RUNTIME_DIR` set, systemd's own words.
 */
const MANAGER_REFUSAL = 'Failed to connect to user scope bus via local transport: '
  + '$DBUS_SESSION_BUS_ADDRESS and $XDG_RUNTIME_DIR not defined';

/**
 The status a command line this command cannot use ends with, which says nothing was measured.
 */
const BAD_OPTIONS_EXIT_STATUS = 2;

/**
 The folder whose name holds spaces, which a word of the printed start line must keep whole.
 */
const SPACED_FOLDER_NAME = 'a folder holding spaces';

/**
 The level whose name holds spaces, which a word of the printed start line must keep whole.
 */
const SPACED_LEVEL = `${LEVEL} at a space`;

//endregion Constants

//region The bench one hold runs on

/**
 What one bench's stand-ins answer.
 */
type TheStandIns = {
  /**
   What the arm that syncs takes, in milliseconds.
   */
  readonly syncMilliseconds?: number;

  /**
   What hyperfine writes to its export file instead of a measurement, when a test names it.
   */
  readonly exported?: string;

  /**
   The status `systemctl` ends with.
   */
  readonly managerStatus?: number;

  /**
   Whether the home holds the folder of the snapshot-free dataset.
   */
  readonly holdsTheBuildFolder?: boolean;
};

/**
 One hold's folders, programs and environment.
 */
type TheBench = {
  readonly root: string;
  readonly home: string;
  readonly readingsFolder: string;
  readonly readingsFile: string;
  readonly probeProgram: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly programsAsked: () => Promise<string>;
  readonly unitOptions: () => Promise<readonly string[]>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reads a log a stand-in appends to, which holds nothing when the stand-in was never started.

 @param file - the log

 @returns what it holds

 @example
 ```ts
 const asked = await logAt('/scratch/asked.log',);
 ```
 */
async function logAt(file: string,): Promise<string> {
  /**
   The log's folder's entries, which say whether the file was ever made.
   */
  const made = await entriesUnder(join(file, '..',),);
  return made.includes(file.slice(file.lastIndexOf('/',) + 1,),) ? await readFile(file, 'utf8',) : '';
}

/**
 Makes one hold's folders and stand-in programs.

 @param answers - what the stand-ins answer

 @returns the bench, which its scope removes

 @example
 ```ts
 await using bench = await aBench({},);
 ```
 */
async function aBench(answers: TheStandIns,): Promise<TheBench> {
  /**
   Everything this hold writes.
   */
  const root = await mkdtemp(join(scratchRoot(), 'probe-hold-',),);
  const home = join(root, 'home',);
  const readingsFolder = join(root, 'readings',);
  const tools = join(root, 'tools',);
  const logs = join(root, 'logs',);
  await Promise.all([
    mkdir(
      (answers.holdsTheBuildFolder === false) ? home : join(home, '.cargo', 'build',),
      { recursive: true, },
    ),
    mkdir(readingsFolder,),
    mkdir(logs,),
  ],);
  /**
   What hyperfine was asked, what the probe was run with, and what the manager was asked.
   */
  const asked = join(logs, 'asked.log',);
  /**
   The options the stand-in `systemd-run` was given before the command it runs.
   */
  const unit = join(logs, 'unit.log',);
  /**
   The seconds hyperfine's stand-in exports for each arm.
   */
  const syncSeconds = (answers.syncMilliseconds ?? SYNC_MILLISECONDS) / MILLISECONDS_PER_SECOND;
  const controlSeconds = CONTROL_MILLISECONDS / MILLISECONDS_PER_SECOND;
  // The export is built after what hyperfine 2.0.0 wrote on this machine on 2026-12-25 for `--runs 1 --shell=none`: the fields
  // the command reads, `results[0].measurements[0].time_wall_clock.value` in seconds, stand where the capture has them.
  const measured = answers.exported
    ?? '{"schema_version":2,"primary_metric":"time_wall_clock","results":[{"measurements":[{"time_wall_clock":{"value":%s,"unit":"second"},"exit_code":0}]}]}';
  await Promise.all([
    // `--shell=none` splits the one command word at its spaces and starts the program it names; a program that is not there ends
    // hyperfine 2.0.0 with status 1 and the sentence below, as captured on this machine on 2026-12-25.
    writeProgram({
      folder: tools,
      name: 'hyperfine',
      body: `printf 'hyperfine %s\\n' "$*" >> '${asked}'
exported="$5"
command="$7"
set -- $command
if [ ! -x "$1" ]; then
  printf "Error: Failed to run command '%s': No such file or directory (os error 2)\\n" "$command" >&2
  exit 1
fi
"$@" || exit 1
seconds='${syncSeconds}'
[ "$3" = 'no-sync' ] && seconds='${controlSeconds}'
printf '${measured}' "$seconds" > "$exported"
`,
    },),
    writeProgram({
      folder: tools,
      name: 'systemctl',
      body: `printf 'systemctl %s\\n' "$*" >> '${asked}'
${((answers.managerStatus ?? 0) === 0) ? '' : `printf '%s\\n' '${MANAGER_REFUSAL}' >&2
`}exit ${String(answers.managerStatus ?? 0,)}
`,
    },),
    writeProgram({
      folder: tools,
      name: 'systemd-run',
      body: `while [ "$1" != '--' ]; do
  printf '%s\\n' "$1" >> '${unit}'
  shift
done
shift
exec "$@"
`,
    },),
    writeProgram({
      folder: tools,
      name: 'the-compiled-probe',
      body: `printf 'probe %s %s\\n' "$1" "$2" >> '${asked}'
`,
    },),
  ],);
  return {
    root,
    home,
    readingsFolder,
    readingsFile: join(readingsFolder, READINGS_NAME,),
    probeProgram: join(tools, 'the-compiled-probe',),
    environment: {
      HOME: home,
      PATH: [tools, '/usr/bin', '/bin',].join(delimiter,),
    },
    async programsAsked(): Promise<string> {
      return await logAt(asked,);
    },
    async unitOptions(): Promise<readonly string[]> {
      return (await logAt(unit,)).split('\n',)
        .filter(function isAWord(word,) {
          return word !== '';
        },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

/**
 The words of a hold that reads a second apart, on one bench.

 @param bench - the bench the hold runs on

 @param holdSeconds - how long the hold lasts

 @returns the words

 @example
 ```ts
 const words = wordsOfAHold({ bench, holdSeconds: 1, },);
 ```
 */
function wordsOfAHold({
  bench,
  holdSeconds,
}: {
  readonly bench: TheBench;
  readonly holdSeconds: number;
},): readonly string[] {
  return [
    `--level=${LEVEL}`,
    `--hold-seconds=${String(holdSeconds,)}`,
    '--period-seconds=1',
    `--readings-file=${bench.readingsFile}`,
    `--program=${bench.probeProgram}`,
  ];
}

/**
 The words of a command line without one option.

 @param words - the words of a complete command line

 @param name - the option left out

 @returns the other words

 @example
 ```ts
 const words = wordsWithout({ words: ['--level=20',], name: 'level', },);
 ```
 */
function wordsWithout({
  words,
  name,
}: {
  readonly words: readonly string[];
  readonly name: string;
},): readonly string[] {
  return words.filter(function isAnother(word,) {
    return !word.startsWith(`--${name}=`,);
  },);
}

/**
 Runs the command from its own file, as the package's task does.

 @param bench - the bench

 @param words - the command's words

 @returns how it ended

 @example
 ```ts
 const ran = await runTheCommand({ bench, words: [], },);
 ```
 */
async function runTheCommand({
  bench,
  words,
}: {
  readonly bench: TheBench;
  readonly words: readonly string[];
},): Promise<CommandOutput> {
  return await runWithOnlyTheseVariables({
    file: process.execPath,
    args: [COMMAND, ...words,],
    cwd: bench.root,
    env: bench.environment,
    seconds: COMMAND_SECONDS,
  },);
}

/**
 The readings a readings file holds, one object a line.

 @param text - the file's text

 @returns each line as data

 @example
 ```ts
 const readings = readingsIn('{"round":1}\n',);
 ```
 */
function readingsIn(text: string,): readonly unknown[] {
  return text.split('\n',)
    .filter(function isALine(line,) {
      return line !== '';
    },)
    .map(function parse(line,): unknown {
      return JSON.parse(line,);
    },);
}

/**
 How many rounds a list of JSON files is, four a round.

 @param rounds - the rounds the hold took

 @returns the JSON files those rounds leave

 @example
 ```ts
 const files = jsonFilesOf(2,);
 ```
 */
function jsonFilesOf(rounds: number,): number {
  return rounds * DATASETS_OF_A_ROUND * ARMS_OF_A_DATASET;
}

//endregion The bench one hold runs on

await describe({
  name: 'hold-the-write-and-sync-probe, started as its unit starts it',
  children: [
    it({
      name: 'prints the one line that holds it, and starts and writes nothing',
      fn: async () => {
        await using bench = await aBench({},);
        const ran = await runTheCommand({
          bench,
          words: [...wordsOfAHold({ bench, holdSeconds: 1, },), '--print-the-start-line',],
        },);
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        // One line: the unit's name carries the level and the moment, and the unit's own words follow it.
        expect(ran.stdout.indexOf('\n',),).toBe(ran.stdout.length - 1,);
        expect(ran.stdout.startsWith(`systemd-run --user --unit=disk-ceiling-probe-${LEVEL}-`,),).toBe(true,);
        expect(ran.stdout,).toContain(' --collect --slice=agent-work.slice --expand-environment=no --property=',);
        expect(ran.stdout,).toContain(
          ` -- ${shellWordOf({ word: process.execPath, })} ${shellWordOf({ word: COMMAND, })} ${shellWordOf({ word: `--level=${LEVEL}`, })} `,
        );
        expect(await entriesUnder(bench.readingsFolder,),).toEqual([],);
        expect(await bench.programsAsked(),).toBe('',);
      },
    },),
    it({
      name: 'answers --help with its usage line and exits zero, and starts and writes nothing',
      fn: async () => {
        await using bench = await aBench({},);
        const ran = await runTheCommand({ bench, words: ['--help',], },);
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toBe(`Usage: ${USAGE}\n`,);
        expect(await entriesUnder(bench.readingsFolder,),).toEqual([],);
        expect(await bench.programsAsked(),).toBe('',);
      },
    },),
    it({
      name: 'the printed line pasted into a shell holds the level to its end, and leaves the readings and each round\'s JSON',
      fn: async () => {
        await using bench = await aBench({},);
        const printed = await runTheCommand({
          bench,
          words: [...wordsOfAHold({ bench, holdSeconds: 1, },), '--print-the-start-line',],
        },);
        const held = await runWithOnlyTheseVariables({
          file: '/bin/sh',
          args: ['-c', printed.stdout,],
          cwd: bench.root,
          env: bench.environment,
          seconds: COMMAND_SECONDS,
        },);
        expect(held.stderr,).toBe('',);
        expect(held.status,).toBe(0,);
        const [datasets, level, ...readingLines] = held.stdout.trimEnd().split('\n',);
        expect(datasets,).toContain(`the reading is taken on home (${bench.readingsFolder}, `,);
        expect(datasets,).toContain(` and cargo-build (${join(bench.home, '.cargo', 'build',)}, `,);
        expect(level?.startsWith(`level ${LEVEL} is held from `,),).toBe(true,);
        expect(level,).toContain(`: a reading every 1 s, failing on a sync over ${String(DEFAULT_BOUND_MILLISECONDS,)} ms twice in a row`,);
        // The hold ends at the first round that starts a hold's length after its start, so a second holds two rounds or, when a
        // timer fires early, three.
        expect(readingLines.length,).toBeGreaterThanOrEqual(ARMS_OF_A_DATASET,);
        const file = await readFile(bench.readingsFile, 'utf8',);
        expect(file,).toBe(`${readingLines.join('\n',)}\n`,);
        const written = readingsIn(file,)
          .map(function shape(reading,) {
            const { round, level: named, datasets: measured, piUnits, } = reading as Record<string, unknown>;
            return { round, named, measured, piUnits, };
          },);
        const arms = { sync: SYNC_MILLISECONDS, 'no-sync': CONTROL_MILLISECONDS, };
        expect(written,).toEqual(readingLines.map(function expected(_line, index,) {
          return { round: index + 1, named: LEVEL, measured: { home: arms, 'cargo-build': arms, }, piUnits: 0, };
        },),);
        const left = await entriesUnder(bench.readingsFolder,);
        expect(left.filter(function atTheTop(path,) {
          return !path.includes('/',);
        },),).toEqual([JSON_FOLDER, READINGS_NAME,],);
        expect(left.filter(function inTheFolder(path,) {
          return path.startsWith(`${JSON_FOLDER}/`,);
        },),).toHaveLength(jsonFilesOf(readingLines.length,),);
        expect(
          await entriesUnder(join(bench.home, '.cargo', 'build',),),
        ).toEqual([],);
        // The probe ran once for each arm of each round, on the folder of its dataset.
        expect((await bench.programsAsked()).split('\n',).filter(function isAProbe(line,) {
          return line.startsWith('probe ',);
        },),).toHaveLength(jsonFilesOf(readingLines.length,),);
        const options = await bench.unitOptions();
        expect(options,).toContain('--user',);
        expect(options,).toContain('--slice=agent-work.slice',);
        expect(options,).toContain('--expand-environment=no',);
      },
    },),
    it({
      name: 'a sync over the bound two rounds in a row ends the hold with the fail rule\'s status and keeps both readings',
      fn: async () => {
        await using bench = await aBench({ syncMilliseconds: OVER_THE_BOUND_MILLISECONDS, },);
        const ran = await runTheCommand({ bench, words: wordsOfAHold({ bench, holdSeconds: COMMAND_SECONDS, },), },);
        expect(ran.status,).toBe(FAILED_LEVEL_EXIT_STATUS,);
        expect(ran.stderr,).toBe(`the level failed: a dataset's sync took over ${String(DEFAULT_BOUND_MILLISECONDS,)} ms twice in a row\n`,);
        const readings = readingsIn(await readFile(bench.readingsFile, 'utf8',),);
        expect(readings,).toHaveLength(ARMS_OF_A_DATASET,);
      },
    },),
    it({
      name: 'prints a start line whose words with spaces reach the hold whole when pasted into a shell',
      fn: async () => {
        await using bench = await aBench({},);
        /**
         The folder whose name holds spaces, which the readings file sits in.
         */
        const spacedFolder = join(bench.root, SPACED_FOLDER_NAME,);
        await mkdir(spacedFolder, { recursive: true, },);
        /**
         The readings file whose path holds spaces.
         */
        const spacedReadingsFile = join(spacedFolder, READINGS_NAME,);
        const printed = await runTheCommand({
          bench,
          words: [
            `--level=${SPACED_LEVEL}`,
            '--hold-seconds=1',
            '--period-seconds=1',
            `--readings-file=${spacedReadingsFile}`,
            `--program=${bench.probeProgram}`,
            '--print-the-start-line',
          ],
        },);
        expect(printed.stderr,).toBe('',);
        expect(printed.status,).toBe(0,);
        const held = await runWithOnlyTheseVariables({
          file: '/bin/sh',
          args: ['-c', printed.stdout,],
          cwd: bench.root,
          env: bench.environment,
          seconds: COMMAND_SECONDS,
        },);
        expect(held.stderr,).toBe('',);
        expect(held.status,).toBe(0,);
        const lines = (await readFile(spacedReadingsFile, 'utf8',)).trimEnd().split('\n',);
        expect(lines.length,).toBeGreaterThanOrEqual(ARMS_OF_A_DATASET,);
        const [first,] = readingsIn(lines.join('\n',),) as readonly { readonly level: string }[];
        expect(first?.level,).toBe(SPACED_LEVEL,);
      },
    },),
    it({
      name: 'a command line it cannot use ends with status 2, names the option and the usage, prints no stack, and starts and writes nothing',
      fn: async () => {
        await using bench = await aBench({},);
        const complete = wordsOfAHold({ bench, holdSeconds: 1, },);
        const cases = [
          { words: [], says: '--readings-file is required.', },
          { words: wordsWithout({ words: complete, name: 'program', },), says: '--program is required.', },
          { words: wordsWithout({ words: complete, name: 'level', },), says: '--level is required.', },
          {
            words: [...wordsWithout({ words: complete, name: 'hold-seconds', },), '--hold-seconds=soon',],
            says: '--hold-seconds must be a number above zero; it was "soon".',
          },
          { words: [...complete, '--bound-milliseconds=-1',], says: '--bound-milliseconds must be zero or a number above it', },
          { words: [...complete, '--bogus=1',], says: '--bogus is not an option this command takes.', },
        ];
        const refusals = await Promise.all(cases.map(async function refusalOf({ words, says, },) {
          const ran = await runTheCommand({ bench, words, },);
          return {
            says,
            status: ran.status,
            named: ran.stderr.includes(says,),
            usage: ran.stderr.includes('Usage: hold-the-write-and-sync-probe --level=<name>',),
            stack: ran.stderr.includes('\n    at '),
            stdout: ran.stdout,
          };
        },),);
        expect(refusals,).toEqual(cases.map(function expected({ says, },) {
          return { says, status: BAD_OPTIONS_EXIT_STATUS, named: true, usage: true, stack: false, stdout: '', };
        },),);
        expect(await entriesUnder(bench.readingsFolder,),).toEqual([],);
        expect(await bench.programsAsked(),).toBe('',);
      },
    },),
    it({
      name: 'a probe program that was never built ends with status 1 and one line, and writes no reading',
      fn: async () => {
        await using bench = await aBench({},);
        const notBuilt = join(bench.root, 'not-built',);
        const ran = await runTheCommand({
          bench,
          words: [...wordsOfAHold({ bench, holdSeconds: 1, },), `--program=${notBuilt}`,],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe(
          `hyperfine could not time sync on ${bench.readingsFolder}: Error: Failed to run command `
            + `'${notBuilt} ${bench.readingsFolder} sync': No such file or directory (os error 2)\n`,
        );
        expect(await entriesUnder(bench.readingsFolder,),).toEqual([JSON_FOLDER,],);
      },
    },),
    it({
      name: 'a home without the build folder ends with status 1 before anything is written',
      fn: async () => {
        await using bench = await aBench({ holdsTheBuildFolder: false, },);
        const ran = await runTheCommand({ bench, words: wordsOfAHold({ bench, holdSeconds: 1, },), },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain(
          `findmnt could not name the dataset behind ${join(bench.home, '.cargo', 'build',)}:`,
        );
        expect(ran.stdout,).toBe('',);
        expect(await entriesUnder(bench.readingsFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'a manager that cannot be asked for the running units ends with status 1 and writes no reading',
      fn: async () => {
        await using bench = await aBench({ managerStatus: 1, },);
        const ran = await runTheCommand({ bench, words: wordsOfAHold({ bench, holdSeconds: 1, },), },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe(`systemctl could not list the Pi units: ${MANAGER_REFUSAL}\n`,);
        expect((await entriesUnder(bench.readingsFolder,)).includes(READINGS_NAME,),).toBe(false,);
      },
    },),
    it({
      name: 'a hyperfine export that holds no measurement ends with status 1 and says what it lacks',
      fn: async () => {
        await using bench = await aBench({ exported: '{"seconds":%s}', },);
        const ran = await runTheCommand({ bench, words: wordsOfAHold({ bench, holdSeconds: 1, },), },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe('hyperfine\'s JSON holds no results list\n',);
        expect((await entriesUnder(bench.readingsFolder,)).includes(READINGS_NAME,),).toBe(false,);
      },
    },),
  ],
},);
