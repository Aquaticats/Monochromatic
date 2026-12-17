/**
 Unit tests for the backend-neutral ephemeral run against recording stand-ins for
 its backend operations: both numbers a caller asks for reach the create that
 makes the machine, the network mode reaches it too, a clone carries no number
 and no network choice because it boots its source's size and definition, and a
 call naming a source machine beside a floor or beside `none` is refused before
 any operation runs rather than quietly dropping what it cannot honour.

 The cases that interrupt a run start a child of their own and send it one
 signal each, by the process number the start answered: a run in the middle of
 its command has to end once its machine is destroyed, and the machine has to be
 destroyed once.

 No machine is made and no command runs: the four operations are stand-ins that
 record their arguments and answer as a backend would.
 
 @module
 */

import {
  mkdtemp,
  open,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, {
  SubprocessError,
  type Result,
} from 'nano-spawn';

import {
  ephemeralRun,
  isAbsentPathError,
  type EphemeralOps,
  type ExecResult,
} from '../../dist/final/node/index.mjs';

//region Stand-in operations

/**
 How many vCPUs the cases ask a machine to have.
 */
const ASKED_VCPUS = 4;

/**
 How much memory the cases ask a machine to have, in gibibytes.
 */
const ASKED_MEMORY_GIB = 8;

/**
 Command the cases hand the guest.
 */
const GUEST_COMMAND = 'uname -a';

/**
 The size line the stand-in create answers with, standing for what a real backend
 says it made.
 */
const THE_SIZE_LINE = 'size at least 4 vCPUs fits a stand-in machine';

/**
 Result the stand-in exec answers with, standing for a guest's own output.
 */
const EXEC_RESULT: ExecResult = {
  exitCode: 0,
  stderr: '',
  stdout: 'Linux baseline',
};

/**
 One operation's arguments, as the helper handed them over.
 */
type Recorded = {
  /**
   Arguments of every create call, in order.
   */
  readonly creates: {
    readonly name: string;
    readonly memoryGiB?: number;
    readonly network?: string;
    readonly vcpus?: number;
  }[];
  /**
   Arguments of every clone call, in order.
   */
  readonly clones: { readonly destination: string; readonly source: string; }[];
  /**
   Names every destroy call was given.
   */
  readonly destroys: string[];
  /**
   Words every exec call was given, with the machine each named.
   */
  readonly execs: { readonly name: string; readonly words: readonly string[]; }[];
};

/**
 Stand-in backend operations recording what the helper asks of them.
 
 @returns the operations and the record they write

 @example
 ```ts
 const { ops, recorded } = recordingOps();
 ```
 */
function recordingOps(): { readonly ops: EphemeralOps; readonly recorded: Recorded; } {
  /**
   What the operations were asked, growing as the helper calls them.
   */
  const recorded: Recorded = {
    creates: [],
    clones: [],
    destroys: [],
    execs: [],
  };
  return {
    ops: {
      create: async function create(args,) {
        recorded.creates.push(args,);
        // The line a real create answers with, which the run carries to its caller.
        return { sizeLine: THE_SIZE_LINE, };
      },
      clone: async function clone(args,) {
        recorded.clones.push(args,);
      },
      destroy: async function destroy({ word, },) {
        recorded.destroys.push(word,);
      },
      exec: async function exec(args,) {
        recorded.execs.push(args,);
        return EXEC_RESULT;
      },
      // The local backend, whose word a sentence naming a command a person can
      // type has to carry.
      kind: 'libvirt',
    },
    recorded,
  };
}

//endregion Stand-in operations

//region Interrupting a run

/**
 Interruptions a run has to end on: a person's Ctrl+C and a manager's stop.
 */
const INTERRUPT_SIGNALS: readonly NodeJS.Signals[] = [
  'SIGINT',
  'SIGTERM',
];

/**
 The stand-in child these cases interrupt, which runs the built helper with
 operations that record what they are asked.

 It is the only process any case here signals, and each case starts its own, so
 the number it signals is one its own start answered.
 */
const CHILD_PATH = join(
  import.meta.dirname,
  'fixture.ephemeral-run-interrupted-child.ts',
);

/**
 The second argument that makes the child's destroy wait before it answers, so a
 case can send a second signal while the first cleanup is still pending.
 */
const DESTROY_WAITS_ARGUMENT = 'destroy-waits';

/**
 How long a case lets the child reach a state before it reads the child as
 unable to start. Starting Node and importing the built entry takes a moment of
 its own, and a loaded host is normal here.
 */
const CHILD_READY_DEADLINE_MS = 30_000;

/**
 How long a case lets the child end after the signal it sent.

 The cleanup the child runs is a stand-in that answers at once, so this is
 margin for a loaded host and not work the child has to do. A child still there
 at this deadline is killed by the case, which reports the deadline.
 */
const CHILD_EXIT_DEADLINE_MS = 5_000;

/**
 How often a case re-reads the record while it waits for the child to reach a state.
 */
const RECORD_POLL_MS = 50;

/**
 Sentinel for a child that had not ended when its deadline passed, so that a
 case tells it apart from every ending the child produced.
 */
const STILL_RUNNING = Symbol('the child was still running when its deadline passed',);

/**
 How long a whole case may take: the deadlines it waits on, twice over, plus the
 folder it removes and the child it ends. A case that reaches this has a child
 that ended at neither deadline, and the harness reports it.
 */
const CASE_TIMEOUT_MS = (2 * (CHILD_READY_DEADLINE_MS + CHILD_EXIT_DEADLINE_MS)) + 10_000;

/**
 How many lines of a child's output a report quotes: enough for a person to see
 the run start and the signal arrive, and not the line per cleanup a run that
 re-enters its own handler prints before it is killed.
 */
const REPORTED_OUTPUT_LINES = 6;

/**
 What the child's stand-in operations were asked, as the child last wrote it.
 */
type ChildRecord = {
  /**
   Names the create stand-in was asked to make, in order.
   */
  readonly creates: string[];
  /**
   Names the destroy stand-in was asked to destroy, in order.
   */
  readonly destroys: string[];
  /**
   Commands the exec stand-in was asked to run, in order.
   */
  readonly execs: string[];
  /**
   Whether the run has reached the exec that never answers.
   */
  readonly waiting: boolean;
};

/**
 How a child ended: the answer a run that finished produced, or the failure that
 ended it, which is what a child a signal killed reports.
 */
type ChildEnding =
  | { readonly kind: 'answered'; readonly result: Result; }
    | { readonly kind: 'failed'; readonly error: unknown; };

/**
 Thrown when the child has written no record yet, which is its state before its
 first write rather than a failure of the read.
 */
class RecordNotWrittenError extends Error {
  /**
   Names the failure so a caught value says what it is.
   */
  override readonly name = 'RecordNotWrittenError';
}

/**
 A child a case started, with the number its start answered.
 */
type StartedChild = {
  /**
   How the child ends, which a case awaits under a deadline of its own.
   */
  readonly ended: Promise<ChildEnding>;
  /**
   The number the start answered, which is the only number a case signals.
   */
  readonly pid: number;
  /**
   The file the child's two streams were pointed at, read after it ends.

   A file rather than a pipe because this child dies of the signal it was sent,
   and a write to a pipe is queued in the process that dies: the lines a person
   would have seen are lost with it, and a case cannot assert them. A write to a
   file lands before the signal does.
   */
  readonly outputPath: string;
  /**
   Ends the child at once, for a case that would otherwise leave it running.
   */
  readonly endNow: () => void;
  /**
   Releases the handle the child's streams were pointed at.
   */
  readonly closeOutput: () => Promise<void>;
};

/**
 Reads a text file, or answers the empty string when nothing is at the path.

 @param path - the file to read

 @returns its text, or the empty string when it is absent

 @throws The read's own failure, for every cause but an absent file
 */
async function readTextIfPresent(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    // An absent path is the child having written nothing yet; every other
    // failure leaves the text unknown, which a case has to report.
    if (isAbsentPathError(error,))
      return '';
    throw error;
  }
}

