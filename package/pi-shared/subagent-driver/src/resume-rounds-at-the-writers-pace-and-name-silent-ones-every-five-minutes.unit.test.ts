/**
 The loop that starts the rounds a provider cut again: the controls the state of issue 6893 asks for, each one running the command as
 a program against a stand-in for each of the three commands it starts.

 A launcher that is not there and a launcher that exits non-zero each leave a line in the log naming the batch as not started with
 the launcher's own words, so no log is empty about a batch that started nothing. The line a pass writes about the cut rounds is read
 by the gate of held batches, which is the only reason its shape is fixed: a pass that may start none of them prints `keeps 0 of N`
 and the gate answers that all of them wait. A running round whose feed has been silent for more than forty-five minutes is named
 once in the caller's own file, and a round that file already names is not named again.

 Every folder is the test's own under its temporary folder, with a home of its own. `git` and `systemctl` are stand-ins on a `PATH`
 of the test's own, and no test starts a batch, a unit or a run: the gate control reads the log this command wrote and nothing else.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  cutRoundsLineOf,
  waitingRoundsOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

//region The numbers every fixture is built from

/**
 The batch list's name, as the resume command prints it after `BATCH `.
 */
const BATCH = 'rounds-resumed-at-175045';

/**
 The list's file name, which is the day it was written on and the batch's own name.
 */
const BATCH_FILE_NAME = `batch-of-2026-12-07-${BATCH}.json`;

/**
 The rounds the list names, which are the rounds a pass resumes.
 */
const ROUND_NAMES: readonly string[] = [
  'a-round',
  'another-round',
  'a-third-round',
];

/**
 The ceilings and the counts of rounds running a stand-in pace command answers for, each one a number the real command could have
 answered: two of three rounds with room left for two of them, and none of three with the ceiling reached.
 */
const PACE_ANSWERS = {
  two: {
    cuts: 0,
    windowSeconds: 300,
    rounds: 18,
    ceiling: 20,
    step: 6,
    answer: 2,
  },
  none: {
    cuts: 0,
    windowSeconds: 300,
    rounds: 20,
    ceiling: 20,
    step: 6,
    answer: 0,
  },
} as const;

/**
 The two ways a stand-in pace command answers, by name.
 */
type PaceMode = keyof typeof PACE_ANSWERS;

/**
 What a stand-in launcher of the test does.
 */
const LAUNCHER_MODES = [
  'starts-the-batch',
  'exits-non-zero',
  'reports-a-round-that-did-not-start',
] as const;

/**
 One launcher mode of the test.
 */
type LauncherMode = (typeof LAUNCHER_MODES)[number];

/**
 How long a running round's feed has been unwritten in the silent case, in seconds: forty-six minutes, which is past the loop's own
 forty-five.
 */
const SILENT_SECONDS = 46 * 60;

//endregion The numbers every fixture is built from

//region The folder one control works in

/**
 A folder the test throws away, holding the runs folder, the caller's silent-rounds file, the home of its own and the stand-in
 programs.
 */
