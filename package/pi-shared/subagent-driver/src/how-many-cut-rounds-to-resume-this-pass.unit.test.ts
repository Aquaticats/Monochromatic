/**
 The command that answers how many of the cut rounds one pass of the resume loop may start again, as a program with a stand-in
 `systemctl` and a runs folder of the test's own: what it answers when the pool cut a run, what the ceiling and the step leave, the
 batch list it keeps, and what it does with a manager that did not answer or a batch list it cannot read.

 No unit of the account's service manager is asked, and no run is started.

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

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The answer a manager that cannot reach its bus prints, captured from a manager on this machine
 (`start-pi-run-in-a-worktree.unit.test.ts` writes it as its own stand-in's answer).
 */
const NO_BUS_ANSWER = 'Failed to connect to bus: No such file or directory';

/**
 One round of the batch list a test hands the command: its name, the branch its run works on, and how long ago its newest finished
 run ended.
 */
type FixtureRound = {
  /**
   The run's name, which is also the start of its run folders' names.
   */
  readonly name: string;

  /**
   The branch the run's work goes on.
   */
  readonly branch: string;

  /**
   How long ago the round's newest finished run ended, in seconds, or nothing for a round that never finished a run.
   */
  readonly finishedSecondsAgo?: number;
};

/**
 A folder with a runs folder, a stand-in `systemctl` and a batch list, all of the test's own.

 @param request - the summaries to write, how many rounds the stand-in lists, what it complains about instead of listing them, the
 batch list's rounds, and the batch file's text when a test hands one that is not a list at all

 @returns the folder and its paths, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ summaries: [], roundsRunning: 5, listingProblem: '', rounds: [], },);
 ```
 */
