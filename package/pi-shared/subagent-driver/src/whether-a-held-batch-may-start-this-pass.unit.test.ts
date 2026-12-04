/**
 The test a pass puts to the pools: how the pool's cuts are counted over the window, what the resume loop's newest line about a cut
 round says, the answer and the line that says why, and the command as a program with a stand-in `systemctl`.

 A runs folder and a resume log of the test's own are read; no unit of the account's service manager is asked, and no run is started.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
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
  CEILING_ROUNDS,
  CUT_LINE_AGE_SECONDS,
  CUT_TEXTS,
  CUT_WINDOW_SECONDS,
  cutsInWindow,
  mayStartThisPass,
  resumeLoopIsActive,
  roundsRunningNow,
  summariesInWindow,
  waitingRoundsOf,
  whyLineOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The count of rounds running at which the gate refuses a held batch: its default, and the count the record of 2026-12-02 states the
 session's own tools hold (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`, "What a day
 of rounds showed on 2026-12-02, measured at 2026-12-02T21:23:30-05:00"). Twenty here is the ceiling the controls name, not a claim
 that twenty is this machine's cap.
 */
const ROUNDS_AT_THE_CEILING = 20;

/**
 The answer a manager that cannot reach its bus prints, captured from a manager on this machine
 (`start-pi-run-in-a-worktree.unit.test.ts` writes it as its own stand-in's answer; `depot-snapshot-mise-cache.md` records a
 session's probe printing it).
 */
const NO_BUS_ANSWER = 'Failed to connect to bus: No such file or directory';

/**
 A runs folder and a resume log of the test's own, with a stand-in `systemctl` beside them.

 @param request - the summaries to write, the log's lines, whether the stand-in says the resume loop is active, how many rounds its
 listing holds, and what it complains about instead of listing them

 @returns the folders and files, and how to remove them

 @example
 ```ts
 await using folder = await makeFolder({ summaries: [{ name: 'a-1', ageSeconds: 10, modelError: '' }], logLines: [], loopActive: true, roundsRunning: 3, listingProblem: '', },);
 ```
 */