type TestFolder = {
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly home: string;
  readonly silentRoundsFile: string;
  readonly resume: string;
  readonly pace: string;
  readonly launcher: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes a stand-in program the test runs with node, which is how this package runs its own commands.

 @param file - the program's path

 @param body - its body, as TypeScript that node runs by stripping its types

 @returns nothing

 @example
 ```ts
 await writeStandIn({ file: '/t/resume.ts', body: 'console.log("nothing to resume")', },);
 ```
 */
async function writeStandIn({
  file,
  body,
}: {
  readonly file: string;
  readonly body: string;
}): Promise<void> {
  await writeFile(file, `${body}\n`,);
}

/**
 Writes the stand-in `systemctl` the loop asks which rounds are running and the gate asks the same of.

 The listing is what `systemctl list-units --no-legend --plain` prints, and every other question is answered `active`, which is what
 `systemctl is-active` prints for a unit that is up.

 @param file - the program's path

 @param units - the names of the units that are running, without the prefix and the suffix

 @returns nothing

 @example
 ```ts
 await writeSystemctl({ file: '/t/bin/systemctl', units: ['a-round'], },);
 ```
 */
async function writeSystemctl({
  file,
  units,
}: {
  readonly file: string;
  readonly units: readonly string[];
}): Promise<void> {
  /**
   The listing's own lines, one per running unit.
   */
  const listed = units
    .map(function line(unit,) {
      return `pi-${unit}.service loaded active running a run of the test`;
    },)
    .join('\n',);
  await writeFile(file, [
    '#!/usr/bin/env bash',
    'case "$*" in',
    // The listing is one line per running unit, each ending in a newline the shell's `printf` writes, which is what
    // `systemctl list-units --no-legend --plain` prints.
    String.raw`  *list-units*) printf '%s\n' ${JSON.stringify(listed,)} ;;`,
    String.raw`  *) printf 'active\n' ;;`,
    'esac',
    '',
  ].join('\n',),);
  await chmod(file, 0o700,);
}

/**
 Writes the stand-in `git` the loop fetches `origin` with, which answers `0` and does nothing.

 @param file - the program's path

 @returns nothing

 @example
 ```ts
 await writeGit({ file: '/t/bin/git' },);
 ```
 */
async function writeGit({ file, }: { readonly file: string },): Promise<void> {
  await writeFile(file, '#!/usr/bin/env bash\nexit 0\n',);
  await chmod(file, 0o700,);
}

/**
 What a stand-in resume command of the test answers.
 */
const RESUME_MODES = [
  'names-the-rounds',
  'names-none',
  'prints-nothing',
] as const;

/**
 One resume mode of the test.
 */
type ResumeMode = (typeof RESUME_MODES)[number];

/**
 Writes the stand-in `resume-every-round-a-provider-error-ended`, which names every round of the fixture and the batch list that
 starts them, or answers that it found none.

 Its lines are the producer's own shape: one `resumes:` line per round, then `BATCH <name>`, and `nothing to resume` for the pass
 that names none. Its third mode prints nothing at all, which is the one answer no command of this package gives and which a later
 shape of it, or a stand-in, could: a log with neither a line nor a batch in it must still say the pass found nothing.

 @param file - the program's path

 @param mode - what it answers

 @returns nothing

 @example
 ```ts
 await writeResume({ file: '/t/resume.ts', mode: 'names-the-rounds' },);
 ```
 */
async function writeResume({
  file,
  mode,
}: {
  readonly file: string;
  readonly mode: ResumeMode;
},): Promise<void> {
  /**
   The lines it prints, which are the stand-in's own, and none when it prints nothing.
   */
  const lines: readonly string[] = (mode === 'names-the-rounds')
    ? [
      ...ROUND_NAMES.map(function resumesOne(name,) {
        return `resumes: ${name} | ended 17:50 | run 1 | uncommitted 2`;
      },),
      `BATCH ${BATCH}`,
    ]
    : (mode === 'names-none')
      ? ['nothing to resume',]
      : [];
  await writeStandIn({
    file,
    body: lines.length === 0
      ? 'process.exitCode = 0;'
      : `for (const line of ${JSON.stringify(lines,)}) console.log(line);`,
  },);
}

/**
 Writes the stand-in `how-many-cut-rounds-to-resume-this-pass`, which answers the number of its mode and keeps that many of the
 list's entries, which is what the real command does with the list it is given.

 The line that says why is built by the producer's own `cutRoundsLineOf` from the numbers of the mode, so no word of it is this
 test's invention.

 @param file - the program's path

 @param mode - the answer it gives, with the numbers the real command would have answered it from

 @returns nothing

 @example
 ```ts
 await writePace({ file: '/t/pace.ts', mode: 'two' },);
 ```
 */
async function writePace({
  file,
  mode,
}: {
  readonly file: string;
  readonly mode: PaceMode;
},): Promise<void> {
  /**
   The numbers of the mode.
   */
  const answer = PACE_ANSWERS[mode];
  await writeStandIn({
    file,
    body: [
      `import { readFile, writeFile } from 'node:fs/promises';`,
      `const file = process.argv.find((word) => word.startsWith('--batch-file=')).slice('--batch-file='.length);`,
      `console.log(${JSON.stringify(String(answer.answer,),)});`,
      `console.log(${JSON.stringify(cutRoundsLineOf(answer,),)});`,
      // A stand-in for the real command's cut: it keeps the first entries of the list, where the real one keeps the longest
      // waiting, which is the one thing this test does not need.
      `const entries = JSON.parse(await readFile(file, 'utf8'));`,
      `if (${String(answer.answer,)} > 0) await writeFile(file, JSON.stringify(entries.slice(0, ${String(answer.answer,)}), null, 2) + '\\n');`,
    ].join('\n',),
  },);
}

/**
 Writes the stand-in `start-batches-in-turn-and-say-which-rounds-did-not-start`, which does what the test's mode says.

 Its `succeeds` lines are the real launcher's own words for a batch whose unit stands, and its failing lines are its own for a round
 that did not start.

 @param file - the program's path

 @param mode - what it does when it is run

 @returns nothing

 @example
 ```ts
 await writeLauncher({ file: '/t/launcher.ts', mode: 'starts-the-batch' },);
 ```
 */
async function writeLauncher({
  file,
  mode,
}: {
  readonly file: string;
  readonly mode: LauncherMode;
},): Promise<void> {
  /**
   The bodies the three modes run, each a stand-in of its own.
   */
  const bodies: Readonly<Record<LauncherMode, string>> = {
    'starts-the-batch': [
      `console.log('starting ${BATCH} (3 rounds; 18 running)');`,
      `console.log('started launch-${BATCH}.service; output in /runs/${BATCH}.out');`,
      `console.log('${BATCH}: 0 of 3 rounds not yet started, 0 failed to start; 18 rounds running');`,
    ].join('\n',),
    'exits-non-zero': [
      `console.error('Error: the batch list could not be read, which the launcher says itself');`,
      `process.exitCode = 1;`,
    ].join('\n',),
    'reports-a-round-that-did-not-start': [
      `console.log('FAILED TO START: a-round (see a-round-start-failure.log)');`,
      `console.log('${BATCH}: 2 of 3 rounds not yet started, 1 failed to start; 18 rounds running');`,
      `process.exitCode = 1;`,
    ].join('\n',),
  };
  await writeStandIn({
    file,
    body: bodies[mode],
  },);
}

/**
 Makes one folder for a control, with the three stand-in commands, a runs folder holding one batch list of {@link ROUND_NAMES}, and
 the stand-ins `git` and `systemctl`.

 @param request - the pace command's answer, what the launcher does, the units that are running, and what the resume command
 answers

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ paceMode: 'two', launcherMode: 'starts-the-batch', units: [], resumeMode: 'names-the-rounds' },);
 ```
 */
async function makeFolder({
  paceMode,
  launcherMode,
  units,
  resumeMode,
}: {
  readonly paceMode: PaceMode;
  readonly launcherMode: LauncherMode;
  readonly units: readonly string[];
  readonly resumeMode: ResumeMode;
},): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-resume-loop-',),);
  /**
   The runs folder, which holds the batch list the resume command writes.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  /**
   The home of the test's own.
   */
  const home = join(path, 'home',);
  await Promise.all([runs, bins, home,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await writeFile(
    join(runs, BATCH_FILE_NAME,),
    `${JSON.stringify(ROUND_NAMES.map(function entry(name,) {
      return { name, branch: `feat/${name}`, };
    },), null, 2,)}\n`,
  );
  /**
   The stand-in resume command.
   */
  const resume = join(path, 'resume.ts',);
  await writeResume({
    file: resume,
    mode: resumeMode,
  },);
  /**
   The stand-in pace command.
   */
  const pace = join(path, 'pace.ts',);
  await writePace({
    file: pace,
    mode: paceMode,
  },);
  /**
   The stand-in launcher.
   */
  const launcher = join(path, 'launcher.ts',);
  await writeLauncher({
    file: launcher,
    mode: launcherMode,
  },);
  await writeSystemctl({
    file: join(bins, 'systemctl',),
    units,
  },);
  await writeGit({ file: join(bins, 'git',), },);
  return {
    path,
    runs,
    bins,
    home,
    silentRoundsFile: join(path, 'silent-rounds.txt',),
    resume,
    pace,
    launcher,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Makes the run folder of one running round, with a feed whose last write the caller sets.

 @param request - the runs folder, the round's name, how long ago its feed was written in seconds, and the newest attempt's number

 @returns the feed's path

 @example
 ```ts
 const feed = await makeRunFolder({ runs, name: 'a-round', silenceSeconds: 2_760, attempt: 1 },);
 ```
 */
async function makeRunFolder({
  runs,
  name,
  silenceSeconds,
  attempt,
}: {
  readonly runs: string;
  readonly name: string;
  readonly silenceSeconds: number;
  readonly attempt: number;
}): Promise<string> {
  /**
   The run's folder.
   */
  const folder = join(runs, `${name}-${String(attempt,)}`,);
  await mkdir(folder, { recursive: true, },);
  /**
   The run's feed.
   */
  const feed = join(folder, 'feed.jsonl',);
  await writeFile(feed, `${JSON.stringify({ kind: 'turn_start', n: 1, },)}\n`,);
  /**
   When the feed was last written, which is the clock's own reading less the silence the caller names.
   */
  const writtenAt = (Date.now() / 1_000) - silenceSeconds;
  await utimes(feed, writtenAt, writtenAt,);
  return feed;
}

//endregion The folder one control works in

//region Running the loop

/**
 Runs the loop as a program, with the test's stand-in `git` and `systemctl` ahead of the programs this machine has.

 @param request - the folder it works in, the launcher it starts, and how many passes it makes

 @returns the status, both streams and the caller's silent-rounds file as it stands afterwards

 @example
 ```ts
 const ran = await runTheLoop({ folder, passes: 1 },);
 ```
 */
async function runTheLoop({
  folder,
  launcher,
  passes = 1,
}: {
  readonly folder: TestFolder;
  readonly launcher: string;
  readonly passes?: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly silentRounds: string;
}> {
  /**
   The loop's command line, which names every command it starts.
   */
  const words = [
    new URL('resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.ts', import.meta.url,).pathname,
    `--resume=${folder.resume}`,
    `--pace=${folder.pace}`,
    `--launcher=${launcher}`,
    `--silent-rounds-file=${folder.silentRoundsFile}`,
    `--runs-folder=${folder.runs}`,
    `--checkout-folder=${folder.path}`,
    `--passes=${String(passes,)}`,
    '--pass-seconds=1',
    '--deadline-seconds=60',
  ];
  /**
   What it answered.
   */
  const ended = await runAProgram({
    words,
    folder,
    boundMilliseconds: 120_000,
  },);
  return {
    ...ended,
    silentRounds: await fileTextOrNothing({ file: folder.silentRoundsFile, },),
  };
}

/**
 Runs one program with the test's own `PATH`, `HOME` and no session bus, and answers with what it printed whatever its status.

 @param request - the words it is given, the folder it runs in, and how long it may take

 @returns the status and both streams

 @example
 ```ts
 const ended = await runAProgram({ words: ['--version'], folder, boundMilliseconds: 60_000 },);
 ```
 */
async function runAProgram({
  words,
  folder,
  boundMilliseconds,
}: {
  readonly words: readonly string[];
  readonly folder: TestFolder;
  readonly boundMilliseconds: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the program printed.
     */
    const done = await execFileAsync(process.execPath, [...words,], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.home,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: boundMilliseconds,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 Runs the gate of held batches against a log the loop wrote.

 @param request - the folder it reads and the log

 @returns the status and both streams

 @example
 ```ts
 const gate = await runTheGate({ folder, log: '/runs/the-loop.log' },);
 ```
 */
async function runTheGate({
  folder,
  log,
}: {
  readonly folder: TestFolder;
  readonly log: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runAProgram({
    words: [
      new URL('say-whether-a-held-batch-may-start-this-pass.ts', import.meta.url,).pathname,
      `--resume-log=${log}`,
      '--resume-unit=resume-rounds-at-the-writers-pace.service',
      `--runs-folder=${folder.runs}`,
    ],
    folder,
    boundMilliseconds: 60_000,
  },);
}

/**
 Reads a file's text, or empty text when it is not there.

 @param file - the file's path

 @returns the file's text

 @example
 ```ts
 const text = await fileTextOrNothing({ file: '/w/silent-rounds.txt' },);
 ```
 */
async function fileTextOrNothing({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    // The one answer this reads as "the file is not there yet": a file no pass has written is no record, and anything else is the
    // test's to see rather than to read as silence.
    if (!((error as { readonly code?: unknown }).code === 'ENOENT')) {
      throw error;
    }
    return '';
  }
}

/**
 Reads the lines of one text that hold something, trimmed.

 @param text - the text

 @returns its lines

 @example
 ```ts
 const lines = linesOf({ text: 'a\n\n b \n' },);
 ```
 */
function linesOf({ text, }: { readonly text: string },): readonly string[] {
  return text.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
}

/**
 Reads the one line of a pass's log that carries the cut rounds' counts, which is the line the gate reads.

 @param text - the log's whole text

 @returns the line

 @throws Error when the log holds no such line, which is a log this control cannot read

 @example
 ```ts
 const line = cutLineIn({ text: ran.stdout },);
 ```
 */
function cutLineIn({ text, }: { readonly text: string },): string {
  /**
   The line, when the log holds one.
   */
  const line = linesOf({ text, },)
    .find(function countsTheCutRounds(one,) {
      return one.includes(' the pool cut ',) && one.includes(' keeps ',);
    },);
  if (line === undefined) {
    throw new Error(`this log holds no line about the cut rounds:\n${text}`,);
  }
  return line;
}

//endregion Running the loop

await describe({
  name: '',
  children: [
    describe({
      name: 'resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes',
      children: [
        //region A launcher that failed
        it({
          name: 'a launcher that is not there leaves one line naming the batch as not started with the launcher\'s own words, so the log is not empty',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             A path no program is at, which is the state of 2026-12-02: the day-old cleaner had removed the launcher.
             */
            const missing = join(folder.path, 'a-launcher-that-is-not-there.ts',);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({
              folder,
              launcher: missing,
            },);
            /**
             The lines that name the batch as not started.
             */
            const notStarted = linesOf({ text: ran.stdout, },)
              .filter(function namesTheBatch(line,) {
                return line.includes('NOT STARTED: ',);
              },);
            expect(notStarted,).toHaveLength(1,);
            expect(notStarted[0],).toContain(BATCH,);
            expect(notStarted[0],).toContain('Cannot find module',);
            expect(notStarted[0],).toContain(missing,);
          },
        },),
        it({
          name: 'a launcher that exits non-zero leaves the lines it printed and one line naming the batch as not started with what it printed',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'exits-non-zero',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('Error: the batch list could not be read, which the launcher says itself',);
            /**
             The lines that name the batch as not started.
             */
            const notStarted = linesOf({ text: ran.stdout, },)
              .filter(function namesTheBatch(line,) {
                return line.includes('NOT STARTED: ',);
              },);
            expect(notStarted,).toHaveLength(1,);
            expect(notStarted[0],).toContain(`NOT STARTED: ${BATCH}`,);
            expect(notStarted[0],).toContain('the batch list could not be read, which the launcher says itself',);
          },
        },),
        it({
          name: 'a launcher that started the batch leaves its own lines whole and no line of the loop\'s own about it',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('starting rounds-resumed-at-175045 (3 rounds; 18 running)',);
            expect(ran.stdout,).toContain('rounds-resumed-at-175045: 0 of 3 rounds not yet started, 0 failed to start; 18 rounds running',);
            expect(ran.stdout,).not.toContain('NOT STARTED: ',);
          },
        },),
        it({
          name: 'the launcher\'s own FAILED TO START line and its rounds not yet started line both reach the log',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'reports-a-round-that-did-not-start',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('FAILED TO START: a-round (see a-round-start-failure.log)',);
            expect(ran.stdout,).toContain('rounds-resumed-at-175045: 2 of 3 rounds not yet started, 1 failed to start',);
          },
        },),
        //endregion A launcher that failed
        //region The line the gate reads
        it({
          name: 'a pass that keeps 2 of 3 cut rounds writes a line the gate reads as 1 round waiting, and the gate itself says so',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            /**
             The line about the cut rounds.
             */
            const line = cutLineIn({ text: ran.stdout, },);
            /**
             What the gate reads out of that line.
             */
            const waiting = waitingRoundsOf({
              lines: [line,],
              nowSeconds: Date.now() / 1_000,
              lineAgeSeconds: 420,
            },);
            expect(waiting.waiting,).toBe(1,);
            expect(waiting.said,).toBe('the resume loop\'s last pass kept 2 of 3 cut round(s)',);
            /**
             The loop's log, written where a unit's standard output would leave it.
             */
            const log = join(folder.path, 'the-loop.log',);
            await writeFile(log, ran.stdout,);
            /**
             What the gate of held batches answered for that log.
             */
            const gate = await runTheGate({
              folder,
              log,
            },);
            expect(linesOf({ text: gate.stdout, },)[0],).toBe('no',);
            expect(gate.stdout,).toContain('the resume loop\'s last pass kept 2 of 3 cut round(s)',);
          },
        },),
        it({
          name: 'a pass that may start none of 3 cut rounds writes keeps 0 of 3, which the gate reads as 3 rounds waiting',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'none',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            /**
             The line about the cut rounds.
             */
            const line = cutLineIn({ text: ran.stdout, },);
            expect(line,).toContain('keeps 0 of 3 round(s)',);
            expect(waitingRoundsOf({
              lines: [line,],
              nowSeconds: Date.now() / 1_000,
              lineAgeSeconds: 420,
            },).waiting,).toBe(3,);
            expect(ran.stdout,).toContain('this pass starts none of the 3 round(s)',);
            // A pass that may start none starts nothing: the stand-in launcher would have printed its first line.
            expect(ran.stdout,).not.toContain('starting rounds-resumed-at-175045',);
          },
        },),
        it({
          name: 'the line about the cut rounds is written before the launcher runs, so a launcher that waits still leaves the gate its answer',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-the-rounds',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            /**
             Where the line about the cut rounds stands among the lines printed.
             */
            const printed = linesOf({ text: ran.stdout, },);
            /**
             Where the launcher's first line stands.
             */
            const launcherLine = printed.findIndex(function startsTheBatch(line,) {
              return line.includes('starting rounds-resumed-at-175045',);
            },);
            expect(launcherLine,).toBeGreaterThanOrEqual(0,);
            /**
             Where the line about the cut rounds stands.
             */
            const cutLinePlace = printed.indexOf(cutLineIn({ text: ran.stdout, },),);
            expect(cutLinePlace,).toBeLessThan(launcherLine,);
          },
        },),
        //endregion The line the gate reads
        //region A pass that named nothing
        it({
          name: 'a pass whose resume command named no round prints that command\'s own line and starts nothing',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'names-none',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('nothing to resume',);
            expect(ran.stdout,).not.toContain('starting rounds-resumed-at-175045',);
          },
        },),
        it({
          name: 'a pass whose resume command printed nothing at all still says it found nothing to resume',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'two',
              launcherMode: 'starts-the-batch',
              units: [],
              resumeMode: 'prints-nothing',
            },);
            /**
             What the loop printed.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('the resume command printed no line at all, so this pass found nothing to resume and starts nothing',);
            expect(ran.stdout,).not.toContain('starting rounds-resumed-at-175045',);
          },
        },),
        //endregion A pass that named nothing
        //region A running round that fell silent
        it({
          name: 'a running round whose feed has not been written for more than 45 minutes is named once in the caller\'s file',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'none',
              launcherMode: 'starts-the-batch',
              units: ['a-silent-round',],
              resumeMode: 'names-none',
            },);
            await makeRunFolder({
              runs: folder.runs,
              name: 'a-silent-round',
              silenceSeconds: SILENT_SECONDS,
              attempt: 1,
            },);
            /**
             What the loop printed and left in the caller's file.
             */
            const ran = await runTheLoop({
              folder,
              launcher: folder.launcher,
              passes: 2,
            },);
            /**
             The lines the caller's file holds.
             */
            const named = linesOf({ text: ran.silentRounds, },);
            expect(named,).toHaveLength(1,);
            expect(named[0],).toContain('A RUNNING ROUND HAS BEEN SILENT FOR 46 MINUTES: a-silent-round',);
            // Both passes saw the silence, and the file names the round once: the second pass found it there already.
            expect(ran.stdout.split('A RUNNING ROUND HAS BEEN SILENT FOR',).length - 1,).toBe(1,);
          },
        },),
        it({
          name: 'a round the caller\'s file already names is not named again',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'none',
              launcherMode: 'starts-the-batch',
              units: ['a-silent-round',],
              resumeMode: 'names-none',
            },);
            await makeRunFolder({
              runs: folder.runs,
              name: 'a-silent-round',
              silenceSeconds: SILENT_SECONDS,
              attempt: 1,
            },);
            /**
             A line an earlier pass wrote for that round, in the words the script wrote it.
             */
            const earlier = '2026-12-07T18:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 45 MINUTES: a-silent-round';
            await writeFile(folder.silentRoundsFile, `${earlier}\n`,);
            /**
             What the loop printed and left in the caller's file.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            // The loop ran: a control whose only assertion is that a line is absent passes on a command that never ran, and
            // that is no control at all.
            expect(ran.stdout,).toContain('nothing to resume',);
            expect(linesOf({ text: ran.silentRounds, },),).toHaveLength(1,);
            expect(ran.stdout,).not.toContain('A RUNNING ROUND HAS BEEN SILENT FOR',);
          },
        },),
        it({
          name: 'a round whose feed was written a minute ago is not named, and a round with no run folder is not named either',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'none',
              launcherMode: 'starts-the-batch',
              units: ['a-working-round', 'a-round-with-no-folder',],
              resumeMode: 'names-none',
            },);
            await makeRunFolder({
              runs: folder.runs,
              name: 'a-working-round',
              silenceSeconds: 60,
              attempt: 1,
            },);
            /**
             What the loop printed and left in the caller's file.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            // The same anchor as the control above: the loop ran and said what it found, and only then is its silence about the
            // two rounds a thing this test has measured.
            expect(ran.stdout,).toContain('nothing to resume',);
            expect(ran.silentRounds,).toBe('');
            expect(ran.stdout,).not.toContain('A RUNNING ROUND HAS BEEN SILENT FOR',);
          },
        },),
        it({
          name: 'the same round named twice in one file is not named by a second line, and a round whose name merely starts another\'s is named on its own',
          fn: async () => {
            await using folder = await makeFolder({
              paceMode: 'none',
              launcherMode: 'starts-the-batch',
              units: ['a-round',],
              resumeMode: 'names-none',
            },);
            await makeRunFolder({
              runs: folder.runs,
              name: 'a-round',
              silenceSeconds: SILENT_SECONDS,
              attempt: 1,
            },);
            /**
             A line about a round whose name only starts this one's, which is no record of this round.
             */
            const other = '2026-12-07T18:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 45 MINUTES: a-round-2';
            await writeFile(folder.silentRoundsFile, `${other}\n`,);
            /**
             What the loop left in the caller's file.
             */
            const ran = await runTheLoop({ folder, launcher: folder.launcher, },);
            /**
             The lines the caller's file holds.
             */
            const named = linesOf({ text: ran.silentRounds, },);
            expect(named,).toHaveLength(2,);
            expect(named[1],).toContain(': a-round',);
            expect(named[1],).not.toContain('a-round-2',);
          },
        },),
        //endregion A running round that fell silent
      ],
    },),
  ],
},);
