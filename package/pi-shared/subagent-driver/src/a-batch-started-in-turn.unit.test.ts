/**
 One batch started in turn: the wait for room, the start of the batch's unit, and the line for each round that did not start.

 Every program the command runs is a stand-in the test writes on a `PATH` of its own: `ps`, `systemctl`, `mise` and `systemd-run`. The
 stand-in `systemd-run` plays what a start leaves behind, which is a run folder for a round that started and a start-failure log for
 one that failed. No test starts a batch, a unit or a run.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  rm,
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
  ROUND_NOT_STARTED,
  addsInFlightOf,
  batchStandingLineOf,
  failedToStartLineOf,
  mayStartNow,
  roomForBatch,
  roundsGoingOf,
  standingOfRound,
  startEndedLineOf,
  startOneBatchInTurn,
  startingLineOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 What the stand-in `systemd-run` leaves behind for one round.
 */
const ROUND_FATES = ['starts', 'fails',] as const;

/**
 One round's fate in a test.
 */
type RoundFate = (typeof ROUND_FATES)[number];

/**
 A folder the test throws away, holding a runs folder, a checkout marker, a home of its own and the stand-in programs.
 */
type TestFolder = {
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes one stand-in shell program.

 @param request - where it goes, its name and its body

 @example
 ```ts
 await writeProgram({ folder: '/t/bin', name: 'ps', body: 'exit 0' },);
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
}): Promise<void> {
  /**
   The program's file.
   */
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 Makes one folder for a test, with a batch list of one round and the programs that play each fate.

 @param request - the batch's name, the rounds it names and what each round does

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ batch: 'a-batch', rounds: { 'a-round': 'starts' } },);
 ```
 */
async function makeFolder({
  batch,
  rounds,
}: {
  readonly batch: string;
  readonly rounds: Readonly<Record<string, RoundFate>>;
},): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-batch-in-turn-',),);
  /**
   The runs folder, its batch lists and its run folders live in.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await mkdir(runs, { recursive: true, },);
  await mkdir(bins, { recursive: true, },);
  await mkdir(join(path, '.git',), { recursive: true, },);
  await writeFile(join(runs, `batch-of-2026-11-29-${batch}.json`,), JSON.stringify(Object.keys(rounds,)
    .map(function entryOf(name,) {
      return { name, branch: `feat/${name}`, };
    },)),);
  /**
   The commands the stand-in `systemd-run` runs once the batch's unit is asked for.
   */
  const leaves = Object.entries(rounds,)
    .map(function lineOf([name, fate,],) {
      return (fate === 'starts')
        ? `mkdir --parents '${join(runs, `${name}-1`,)}'`
        : `printf 'the launcher could not start it\\n' > '${join(runs, `${name}-start-failure.log`,)}'`;
    },)
    .join('\n',);
  await writeProgram({
    folder: bins,
    name: 'systemd-run',
    body: leaves,
  },);
  await writeProgram({
    folder: bins,
    name: 'mise',
    body: `printf '%s\\n' '/bin:/usr/bin'`,
  },);
  await writeProgram({
    folder: bins,
    name: 'ps',
    body: `printf '%s\\n' 'node    node a-command-that-adds-nothing'`,
  },);
  await writeProgram({
    folder: bins,
    name: 'systemctl',
    body: [
      `if [ "$3" = "is-active" ] || [ "$4" = "is-active" ]; then printf '%s\\n' 'inactive'; exit 3; fi`,
      `printf '%s\\n' 'pi-a-run-that-was-running.service loaded active running a run'`,
    ].join('\n',),
  },);
  return {
    path,
    runs,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the launcher as a program.

 @param request - the folder it works in, the batch, and how long it may wait for the batch's rounds

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheLauncher({ folder, batch: 'a-batch' },);
 ```
 */
async function runTheLauncher({
  folder,
  batch,
}: {
  readonly folder: TestFolder;
  readonly batch: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the launcher printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('start-batches-in-turn-and-say-which-rounds-did-not-start.ts', import.meta.url,).pathname,
      `--batch=${batch}`,
      `--runs-folder=${folder.runs}`,
      '--most-rounds-at-once=64',
      '--period-seconds=1',
      '--start-deadline-seconds=2',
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

await describe({
  name: '',
  children: [
    describe({
      name: roomForBatch.name,
      children: [
        it({
          name: 'leaves the rounds going the room the whole batch needs',
          fn: async () => {
            expect(roomForBatch({ mostRoundsAtOnce: 64, rounds: 3, },),).toBe(61,);
          },
        },),
      ],
    },),
    describe({
      name: addsInFlightOf.name,
      children: [
        it({
          name: 'counts a worktree add of Git and of this repository\'s wrapper, and no other command',
          fn: async () => {
            expect(addsInFlightOf({ listing: [
              'git     git worktree add /w feat/a',
              'monochromatic-git-policy-cli monochromatic-git-policy-cli worktree add /w feat/b',
              'node    node start-pi-run-in-a-worktree',
              'git     git status',
              'giti    giti worktree add /w feat/c',
            ].join('\n',), },),).toBe(2,);
          },
        },),
      ],
    },),
    describe({
      name: roundsGoingOf.name,
      children: [
        it({
          name: 'counts the units whose names begin with pi-, and no launch- unit',
          fn: async () => {
            expect(roundsGoingOf({ listing: [
              'pi-a.service loaded active running a',
              'pi-b.service loaded active running b',
              'launch-a-batch.service loaded active running c',
            ].join('\n',), },),).toBe(2,);
          },
        },),
      ],
    },),
    describe({
      name: mayStartNow.name,
      children: [
        it({
          name: 'allows a start only when nothing is making a worktree and the machine has room',
          fn: async () => {
            expect(mayStartNow({ adds: 0, roundsGoing: 4, room: 60, },),).toBe(true,);
            expect(mayStartNow({ adds: 1, roundsGoing: 4, room: 60, },),).toBe(false,);
            expect(mayStartNow({ adds: 0, roundsGoing: 61, room: 60, },),).toBe(false,);
            expect(mayStartNow({ adds: 0, roundsGoing: 60, room: 60, },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: standingOfRound.name,
      children: [
        it({
          name: 'reads a round as started by its unit or by one more run folder, as failed by its own log, and as neither otherwise',
          fn: async () => {
            expect(standingOfRound({ name: 'a', unitActive: true, foldersBefore: 0, foldersNow: 0, failedAfterTheStartBegan: false, },),).toBe('started',);
            expect(standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 2, failedAfterTheStartBegan: false, },),).toBe('started',);
            expect(standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 1, failedAfterTheStartBegan: true, },),).toBe('failed',);
            expect(standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 1, failedAfterTheStartBegan: false, },),).toBe(ROUND_NOT_STARTED,);
          },
        },),
      ],
    },),
    describe({
      name: 'the lines a turn prints',
      children: [
        it({
          name: 'say what is starting, what the start ended with, which round failed, and how many have not started',
          fn: async () => {
            expect(startingLineOf({ batch: 'a-batch', rounds: 1, roundsGoing: 7, },),).toBe('starting a-batch (1 rounds; 7 running)',);
            expect(startEndedLineOf({ batch: 'a-batch', status: 0, },),).toBe('the start of a-batch ended with status 0',);
            expect(failedToStartLineOf({ name: 'a-round', },),).toBe('FAILED TO START: a-round (see a-round-start-failure.log)',);
            expect(batchStandingLineOf({ batch: 'a-batch', open: 1, rounds: 2, failed: 0, roundsGoing: 9, },),).toBe('a-batch: 1 of 2 rounds not yet started, 0 failed to start; 9 rounds running',);
          },
        },),
      ],
    },),
    describe({
      name: startOneBatchInTurn.name,
      children: [
        it({
          name: 'waits for room, starts the batch once, and says which of its rounds started and which did not',
          fn: async () => {
            /**
             What the turn was asked to read, each answered by the test.
             */
            const asked = {
              adds: [1, 0,],
              starts: 0,
              roundings: 0,
            };
            /**
             What starting the batch's unit answered.
             */
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              rounds: ['a-round', 'b-round',],
              mostRoundsAtOnce: 64,
              addsInFlight: async function addsInFlight() {
                return asked.adds.shift() ?? 0;
              },
              roundsGoing: async function roundsGoing() {
                return 4;
              },
              startUnit: async function startUnit() {
                asked.starts += 1;
                return 0;
              },
              roundStanding: async function roundStanding(name,) {
                asked.roundings += 1;
                return {
                  name,
                  unitActive: false,
                  foldersBefore: 0,
                  foldersNow: name === 'a-round' ? 1 : 0,
                  failedAfterTheStartBegan: false,
                };
              },
              wait: async function wait() {
                // The test's own wait costs nothing: the deadline is what ends the wait, and the seam counts the looks.
                asked.roundings += 0;
              },
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 0,
              now: Date.now,
            },);
            expect(asked.starts,).toBe(1,);
            expect(ending.lines,).toEqual([
              'starting a-batch (2 rounds; 4 running)',
              'the start of a-batch ended with status 0',
              'a-batch: 1 of 2 rounds not yet started, 0 failed to start; 4 rounds running',
            ],);
            expect(ending.open,).toBe(1,);
            expect(ending.failed,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'start-batches-in-turn-and-say-which-rounds-did-not-start',
      children: [
        it({
          name: 'starts the batch through a unit of its own and says which of its rounds did not start',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'a-batch',
              rounds: {
                'a-round': 'starts',
                'b-round': 'fails',
              },
            },);
            /**
             What the launcher printed.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'a-batch',
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toContain('starting a-batch (2 rounds; 1 running)',);
            expect(ran.stdout,).toContain('the start of a-batch ended with status 0',);
            expect(ran.stdout,).toContain('FAILED TO START: b-round (see b-round-start-failure.log)',);
            expect(ran.stdout,).toContain('a-batch: 0 of 2 rounds not yet started, 1 failed to start; 1 rounds running',);
            // The stand-in systemd-run is what left the two rounds where they are, so the run folder and the log are the test's
            // own reading of what a start leaves.
            expect(await readdir(folder.runs,),).toContain('a-round-1',);
          },
        },),
        it({
          name: 'refuses a line that names no batch, and refuses one whose list is not there',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'a-batch',
              rounds: { 'a-round': 'starts', },
            },);
            try {
              await execFileAsync(process.execPath, [
                new URL('start-batches-in-turn-and-say-which-rounds-did-not-start.ts', import.meta.url,).pathname,
                `--runs-folder=${folder.runs}`,
              ], {
                cwd: folder.path,
                env: { PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,), HOME: folder.path, },
                encoding: 'utf8',
                timeout: 60_000,
              },);
              throw new Error('a line that names no batch was accepted',);
            }
            catch (caught) {
              /**
               What the failure carries.
               */
              const failure = caught as { readonly stderr?: unknown };
              expect(String(failure.stderr,),).toContain('--batch names no batch, so nothing was started.',);
            }
            /**
             What the launcher answered for a list that is not there.
             */
            const missing = await runTheLauncher({
              folder,
              batch: 'a-batch-nobody-wrote',
            },);
            expect(missing.status,).not.toBe(0,);
            expect(missing.stderr,).toContain('cannot be read (',);
            expect(missing.stderr,).toContain('so nothing could be started from it.',);
          },
        },),
      ],
    },),
  ],
},);
