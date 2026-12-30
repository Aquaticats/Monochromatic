/**
 One batch started in turn: the wait for room, the start of the batch's unit, and the line for each round that did not start.

 Every program the command runs is a stand-in the test writes on a `PATH` of its own: `ps`, `systemctl`, `mise` and `systemd-run`. The
 stand-in `systemd-run` plays what a start leaves behind, which is a run folder for a round that started and a start-failure log for
 one that failed, or both in the order a failed start after allocating its folder leaves. No test starts a batch, a unit or a run.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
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
  ROUND_NOT_STARTED,
  addsInFlightOf,
  batchStartedOf,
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
const ROUND_FATES = ['starts', 'fails', 'failsAfterAllocatingAFolder',] as const;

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
 A clock a case reads and moves by hand, and the waits asked of it.

 @param startsAt - the time the clock is set to first

 @returns the clock, its waits, and how a wait moves it

 @example
 ```ts
 const clock = clockAt(0,);
 ```
 */
function clockAt(startsAt: number,): {
  readonly now: () => number;
  readonly waits: readonly number[];
  readonly wait: (milliseconds: number) => Promise<void>;
} {
  /**
   What changes as the case runs: the time, and every wait asked of it.
   */
  const state: { at: number; waits: number[] } = {
    at: startsAt,
    waits: [],
  };
  return {
    now: function now() {
      return state.at;
    },
    waits: state.waits,
    wait: async function wait(milliseconds,) {
      state.waits.push(milliseconds,);
      state.at += milliseconds;
    },
  };
}

/**
 Makes one folder for a test, with a batch list of one round and the programs that play each fate.

 @param request - the batch's name, the rounds it names and what each round does, whether the stand-in `systemd-run` starts the unit
 at all, what the stand-in `systemctl` says the batch's unit is doing, whether the rounds' own units are up, and whether the
 stand-in `ps` reports a worktree add in flight

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ batch: 'a-batch', rounds: { 'a-round': 'starts' } },);
 ```
 */