async function makeFolder({
  summaries,
  roundsRunning = 0,
  listingProblem = '',
  rounds = [],
  batchText,
}: {
  readonly summaries: readonly {
    readonly name: string;
    readonly ageSeconds: number;
    readonly modelError: string;
  }[];
  readonly roundsRunning?: number;
  readonly listingProblem?: string;
  readonly rounds?: readonly FixtureRound[];
  readonly batchText?: string;
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly batch: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-cut-rounds-pace-',),);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  /**
   The batch list the command keeps.
   */
  const batch = join(path, 'batch.json',);
  await mkdir(runs, { recursive: true, },);
  await mkdir(bins, { recursive: true, },);
  await Promise.all([
    ...summaries.map(async function writeOne(summary,) {
      await mkdir(join(runs, summary.name,), { recursive: true, },);
      /**
       The summary's path.
       */
      const file = join(runs, summary.name, 'summary.json',);
      await writeFile(file, JSON.stringify({ modelError: summary.modelError, },),);
      /**
       When the driver last wrote it, which is what the window is read from.
       */
      const written = new Date(Date.now() - (summary.ageSeconds * 1_000),);
      await utimes(file, written, written,);
    },),
    ...rounds.flatMap(function foldersOf(round,) {
      if (round.finishedSecondsAgo === undefined) {
        return [];
      }
      /**
       How long ago the round's newest finished run ended, in seconds, which the closure below reads.
       */
      const endedSecondsAgo: number = round.finishedSecondsAgo;
      return [(async function writeTheFinishedRun() {
        await mkdir(join(runs, `${round.name}-1`,), { recursive: true, },);
        /**
         The finished run's summary, whose mtime is when the round last ended.
         */
        const file = join(runs, `${round.name}-1`, 'summary.json',);
        await writeFile(file, JSON.stringify({ modelError: '', },),);
        /**
         When the run ended, which is what the round's wait is read from.
         */
        const ended = new Date(Date.now() - (endedSecondsAgo * 1_000),);
        await utimes(file, ended, ended,);
      })()];
    },),
  ]);
  await writeFile(
    batch,
    batchText ?? `${JSON.stringify(rounds.map(function entryOf(round,) {
      return {
        name: round.name,
        branch: round.branch,
      };
    },), null, 2)}\n`,
  );
  /**
   The stand-in manager, which answers the listing the test gives it. A listing holds the columns `systemctl list-units` prints,
   `pi-a.service loaded active running a`, which is the shape the count reads. An answer it cannot give is the one a manager with no
   bus prints.
   */
  const systemctl = join(bins, 'systemctl',);
  /**
   The listing the stand-in prints, one quoted word per running round, so `printf` writes one line for each of them.
   */
  const listing = Array.from(
    { length: roundsRunning, },
    function line(_, index) {
      return JSON.stringify(`pi-a-run-${String(index,)}.service loaded active running a run of the test`,);
    },
  ).join(' ',);
  /**
   What the stand-in answers a listing with: the listing, or the complaint of a manager it could not reach.
   */
  const listUnits = (listingProblem === '')
    ? `printf '%s\\n' ${listing}`
    : `printf '%s\\n' ${JSON.stringify(listingProblem,)} >&2\nexit 1`;
  await writeFile(systemctl, [
    '#!/usr/bin/env bash',
    'case "$*" in',
    `  *list-units*) ${listUnits} ;;`,
    '  *) printf \'%s\\n\' inactive ;;',
    'esac',
    '',
  ].join('\n',),);
  await chmod(systemctl, 0o700,);
  return {
    path,
    runs,
    bins,
    batch,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command as a program.

 @param request - the folder it reads, and the words after its own

 @returns the status and both streams

 @example
 ```ts
 const asked = await runTheCommand({ folder, words: ['--ceiling-rounds=20',], },);
 ```
 */
async function runTheCommand({
  folder,
  words = [],
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly bins: string;
    readonly batch: string;
  };
  readonly words?: readonly string[];
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('how-many-cut-rounds-to-resume-this-pass.ts', import.meta.url,).pathname,
      `--runs-folder=${folder.runs}`,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 120_000,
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
 The lines a command printed, without the empty one after the last line break.
 */
function linesOf({ stdout, }: { readonly stdout: string },): readonly string[] {
  return stdout.split('\n',)
    .filter(function isALine(line,) {
      return line !== '';
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'how-many-cut-rounds-to-resume-this-pass',
      children: [
        //region The answer a pass reads

        it({
          name: 'answers none while the pool cut a run inside the window, and says how many it counted',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [
                {
                  name: 'a-1',
                  ageSeconds: 10,
                  modelError: 'There is no eligible writer-pool member: qwen is held',
                },
                {
                  name: 'b-1',
                  ageSeconds: 20,
                  modelError: '429: {"message":"You\'ve hit your concurrent flex request limit"}',
                },
                {
                  name: 'c-1',
                  ageSeconds: 30,
                  modelError: 'There is no eligible writer-pool member: synthetic is held',
                },
                {
                  name: 'd-1',
                  ageSeconds: 400,
                  modelError: '',
                },
              ],
              roundsRunning: 5,
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(asked.status,).toBe(0,);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('0',);
            expect(linesOf({ stdout: asked.stdout, },)[1],).toContain('the pool cut 3 run(s)',);
            expect(linesOf({ stdout: asked.stdout, },)[1],).toContain('in the last 5 minutes',);
          },
        },),
        it({
          name: 'answers the room the ceiling leaves when nothing was cut',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [{
                name: 'a-1',
                ageSeconds: 10,
                modelError: '',
              },],
              roundsRunning: 19,
            },);
            /**
             What the command answered, with the ceiling the session sets.
             */
            const asked = await runTheCommand({
              folder,
              words: ['--ceiling-rounds=20',],
            },);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('1',);
            expect(linesOf({ stdout: asked.stdout, },)[1],).toContain('19 round(s) are running',);
            expect(linesOf({ stdout: asked.stdout },)[1],).toContain('the ceiling is 20',);
          },
        },),
        it({
          name: 'answers the step when the ceiling leaves more room than the step',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 5,
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('6',);
          },
        },),

        //endregion The answer a pass reads

        //region The batch list it keeps

        it({
          name: 'keeps a batch list to the answer and leaves the rounds that waited longest standing in it',
          fn: async () => {
            /**
             Nine rounds of known waits, the first of them ended longest ago.
             */
            const rounds: readonly FixtureRound[] = [
              { name: 'r-1', branch: 'feat/r-1', finishedSecondsAgo: 900, },
              { name: 'r-2', branch: 'feat/r-2', finishedSecondsAgo: 800, },
              { name: 'r-3', branch: 'feat/r-3', finishedSecondsAgo: 700, },
              { name: 'r-4', branch: 'feat/r-4', finishedSecondsAgo: 600, },
              { name: 'r-5', branch: 'feat/r-5', finishedSecondsAgo: 500, },
              { name: 'r-6', branch: 'feat/r-6', finishedSecondsAgo: 400, },
              { name: 'r-7', branch: 'feat/r-7', finishedSecondsAgo: 300, },
              { name: 'r-8', branch: 'feat/r-8', finishedSecondsAgo: 200, },
              { name: 'r-9', branch: 'feat/r-9', finishedSecondsAgo: 100, },
            ];
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 5,
              rounds,
            },);
            /**
             What the command answered, and the list it kept.
             */
            const asked = await runTheCommand({
              folder,
              words: [`--batch-file=${folder.batch}`,],
            },);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('6',);
            /**
             What the file holds now.
             */
            const kept: unknown = JSON.parse(await readFile(
              folder.batch,
              'utf8',
            ),);
            expect((kept as readonly { readonly name: string }[]).map(function nameOf(entry) {
              return entry.name;
            },),).toEqual([
              'r-1',
              'r-2',
              'r-3',
              'r-4',
              'r-5',
              'r-6',
            ],);
          },
        },),
        it({
          name: 'keeps the rounds that waited longest even when the list is written in another order, and reads a round with no finished run as waited since the beginning',
          fn: async () => {
            /**
             Three rounds, of which the one written last waited longest and the one with no finished run waited always.
             */
            const rounds: readonly FixtureRound[] = [
              { name: 'r-recent', branch: 'feat/r-recent', finishedSecondsAgo: 60, },
              { name: 'r-never-finished', branch: 'feat/r-never-finished', },
              { name: 'r-old', branch: 'feat/r-old', finishedSecondsAgo: 600, },
            ];
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 17,
              rounds,
            },);
            /**
             What the command answered, and the list it kept.
             */
            const asked = await runTheCommand({
              folder,
              words: [`--batch-file=${folder.batch}`,],
            },);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('3',);
            /**
             What the file holds now.
             */
            const kept: unknown = JSON.parse(await readFile(
              folder.batch,
              'utf8',
            ),);
            expect((kept as readonly { readonly name: string }[]).map(function nameOf(entry) {
              return entry.name;
            },),).toEqual([
              'r-never-finished',
              'r-old',
              'r-recent',
            ],);
          },
        },),

        //endregion The batch list it keeps

        //region A manager that did not answer, and a list that cannot be read

        it({
          name: 'reads a service manager that did not answer as no answer and not as no cut round',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 0,
              listingProblem: NO_BUS_ANSWER,
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(asked.status,).not.toBe(0,);
            expect(linesOf({ stdout: asked.stdout, },),).toHaveLength(0,);
            /**
             The one line it printed instead of an answer.
             */
            const said = linesOf({ stdout: asked.stderr, },);
            expect(said,).toHaveLength(1,);
            expect(said[0],).toContain('systemctl exited 1',);
            expect(said[0],).toContain(NO_BUS_ANSWER,);
          },
        },),
        it({
          name: 'refuses a batch list it cannot read in one line naming the file, and writes none of it',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 5,
            },);
            /**
             The batch list the test names, which is not there.
             */
            const missing = join(folder.path, 'no-such-batch.json',);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({
              folder,
              words: [`--batch-file=${missing}`,],
            },);
            expect(asked.status,).not.toBe(0,);
            expect(linesOf({ stdout: asked.stdout, },),).toHaveLength(0,);
            /**
             The one line it printed.
             */
            const said = linesOf({ stdout: asked.stderr, },);
            expect(said,).toHaveLength(1,);
            expect(said[0],).toContain(missing,);
            expect(said[0],).toContain('could not be read',);
          },
        },),
        it({
          name: 'refuses a batch list that is no list of entries in one line naming the file, and leaves the file as it was',
          fn: async () => {
            /**
             What the file holds, which is no list.
             */
            const notAList = '{"name":"r-1"}';
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 5,
              batchText: notAList,
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({
              folder,
              words: [`--batch-file=${folder.batch}`,],
            },);
            expect(asked.status,).not.toBe(0,);
            expect(linesOf({ stdout: asked.stdout, },),).toHaveLength(0,);
            /**
             The one line it printed.
             */
            const said = linesOf({ stdout: asked.stderr, },);
            expect(said,).toHaveLength(1,);
            expect(said[0],).toContain(folder.batch,);
            expect(await readFile(
              folder.batch,
              'utf8',
            ),).toBe(notAList,);
          },
        },),
        it({
          name: 'leaves the batch list whole when this pass may start none',
          fn: async () => {
            /**
             Two rounds, of which one is cut by the pool inside the window: the list is the queue a later pass starts.
             */
            const rounds: readonly FixtureRound[] = [
              { name: 'r-1', branch: 'feat/r-1', finishedSecondsAgo: 900, },
              { name: 'r-2', branch: 'feat/r-2', finishedSecondsAgo: 800, },
            ];
            await using folder = await makeFolder({
              summaries: [{
                name: 'a-1',
                ageSeconds: 10,
                modelError: 'There is no eligible writer-pool member: qwen is held',
              },],
              roundsRunning: 5,
              rounds,
            },);
            /**
             What the file held before the command ran.
             */
            const before = await readFile(
              folder.batch,
              'utf8',
            );
            /**
             What the command answered.
             */
            const asked = await runTheCommand({
              folder,
              words: [`--batch-file=${folder.batch}`,],
            },);
            expect(linesOf({ stdout: asked.stdout, },)[0],).toBe('0',);
            expect(await readFile(
              folder.batch,
              'utf8',
            ),).toBe(before,);
          },
        },),
        it({
          name: 'prints its usage line when the caller asks for it',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              roundsRunning: 0,
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({
              folder,
              words: ['--help',],
            },);
            expect(asked.status,).toBe(0,);
            expect(asked.stdout,).toContain('Usage: how-many-cut-rounds-to-resume-this-pass',);
          },
        },),

        //endregion A manager that did not answer, and a list that cannot be read
      ],
    },),
  ],
},);
