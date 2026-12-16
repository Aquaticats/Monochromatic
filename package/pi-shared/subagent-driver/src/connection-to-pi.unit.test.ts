/**
 The channel to Pi against a stand-in `pi`: answers, silence, odd output, and every stage of ending. Each test uses its own
 disposable folder.

 @module
 */

import { constants, } from 'node:fs';
import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  open,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { kill, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type CommandAnswer,
  type ConnectionToPi,
  type PiRecord,
  startConnectionToPi,
} from '../dist/final/node/index.mjs';
import {
  COMPACTION_FAILURE_TEXT,
  COMPACTION_MILLISECONDS,
} from './stand-in-pi-compaction-plays-fixture.ts';
import { IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO, } from './stand-in-pi-ending-with-output-held-fixture.ts';
import { STANDARD_ERROR_TEXT, } from './stand-in-pi-records-fixture.ts';

const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 Milliseconds Pi gets at each stage of ending in the tests about escalating past a stage: the scenario there ignores its input
 closing or its first signal, so the stage bound is the thing being waited out, and it is short so the test is quick.
 */
const ESCALATION_GRACE_MILLISECONDS = 1_500;
/**
 Milliseconds the channel waits for Pi's output to end after its exit in the control about an exit whose output a tool holds:
 longer than a stage of the ending, so the channel's own close cannot arrive before the ending asks what the process left. The
 timer is unref'd, so a test that ends it early leaves nothing alive.
 */
const OUTPUT_FALLBACK_MILLISECONDS = 1_000;
/**
 Milliseconds a stage of the ending is given in that control: shorter than the output's fallback, so the ending is over while the
 channel has not yet closed its output.
 */
const SHORT_ENDING_STAGE_MILLISECONDS = 200;
/**
 Milliseconds to wait for an answer that must arrive. The stand-in starts, answers and leaves in a fraction of this even with a
 capped processor; the bound only matters when the connection, not the machine, is what failed, so it is generous.
 */
const ANSWER_MILLISECONDS = 60_000;
/** Milliseconds to wait for an answer that will never come, far below the bound the driver ships. */
const SHORT_ANSWER_MILLISECONDS = 50;
/**
 Milliseconds of silence a wait allows in the tests where Pi reports a compaction while the wait runs. It is far below the
 compaction the scenarios play, so a wait that counted the compaction as silence would end mid-way through it. These tests hand
 the connection a clock of their own, so how fast the host carries the stand-in's report no longer decides whether the bound is
 spent before the report is read.
 */
const COMPACTION_BOUND_MILLISECONDS = 300;
/**
 Milliseconds between looks at what a test waits for.
 */
const LOOK_MILLISECONDS = 20;
/**
 What a test hears once the connection has noticed Pi gone, which is the report it waits for instead of a wall-clock guess at how
 fast this machine runs a process.
 */
const EXIT_REPORTED = 'exit noted';
/**
 Milliseconds a test waits for something the connection reports before giving up on it. What it waits for is a report the
 connection makes as the event arrives, so only a starved host can spend this.
 */
const REPORT_DEADLINE_MILLISECONDS = 60_000;

type Heard = {
  readonly events: PiRecord[];
  readonly unreadable: string[];
  readonly problems: string[];
};

/**
 A clock a test owns, so a bound a wait counts is spent at a moment the test decides rather than at one the host's own scheduling
 decides for it.
 */
type TestClock = {
  /**
   What the connection reads wherever it would read the machine's clock.
   */
  readonly read: () => number;

  /**
   How much more time the connection is told has passed.
   */
  readonly advance: (milliseconds: number,) => void;
};

/**
 Makes a clock that stands still until a test moves it.

 @param at - the moment it starts at, which is the machine's own so a deadline a test is not about still lies ahead

 @returns the clock, and the two ways a test moves it
 */
function clockTheTestOwns(at: number = Date.now(),): TestClock {
  /**
   What the connection reads.
   */
  const state: { now: number } = { now: at, };
  return {
    read: () => state.now,
    advance: (milliseconds,) => {
      state.now += milliseconds;
    },
  };
}