async function makeFolder({
  batch,
  rounds,
  startsTheUnit = true,
  batchUnitState = 'inactive',
  roundsAreRunning = false,
  worktreeAddInFlight = false,
}: {
  readonly batch: string;
  readonly rounds: Readonly<Record<string, RoundFate>>;
  readonly startsTheUnit?: boolean;
  readonly batchUnitState?: string;
  readonly roundsAreRunning?: boolean;
  readonly worktreeAddInFlight?: boolean;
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
  await mkdir(join(path, '.chromapm',), { recursive: true, },);
  await writeFile(join(path, '.chromapm', 'environment.list',), '',);
  await writeFile(join(runs, `batch-of-2026-11-29-${batch}.json`,), JSON.stringify(Object.keys(rounds,)
    .map(function entryOf(name,) {
      return { name, branch: `feat/${name}`, };
    },)),);
  /**
   The commands the stand-in `systemd-run` runs once the batch's unit is asked for.
   */
  const leaves = Object.entries(rounds,)
    .map(function lineOf([name, fate,],) {
      if (fate === 'starts') {
        return `mkdir --parents '${join(runs, `${name}-1`,)}'`;
      }
      if (fate === 'fails') {
        return `printf 'the launcher could not start it\\n' > '${join(runs, `${name}-start-failure.log`,)}'`;
      }
      return [
        `mkdir --parents '${join(runs, `${name}-1`,)}'`,
        `printf 'the launcher could not start it\\n' > '${join(runs, `${name}-start-failure.log`,)}'`,
      ].join('\n',);
    },)
    .join('\n',);
  await writeProgram({
    folder: bins,
    name: 'systemd-run',
    body: startsTheUnit ? leaves : [
      // A stand-in's own words for a start the manager refused, which is what a unit that is already there or one the account may not
      // start answers: no claim about what systemd-run prints rests on this line.
      `printf '%s\\n' 'the stand-in systemd-run started no unit' >&2`,
      'exit 1',
    ].join('\n',),
  },);
  await writeProgram({
    folder: bins,
    name: 'ps',
    body: `printf '%s\\n' '${worktreeAddInFlight ? 'git     git worktree add /w feat/a' : 'node    node a-command-that-adds-nothing'}'`,
  },);
  await writeProgram({
    folder: bins,
    name: 'systemctl',
    body: [
      // The two questions the launcher asks: the state of one unit by name, and the listing of the runs going.
      `if [ "$2" = "is-active" ]; then`,
      `  case "$3" in`,
      `    launch-*) printf '%s\\n' '${batchUnitState}'; exit 0 ;;`,
      `    pi-*) ${roundsAreRunning ? `printf '%s\\n' 'active'; exit 0` : `printf '%s\\n' 'inactive'; exit 3`} ;;`,
      `  esac`,
      `  printf '%s\\n' 'inactive'; exit 3`,
      'fi',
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

 @param request - the folder it works in, the batch, how long it may wait for room before its start, the pause between looks, how
 long it may wait for the batch's rounds, and how long the test lets it run

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheLauncher({ folder, batch: 'a-batch' },);
 ```
 */
async function runTheLauncher({
  folder,
  batch,
  waitDeadlineSeconds,
  periodSeconds = 1,
  startDeadlineSeconds = 30,
  timeoutMilliseconds = 120_000,
}: {
  readonly folder: TestFolder;
  readonly batch: string;
  readonly waitDeadlineSeconds?: number;
  readonly periodSeconds?: number;
  readonly startDeadlineSeconds?: number;
  readonly timeoutMilliseconds?: number;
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
      `--period-seconds=${String(periodSeconds,)}`,
      `--start-deadline-seconds=${String(startDeadlineSeconds,)}`,
      ...((waitDeadlineSeconds === undefined) ? [] : [`--wait-deadline-seconds=${String(waitDeadlineSeconds,)}`,]),
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: timeoutMilliseconds,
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
          name: 'reads an active unit as started, a failure log written since the start as failed even after a new folder, a new folder without that log as started, and neither otherwise',
          fn: async () => {
            expect(standingOfRound({ name: 'a', unitActive: true, foldersBefore: 0, foldersNow: 0, failedAfterTheStartBegan: false, },),).toBe('started',);
            expect(standingOfRound({ name: 'a', unitActive: true, foldersBefore: 0, foldersNow: 0, failedAfterTheStartBegan: true, },),).toBe('started',);
            expect(standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 2, failedAfterTheStartBegan: false, },),).toBe('started',);
            expect(standingOfRound({ name: 'a', unitActive: false, foldersBefore: 1, foldersNow: 2, failedAfterTheStartBegan: true, },),).toBe('failed',);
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
            expect(startEndedLineOf({
              batch: 'a-batch',
              status: 0,
              unit: 'launch-batch-of-2026-11-29-a-batch.service',
              outputFile: '/runs/batch-of-2026-11-29-a-batch.out',
            },),).toBe('the start of a-batch ended with status 0',);
            expect(failedToStartLineOf({ name: 'a-round', },),).toBe('FAILED TO START: a-round (see a-round-start-failure.log)',);
            expect(batchStandingLineOf({ batch: 'a-batch', open: 1, rounds: 2, failed: 0, roundsGoing: 9, },),).toBe('a-batch: 1 of 2 rounds not yet started, 0 failed to start; 9 rounds running',);
          },
        },),
        it({
          name: 'read a unit that was already up as a batch that started, and a unit that is not up as a batch that started nothing',
          fn: async () => {
            expect(batchStartedOf({ unitState: 'active', },),).toBe(true,);
            expect(batchStartedOf({ unitState: 'activating', },),).toBe(true,);
            expect(startEndedLineOf({
              batch: 'a-batch',
              status: 1,
              unit: 'launch-batch-of-2026-11-29-a-batch.service',
              unitState: 'active',
              outputFile: '/runs/batch-of-2026-11-29-a-batch.out',
            },),).toBe('the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is active, so the batch is already running and this start started nothing',);
            for (const state of ['inactive', 'failed', 'deactivating', 'unknown',]) {
              expect(batchStartedOf({ unitState: state, },),).toBe(false,);
              expect(startEndedLineOf({
                batch: 'a-batch',
                status: 1,
                unit: 'launch-batch-of-2026-11-29-a-batch.service',
                unitState: state,
                outputFile: '/runs/batch-of-2026-11-29-a-batch.out',
              },),).toBe(`the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is ${state}, so the batch did not start, and the unit's own reason is in /runs/batch-of-2026-11-29-a-batch.out`,);
            }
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
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: ['a-round', 'b-round',],
              mostRoundsAtOnce: 64,
              waitDeadlineMilliseconds: 60_000,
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
              batchUnitState: async function batchUnitState() {
                throw new Error('the unit of a batch whose start answered 0 is not asked about',);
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
            expect(ending.started,).toBe(true,);
          },
        },),
        it({
          name: 'reads a batch whose unit was already up as started, and starts nothing again for it',
          fn: async () => {
            /**
             What the turn asked of the machine.
             */
            const asked = {
              starts: 0,
            };
            /**
             What a turn ends with when the unit-starting command refused a unit that was up already: the round runs in its own unit,
             so nothing is started a second time and the batch counts as started.
             */
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: ['a-round',],
              mostRoundsAtOnce: 64,
              waitDeadlineMilliseconds: 60_000,
              addsInFlight: async function addsInFlight() {
                return 0;
              },
              roundsGoing: async function roundsGoing() {
                return 4;
              },
              startUnit: async function startUnit() {
                asked.starts += 1;
                return 1;
              },
              batchUnitState: async function batchUnitState() {
                return 'active';
              },
              roundStanding: async function roundStanding(name,) {
                return {
                  name,
                  unitActive: true,
                  foldersBefore: 1,
                  foldersNow: 1,
                  failedAfterTheStartBegan: false,
                };
              },
              wait: async function wait() {
                throw new Error('a batch whose round is up is not waited for',);
              },
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 10_000,
              now: Date.now,
            },);
            expect(asked.starts,).toBe(1,);
            expect(ending.started,).toBe(true,);
            expect(ending.lines,).toEqual([
              'starting a-batch (1 rounds; 4 running)',
              'the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is active, so the batch is already running and this start started nothing',
              'a-batch: 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running',
            ],);
            expect(ending.failed,).toEqual([],);
          },
        },),
        it({
          name: 'starts a ready batch without waiting, and waits for room only up to the wait deadline',
          fn: async () => {
            /**
             The clock that moves by what the wait asks of it.
             */
            const readyClock = clockAt(0,);
            /**
             A ready batch that fits exactly on an idle machine.
             */
            const readyRounds = ['a-round',] as const;
            const ready = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: readyRounds,
              mostRoundsAtOnce: readyRounds.length,
              waitDeadlineMilliseconds: 1_000,
              addsInFlight: async function addsInFlight() {
                return 0;
              },
              roundsGoing: async function roundsGoing() {
                return 0;
              },
              startUnit: async function startUnit() {
                return 0;
              },
              batchUnitState: async function batchUnitState() {
                throw new Error('the unit of a batch whose start answered 0 is not asked about',);
              },
              roundStanding: async function roundStanding(name,) {
                return {
                  name,
                  unitActive: true,
                  foldersBefore: 0,
                  foldersNow: 0,
                  failedAfterTheStartBegan: false,
                };
              },
              wait: readyClock.wait,
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 10_000,
              now: readyClock.now,
            },);
            expect(ready.started,).toBe(true,);
            expect(readyClock.waits,).toEqual([],);
            /**
             The clock of a wait that finds room on its last look before the deadline.
             */
            const roomClock = clockAt(0,);
            /**
             How many worktree adds are in flight at each look.
             */
            const adds = [1, 1, 0,];
            /**
             What starting the batch's unit answered.
             */
            let starts = 0;
            /**
             What the turn that waited for room and then started did.
             */
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: ['a-round',],
              mostRoundsAtOnce: 64,
              waitDeadlineMilliseconds: 25_000,
              addsInFlight: async function addsInFlight() {
                return adds.shift() ?? 0;
              },
              roundsGoing: async function roundsGoing() {
                return 4;
              },
              startUnit: async function startUnit() {
                starts += 1;
                return 0;
              },
              batchUnitState: async function batchUnitState() {
                throw new Error('the unit of a batch whose start answered 0 is not asked about',);
              },
              roundStanding: async function roundStanding(name,) {
                return {
                  name,
                  unitActive: true,
                  foldersBefore: 0,
                  foldersNow: 0,
                  failedAfterTheStartBegan: false,
                };
              },
              wait: roomClock.wait,
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 10_000,
              now: roomClock.now,
            },);
            expect(starts,).toBe(1,);
            expect(roomClock.waits,).toEqual([10_000, 10_000,],);
            expect(ending.started,).toBe(true,);
          },
        },),
        it({
          name: 'refuses a batch larger than its cap without polling, sleeping or starting anything',
          fn: async () => {
            const rounds = ['a-round', 'another-round',] as const;
            const mostRoundsAtOnce = rounds.length - 1;
            async function unexpectedCall(): Promise<never> {
              throw new Error('waiting or launching cannot make this batch fit',);
            }
            const ending = await startOneBatchInTurn({
              batch: 'too-many',
              batchFile: '/runs/too-many.json',
              rounds,
              mostRoundsAtOnce,
              waitDeadlineMilliseconds: 1_000,
              addsInFlight: unexpectedCall,
              roundsGoing: unexpectedCall,
              startUnit: unexpectedCall,
              batchUnitState: unexpectedCall,
              roundStanding: unexpectedCall,
              wait: unexpectedCall,
              periodMilliseconds: 1_000,
              deadlineMilliseconds: 1_000,
              now: Date.now,
            },);
            expect(ending.started,).toBe(false,);
            expect(ending.open,).toBe(rounds.length,);
            expect(ending.failed,).toEqual([],);
            expect(ending.lines,).toEqual([
              'too-many was not started: its 2 rounds exceed --most-rounds-at-once=1. Split the batch or raise the cap to at least 2.',
            ],);
          },
        },),
        it({
          name: 'refuses a batch when a slow count first finds room at the deadline',
          fn: async () => {
            const clock = clockAt(0,);
            const waitDeadlineMilliseconds = 1_000;
            const rounds = ['a-round',] as const;
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/a-batch.json',
              rounds,
              mostRoundsAtOnce: rounds.length,
              waitDeadlineMilliseconds,
              addsInFlight: async () => 0,
              roundsGoing: async function slowCount() {
                await clock.wait(waitDeadlineMilliseconds,);
                return 0;
              },
              startUnit: async function lateStart() {
                throw new Error('the count arrived too late to launch the batch',);
              },
              batchUnitState: async function unexpectedState() {
                throw new Error('nothing started',);
              },
              roundStanding: async function unexpectedRound() {
                throw new Error('no round was started',);
              },
              wait: clock.wait,
              periodMilliseconds: waitDeadlineMilliseconds,
              deadlineMilliseconds: waitDeadlineMilliseconds,
              now: clock.now,
            },);
            expect(ending.started,).toBe(false,);
            expect(ending.open,).toBe(rounds.length,);
            expect(clock.waits,).toEqual([waitDeadlineMilliseconds,],);
          },
        },),
        it({
          name: 'refuses to start a batch whose wait for room expires, names what it waited for, and looks at no round',
          fn: async () => {
            /**
             The clock that moves by what the wait asks of it.
             */
            const clock = clockAt(0,);
            /**
             How many waits the wait asked for, which an old loop that never read the deadline would spend for ever.
             */
            let waits = 0;
            /**
             What starting the batch's unit answered.
             */
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: ['a-round', 'b-round',],
              mostRoundsAtOnce: 64,
              waitDeadlineMilliseconds: 15_000,
              addsInFlight: async function addsInFlight() {
                return 1;
              },
              roundsGoing: async function roundsGoing() {
                return 4;
              },
              startUnit: async function startUnit() {
                throw new Error('a batch whose wait for room expired was started',);
              },
              batchUnitState: async function batchUnitState() {
                throw new Error('a batch whose wait for room expired was asked about its unit',);
              },
              roundStanding: async function roundStanding(name,) {
                throw new Error(`a batch whose wait for room expired was looked at for its round ${name}`,);
              },
              wait: async function wait(milliseconds,) {
                waits += 1;
                if (waits > 2) {
                  throw new Error('the wait for room did not end at --wait-deadline-seconds',);
                }
                await clock.wait(milliseconds,);
              },
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 10_000,
              now: clock.now,
            },);
            expect(clock.waits,).toEqual([10_000, 5_000,],);
            expect(ending.lines,).toEqual([
              'a-batch was not started: --wait-deadline-seconds=15 expired while waiting for room (worktree adds in flight: 1, rounds running: 4, room for 62); its 2 rounds did not start',
            ],);
            expect(ending.started,).toBe(false,);
            expect(ending.open,).toBe(2,);
            expect(ending.failed,).toEqual([],);
          },
        },),
        it({
          name: 'reads a batch whose unit the manager could not bring up as not started, names the unit and its output, and waits for nothing',
          fn: async () => {
            /**
             What a turn ends with when the manager could not bring the batch's unit up: nothing of the batch runs, so no round is
             looked at, and the ending line carries the unit's state and the file the unit writes its own reason in.
             */
            const ending = await startOneBatchInTurn({
              batch: 'a-batch',
              batchFile: '/runs/batch-of-2026-11-29-a-batch.json',
              rounds: ['a-round', 'b-round',],
              mostRoundsAtOnce: 64,
              waitDeadlineMilliseconds: 60_000,
              addsInFlight: async function addsInFlight() {
                return 0;
              },
              roundsGoing: async function roundsGoing() {
                return 4;
              },
              startUnit: async function startUnit() {
                return 1;
              },
              batchUnitState: async function batchUnitState() {
                return 'failed';
              },
              roundStanding: async function roundStanding(name,) {
                throw new Error(`a batch whose unit is not up has no round to look at, and ${name} was looked at`,);
              },
              wait: async function wait() {
                throw new Error('a batch whose unit is not up is not waited for',);
              },
              periodMilliseconds: 10_000,
              deadlineMilliseconds: 10_000,
              now: Date.now,
            },);
            expect(ending.started,).toBe(false,);
            expect(ending.lines,).toEqual([
              'starting a-batch (2 rounds; 4 running)',
              "the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is failed, so the batch did not start, and the unit's own reason is in /runs/batch-of-2026-11-29-a-batch.out",
            ],);
            expect(ending.open,).toBe(2,);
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
          name: 'reports every failed start, including one that allocated its run folder before it failed',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'four-failed-starts',
              rounds: {
                'a-round': 'fails',
                'b-round': 'fails',
                'c-round': 'fails',
                'd-round': 'failsAfterAllocatingAFolder',
              },
            },);
            /**
             What the launcher printed for four starts that failed, one of them after its run folder stood.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'four-failed-starts',
            },);
            expect(ran.status,).toBe(0,);
            for (const name of ['a-round', 'b-round', 'c-round', 'd-round',]) {
              expect(ran.stdout,).toContain(`FAILED TO START: ${name} (see ${name}-start-failure.log)`,);
            }
            expect(ran.stdout,).toContain('four-failed-starts: 0 of 4 rounds not yet started, 4 failed to start; 1 rounds running',);
            expect(await readdir(folder.runs,),).toContain('d-round-1',);
          },
        },),
        it({
          name: 'keeps an active run and a working start apart from failure logs written before this start began',
          fn: async () => {
            await using activeFolder = await makeFolder({
              batch: 'active-with-stale-failure',
              rounds: { 'a-round': 'starts', },
              startsTheUnit: false,
              batchUnitState: 'active',
              roundsAreRunning: true,
            },);
            /**
             The failure log the active round left before this start.
             */
            const activeFailure = join(activeFolder.runs, 'a-round-start-failure.log',);
            await writeFile(activeFailure, 'an earlier start failed\n',);
            await utimes(activeFailure, new Date(1_000_000,), new Date(1_000_000,),);
            /**
             What the launcher printed for a round whose unit is active despite an older failure log.
             */
            const active = await runTheLauncher({
              folder: activeFolder,
              batch: 'active-with-stale-failure',
            },);
            expect(active.status,).toBe(0,);
            expect(active.stdout,).not.toContain('FAILED TO START: a-round',);
            expect(active.stdout,).toContain('active-with-stale-failure: 0 of 1 rounds not yet started, 0 failed to start; 1 rounds running',);
            await using folder = await makeFolder({
              batch: 'working-start-with-stale-failure',
              rounds: {
                'a-round': 'starts',
                'b-round': 'fails',
              },
            },);
            /**
             The failure log standing before the working round gained its run folder.
             */
            const staleFailure = join(folder.runs, 'a-round-start-failure.log',);
            await writeFile(staleFailure, 'an earlier start failed\n',);
            await utimes(staleFailure, new Date(1_000_000,), new Date(1_000_000,),);
            /**
             What the launcher printed for a working start beside a failed start.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'working-start-with-stale-failure',
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).not.toContain('FAILED TO START: a-round',);
            expect(ran.stdout).toContain('FAILED TO START: b-round (see b-round-start-failure.log)',);
            expect(ran.stdout).toContain('working-start-with-stale-failure: 0 of 2 rounds not yet started, 1 failed to start; 1 rounds running',);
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
        it({
          name: 'ends 0 for a batch whose unit was up already, says this start started nothing, and starts no round again',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'a-batch',
              rounds: { 'a-round': 'starts', },
              startsTheUnit: false,
              batchUnitState: 'active',
              roundsAreRunning: true,
            },);
            /**
             What the launcher printed for a batch whose unit the manager refused to start again.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'a-batch',
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toContain('the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is active, so the batch is already running and this start started nothing',);
            // The round whose unit is up was read as started, so no look waited for it, and nothing of the batch was started again:
            // the stand-in systemd-run left no run folder for the round it was asked about.
            expect(ran.stdout,).toContain('a-batch: 0 of 1 rounds not yet started, 0 failed to start; 1 rounds running',);
            expect(await readdir(folder.runs,),).not.toContain('a-round-1',);
          },
        },),
        it({
          name: 'refuses a batch whose wait for room exceeds --wait-deadline-seconds, prints why, exits 1, and starts nothing',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'a-batch',
              rounds: { 'a-round': 'starts', },
              worktreeAddInFlight: true,
            },);
            /**
             What the launcher printed for a batch whose wait for room expired before any round was looked at.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'a-batch',
              waitDeadlineSeconds: 0.05,
              periodSeconds: 0.01,
              timeoutMilliseconds: 30_000,
            },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toContain('a-batch was not started: --wait-deadline-seconds=0.05 expired while waiting for room (worktree adds in flight: 1, rounds running: 1, room for 63); its 1 rounds did not start',);
            expect(ran.stdout,).not.toContain('starting a-batch',);
            expect(ran.stdout,).not.toContain('the start of a-batch',);
            expect(ran.stdout,).not.toContain('rounds not yet started',);
            expect(await readdir(folder.runs,),).not.toContain('a-round-1',);
          },
        },),
        it({
          name: 'ends 1 for a batch whose unit the manager could not bring up, and names the unit and the file it writes its reason in',
          fn: async () => {
            await using folder = await makeFolder({
              batch: 'a-batch',
              rounds: { 'a-round': 'starts', },
              startsTheUnit: false,
              batchUnitState: 'failed',
            },);
            /**
             What the launcher printed for a batch that started nothing.
             */
            const ran = await runTheLauncher({
              folder,
              batch: 'a-batch',
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stdout,).toContain(`the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is failed, so the batch did not start, and the unit's own reason is in ${join(folder.runs, 'batch-of-2026-11-29-a-batch.out',)}`,);
            // Nothing waited for a round of a batch that is not up, and nothing started one.
            expect(ran.stdout,).not.toContain('rounds not yet started',);
            expect(await readdir(folder.runs,),).not.toContain('a-round-1',);
          },
        },),
      ],
    },),
  ],
},);
