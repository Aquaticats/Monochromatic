/**
 Naming a tool call a run holds open past the limit the finished runs give: one line per call in the run folder's own file, no
 line for a call inside the limit, one line per call however many looks follow, and nothing at all while the runs folder holds no
 finished call to learn a limit from.

 Every runs folder here is one this test writes and throws away, and the calls and the clock are handed in, so no test waits for
 one.

 The desktop is a stand-in everywhere in this file: a naming hands one notification to the sender it was given, and no case
 reaches a real desktop. This process's session bus address leads nowhere, so a case that forgot its stand-in could not reach
 one either.

 @module
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { NO_BUS, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type FinishedRunEvidence,
  LOOK_INTERVAL_MILLISECONDS,
  MILLISECONDS_PER_MINUTE,
  type NamedCallNotification,
  OVERDUE_CALL_FILE_NAME,
  type NotifyOfNamedCall,
  type OpenToolCall,
  evidenceFromRunsFolder,
  standInRunsFolder,
  startNamingOverdueCalls,
} from '../dist/final/node/index.mjs';

process.env.DBUS_SESSION_BUS_ADDRESS = NO_BUS;

/**
 The code the operating system gave a missing path.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 A call that ended after ten minutes, which is then the limit a call may stay open: one finished call is a sample too small for the
 percentile asked of it, so it answers its own longest value.
 */
const LONG_CALL = 10 * MILLISECONDS_PER_MINUTE;

/**
 The moment a look in these tests reads the time at.
 */
const NOW = 1_800_000_000_000;

/**
 A call the driver's own record would have started, as the feed records it.

 @param tool - the tool the call runs

 @param startedMilliseconds - when it started, as milliseconds since the run started

 @returns the call

 @example
 ```ts
 const call = callOf({ tool: 'bash', startedMilliseconds: 4_000, },);
 ```
 */
function callOf({
  tool,
  startedMilliseconds,
}: {
  readonly tool: string;
  readonly startedMilliseconds: number;
},): OpenToolCall {
  return {
    tool,
    startedMilliseconds,
    argumentsPreview: 'pants --no-pantsd export-codegen //package/x:test',
  };
}

/**
 One run under test: the runs folder with the finished run it learns the limit from, the run's own folder, the calls Pi holds
 open, and the clock the naming reads.

 @internal
 */