/**
 Reads the child's record.

 @param path - the record path the child was given

 @returns the snapshot the child last wrote

 @throws RecordNotWrittenError when the child has written no snapshot yet

 @throws The read's own failure, for every other cause
 */
async function readChildRecord(path: string,): Promise<ChildRecord> {
  /**
   The snapshot's text, read whole so a rename is never caught half-way.
   */
  const text = await readTextIfPresent(path,);
  if (text === '')
    throw new RecordNotWrittenError(`the child has written no record at ${path} yet`,);
  return JSON.parse(text,) as ChildRecord;
}

/**
 How many machines the child's record says it destroyed.

 @param path - the record path the child was given

 @returns the number, zero when the child wrote no record at all
 */
async function destroyedCount(path: string,): Promise<number> {
  try {
    return (await readChildRecord(path,)).destroys.length;
  }
  catch (error: unknown) {
    if (error instanceof RecordNotWrittenError)
      return 0;
    throw error;
  }
}

/**
 Waits until the child's record satisfies a state, and answers that record.

 @param options - the record path, the state wanted, the test that recognises
   it, and the deadline for reaching it

 @returns the record that satisfied the test

 @throws Error when the child's record does not satisfy the test within the deadline
 */
async function readRecordUntil({
  path,
  deadlineMs,
  reached,
  state,
}: {
  readonly path: string;
  readonly deadlineMs: number;
  readonly reached: (record: ChildRecord,) => boolean;
  readonly state: string;
},): Promise<ChildRecord> {
  /**
   When this wait started, so that it ends at its own deadline rather than never.
   */
  const startedAt = performance.now();
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- a read after each wait: the file the child writes is the only thing asked
      const record = await readChildRecord(path,);
      if (reached(record,))
        return record;
    }
    catch (error: unknown) {
      if (!(error instanceof RecordNotWrittenError))
        throw error;
    }
    if ((performance.now() - startedAt)
      >= deadlineMs) {
      throw new Error(
        `the child did not reach ${state} within ${String(deadlineMs)} ms`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- the pause between two reads is the loop itself
    await delay(RECORD_POLL_MS,);
  }
}