type Opened = {
  readonly connection: ConnectionToPi;
  readonly heard: Heard;
  readonly log: string;
  readonly standardErrorFile: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a named pipe, which waits for a writer.

 @param path - where the pipe is made
 */
async function makePipe(path: string,): Promise<void> {
  await execFileAsync('mkfifo', [path,],);
}

/**
 Waits until what the connection reported contains a text.

 @param heard - what the connection reported

 @param text - text to wait for
 */
async function waitForProblem({
  heard,
  text,
}: {
  readonly heard: Heard;
  readonly text: string
},): Promise<void> {
  /**
   When to give up.
   */
  const deadline = Date.now() + REPORT_DEADLINE_MILLISECONDS;
  while (Date.now() <= deadline) {
    if (heard.problems.some((problem,) => problem.includes(text,))) {
      return;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- a report arrives on its own schedule, so the test looks again after waiting; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
  throw new Error(`no problem naming ${text}; the ones reported were ${heard.problems.join(', ')}`,);
}

/**
 Waits until the connection has reported an event of a kind, which it reports as the record arrives.

 @param heard - what the connection reported

 @param type - the record's own type

 @param atLeast - how many reports of that kind to wait for
 */
async function waitForEvent({
  heard,
  type,
  atLeast = 1,
}: {
  readonly heard: Heard;
  readonly type: string;
  readonly atLeast?: number;
},): Promise<void> {
  /**
   When to give up.
   */
  const deadline = Date.now() + REPORT_DEADLINE_MILLISECONDS;
  while (Date.now() <= deadline) {
    if (heard.events.filter((record,) => record.type === type).length >= atLeast) {
      return;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- a report arrives on its own schedule, so the test looks again after waiting; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
  throw new Error(
    `the connection reported ${String(heard.events.filter((record,) => record.type === type).length,)} of the ${String(atLeast,)} ${type} records waited for; what it reported was ${heard.events.map((record,) => String(record.type,)).join(', ')}`,
  );
}

/**
 Sends one command under the bound these tests wait with, so a test that is not about the deadline still gets one. An answer that
 must arrive gets the whole of that bound as silence, not the bound the driver ships: what a test waits for there is an answer the
 connection is to carry, and a stand-in's own start-up on a capped processor can spend more than the 30 s a real run allows.

 @param connection - the running Pi

 @param request - the command, and any shorter silence bound or deadline the test is about

 @returns Pi's answer, or how waiting for it ended
 */
async function sendTo(
  connection: ConnectionToPi,
  request: {
    readonly command: PiRecord;
    readonly answerMilliseconds?: number;
    readonly deadline?: number;
  },
): Promise<CommandAnswer> {
  return await connection.send({
    ...request,
    answerMilliseconds: request.answerMilliseconds ?? ANSWER_MILLISECONDS,
    deadline: request.deadline ?? (Date.now() + ANSWER_MILLISECONDS),
  },);
}

/**
 Pi's own record, which a test asserting on an answer expects.

 @param answer - how waiting for the answer ended

 @returns Pi's response record

 @throws when the driver's own bound ended the wait instead
 */
function answeredRecord(answer: CommandAnswer,): PiRecord {
  if (answer.ending !== 'answered') {
    throw new Error(`Pi answered nothing; the wait ended as ${answer.ending}: ${answer.problem}`,);
  }
  return answer.record;
}

/**
 What the driver named for ending a wait, which a test expecting no answer asserts on.

 @param answer - how waiting for the answer ended

 @returns the driver's words for it

 @throws when Pi answered instead
 */
function problemOf(answer: CommandAnswer,): string {
  if (answer.ending === 'answered') {
    throw new Error('Pi answered, so no bound is named',);
  }
  return answer.problem;
}

/**
 What Pi reported of a compaction the wait spanned.

 @param answer - how waiting for the answer ended

 @returns the compaction's own words, or nothing when Pi named none

 @throws when Pi answered instead
 */
function compactionProblemOf(answer: CommandAnswer,): string {
  if (answer.ending === 'answered') {
    throw new Error('Pi answered, so no compaction is recorded',);
  }
  const { compactionProblem } = answer;
  if (compactionProblem === undefined) {
    throw new Error(`no compaction was recorded; the wait ended as ${answer.ending}: ${answer.problem}`,);
  }
  return compactionProblem;
}

/**
 Reads the stand-in's log, which does not exist when Pi never started.

 @param log - file the stand-in writes

 @returns the log's text, or nothing when it was never written
 */
async function readLog(log: string,): Promise<string> {
  try {
    return await readFile(log, 'utf8',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return '';
    }
    throw error;
  }
}

/**
 Waits until the stand-in's log holds a line.

 @param log - file the stand-in writes

 @param text - text to wait for
 */
async function waitForLogLine({
  log,
  text,
}: {
  readonly log: string;
  readonly text: string
},): Promise<void> {
  /**
   When to give up.
   */
  const deadline = Date.now() + REPORT_DEADLINE_MILLISECONDS;
  while (Date.now() <= deadline) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the log is read again after each wait, which is the whole point of the loop; see doc/lint/sequential-awaits.md
    if ((await readLog(log,)).includes(text,)) {
      return;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the stand-in writes its log as it goes, so the test looks again after waiting; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
  throw new Error(`the log never showed ${text}`,);
}

/**
 Ends the tool a scenario started, so no fixture outlives the test.

 @param log - file the stand-in logs the tool's process number to
 */
async function stopToolIn(log: string,): Promise<void> {
  /**
   The log, which holds no tool line when the scenario started none, and does not exist when Pi never started.
   */
  const logged = await readLog(log,);
  /**
   The tool's process number, when the log holds one.
   */
  const toolLine = logged.split('\n',).find((line,) => line.startsWith('tool ',));
  if (toolLine !== undefined) {
    try {
      kill(
        Number(toolLine.slice('tool '.length,),),
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
        throw error;
      }
    }
  }
}

async function openConnection(
  {
    scenario,
    withoutPi = false,
    standardErrorIsPipe = false,
    graceMilliseconds,
    now,
  }: {
    readonly scenario: string;
    readonly withoutPi?: boolean;
    readonly standardErrorIsPipe?: boolean;

    /**
     How long Pi gets at each stage of ending. Absent means the bound the driver ships, which is what a test about Pi leaving
     on its own terms needs: a starved host has to be allowed the same leave a real run would take.
     */
    readonly graceMilliseconds?: number;

    /**
     The clock every wait for an answer counts its bounds on. Absent, the connection reads the machine's clock, which is what a
     test whose subject is not a bound wants.
     */
    readonly now?: () => number;
  },
): Promise<Opened> {
  const folder = await mkdtemp(join(scratchRoot(), 'pi-connection-',),);
  const log = join(folder, 'commands.log',);
  const standardErrorFile = join(folder, 'stderr.log',);
  /**
   A folder holding no executable, so a test that takes Pi away cannot reach a real one.
   */
  const withoutExecutables = join(folder, 'no-executables',);
  await mkdir(withoutExecutables,);
  if (standardErrorIsPipe) {
    await makePipe(standardErrorFile,);
  }
  if (!withoutPi) {
    await writeFile(join(folder, 'pi',), `#!/usr/bin/env bash\nexec '${process.execPath}' '${STAND_IN}' "$@"\n`,);
    await chmod(join(folder, 'pi',), 0o700,);
  }
  const heard: Heard = { events: [], unreadable: [], problems: [], };
  const connection = startConnectionToPi({
    piArguments: [],
    workingFolder: folder,
    environment: {
      PATH: withoutPi ? withoutExecutables : [folder, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
      HOME: process.env.HOME,
      // The stand-in keeps the session file of its fresh start here, in the folder this test removes.
      TMPDIR: folder,
      STAND_IN_PI_SCENARIO: scenario,
      STAND_IN_PI_LOG: log,
    },
    standardErrorFile,
    ...(graceMilliseconds === undefined ? {} : { graceMilliseconds, }),
    ...(now === undefined ? {} : { now, }),
    listeners: {
      onEvent: (record,) => {
        heard.events.push(record,);
      },
      onUnreadableLine: (line,) => {
        heard.unreadable.push(line,);
      },
      onExit: () => {
        heard.problems.push(EXIT_REPORTED,);
      },
      onProblem: (problem,) => {
        heard.problems.push(problem,);
      },
    },
  },);
  return {
    connection,
    heard,
    log,
    standardErrorFile,
    async [Symbol.asyncDispose]() {
      await connection.shutDown();
      await stopToolIn(log,);
      if (standardErrorIsPipe) {
        /**
         A reader of the pipe, so the copy's open finishes and the test process holds nothing open.
         */
        const reader = await open(
          standardErrorFile,
          constants.O_RDONLY | constants.O_NONBLOCK,
        );
        await reader.close();
      }
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'the connection to Pi',
  children: [
    it({
      name: 'matches an answer to its command and ends Pi by closing its input',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'normal', },);
        const answer = await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        expect(answeredRecord(answer,).success,).toBe(true,);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(opened.connection.hasExited(),).toBe(true,);
        expect(opened.connection.exitDetails().code,).toBe(0,);
      },
    },),
    it({
      name: 'matches an answer to a command that brought an identifier of its own',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'normal', },);
        const answer = await sendTo(opened.connection, {
          command: {
            id: 'custom',
            type: 'get_state',
          },
          answerMilliseconds: ANSWER_MILLISECONDS,
        },);
        expect(answeredRecord(answer,).success,).toBe(true,);
      },
    },),
    it({
      name: 'a silent Pi gives a failed answer naming the bound asked for, so that bound is the one used',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'exit-later', },);
        const answer = await sendTo(opened.connection, {
          command: { type: 'get_state', },
          answerMilliseconds: SHORT_ANSWER_MILLISECONDS,
        },);
        expect(answer.ending,).toBe('silence',);
        // The answer that named no bound, or Pi's own leaving, would be a different text; this one proves the bound asked for
        // was the bound used, whatever the host's schedule made of the two timers.
        expect(problemOf(answer,),).toBe(`no answer in ${String(SHORT_ANSWER_MILLISECONDS,)} ms`,);
      },
    },),
    it({
      name: 'a compaction under way is not silence, so the wait outlives the bound asked for and still takes the answer',
      fn: async () => {
        /**
         The clock this control owns, so the bound is spent at a moment this test decides.
         */
        const clock = clockTheTestOwns();
        await using opened = await openConnection({
          scenario: 'compaction-then-answer',
          now: clock.read,
        },);
        // One command first, so the stand-in is up before the bound starts: a bound this short would otherwise be spent on
        // the stand-in's own start-up, which is not what this test is about.
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const started = clock.read();
        const answered = sendTo(opened.connection, {
          command: {
            type: 'prompt',
            message: 'hello',
          },
          answerMilliseconds: COMPACTION_BOUND_MILLISECONDS,
          deadline: started + ANSWER_MILLISECONDS,
        },);
        // The compaction is under way once the connection has read the report of it, which is the report that moves the bound.
        // What this control needs from the host is a late report, never a timely one: a report that misses the bound still
        // pauses it, because the clock the connection reads has not moved.
        await waitForEvent({
          heard: opened.heard,
          type: 'compaction_start',
        },);
        // A compaction's worth of the clock the connection reads passes while Pi compacts, longer than the bound: a wait that
        // counted that time as silence would end here, on the bound it asked for.
        clock.advance(COMPACTION_MILLISECONDS,);
        // The machine's own time, so a bound already armed comes due and looks at that clock again.
        await wait(COMPACTION_BOUND_MILLISECONDS + LOOK_MILLISECONDS,);
        const answer = await answered;
        expect(answer.ending,).toBe('answered',);
        expect(answeredRecord(answer,).success,).toBe(true,);
        // The compaction held the answer past the bound, which is what proves the bound stopped counting while Pi compacted.
        expect(clock.read() - started,).toBeGreaterThan(COMPACTION_BOUND_MILLISECONDS,);
      },
    },),
    it({
      name: 'a compaction that never ends is ended by the deadline, and the answer names the compaction it waited on',
      fn: async () => {
        /**
         The clock this control owns, so the deadline is spent at a moment this test decides.
         */
        const clock = clockTheTestOwns();
        await using opened = await openConnection({
          scenario: 'compaction-never-ends',
          now: clock.read,
        },);
        // One command first, so the stand-in is up and its compaction is under way before the deadline starts: a deadline this
        // short would otherwise be spent on the stand-in's own start-up, which is not what this test is about.
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const started = clock.read();
        const answered = sendTo(opened.connection, {
          command: {
            type: 'prompt',
            message: 'hello',
          },
          deadline: started + COMPACTION_MILLISECONDS,
        },);
        // The compaction is under way once the connection has read the report of it, so the deadline is spent knowing that.
        await waitForEvent({
          heard: opened.heard,
          type: 'compaction_start',
        },);
        // The wall bound the caller gave passes while Pi compacts, which is the one bound a compaction cannot hold off.
        clock.advance(COMPACTION_MILLISECONDS,);
        const answer = await answered;
        expect(answer.ending,).toBe('deadline',);
        expect(problemOf(answer,),).toContain('compacting',);
        expect(compactionProblemOf(answer,),).toContain('compacting',);
        // The wall bound the caller gave is the one that ended it, not the far longer silence bound the driver ships.
        expect(clock.read() - started,).toBeLessThan(ANSWER_MILLISECONDS / 2,);
      },
    },),
    it({
      name: 'a compaction Pi reports twice is one compaction, so its second report does not spend the bound',
      fn: async () => {
        /**
         The clock this control owns, so the bound is spent at a moment this test decides.
         */
        const clock = clockTheTestOwns();
        await using opened = await openConnection({
          scenario: 'compaction-reported-twice',
          now: clock.read,
        },);
        // One command first, so the stand-in is up before the bound starts: a bound this short would otherwise be spent on
        // the stand-in's own start-up, which is not what this test is about.
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const started = clock.read();
        const answered = sendTo(opened.connection, {
          command: {
            type: 'prompt',
            message: 'hello',
          },
          answerMilliseconds: COMPACTION_BOUND_MILLISECONDS,
          deadline: started + ANSWER_MILLISECONDS,
        },);
        // Both reports of the one compaction, so the bound is spent after the second of them.
        await waitForEvent({
          heard: opened.heard,
          type: 'compaction_start',
          atLeast: 2,
        },);
        // A wait that counted the repeated report as a second start would have armed its bound again, and the bound it armed
        // there is spent by the clock below: a compaction's worth, which is longer than the bound.
        clock.advance(COMPACTION_MILLISECONDS,);
        const answer = await answered;
        expect(answer.ending,).toBe('answered',);
        expect(answeredRecord(answer,).success,).toBe(true,);
        expect(clock.read() - started,).toBeGreaterThan(COMPACTION_BOUND_MILLISECONDS,);
      },
    },),
    it({
      name: 'a failed compaction is named in the answer that stops waiting, and the silence bound still ends that wait',
      fn: async () => {
        /**
         The clock this control owns, so the bound is spent at a moment this test decides.
         */
        const clock = clockTheTestOwns();
        await using opened = await openConnection({
          scenario: 'compaction-fails',
          now: clock.read,
        },);
        // One command first, so the stand-in is up before the bound starts: a bound this short would otherwise be spent on
        // the stand-in's own start-up, which is not what this test is about.
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const started = clock.read();
        const answered = sendTo(opened.connection, {
          command: {
            type: 'prompt',
            message: 'hello',
          },
          answerMilliseconds: COMPACTION_BOUND_MILLISECONDS,
          deadline: started + ANSWER_MILLISECONDS,
        },);
        // The compaction is over, and Pi says nothing more, once the connection has read the record of its end.
        await waitForEvent({
          heard: opened.heard,
          type: 'compaction_end',
        },);
        // The compaction that ended took its own length in the clock the connection reads, and the silence bound begins again
        // there: a wait that counted the bound from the command, not from the compaction's end, would have ended inside it.
        clock.advance(COMPACTION_MILLISECONDS,);
        const answer = await answered;
        expect(answer.ending,).toBe('silence',);
        expect(problemOf(answer,),).toBe(`no answer in ${String(COMPACTION_BOUND_MILLISECONDS,)} ms`,);
        expect(compactionProblemOf(answer,),).toContain(COMPACTION_FAILURE_TEXT,);
        // The bound is measured from the end of the compaction, so the wait outlived the compaction and then some.
        expect(clock.read() - started,).toBeGreaterThan(COMPACTION_BOUND_MILLISECONDS,);
      },
    },),
    it({
      name: 'a command waiting when Pi exits gets a failed answer, and later commands fail at once',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'exits-silently', },);
        const answer = await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        expect(answer.ending,).toBe('pi-exited',);
        expect(problemOf(answer,),).toBe('pi exited',);
        expect(opened.connection.exitDetails().code,).toBe(3,);
        const later = await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        expect(later.ending,).toBe('pi-exited',);
        opened.connection.write({ type: 'get_state', },);
      },
    },),
    it({
      name: 'a Pi that stays after its input closes is ended with SIGTERM',
      fn: async () => {
        await using opened = await openConnection({
          scenario: 'ignores-input-close',
          graceMilliseconds: ESCALATION_GRACE_MILLISECONDS,
        },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(opened.connection.exitDetails().signal,).toBe('SIGTERM',);
      },
    },),
    it({
      name: 'a Pi that ignores SIGTERM is ended with SIGKILL',
      fn: async () => {
        await using opened = await openConnection({
          scenario: 'ignores-sigterm',
          graceMilliseconds: ESCALATION_GRACE_MILLISECONDS,
        },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(opened.connection.exitDetails().signal,).toBe('SIGKILL',);
      },
    },),
    it({
      name: 'a Pi that stayed until SIGKILL and whose output a tool holds is recorded as gone',
      fn: async () => {
        // The channel hears of Pi's exit through its output closing, which the tool keeps open; the operating system's status
        // is what says Pi has gone while the ending's bounds are spent.
        await using opened = await openConnection({
          scenario: IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO,
          graceMilliseconds: OUTPUT_FALLBACK_MILLISECONDS,
        },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const outcome = await opened.connection.shutDown({ graceMilliseconds: SHORT_ENDING_STAGE_MILLISECONDS, },);
        expect(outcome.stopped,).toBe(true,);
        expect(opened.connection.hasExited(),).toBe(true,);
        expect(opened.connection.exitDetails(),).toEqual({ signal: 'SIGKILL', },);
      },
    },),
    it({
      name: 'a tool still holding the output open does not keep the driver waiting',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'keeps-output-open', },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(opened.connection.hasExited(),).toBe(true,);
        expect(opened.connection.exitDetails().code,).toBe(0,);
      },
    },),
    it({
      name: 'skips a blank line, reports a line that is not a record, and treats a response without a text id as an event',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'odd-lines', },);
        const answer = await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        expect(answeredRecord(answer,).success,).toBe(true,);
        expect(opened.heard.unreadable,).toEqual(['[1]',],);
        expect(opened.heard.events,).toEqual([{ type: 'response', id: 7, },],);
      },
    },),
    it({
      name: 'a Pi that cannot be started is reported, and a command sent to it fails',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'normal', withoutPi: true, },);
        const answer = await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        expect(answer.ending,).toBe('pi-exited',);
        expect(problemOf(answer,),).toBe('pi exited',);
        expect(String(opened.connection.exitDetails().processError,),).toContain('ENOENT',);
      },
    },),
    it({
      name: 'keeps what Pi writes to its standard error',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'stderr-note', },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(await readFile(opened.standardErrorFile, 'utf8',),).toContain(STANDARD_ERROR_TEXT,);
      },
    },),
    it({
      name: 'a standard error copy that cannot finish is reported, and ending the run still returns',
      fn: async () => {
        // Pi leaves on its own before the run is ended, so the ending is asked to survive the copy alone. Whether a live Pi
        // leaves inside the stages a test can afford is this machine's to decide: a process can sit in uninterruptible sleep
        // until its own input or output finishes, and no signal reaches it before then. The run's own two stages are covered by
        // the tests above that expect Pi to ignore its input closing and its first signal.
        await using opened = await openConnection({
          scenario: 'crash',
          standardErrorIsPipe: true,
          graceMilliseconds: ESCALATION_GRACE_MILLISECONDS,
        },);
        await waitForProblem({
          heard: opened.heard,
          text: EXIT_REPORTED,
        },);
        const outcome = await opened.connection.shutDown();
        expect(outcome.stopped,).toBe(true,);
        expect(opened.heard.problems.some((problem,) => problem.includes('standard error',)),).toBe(true,);
      },
    },),
    it({
      name: 'a write to a Pi that closed its input is reported, and is not taken for an exit',
      fn: async () => {
        await using opened = await openConnection({ scenario: 'closes-input', },);
        await sendTo(opened.connection, { command: { type: 'get_state', }, },);
        await waitForLogLine({ log: opened.log, text: 'marker input-closed', },);
        opened.connection.write({ type: 'get_state', },);
        await waitForProblem({ heard: opened.heard, text: 'could not write', },);
        expect(opened.connection.hasExited(),).toBe(false,);
      },
    },),
  ],
},);