type RunUnderTest = {
  readonly runs: Awaited<ReturnType<typeof standInRunsFolder>>;
  readonly runFolder: string;

  /**
   The calls the run holds open, which a test changes as a run would.
   */
  readonly calls: OpenToolCall[];

  /**
   How long the run has lasted, which a test moves instead of waiting.
   */
  readonly time: { elapsedMilliseconds: number; now: number };

  /**
   How many times the finished runs were read.
   */
  readonly reads: { count: number };

  /**
   Every problem the naming reported.
   */
  readonly problems: string[];

  /**
   Every line the naming said, which is what the run's unit journal would hold.
   */
  readonly said: string[];

  /**
   Every notification the naming started, in the order it started them.
   */
  readonly notifications: NamedCallNotification[];

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Stands in for the desktop in a case whose subject is not the notification: it records what it was told, so a case can say that a
 naming told it nothing.

 @returns the notifications it was told, and the sender that records them

 @example
 ```ts
 const desktop = theDesktopStandIn();
 ```
 */
function theDesktopStandIn(): {
  readonly told: NamedCallNotification[];
  readonly notifyOfNamedCall: NotifyOfNamedCall;
} {
  /**
   Every notification this stand-in was told, in order.
   */
  const told: NamedCallNotification[] = [];
  return {
    told,
    notifyOfNamedCall: function notifyOfNamedCall(notification: NamedCallNotification,): void {
      told.push(notification,);
    },
  };
}

/**
 Writes the runs folder one test's run belongs to: a finished run whose one call took {@link LONG_CALL}, and the folder of the run
 under test inside it.

 @returns the run under test

 @example
 ```ts
 await using run = await runOf();
 ```
 */
async function runOf(): Promise<RunUnderTest> {
  /**
   The runs folder, holding the finished run.
   */
  const runs = await standInRunsFolder({
    runs: [
      {
        name: 'finished-1',
        summary: {
          endReason: 'idle',
          totalMilliseconds: 2 * LONG_CALL,
        },
        feedLines: [
          {
            t: 0,
            kind: 'tool_start',
            tool: 'bash',
          },
          {
            t: LONG_CALL,
            kind: 'tool_end',
            tool: 'bash',
          },
        ],
      },
    ],
  },);
  /**
   The folder the run under test writes into.
   */
  const runFolder = runs.entryPathOf('mine-1',);
  await mkdir(runFolder,);
  return {
    runs,
    runFolder,
    calls: [],
    time: { elapsedMilliseconds: 0, now: NOW, },
    reads: { count: 0, },
    problems: [],
    said: [],
    notifications: [],
    async [Symbol.asyncDispose](): Promise<void> {
      await runs[Symbol.asyncDispose]();
    },
  };
}

/**
 Reads the lines the run's own naming wrote.

 @param runFolder - the run's folder

 @returns the lines, or nothing when the file is not there

 @example
 ```ts
 const lines = await linesOf('/runs/a-1',);
 ```
 */
async function linesOf(runFolder: string,): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(
        runFolder,
        OVERDUE_CALL_FILE_NAME,
      ),
      { encoding: 'utf8', },
    )).split('\n',)
      .filter(function isALine(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 The naming of one run under test, with the limit read from the run's own runs folder.

 @param run - the run under test

 @param readEvidence - how the finished runs are read, which a test replaces to count the readings

 @returns what to look with

 @example
 ```ts
 const naming = namingOf(run,);
 ```
 */
function namingOf(
  run: RunUnderTest,
  readEvidence?: (request: { readonly runsFolder: string }) => Promise<FinishedRunEvidence>,
) {
  return startNamingOverdueCalls({
    runsFolder: run.runs.path,
    runFolder: run.runFolder,
    openCalls: function openCalls() {
      return run.calls;
    },
    elapsedMilliseconds: function elapsedMilliseconds() {
      return run.time.elapsedMilliseconds;
    },
    now: function now() {
      return run.time.now;
    },
    noteProblem: function noteProblem(problem,) {
      run.problems.push(problem,);
    },
    // The lines this test's run would say belong to the test's own record: the suite's output is for the suite.
    sayNamed: async function sayNamed(line,) {
      run.said.push(line,);
    },
    notifyOfNamedCall: function notifyOfNamedCall(notification,) {
      run.notifications.push(notification,);
    },
    ...(readEvidence === undefined ? {} : { readEvidence, }),
  },);
}

await describe({
  name: startNamingOverdueCalls.name,
  children: [
    it({
      name: 'names a call open past the limit the finished runs give, in the run folder\'s own file',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 2 * MILLISECONDS_PER_MINUTE,
        },),);
        // Fourteen minutes of a run with a call that started two minutes into it: the call has been open for twelve.
        run.time.elapsedMilliseconds = 14 * MILLISECONDS_PER_MINUTE;
        await namingOf(run,)
          .look();
        /**
         What the file holds.
         */
        const lines = await linesOf(run.runFolder,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('STUCK? bash open 12 min',);
        expect(lines[0],).toContain('99.9% of 1 finished calls ended within 10 min',);
        expect(lines[0],).toContain('started 2 min into the run',);
        // The same line, with the run's own name in front of it, is what the run's unit journal holds.
        expect(run.said,).toEqual([`${basename(run.runFolder,)}: ${lines[0]}`,],);
      },
    },),
    it({
      name: 'names no call that is still inside the limit',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: MILLISECONDS_PER_MINUTE,
        },),);
        // The call has been open one millisecond less than the limit.
        run.time.elapsedMilliseconds = (MILLISECONDS_PER_MINUTE + LONG_CALL) - 1;
        await namingOf(run,)
          .look();
        expect(await linesOf(run.runFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'names one call once, however many looks follow it',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         The naming, looked with three times.
         */
        const naming = namingOf(run,);
        await naming.look();
        run.time.elapsedMilliseconds = 12 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        await naming.look();
        expect(await linesOf(run.runFolder,),).toHaveLength(1,);
        // The journal is told once for the same reason: a call named once is a call said once.
        expect(run.said,).toHaveLength(1,);
      },
    },),
    it({
      name: 'names the next call on its own line once that one passes the limit',
      fn: async () => {
        await using run = await runOf();
        /**
         The first call, which passes the limit.
         */
        const first = callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },);
        run.calls.push(first,);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         The naming of this run.
         */
        const naming = namingOf(run,);
        await naming.look();
        // The first call ends and a second starts, which is the shape of a run working through long steps.
        run.calls.splice(
          0,
          1,
        );
        run.calls.push(callOf({
          tool: 'edit',
          startedMilliseconds: 11 * MILLISECONDS_PER_MINUTE,
        },),);
        run.time.elapsedMilliseconds = 23 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        /**
         What the file holds.
         */
        const lines = await linesOf(run.runFolder,);
        expect(lines,).toHaveLength(2,);
        expect(lines[1],).toContain('STUCK? edit open 12 min',);
      },
    },),
    it({
      name: 'writes nothing while the runs folder holds no finished call to give a limit',
      fn: async () => {
        await using runs = await standInRunsFolder({
          runs: [
            {
              name: 'finished-1',
              summary: {
                endReason: 'idle',
                totalMilliseconds: LONG_CALL,
              },
            },
          ],
        },);
        /**
         The folder of the run under test, which is a run still going.
         */
        const runFolder = runs.entryPathOf('mine-1',);
        await mkdir(runFolder,);
        /**
         The calls the run holds open, and the clock it reads.
         */
        const time = { elapsedMilliseconds: 100 * LONG_CALL, };
        /**
         The desktop this case records, which a naming of no call must never tell.
         */
        const desktop = theDesktopStandIn();
        /**
         The naming of that run.
         */
        const naming = startNamingOverdueCalls({
          runsFolder: runs.path,
          runFolder,
          openCalls: function openCalls() {
            return [callOf({
              tool: 'bash',
              startedMilliseconds: 0,
            },),];
          },
          elapsedMilliseconds: function elapsedMilliseconds() {
            return time.elapsedMilliseconds;
          },
          noteProblem: function noteProblem() {
            // A folder with no finished call is no problem to report.
          },
          notifyOfNamedCall: desktop.notifyOfNamedCall,
        },);
        await naming.look();
        expect(await linesOf(runFolder,),).toEqual([],);
        expect(desktop.told,).toEqual([],);
      },
    },),
    it({
      name: 'reads the finished runs once for a call inside the limit, however many looks follow',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = MILLISECONDS_PER_MINUTE;
        /**
         The desktop this case records, which a naming of no call must never tell.
         */
        const desktop = theDesktopStandIn();
        /**
         The naming of this run, counting its readings.
         */
        const naming = startNamingOverdueCalls({
          runsFolder: run.runs.path,
          runFolder: run.runFolder,
          openCalls: function openCalls() {
            return run.calls;
          },
          elapsedMilliseconds: function elapsedMilliseconds() {
            return run.time.elapsedMilliseconds;
          },
          now: function now() {
            return run.time.now;
          },
          noteProblem: function noteProblem(problem,) {
            run.problems.push(problem,);
          },
          readEvidence: async function readEvidence(request,) {
            run.reads.count += 1;
            return await evidenceFromRunsFolder(request,);
          },
          notifyOfNamedCall: desktop.notifyOfNamedCall,
        },);
        await naming.look();
        run.time.elapsedMilliseconds = 2 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        run.time.elapsedMilliseconds = 3 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        expect(run.reads.count,).toBe(1,);
        expect(await linesOf(run.runFolder,),).toEqual([],);
        expect(desktop.told,).toEqual([],);
      },
    },),
    it({
      name: 'names nothing, and says why once, when the finished runs cannot be read',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         The desktop this case records, which a naming of no call must never tell.
         */
        const desktop = theDesktopStandIn();
        /**
         The naming of this run, whose readings fail.
         */
        const naming = startNamingOverdueCalls({
          runsFolder: run.runs.path,
          runFolder: run.runFolder,
          openCalls: function openCalls() {
            return run.calls;
          },
          elapsedMilliseconds: function elapsedMilliseconds() {
            return run.time.elapsedMilliseconds;
          },
          now: function now() {
            return run.time.now;
          },
          noteProblem: function noteProblem(problem,) {
            run.problems.push(problem,);
          },
          readEvidence: async function readEvidence() {
            throw new Error('the folder stopped answering',);
          },
          notifyOfNamedCall: desktop.notifyOfNamedCall,
        },);
        await naming.look();
        // A second look inside the look interval is not tried again, so a folder that cannot be read is read once per interval.
        run.time.now += LOOK_INTERVAL_MILLISECONDS / 2;
        await naming.look();
        expect(run.problems,).toHaveLength(1,);
        expect(run.problems[0],).toContain('the folder stopped answering',);
        expect(await linesOf(run.runFolder,),).toEqual([],);
        expect(desktop.told,).toEqual([],);
      },
    },),
    it({
      name: 'tells the desktop once about a call it names, with the line the run folder holds',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 2 * MILLISECONDS_PER_MINUTE,
        },),);
        run.time.elapsedMilliseconds = 14 * MILLISECONDS_PER_MINUTE;
        await namingOf(run,)
          .look();
        /**
         The lines the run folder holds, which are the whole of what was named.
         */
        const lines = await linesOf(run.runFolder,);

        expect(run.notifications,).toHaveLength(1,);
        // A desktop showing several runs needs the run named, and the folder's line alone does not name it.
        expect(run.notifications[0]?.runName,).toBe('mine-1',);
        expect(run.notifications[0]?.line,).toBe(lines[0],);
      },
    },),
    it({
      name: 'tells the desktop nothing about a call inside the limit',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: MILLISECONDS_PER_MINUTE,
        },),);
        run.time.elapsedMilliseconds = (MILLISECONDS_PER_MINUTE + LONG_CALL) - 1;
        await namingOf(run,)
          .look();

        expect(await linesOf(run.runFolder,),).toEqual([],);
        expect(run.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'tells the desktop nothing twice about the same naming, however many looks follow',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         The naming, looked with three times.
         */
        const naming = namingOf(run,);
        await naming.look();
        run.time.elapsedMilliseconds = 12 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        await naming.look();

        expect(await linesOf(run.runFolder,),).toHaveLength(1,);
        expect(run.notifications,).toHaveLength(1,);
      },
    },),
    it({
      name: 'tells the desktop about each of two calls named in one look, one notification per call',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(
          callOf({
            tool: 'bash',
            startedMilliseconds: 0,
          },),
          callOf({
            tool: 'read',
            startedMilliseconds: MILLISECONDS_PER_MINUTE,
          },),
        );
        run.time.elapsedMilliseconds = 12 * MILLISECONDS_PER_MINUTE;
        await namingOf(run,)
          .look();
        /**
         The lines the run folder holds for the two calls.
         */
        const lines = await linesOf(run.runFolder,);

        expect(lines,).toHaveLength(2,);
        expect(run.notifications,).toHaveLength(2,);
        expect(run.notifications.map(function lineOf(notification,) {
          return notification.line;
        },),).toEqual(lines,);
      },
    },),
    it({
      name: 'keeps the line and says what it could not tell the desktop when the sender throws',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         Every line the naming left on the stream an operator reads.
         */
        const refusals: string[] = [];
        /**
         The naming of this run, whose sender refuses to carry a notification.
         */
        const naming = startNamingOverdueCalls({
          runsFolder: run.runs.path,
          runFolder: run.runFolder,
          openCalls: function openCalls() {
            return run.calls;
          },
          elapsedMilliseconds: function elapsedMilliseconds() {
            return run.time.elapsedMilliseconds;
          },
          now: function now() {
            return run.time.now;
          },
          noteProblem: function noteProblem(problem,) {
            run.problems.push(problem,);
          },
          notifyOfNamedCall: function notifyOfNamedCall() {
            throw new Error('the sender is gone',);
          },
          reportRefusal: function reportRefusal(line,) {
            refusals.push(line,);
          },
        },);
        // A throw out of here would end the watch that looks with this naming, which is what this case is about.
        await naming.look();

        expect(await linesOf(run.runFolder,),).toHaveLength(1,);
        // One line, on the stream an operator reads rather than in the run's feed, which says only what the folder did.
        expect(refusals,).toHaveLength(1,);
        expect(refusals[0],).toContain('the sender is gone',);
        expect(run.problems,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the line the run folder holds, and says why, when the journal will not take it',
      fn: async () => {
        await using run = await runOf();
        run.calls.push(callOf({
          tool: 'bash',
          startedMilliseconds: 0,
        },),);
        run.time.elapsedMilliseconds = 11 * MILLISECONDS_PER_MINUTE;
        /**
         A journal that refuses every line, which is the driver's own standard error gone wrong.
         */
        const refusal = 'the journal will not take a line';
        /**
         The naming of this run, whose own line writer fails.
         */
        const naming = startNamingOverdueCalls({
          runsFolder: run.runs.path,
          runFolder: run.runFolder,
          openCalls: function openCalls() {
            return run.calls;
          },
          elapsedMilliseconds: function elapsedMilliseconds() {
            return run.time.elapsedMilliseconds;
          },
          now: function now() {
            return run.time.now;
          },
          noteProblem: function noteProblem(problem,) {
            run.problems.push(problem,);
          },
          sayNamed: async function sayNamed() {
            throw new Error(refusal,);
          },
          notifyOfNamedCall: theDesktopStandIn().notifyOfNamedCall,
        },);
        // A journal that fails is no reason for the look to fail: a naming ends, signals and steers nothing.
        await naming.look();
        expect(run.problems,).toHaveLength(1,);
        expect(run.problems[0],).toContain(refusal,);
        // The folder keeps the finding, because the folder is where the call was named, and a call named once is not named again.
        expect(await linesOf(run.runFolder,),).toHaveLength(1,);
        run.time.elapsedMilliseconds = 12 * MILLISECONDS_PER_MINUTE;
        await naming.look();
        expect(run.problems,).toHaveLength(1,);
        expect(await linesOf(run.runFolder,),).toHaveLength(1,);
      },
    },),
  ],
},);
