/**
 The command that starts each waiting brief as soon as it is queued: the files it keeps, the lines it prints, many briefs queued
 with no agent count, a slow start beside a fast one, a failed start and a short file cache. Each test writes its own folder, a
 home of its own and stand-ins for systemd and the launcher, and touches no unit, no queue and no agent of this account.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  endProcessGroupAndWait,
} from './a-process-group-of-a-stopped-program-fixture.ts';
import {
  basenameOfFolder,
  cacheTargetGibOf,
  clockTextOf,
  emptyQueueLineOf,
  memoryShortLineOf,
  queueLinesOf,
  queueTextWithoutLine,
  roundsNamedInUnitListingOf,
  startedWaitingBriefLineOf,
  startsGoingLineOf,
  startingWaitingBriefLineOf,
  waitingBriefNotStartedLineOf,
} from '../dist/final/node/index.mjs';

/**
 The command's source file, which the tests start as the task does.
 */
const COMMAND_SOURCE = new URL('start-each-waiting-brief-the-moment-a-place-frees.ts', import.meta.url,).pathname;

/**
 How many bytes one gibibyte holds, as the fixture's ZFS target writes it.
 */
const BYTES_PER_GIB = 1_073_741_824;

/**
 The cache target the fixture writes, in GiB: enough room for the starts of these tests.
 */
const ROOM_GIB = 20;

/**
 How many briefs one test queues, more than one start and more than the starts that may go at once.
 */
const MANY_BRIEFS = 6;

/**
 How many active agent units the stand-in `systemctl` would list, far more than the old level of twenty-four.
 */
const MANY_AGENTS_RUNNING = 30;

/**
 A folder a test throws away, holding the state files, a home of its own, the stand-in `systemctl` and the start event log.
 */