async function makeFolder({
  summaries,
  logLines,
  loopActive,
  roundsRunning = 0,
  listingProblem = '',
}: {
  readonly summaries: readonly {
    readonly name: string;
    readonly ageSeconds: number;
    readonly modelError: string;
  }[];
  readonly logLines: readonly string[];
  readonly loopActive: boolean;
  readonly roundsRunning?: number;
  readonly listingProblem?: string;
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly log: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-held-batch-gate-',),);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await mkdir(runs, { recursive: true, },);
  await mkdir(bins, { recursive: true, },);
  await Promise.all(summaries.map(async function writeOne(summary,) {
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
  },));
  /**
   The resume loop's log.
   */
  const log = join(path, 'resume.log',);
  await writeFile(log, `${logLines.join('\n',)}\n`,);
  /**
   The stand-in manager, which answers the state and the listing the test gives it. A listing holds the columns `systemctl
   list-units` prints, `pi-a.service loaded active running a`, which is the shape `roundsGoingOf` reads. An answer it cannot give is
   the one a manager with no bus prints, `Failed to connect to bus: No such file or directory`, the text the stand-in of
   `start-pi-run-in-a-worktree.unit.test.ts` answers with.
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
    `  *) printf '%s\\n' ${loopActive ? 'active' : 'inactive'} ;;`,
    'esac',
    '',
  ].join('\n',),);
  await chmod(systemctl, 0o700,);
  return {
    path,
    runs,
    log,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the gate as a program.

 @param request - the folder it reads and the manager it asks

 @returns the status and both streams

 @example
 ```ts
 const asked = await runTheGate({ folder },);
 ```
 */
async function runTheGate({
  folder,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly log: string;
    readonly bins: string;
  };
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the gate printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('say-whether-a-held-batch-may-start-this-pass.ts', import.meta.url,).pathname,
      `--resume-log=${folder.log}`,
      '--resume-unit=resume-rounds-at-the-writers-pace.service',
      `--runs-folder=${folder.runs}`,
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 60_000,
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

await describe({
  name: '',
  children: [
    describe({
      name: cutsInWindow.name,
      children: [
        it({
          name: 'counts the runs the pool cut inside the window, and leaves out a run that ended another way and one older than the window',
          fn: async () => {
            expect(cutsInWindow({
              summaries: [
                { writtenAtSeconds: 950, modelError: 'There is no eligible writer-pool member: qwen is held', },
                { writtenAtSeconds: 950, modelError: '429: {"message":"You\'ve hit your concurrent flex request limit"}', },
                { writtenAtSeconds: 950, modelError: '', },
                { writtenAtSeconds: 50, modelError: 'There is no eligible writer-pool member: qwen is held', },
              ],
              nowSeconds: 1_000,
              windowSeconds: CUT_WINDOW_SECONDS,
            },),).toBe(2,);
          },
        },),
        it({
          name: 'counts a summary whose time is unknown as no cut, and reads its two refusal texts from the producers that write them',
          fn: async () => {
            expect(CUT_TEXTS,).toContain('no eligible writer-pool member',);
            expect(CUT_TEXTS,).toContain('concurrent flex request limit',);
            expect(cutsInWindow({
              summaries: [{ modelError: 'no eligible writer-pool member', },],
              nowSeconds: 1_000,
              windowSeconds: 900,
            },),).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: waitingRoundsOf.name,
      children: [
        it({
          name: 'reads how many cut rounds the resume loop kept in its last pass, and its silence as none',
          fn: async () => {
            /**
             The clock the line's age is read from, which is a minute after the line was written.
             */
            const nowSeconds = Date.parse('2026-12-01T21:05:00Z',) / 1_000;
            expect(waitingRoundsOf({
              lines: ['the loop started', '2026-12-01T21:04:00Z the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop',],
              nowSeconds,
              lineAgeSeconds: CUT_LINE_AGE_SECONDS,
            },),).toEqual({
              waiting: 2,
              said: 'the resume loop\'s last pass kept 1 of 3 cut round(s)',
            },);
            expect(waitingRoundsOf({
              lines: ['the loop started',],
              nowSeconds,
              lineAgeSeconds: CUT_LINE_AGE_SECONDS,
            },),).toEqual({
              waiting: 0,
              said: 'the resume loop wrote no line about a cut round in its last pass',
            },);
          },
        },),
        it({
          name: 'reads a line older than the loop\'s own pass as its silence, and a log that is not there as silence too',
          fn: async () => {
            /**
             The clock the line's age is read from, which is an hour after the line was written.
             */
            const nowSeconds = Date.parse('2026-12-01T22:04:00Z',) / 1_000;
            expect(waitingRoundsOf({
              lines: ['2026-12-01T21:04:00Z the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop',],
              nowSeconds,
              lineAgeSeconds: CUT_LINE_AGE_SECONDS,
            },).waiting,).toBe(0,);
            expect(waitingRoundsOf({
              lines: ['',],
              nowSeconds,
              lineAgeSeconds: CUT_LINE_AGE_SECONDS,
            },).said,).toBe('the resume loop wrote no line about a cut round in its last pass',);
          },
        },),
      ],
    },),
    describe({
      name: mayStartThisPass.name,
      children: [
        it({
          name: 'allows a batch only when the pool cut nothing, no cut round waits, fewer rounds run than the ceiling, and the resume loop answers',
          fn: async () => {
            expect(mayStartThisPass({ cuts: 0, waiting: 0, rounds: { running: 0, }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(true,);
            expect(mayStartThisPass({ cuts: 0, waiting: 0, rounds: { running: CEILING_ROUNDS - 1, }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(true,);
            expect(mayStartThisPass({ cuts: 1, waiting: 0, rounds: { running: 0, }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(false,);
            expect(mayStartThisPass({ cuts: 0, waiting: 1, rounds: { running: 0, }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(false,);
            expect(mayStartThisPass({ cuts: 0, waiting: 0, rounds: { running: CEILING_ROUNDS, }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(false,);
            expect(mayStartThisPass({ cuts: 0, waiting: 0, rounds: { said: 'systemctl exited 1: Failed to connect to bus', }, ceiling: CEILING_ROUNDS, resumeLoopActive: true, },),).toBe(false,);
            expect(mayStartThisPass({ cuts: 0, waiting: 0, rounds: { running: 0, }, ceiling: CEILING_ROUNDS, resumeLoopActive: false, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: whyLineOf.name,
      children: [
        it({
          name: 'gives the count, the window in minutes, what the loop said, the rounds running and the ceiling, and whether it answers',
          fn: async () => {
            expect(whyLineOf({
              cuts: 2,
              windowSeconds: 900,
              said: 'the resume loop\'s last pass kept 1 of 3 cut round(s)',
              rounds: { running: CEILING_ROUNDS, },
              ceiling: CEILING_ROUNDS,
              resumeLoopActive: false,
            },),).toBe(`the pool cut 2 run(s) in the last 15 minutes; the resume loop's last pass kept 1 of 3 cut round(s); ${String(CEILING_ROUNDS,)} round(s) are running and the ceiling is ${String(CEILING_ROUNDS,)}; the resume loop is not answering`,);
          },
        },),
        it({
          name: 'says what the service manager answered when it gave no count, and the ceiling all the same',
          fn: async () => {
            expect(whyLineOf({
              cuts: 0,
              windowSeconds: 900,
              said: 'the resume loop wrote no line about a cut round in its last pass',
              rounds: { said: 'systemctl exited 1: Failed to connect to bus', },
              ceiling: CEILING_ROUNDS,
              resumeLoopActive: true,
            },),).toBe(`the pool cut 0 run(s) in the last 15 minutes; the resume loop wrote no line about a cut round in its last pass; the rounds running could not be read (systemctl exited 1: Failed to connect to bus), and the ceiling is ${String(CEILING_ROUNDS,)}; the resume loop is active`,);
          },
        },),
      ],
    },),
    describe({
      name: resumeLoopIsActive.name,
      children: [
        it({
          name: 'reads an active unit as answering, and any other state as not',
          fn: async () => {
            /**
             A stand-in for the manager, which prints the state the test gives it.
             */
            async function stateOf(state: string,) {
              return {
                status: (state === 'active') ? 0 : 3,
                stdout: `${state}\n`,
                stderr: '',
              };
            }

            expect(await resumeLoopIsActive({
              run: async function active() {
                return await stateOf('active',);
              },
              resumeUnit: 'resume-rounds.service',
            },),).toBe(true,);
            expect(await resumeLoopIsActive({
              run: async function inactive() {
                return await stateOf('inactive',);
              },
              resumeUnit: 'resume-rounds.service',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: roundsRunningNow.name,
      children: [
        it({
          name: 'counts the pi- units of a running listing, asking the same question the pass asks',
          fn: async () => {
            /**
             What the gate asked the manager, which is the listing and not a unit's state.
             */
            const asked: { readonly words: readonly string[] }[] = [];
            expect(await roundsRunningNow({
              run: async function lists(request,) {
                asked.push({ words: request.words, },);
                return {
                  status: 0,
                  stdout: 'pi-a.service loaded active running a\npi-b.service loaded active running b\nlaunch-c.service loaded active running c\n',
                  stderr: '',
                };
              },
            },),).toEqual({ running: 2, },);
            expect(asked[0]?.words,).toContain('--user',);
            expect(asked[0]?.words,).toContain('list-units',);
            expect(asked[0]?.words,).toContain('--state=running',);
          },
        },),
        it({
          name: 'reads a manager that gave no listing as no count at all, with what it answered',
          fn: async () => {
            expect(await roundsRunningNow({
              run: async function complains() {
                return {
                  status: 1,
                  stdout: '',
                  stderr: 'Failed to connect to bus: No such file or directory\n',
                };
              },
            },),).toEqual({ said: 'systemctl exited 1: Failed to connect to bus: No such file or directory', },);
            expect(await roundsRunningNow({
              run: async function neverRan() {
                return {
                  status: -1,
                  stdout: '',
                  stderr: '',
                  problem: 'spawn systemctl ENOENT',
                };
              },
            },),).toEqual({ said: 'systemctl could not be run (spawn systemctl ENOENT)', },);
          },
        },),
      ],
    },),
    describe({
      name: summariesInWindow.name,
      children: [
        it({
          name: 'reads the summaries of the runs that ended inside the window, with the error each ended on, and no older one',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [
                { name: 'a-1', ageSeconds: 10, modelError: 'concurrent flex request limit', },
                { name: 'b-1', ageSeconds: 5_000, modelError: 'concurrent flex request limit', },
              ],
              logLines: [],
              loopActive: true,
            },);
            /**
             What the window holds.
             */
            const summaries = await summariesInWindow({
              runsFolder: folder.runs,
              nowSeconds: Date.now() / 1_000,
              windowSeconds: CUT_WINDOW_SECONDS,
            },);
            expect(summaries.map(function nameOf(summary,) {
              return summary.modelError;
            },),).toEqual(['concurrent flex request limit',],);
          },
        },),
        it({
          name: 'reads a run folder still going, and a summary that is not whole, as no evidence of a cut',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: true,
            },);
            await mkdir(join(folder.runs, 'still-going-1',), { recursive: true, },);
            await mkdir(join(folder.runs, 'cut-short-1',), { recursive: true, },);
            await writeFile(join(folder.runs, 'cut-short-1', 'summary.json',), '{"modelError": "no eligible',);
            expect(await summariesInWindow({
              runsFolder: folder.runs,
              nowSeconds: Date.now() / 1_000,
              windowSeconds: CUT_WINDOW_SECONDS,
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'say-whether-a-held-batch-may-start-this-pass',
      children: [
        it({
          name: 'refuses a held batch while twenty rounds run, and names the count and the ceiling',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: true,
              roundsRunning: ROUNDS_AT_THE_CEILING,
            },);
            /**
             What the gate printed.
             */
            const asked = await runTheGate({ folder, },);
            expect(asked.stdout.split('\n',)[0],).toBe('no',);
            expect(asked.stdout,).toContain(`${String(ROUNDS_AT_THE_CEILING,)} round(s) are running and the ceiling is ${String(ROUNDS_AT_THE_CEILING,)}`,);
          },
        },),
        it({
          name: 'allows a held batch while nineteen rounds run',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: true,
              roundsRunning: ROUNDS_AT_THE_CEILING - 1,
            },);
            /**
             What the gate printed.
             */
            const asked = await runTheGate({ folder, },);
            expect(asked.stdout.split('\n',)[0],).toBe('yes',);
            expect(asked.stdout,).toContain(`${String(ROUNDS_AT_THE_CEILING - 1,)} round(s) are running and the ceiling is ${String(ROUNDS_AT_THE_CEILING,)}`,);
          },
        },),
        it({
          name: 'reads a service manager that did not answer as no answer this pass, never as no rounds run',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: true,
              listingProblem: NO_BUS_ANSWER,
            },);
            /**
             What the gate printed.
             */
            const asked = await runTheGate({ folder, },);
            expect(asked.stdout.split('\n',)[0],).toBe('no',);
            expect(asked.stdout,).toContain('the rounds running could not be read',);
            expect(asked.stdout,).toContain(NO_BUS_ANSWER,);
          },
        },),
        it({
          name: 'says yes and why when the pool cut nothing, no cut round waits and the resume loop answers',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [{ name: 'a-1', ageSeconds: 10, modelError: '', },],
              logLines: ['2026-12-01T21:04:00Z the pool cut 0 run(s) and keeps 0 of 2 round(s) after the loop',],
              loopActive: true,
            },);
            /**
             What the gate printed.
             */
            const asked = await runTheGate({ folder, },);
            expect(asked.status,).toBe(0,);
            expect(asked.stdout.split('\n',)[0],).toBe('yes',);
            expect(asked.stdout,).toContain('the pool cut 0 run(s) in the last 15 minutes;',);
            expect(asked.stdout,).toContain('the resume loop is active',);
          },
        },),
        it({
          name: 'says no and names a cut run inside the window, printing the same line a pass would hold the queue with',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [{ name: 'a-1', ageSeconds: 10, modelError: 'There is no eligible writer-pool member: qwen is held', },],
              logLines: [],
              loopActive: true,
            },);
            /**
             What the gate printed.
             */
            const asked = await runTheGate({ folder, },);
            expect(asked.stdout.split('\n',)[0],).toBe('no',);
            expect(asked.stdout,).toContain('the pool cut 1 run(s) in the last 15 minutes;',);
          },
        },),
        it({
          name: 'says no when a cut round waits, and no when the resume loop does not answer',
          fn: async () => {
            await using waiting = await makeFolder({
              summaries: [],
              logLines: [`${new Date(Date.now() - 60_000,).toISOString()} the pool cut 2 run(s) and keeps 1 of 2 round(s) after the loop`,],
              loopActive: true,
            },);
            expect((await runTheGate({ folder: waiting, },)).stdout.split('\n',)[0],).toBe('no',);
            await using silent = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: false,
            },);
            /**
             What the gate printed about a loop that does not answer.
             */
            const asked = await runTheGate({ folder: silent, },);
            expect(asked.stdout.split('\n',)[0],).toBe('no',);
            expect(asked.stdout,).toContain('the resume loop is not answering',);
          },
        },),
        it({
          name: 'refuses a line that names no resume log or no resume unit',
          fn: async () => {
            await using folder = await makeFolder({
              summaries: [],
              logLines: [],
              loopActive: true,
            },);
            /* oxlint-disable eslint/no-await-in-loop -- one refused line after another, each its own process, which is what a
               test of two refusals is. See doc/lint/sequential-awaits.md. */
            for (const words of [
              ['--resume-unit=a.service',],
              ['--resume-log=a.log',],
            ]) {
              try {
                await execFileAsync(process.execPath, [
                  new URL('say-whether-a-held-batch-may-start-this-pass.ts', import.meta.url,).pathname,
                  ...words,
                ], {
                  cwd: folder.path,
                  env: { PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,), HOME: folder.path, },
                  encoding: 'utf8',
                  timeout: 60_000,
                },);
                throw new Error('a line that names one option of two was accepted',);
              }
              catch (caught) {
                /**
                 What the failure carries.
                 */
                const failure = caught as { readonly stderr?: unknown };
                expect(String(failure.stderr,),).toContain('is required',);
              }
            }
            /* oxlint-enable eslint/no-await-in-loop */
          },
        },),
      ],
    },),
  ],
},);