/**
 Starts this case's own child: the stand-in run, given the record path and any
 argument that changes what its destroy does.

 Its two streams are pointed at a file inside the case's folder, which is this
 case's to read and the child's to write.

 @param options - the folder this case made, and the arguments after the child's
   own path: `destroy-waits` when the destroy has to stay pending

 @returns the child, the number its start answered, and the way a case ends it

 @throws Error when the start answered no process number
 */
async function startChild({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): Promise<StartedChild> {
  /**
   The file this child's standard output and standard error are written to.
   */
  const outputPath = join(
    folder,
    'child-output.txt',
  );
  /**
   The handle those streams are pointed at, which a case releases after the child ends.
   */
  const output = await open(outputPath, 'a',);
  /**
   The child itself, whose streams are this case's file.
   */
  const child = spawn(
    process.execPath,
    [CHILD_PATH, ...args,],
    { stdio: [
      'ignore',
      output.fd,
      output.fd,
    ], },
  );
  /**
   The child process behind it, which is where the number a case signals comes from.
   */
  const childProcess = await child.nodeChildProcess;
  /**
   The number the start answered.
   */
  const { pid, } = childProcess;
  if (pid === undefined)
    throw new Error(`this case started ${CHILD_PATH} and was given no process number`,);
  return {
    closeOutput: async function closeOutput(): Promise<void> {
      await output.close();
    },
    ended: (async function settle(): Promise<ChildEnding> {
      try {
        return { kind: 'answered', result: await child, };
      }
      catch (error: unknown) {
        return { kind: 'failed', error, };
      }
    })(),
    endNow: function endNow(): void {
      childProcess.kill('SIGKILL',);
    },
    outputPath,
    pid,
  };
}

/**
 Waits for the child to end, up to the deadline a case gives it.

 @param child - the child a case started

 @returns how the child ended, or the sentinel when it was still running at the deadline
 */
async function awaitEnding(child: StartedChild,): Promise<ChildEnding | typeof STILL_RUNNING> {
  return await Promise.race([
    child.ended,
    delay(CHILD_EXIT_DEADLINE_MS,)
      .then(function passed(): typeof STILL_RUNNING {
        return STILL_RUNNING;
      },),
  ],);
}

/**
 What a child printed, read from the file its streams were pointed at.

 A run that re-enters its own handler prints a line per cleanup until it is
 killed, so the report quotes a few lines and counts the rest rather than
 carrying thousands of them.

 @param child - the child a case started

 @returns the start of what it printed, on both streams
 */
async function outputOf(child: StartedChild,): Promise<string> {
  /**
   Everything the child printed, which is everything a person would have seen.
   */
  const output = await readTextIfPresent(child.outputPath,);
  /**
   The same output, one line per entry.
   */
  const lines = output.split('\n',);
  if (lines.length <= REPORTED_OUTPUT_LINES)
    return output;
  return `${lines.slice(
    0,
    REPORTED_OUTPUT_LINES,
  ).join('\n',)}\n… ${String(lines.length - REPORTED_OUTPUT_LINES)} further lines`;
}

/**
 Kills a child that did not end on its own and answers the error a case throws.

 @param options - the still-running child, the signal the case sent it, and the
   record path it writes

 @returns the error that reports the deadline, what the child had destroyed by
   then, and what it printed
 */
async function stillRunningReport({
  child,
  signal,
  recordPath,
}: {
  readonly child: StartedChild;
  readonly signal: NodeJS.Signals;
  readonly recordPath: string;
},): Promise<Error> {
  child.endNow();
  await child.ended;
  /**
   What the child had done by the time the case gave up on it.
   */
  const destroyed = await destroyedCount(recordPath,);
  return new Error(
    `the child (pid ${String(child.pid)}) was still running ${String(CHILD_EXIT_DEADLINE_MS)} ms after ${signal}, so this case killed it: an interruption the process still listens for re-enters its own handler and never ends it. By then it had destroyed ${String(destroyed)} machine(s). Its output was:\n${await outputOf(child,)}`,
  );
}

/**
 The failure a child that ended by a signal reports.

 @param ending - how the child ended

 @returns the failure, which holds the status the child ended with

 @throws Error when the child answered a result instead, which a run nobody
   interrupted does
 */
function signalledEnding(ending: ChildEnding,): SubprocessError {
  /**
   The failure that ended the child, absent when it answered a result.
   */
  const failure = (ending.kind === 'failed') ? ending.error : undefined;
  if (failure instanceof SubprocessError)
    return failure;
  throw new Error(
    'the child did not end by a signal',
  );
}

/**
 How many whole occurrences of a phrase a text holds.

 @param options - the text and the phrase to count

 @returns the number of occurrences
 */
function occurrencesOf({
  text,
  phrase,
}: {
  readonly text: string;
  readonly phrase: string;
},): number {
  return text.split(phrase,).length - 1;
}

/**
 What a case leaves behind when its scope ends: the folder it made and the child
 it started, ended and removed in that order.

 @param options - the folder and the child

 @returns the disposal a case holds with `await using`
 */
function leavesNothingBehind({
  folder,
  child,
}: {
  readonly folder: string;
  readonly child: StartedChild;
},): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      child.endNow();
      // The child is ended before the folder goes, and awaited, so nothing of
      // this case outlives it: a stand-in that outlived its test has written
      // into a folder another case then owns.
      await child.ended;
      await child.closeOutput();
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Interrupts a run with one signal and checks that it ended and cleaned up once.

 A child of this case's own runs the built helper with operations that record
 what they are asked, and the case sends the signal to the number that start
 answered: nothing else on this machine is signalled, and no guest is made.

 @param signal - the signal an interruption arrives as

 @throws Error when the child does not end, does not die of the signal, or
   destroys anything but the one machine it made
 */
async function interruptTheRun(signal: NodeJS.Signals,): Promise<void> {
  /**
   The folder this case's record lives in, removed when the case ends.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'ephemeral-run-interrupt-',
  ),);
  /**
   The path the child writes what its operations were asked to.
   */
  const recordPath = join(
    folder,
    'record.json',
  );
  /**
   The child this case started, ended by this case before it ends.
   */
  const child = await startChild({
    args: [recordPath,],
    folder,
  },);
  await using _leavesNothingBehind = leavesNothingBehind({
    child,
    folder,
  },);
  // The run has to be in the middle of its command when the signal arrives: a
  // signal that reaches a process whose run registered no handler yet ends
  // nothing the run made.
  await readRecordUntil({
    path: recordPath,
    deadlineMs: CHILD_READY_DEADLINE_MS,
    reached: function waiting(record,) {
      return record.waiting;
    },
    state: 'its wait for the command',
  },);
  process.kill(
    child.pid,
    signal,
  );
  /**
   How the child ended after the one signal this case sent.
   */
  const ending = await awaitEnding(child,);
  if (ending === STILL_RUNNING) {
    throw await stillRunningReport({
      child,
      recordPath,
      signal,
    },);
  }
  /**
   What the signal did to the child: the status it ended with.
   */
  const failure = signalledEnding(ending,);
  expect(failure.signalName,).toBe(signal,);
  // A child that dies of the signal leaves no exit status of its own, which is
  // how a shell and a manager tell an interrupted run from a failed one.
  expect(failure.exitCode,).toBeUndefined();
  /**
   What the stand-in operations were asked before the process ended.
   */
  const record = await readChildRecord(recordPath,);
  expect(record.destroys,).toEqual(record.creates,);
  expect(record.destroys,).toHaveLength(1,);
  /**
   What the child printed: the lines a person is left with after one interruption.
   */
  const printed = await readTextIfPresent(child.outputPath,);
  // One cleanup line and one destroy line: the guard and the handler ran the
  // same teardown, so the machine is destroyed once and said so once.
  expect(occurrencesOf({
    phrase: `received ${signal}, cleaning up`,
    text: printed,
  },),).toBe(1,);
  expect(occurrencesOf({
    phrase: 'destroying ephemeral VM',
    text: printed,
  },),).toBe(1,);
}

/**
 Interrupts a run twice and checks that the second signal ends it while the first
 cleanup is still pending.

 The destroy stand-in waits before it answers, so the first signal's cleanup is
 still in flight when the second signal arrives: a person who presses Ctrl+C
 twice wants the process gone, and this is the case that decides whether the
 handlers are still there to hear the second one.

 @throws Error when the second signal leaves the child running or destroys a
   second machine
 */
async function interruptTwiceDuringTheCleanup(): Promise<void> {
  /**
   The folder this case's record lives in, removed when the case ends.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'ephemeral-run-interrupt-twice-',
  ),);
  /**
   The path the child writes what its operations were asked to.
   */
  const recordPath = join(
    folder,
    'record.json',
  );
  /**
   The child this case started, ended by this case before it ends.
   */
  const child = await startChild({
    args: [
      recordPath,
      DESTROY_WAITS_ARGUMENT,
    ],
    folder,
  },);
  await using _leavesNothingBehind = leavesNothingBehind({
    child,
    folder,
  },);
  await readRecordUntil({
    path: recordPath,
    deadlineMs: CHILD_READY_DEADLINE_MS,
    reached: function waiting(record,) {
      return record.waiting;
    },
    state: 'its wait for the command',
  },);
  process.kill(
    child.pid,
    'SIGINT',
  );
  // The first signal's cleanup has to be in flight, which is the whole point of
  // the second signal: a destroy that has been asked for and not answered.
  await readRecordUntil({
    path: recordPath,
    deadlineMs: CHILD_READY_DEADLINE_MS,
    reached: function destroying(record,) {
      return record.destroys.length > 0;
    },
    state: 'the destroy of its machine',
  },);
  process.kill(
    child.pid,
    'SIGINT',
  );
  /**
   How the child ended after the second signal.
   */
  const ending = await awaitEnding(child,);
  if (ending === STILL_RUNNING) {
    throw await stillRunningReport({
      child,
      recordPath,
      signal: 'SIGINT',
    },);
  }
  /**
   What the second signal did to the child.
   */
  const failure = signalledEnding(ending,);
  expect(failure.signalName,).toBe('SIGINT',);
  expect(failure.exitCode,).toBeUndefined();
  /**
   What the stand-in operations were asked: the machine was destroyed once, and
   the second signal did not ask for it again.
   */
  const record = await readChildRecord(recordPath,);
  expect(record.destroys,).toHaveLength(1,);
}

//endregion Interrupting a run

await describe({
  name: ephemeralRun.name,
  concurrency: 1,
  children: [
    it({
      name: 'hands both floors to the create that makes a fresh machine',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        const result = await ephemeralRun({
          words: [GUEST_COMMAND,],
          memoryGiB: ASKED_MEMORY_GIB,
          ops,
          vcpus: ASKED_VCPUS,
        },);
        expect(result.result,).toBe(EXEC_RESULT,);
        // The line naming the machine the command ran in reaches the caller.
        expect(result.created.sizeLine,).toBe(THE_SIZE_LINE,);
        const [created,] = recorded.creates;
        expect(created?.memoryGiB,).toBe(ASKED_MEMORY_GIB,);
        expect(created?.vcpus,).toBe(ASKED_VCPUS,);
        // The command ran in the machine the create made, and that machine was destroyed.
        expect(recorded.execs,).toHaveLength(1,);
        expect(recorded.execs[0]?.name,).toBe(created?.name,);
        // The words the caller gave reach the backend as words, in its order.
        expect(recorded.execs[0]?.words,).toEqual([GUEST_COMMAND,],);
        expect(recorded.destroys,).toEqual([created?.name,],);
      },
    },),
    it({
      name: 'removes no machine when its create failed',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        /**
         A create that refuses without making a machine, as a name conflict or a failed request does.
         */
        const failingOps: EphemeralOps = {
          ...ops,
          create: async function create() {
            throw new Error('create refused',);
          },
        };
        let caught: unknown;
        try {
          await ephemeralRun({
            words: [GUEST_COMMAND,],
            ops: failingOps,
          },);
        }
        catch (thrown: unknown) {
          caught = thrown;
        }
        expect(caughtValueText(caught,),).toContain('create refused',);
        expect(recorded.destroys,).toHaveLength(0,);
        expect(recorded.execs,).toHaveLength(0,);
      },
    },),
    it({
      name: 'hands a create no number when the caller asked for none',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        await ephemeralRun({
          words: [GUEST_COMMAND,],
          ops,
        },);
        const [created,] = recorded.creates;
        expect(created,).toBeDefined();
        // Absence travels as a missing key, which is what keeps a backend doing
        // exactly what it did before the floors existed.
        expect(Object.hasOwn(created ?? {}, 'memoryGiB',),).toBe(false,);
        expect(Object.hasOwn(created ?? {}, 'vcpus',),).toBe(false,);
      },
    },),
    it({
      name: 'clones when a source machine was named and no floor was asked',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        const result = await ephemeralRun({
          words: [GUEST_COMMAND,],
          from: 'base-01',
          ops,
        },);
        expect(recorded.creates,).toHaveLength(0,);
        expect(recorded.clones,).toHaveLength(1,);
        expect(recorded.clones[0]?.source,).toBe('base-01',);
        expect(recorded.execs[0]?.name,).toBe(recorded.clones[0]?.destination,);
        // A clone keeps its source's size and made no size choice, so it names none.
        expect(result.created.sizeLine,).toBe('',);
      },
    },),
    it({
      name: 'refuses a floor beside a source machine instead of dropping the floor',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        /**
         The refusal this call threw, when it threw one.
         */
        let caught: unknown;
        try {
          await ephemeralRun({
            words: [GUEST_COMMAND,],
            from: 'base-01',
            memoryGiB: ASKED_MEMORY_GIB,
            ops,
            vcpus: ASKED_VCPUS,
          },);
        }
        catch (thrown: unknown) {
          caught = thrown;
        }
        /**
         What the refusal says: the source machine it cannot resize and the floors
         it cannot honour.
         */
        const message = caughtValueText(caught,);
        expect(message,).toContain('at least 4 vCPUs',);
        expect(message,).toContain('at least 8 GiB of memory',);
        expect(message,).toContain('base-01',);
        // Nothing was created, cloned, run or destroyed: the refusal comes before the
        // first operation.
        expect(recorded.creates,).toHaveLength(0,);
        expect(recorded.clones,).toHaveLength(0,);
        expect(recorded.execs,).toHaveLength(0,);
        expect(recorded.destroys,).toHaveLength(0,);
      },
    },),
    it({
      name: 'hands the network mode to the create that makes a fresh machine',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        await ephemeralRun({
          words: [GUEST_COMMAND,],
          network: 'none',
          ops,
        },);
        const [created,] = recorded.creates;
        expect(created?.network,).toBe('none',);
      },
    },),
    it({
      name: 'hands a create no network mode when the caller asked for none',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        await ephemeralRun({
          words: [GUEST_COMMAND,],
          ops,
        },);
        const [created,] = recorded.creates;
        // Absence travels as a missing key, so a backend that names no mode gives
        // the guest exactly the device it gave before the switch existed.
        expect(Object.hasOwn(created ?? {}, 'network',),).toBe(false,);
      },
    },),
    it({
      name: 'refuses no network device beside a source machine instead of dropping it',
      fn: async () => {
        const { ops, recorded, } = recordingOps();
        /**
         The refusal this call threw, when it threw one.
         */
        let caught: unknown;
        try {
          await ephemeralRun({
            words: [GUEST_COMMAND,],
            from: 'base-01',
            network: 'none',
            ops,
          },);
        }
        catch (thrown: unknown) {
          caught = thrown;
        }
        /**
         What the refusal says: the source machine whose definition the clone takes,
         and both ways on.
         */
        const message = caughtValueText(caught,);
        expect(message,).toContain('base-01',);
        expect(message,).toContain('network device',);
        // Nothing was created, cloned, run or destroyed: the refusal comes before the
        // first operation.
        expect(recorded.creates,).toHaveLength(0,);
        expect(recorded.clones,).toHaveLength(0,);
        expect(recorded.execs,).toHaveLength(0,);
        expect(recorded.destroys,).toHaveLength(0,);
      },
    },),

    //region Interrupting a run

    describe({
      name: 'an interrupted run',
      concurrency: 1,
      children: [
        ...INTERRUPT_SIGNALS.map(function mapSignal(signal,) {
          return it({
            name: `destroys its machine once and ends when ${signal} interrupts it`,
            fn: async () => {
              await interruptTheRun(signal,);
            },
            timeout: CASE_TIMEOUT_MS,
          },);
        },),
        it({
          name: 'ends at the second signal while the first cleanup is still pending',
          fn: interruptTwiceDuringTheCleanup,
          timeout: CASE_TIMEOUT_MS,
        },),
      ],
    },),

    //endregion Interrupting a run
  ],
},);