type TestFolder = {
  readonly path: string;
  readonly state: string;
  readonly bins: string;
  readonly home: string;
  readonly arcstats: string;
  readonly startLog: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes one stand-in program the test's own account can run.

 @param file - the program's path

 @param body - its bash body

 @returns nothing

 @example
 ```ts
 await writeProgram({ file: '/t/bin/systemctl', body: 'exit 0' },);
 ```
 */
async function writeProgram({
  file,
  body,
}: {
  readonly file: string;
  readonly body: string;
}): Promise<void> {
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 Makes one folder for a test of the filler.

 @param request - the queue's folders, the agents systemd would list, the launcher's body and the cache target's GiB

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ queue: ['/w/a'], agentLines: [], launcherBody: 'console.log(1)', },);
 ```
 */
async function makeFolder({
  queue,
  agentLines,
  launcherBody,
  roomGib = ROOM_GIB,
}: {
  readonly queue: readonly string[];
  readonly agentLines: readonly string[];
  readonly launcherBody: string;
  readonly roomGib?: number;
},): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-fill-each-place-',),);
  /**
   The state folder.
   */
  const state = join(path, 'state',);
  /**
   The stand-in programs.
   */
  const bins = join(path, 'bin',);
  /**
   The home of the test's own.
   */
  const home = join(path, 'home',);
  await Promise.all([state, bins, home,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await writeFile(join(state, 'queue.txt',), queue.map(function line(folder,) {
    return `${folder}\n`;
  },)
    .join(''),);
  await writeFile(join(state, 'started.txt',), '',);
  /**
   The ZFS target file.
   */
  const arcstats = join(path, 'arcstats',);
  await writeFile(arcstats, `name type data\nc 1 ${String(roomGib * BYTES_PER_GIB,)}\n`,);
  /**
   The event log the slow and fast launchers append to.
   */
  const startLog = join(path, 'start-events.log',);
  await writeFile(startLog, '',);
  /**
   The stand-in `systemctl`, which prints the lines the test says are running.
   */
  const agentListing = agentLines.length === 0
    ? 'exit 0'
    : `printf '%s\\n' ${JSON.stringify(agentLines.join('\n',),)}`;
  await writeProgram({
    file: join(bins, 'systemctl',),
    body: agentListing,
  },);
  /**
   The stand-in launcher.
   */
  const launcher = join(path, 'launcher.ts',);
  await writeFile(launcher, `${launcherBody}\n`,);
  return {
    path,
    state,
    bins,
    home,
    arcstats,
    startLog,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Reads the launcher's event log as events, one line each: `start <name> <milliseconds>` or `end <name> <milliseconds>`.

 @param folder - the test folder

 @returns the events in the order they were written

 @example
 ```ts
 const events = await eventsOf({ folder },);
 ```
 */
async function eventsOf({ folder, }: { readonly folder: TestFolder },): Promise<readonly {
  readonly kind: string;
  readonly name: string;
  readonly at: number
}[]> {
  return (await readFile(folder.startLog, 'utf8',))
    .trim()
    .split('\n',)
    .filter(function saysSomething(line,) {
      return line !== '';
    },)
    .map(function eventOf(line,) {
      /**
       The three words of the event line.
       */
      const [kind = '', name = '', at = '0',] = line.split(' ',);
      return {
        kind,
        name,
        at: Number(at,),
      };
    },);
}

/**
 How long a run may take to reach the line it is watched for, which is a bound on a hung command and not the test's decision.
 */
const LINE_WATCH_BOUND_MILLISECONDS = 180_000;

/**
 How long one test may take, which covers its watched run and every launcher it starts, and only ends a hang.
 */
const TEST_TIMEOUT_MILLISECONDS = 180_000;

/**
 How long the command's own deadline is set when a test watches for its line: long enough that the line is the event that ends
 the test, never a wall-clock window.
 */
const WATCHED_RUN_DEADLINE_SECONDS = 60;

/**
 What one run of the filler printed and how it ended.
 */
type FillerRun = {
  readonly stdout: string;
  readonly stderr: string;
  readonly status: number;
  readonly signal: string;
  readonly endedByTheTest: boolean;
};

/**
 Runs the filler as the task does, against the test folder's stand-ins, and ends it on the line the test watches for or on
 the command's own exit.

 @param folder - the test folder

 @param untilLines - lines the command prints when the event under test happened; once all are there the run ends

 @param startedBy - what the environment says started the command, when a test plants a copy of itself

 @returns what the command printed, how it ended, and whether the watched line ended it

 @example
 ```ts
 const ran = await runFiller({ folder, untilLines: ['the queue is empty',] },);
 ```
 */
async function runFiller({
  folder,
  untilLines,
  startedBy,
}: {
  readonly folder: TestFolder;
  readonly untilLines?: readonly string[];
  readonly startedBy?: string;
},): Promise<FillerRun> {
  /**
   The filler's process.
   */
  const child = spawn(process.execPath, [
    COMMAND_SOURCE,
    `--folder=${folder.state}`,
    `--launcher=${join(folder.path, 'launcher.ts',)}`,
    `--deadline-seconds=${String(WATCHED_RUN_DEADLINE_SECONDS,)}`,
    '--period-seconds=0.01',
    `--arcstats-file=${folder.arcstats}`,
  ], {
    cwd: folder.path,
    env: {
      PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
      HOME: folder.home,
      DBUS_SESSION_BUS_ADDRESS: '',
      START_LOG: folder.startLog,
      ...((startedBy === undefined) ? {} : { MONOCHROMATIC_ROUND_TOOL_STARTED_BY: startedBy }),
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    detached: true,
  },);
  /**
   The process number of the filler's process group, which is its own.
   */
  const { pid, } = child;
  /**
   What the run has collected so far, and whether its ending is decided.
   */
  const collected = {
    stdout: '',
    stderr: '',
    decided: false,
    endedByTheTest: false,
  };
  /**
   What ended the run, once its stream or its ending settled it.
   */
  const outcome = await new Promise<{ readonly error?: Error; readonly result?: FillerRun }>(function run(resolve,) {
    /**
     The bound that keeps a command which never prints the watched line from holding the test forever.
     */
    const timer = setTimeout(function giveUp() {
      if (collected.decided) {
        return;
      }
      collected.decided = true;
      resolve({
        error: new Error(
          `the filler did not print ${JSON.stringify(untilLines)} within ${String(LINE_WATCH_BOUND_MILLISECONDS,)} ms; stdout ${JSON.stringify(collected.stdout,)}; stderr ${JSON.stringify(collected.stderr,)}`,
        ),
      },);
    }, LINE_WATCH_BOUND_MILLISECONDS,);
    child.stdout.on('data', function collect(chunk: Buffer,) {
      collected.stdout += chunk.toString();
      if ((!collected.decided) && (untilLines !== undefined) && untilLines.every(function isPrinted(line,) {
        return collected.stdout.includes(line,);
      },)) {
        collected.endedByTheTest = true;
        child.kill('SIGTERM',);
      }
    },);
    child.stderr.on('data', function collect(chunk: Buffer,) {
      collected.stderr += chunk.toString();
    },);
    child.on('error', function failed(error,) {
      if (collected.decided) {
        return;
      }
      collected.decided = true;
      clearTimeout(timer,);
      resolve({ error, },);
    },);
    child.on('close', function ended(code: unknown, signal: unknown,) {
      clearTimeout(timer,);
      if (collected.decided) {
        return;
      }
      collected.decided = true;
      resolve({
        result: {
          stdout: collected.stdout,
          stderr: collected.stderr,
          status: ((typeof code) === 'number') ? code : (-1),
          signal: ((typeof signal) === 'string') ? signal : '',
          endedByTheTest: collected.endedByTheTest,
        },
      },);
    },);
  },);
  if (pid !== undefined) {
    await endProcessGroupAndWait({ pid, },);
  }
  if (outcome.error !== undefined) {
    throw outcome.error;
  }
  if (outcome.result === undefined) {
    throw new Error('the filler ended without a result',);
  }
  return outcome.result;
}

/**
 The stand-in launcher that succeeds and says which folder it was given.
 */
const A_LAUNCHER_THAT_SUCCEEDS = [
  `const [folder] = process.argv.slice(2);`,
  `console.log('the stand-in launcher started ' + folder);`,
].join('\n',);

/**
 The stand-in launcher that fails.
 */
const A_LAUNCHER_THAT_FAILS = [
  `console.error('Error: the brief could not be started');`,
  `process.exitCode = 7;`,
].join('\n',);

/**
 The longest a slow stand-in launcher waits for its event, which only a command that starts nothing beside a slow start reaches: long
 enough for a start on a busy computer, and shorter than the test's own bound.
 */
const SLOW_LAUNCHER_BOUND_MILLISECONDS = 60_000;

/**
 The stand-in launcher that ends at once for every brief but one named `slow`, whose start goes on until an event of another start.
 So a slow start lasts as long as the other one needs, on an idle computer and on a busy one.

 @param until - the lines of a function's body that says whether the event has happened; `log` is the path of the log of starts

 @returns the launcher's program text

 @example
 ```ts
 const launcherBody = launcherSlowUntil([`return existsSync(log);`,],);
 ```
 */
function launcherSlowUntil(until: readonly string[],): string {
  return [
    `import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';`,
    `const [folder] = process.argv.slice(2);`,
    `const name = folder.split('/').pop();`,
    `const log = process.env.START_LOG;`,
    `writeFileSync(log + '.' + name + '.pid', String(process.pid));`,
    `appendFileSync(log, 'start ' + name + ' ' + Date.now() + '\\n');`,
    `function itHappened() {`,
    ...until,
    `}`,
    `if (name.includes('slow')) {`,
    `  const bound = Date.now() + ${String(SLOW_LAUNCHER_BOUND_MILLISECONDS,)};`,
    `  while ((!itHappened()) && (Date.now() < bound)) await new Promise((resolve) => setTimeout(resolve, 10));`,
    `}`,
    `appendFileSync(log, 'end ' + name + ' ' + Date.now() + '\\n');`,
    `console.log('the stand-in launcher ended for ' + name);`,
  ].join('\n',);
}

/**
 The launcher whose slow start goes on until the process that started `fast-brief` has been there and is gone.
 */
const A_LAUNCHER_SLOW_UNTIL_THE_FAST_ONE_IS_OVER = launcherSlowUntil([
  `  const pidFile = log + '.fast-brief.pid';`,
  `  if (!existsSync(pidFile)) return false;`,
  `  try { process.kill(Number(readFileSync(pidFile, 'utf8')), 0); return false; }`,
  `  catch { return true; }`,
],);

/**
 The launcher whose slow starts go on until a second one has begun.
 */
const A_LAUNCHER_SLOW_UNTIL_A_SECOND_START = launcherSlowUntil([
  `  return readFileSync(log, 'utf8').split('\\n').filter((line) => line.startsWith('start ')).length > 1;`,
],);

await describe({
  name: '',
  children: [
    //region The files and the printed words

    describe({
      name: 'the waiting brief queue files',
      children: [
        it({
          name: 'reads the queue lines trimmed and without the blank ones, and removes the started line whole',
          fn: async () => {
            /**
             The queue with blank lines and spaces around its entries.
             */
            const text = ' /w/a \n\n/w/b\n';
            expect(queueLinesOf({ text, },),).toEqual(['/w/a', '/w/b',],);
            expect(queueTextWithoutLine({ text, line: '/w/a', },),).toBe('/w/b\n',);
          },
        },),
        it({
          name: 'reads the brief name from a folder and the cache target from the kstat text',
          fn: async () => {
            expect(basenameOfFolder({ folder: '/w/a-brief/', },),).toBe('a-brief',);
            expect(basenameOfFolder({ folder: '/w/a-brief', },),).toBe('a-brief',);
            expect(basenameOfFolder({ folder: '/', },),).toBe('',);
            expect(cacheTargetGibOf({ text: `name type data\nc 1 ${String(ROOM_GIB * BYTES_PER_GIB,)}\n`, },),).toBe(ROOM_GIB,);
            let caught: unknown;
            try {
              cacheTargetGibOf({ text: 'name type data\n', },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect(String(caught,),).toContain('holds no line beginning with "c "',);
            let badTarget: unknown;
            try {
              cacheTargetGibOf({ text: 'c 1 not-a-number\n', },);
            }
            catch (error) {
              badTarget = error;
            }
            expect(badTarget,).toBeInstanceOf(Error,);
            expect(String(badTarget,),).toContain('is no number',);
          },
        },),
        it({
          name: 'reads the names of the pi- units active or activating and leaves the others out',
          fn: async () => {
            expect(roundsNamedInUnitListingOf({ listing: [
              'pi-a.service loaded active running a',
              'launch-a-batch.service loaded active running c',
              'pi-b.service loaded activating start b',
              'pi-c loaded active running c',
            ].join('\n',), },),).toEqual(['a', 'b', 'c',],);
          },
        },),
      ],
    },),

    describe({
      name: 'the printed words',
      children: [
        it({
          name: 'names the clock, the starting, started and not started lines, and the holding lines as the scratch script did',
          fn: async () => {
            /**
             The clock of a fixed moment.
             */
            const clock = clockTextOf({ date: new Date('2026-12-18T07:05:09',), },);
            expect(clock,).toBe('07:05:09',);
            expect(startingWaitingBriefLineOf({ name: 'a', room: 20, },),).toBe(
              'starting a | cache target 20 GiB',
            );
            expect(startedWaitingBriefLineOf({ name: 'a', seconds: 30, otherStartsGoing: 1, },),).toBe(
              'started a | after 30 s, 1 other starts going',
            );
            expect(waitingBriefNotStartedLineOf({ name: 'a', seconds: 30, otherStartsGoing: 0, reason: 'Error: x', },),).toBe(
              'NOT STARTED a | after 30 s, 0 other starts going Error: x',
            );
            expect(startsGoingLineOf({ atOnce: 4, waiting: 2, },),).toBe('4 starts going, 2 briefs wait',);
            expect(memoryShortLineOf({ waiting: 2, },),).toBe('memory is short: ZFS gives its file cache away, 2 briefs wait',);
            expect(emptyQueueLineOf(),).toBe('the queue is empty',);
          },
        },),
      ],
    },),

    //endregion The files and the printed words

    //region The command with a stand-in launcher

    describe({
      name: 'start-each-waiting-brief-the-moment-a-place-frees',
      children: [
        it({
          name: 'starts the next waiting brief in a free place, moves its line to started.txt and logs its launcher',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/free-brief',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_SUCCEEDS,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['the queue is empty',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('starting free-brief | cache target 20 GiB',);
            expect(ran.stdout,).toContain('started free-brief | after ',);
            expect(ran.stdout,).toContain('other starts going',);
            expect(ran.stdout,).toContain('the queue is empty',);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe('/w/free-brief\n',);
            expect(await readFile(join(folder.state, 'start-of-free-brief.log',), 'utf8',),).toContain(
              'the stand-in launcher started /w/free-brief',
            );
          },
        },),
        it({
          name: 'starts many waiting briefs while far more agents run and no level file is there',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            /**
             The queued briefs, more than one start and more than the old level of twenty-four agents.
             */
            const queue = Array.from({ length: MANY_BRIEFS, }, function brief(_, index,) {
              return `/w/many-slow-brief-${String(index + 1,)}`;
            },);
            await using folder = await makeFolder({
              queue,
              agentLines: Array.from({ length: MANY_AGENTS_RUNNING, }, function agent(_, index,) {
                return `pi-busy-${String(index + 1,)}.service loaded active running a brief`;
              },),
              launcherBody: A_LAUNCHER_SLOW_UNTIL_A_SECOND_START,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['the queue is empty',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            for (const folderLine of queue) {
              /**
               The brief's name, which the printed line carries.
               */
              const name = basenameOfFolder({ folder: folderLine, },);
              expect(ran.stdout,).toContain(`starting ${name} | cache target 20 GiB`,);
            }
            expect(ran.stdout,).not.toContain('agents at work or starting',);
            /**
             When each launcher began and ended.
             */
            const events = await eventsOf({ folder, },);
            /**
             Where the first end stands in the log, whose lines stand in the order they were written: two events of one millisecond carry the
             same time.
             */
            const firstEnd = events.findIndex(function isAnEnd(event,) {
              return event.kind === 'end';
            },);
            expect(firstEnd,).toBeGreaterThan((-1),);
            expect(events.slice(0, firstEnd,).filter(function isAStart(event,) {
              return event.kind === 'start';
            },).length,).toBeGreaterThan(1,);
            expect(events.filter(function isAStart(event,) {
              return event.kind === 'start';
            },),).toHaveLength(queue.length,);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe(
              queue.map(function line(folderLine,) {
                return `${folderLine}\n`;
              },)
                .join(''),
            );
          },
        },),
        it({
          name: 'starts a waiting brief when level.txt is missing',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/no-level-brief',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_SUCCEEDS,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['the queue is empty',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('starting no-level-brief | cache target 20 GiB',);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe('/w/no-level-brief\n',);
          },
        },),
        it({
          name: 'starts a waiting brief when level.txt holds zero',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/level-zero-brief',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_SUCCEEDS,
            },);
            await writeFile(join(folder.state, 'level.txt',), '0\n',);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['the queue is empty',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('starting level-zero-brief | cache target 20 GiB',);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe('/w/level-zero-brief\n',);
          },
        },),
        it({
          name: 'starts a fast brief beside a slow one while the slow start is still going',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/slow-brief', '/w/fast-brief',],
              agentLines: [],
              launcherBody: A_LAUNCHER_SLOW_UNTIL_THE_FAST_ONE_IS_OVER,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({
              folder,
              untilLines: ['started fast-brief | after ', 'started slow-brief | after ',],
            },);
            expect(ran.endedByTheTest,).toBe(true,);
            /**
             When each launcher began and ended.
             The order is asked of these events and not of the printed lines:
             the fast launcher notes its end before its process is gone,
             so the command can see the slow one's exit first.
             */
            const events = await eventsOf({ folder, },);
            /**
             The first moment a named event happened.
             */
            function atOf(kind: string, name: string,): number {
              return events.find(function isThatEvent(event,) {
                return (event.kind === kind) && (event.name === name);
              },)?.at ?? 0;
            }
            expect(atOf('start', 'slow-brief',),).toBeGreaterThan(0,);
            expect(atOf('start', 'fast-brief',),).toBeGreaterThan(0,);
            expect(atOf('end', 'fast-brief',),).toBeGreaterThan(0,);
            expect(atOf('end', 'slow-brief',),).toBeGreaterThan(0,);
            expect(atOf('start', 'fast-brief',),).toBeLessThan(atOf('end', 'slow-brief',),);
            expect(atOf('end', 'fast-brief',),).toBeLessThan(atOf('end', 'slow-brief',),);
            expect(ran.stdout,).toContain('starting slow-brief | cache target 20 GiB',);
            expect(ran.stdout,).toContain('starting fast-brief | cache target 20 GiB',);
            expect(ran.stdout.indexOf('started fast-brief | after ',),).toBeGreaterThan((-1),);
            expect(ran.stdout.indexOf('started slow-brief | after ',),).toBeGreaterThan((-1),);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe(
              '/w/slow-brief\n/w/fast-brief\n',
            );
          },
        },),
        it({
          name: 'names a start that failed with its reason and keeps its line in started.txt',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/failed-brief',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_FAILS,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['NOT STARTED failed-brief | after ',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('NOT STARTED failed-brief | after ',);
            expect(ran.stdout,).toContain('Error: the brief could not be started',);
            expect(ran.stdout.split('\n',)
              .filter(function namesAStartedFailedBrief(line,) {
                return line.includes('started failed-brief |') && (!line.includes('NOT STARTED',));
              },),).toHaveLength(0,);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe('/w/failed-brief\n',);
            expect(await readFile(join(folder.state, 'start-of-failed-brief.log',), 'utf8',),).toContain(
              'the brief could not be started',
            );
          },
        },),
        it({
          name: 'names a start that exited zero with the waiting-brief starter line for an agent that never started',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/marker-failed-brief',],
              agentLines: [],
              launcherBody: `console.log('marker-failed-brief add began 1.0 s, agent started   -1.0 s, ENDED WITHOUT AN AGENT');`,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['NOT STARTED marker-failed-brief | after ',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('NOT STARTED marker-failed-brief | after ',);
            expect(ran.stdout,).toContain('agent started   -1.0',);
            expect(await readFile(join(folder.state, 'started.txt',), 'utf8',),).toBe('/w/marker-failed-brief\n',);
          },
        },),
        it({
          name: 'holds the queue while ZFS wants more room for its file cache than the readings leave',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/brief-in-short-memory',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_SUCCEEDS,
              roomGib: 1,
            },);
            /**
             What the command printed.
             */
            const ran = await runFiller({ folder, untilLines: ['memory is short: ZFS gives its file cache away, 1 briefs wait',], },);
            expect(ran.endedByTheTest,).toBe(true,);
            expect(ran.stdout,).toContain('memory is short: ZFS gives its file cache away, 1 briefs wait',);
            expect(ran.stdout,).not.toContain('starting brief-in-short-memory',);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('/w/brief-in-short-memory\n',);
          },
        },),
        it({
          name: 'refuses to be started by a copy of itself, and starts nothing',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder({
              queue: ['/w/brief-behind-a-refusal',],
              agentLines: [],
              launcherBody: A_LAUNCHER_THAT_SUCCEEDS,
            },);
            /**
             What the command answered when the environment said a copy of it started it.
             */
            const ran = await runFiller({
              folder,
              startedBy: 'start-each-waiting-brief-the-moment-a-place-frees',
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('was started by a copy of itself, which the project forbids',);
            expect(await readFile(join(folder.state, 'queue.txt',), 'utf8',),).toBe('/w/brief-behind-a-refusal\n',);
          },
        },),
      ],
    },),

    //endregion The command with a stand-in launcher
  ],
},);
