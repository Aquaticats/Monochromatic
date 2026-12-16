/**
 What the stand-in Pi does with a prompt when the subject of a test is work a run leaves running: it starts a real process the
 machine's own process table holds, reports it the way the `process` tool reports one, and ends its turn. A driver that reads the
 run's feed and the process table has something real to find, and the process it finds belongs to no stub.

 The plays here are the two a wake is judged by: work that ends while the run has time left, and work that outlasts it.

 @module
 */

import { spawn, } from 'node:child_process';
import { env, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { POLL_MILLISECONDS, } from '../dist/final/node/index.mjs';
import {
  seen,
  writeLogLine,
} from './stand-in-pi-log-fixture.ts';
import {
  answer,
  emit,
  finishRun,
} from './stand-in-pi-records-fixture.ts';

/**
 Milliseconds the work a run leaves behind takes when it ends inside the run: shorter than the run's wall clock and long enough
 that the driver looks at the process table more than once while it runs.
 */
export const WORK_MILLISECONDS = 1_500;

/**
 Milliseconds the work takes when it outlasts the run, so the run can only end on its own wall clock. A test that sized the run's
 wall clock from this host names its own figure in `STAND_IN_PI_WORK_MILLISECONDS`, so that the work outlasts whatever clock the
 host made it size; this is what the work takes when no test names one.
 */
export const WORK_BEYOND_THE_RUN_MILLISECONDS = 30_000;

/**
 Milliseconds a planted pause holds the stand-in's turn after it starts its work: twice the life that work ships with, so the
 driver's single ask, which comes one poll after the turn ends, arrives after the work would have ended.

 The pause stands in for a loaded host. Such a host stretched the interval from the stand-in's start of the work to that single ask
 past the life the work ships with, the ask then found nothing, and the run ended `idle` with no `waiting` line on its feed, which
 is the state a sizing run of a wall clock cannot be made from; the package's record of that state carries the run
 (`doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`,
 "A wall clock sized from another run's moment").
 This pause gives any host that shape without any load, and the play's work life is what a test names so that the work outlasts it.
 */
const PLANTED_PAUSE_MILLISECONDS = 2 * WORK_MILLISECONDS;

/**
 The scenario whose turn the stand-in holds after it starts its work, so the driver's single ask for that work arrives after the
 life the work ships with would have ended.
 */
export const PLANTED_PAUSE_SCENARIO = 'leaves-work-running-behind-a-planted-pause';

/**
 The variable that names how long the work a play leaves running lives, in milliseconds.
 */
const WORK_MILLISECONDS_VARIABLE = 'STAND_IN_PI_WORK_MILLISECONDS';

/**
 Milliseconds the work a play leaves running lives: the value the starting test named, or the figure the play ships when it named
 none.

 @param unlessNamed - what the work lives when no test named a value

 @returns the milliseconds that work lives

 @throws Error when the variable names no positive number of milliseconds
 */
function millisecondsTheWorkLives({ unlessNamed, }: { readonly unlessNamed: number },): number {
  /**
   What the starting test named, if it named anything.
   */
  const named = env[WORK_MILLISECONDS_VARIABLE];
  if (named === undefined) {
    return unlessNamed;
  }
  /**
   That value, as a number of milliseconds.
   */
  const milliseconds = Number(named,);
  if ((!Number.isFinite(milliseconds,)) || (milliseconds <= 0)) {
    throw new Error(`${WORK_MILLISECONDS_VARIABLE} must name a positive number of milliseconds; it named "${named}"`,);
  }
  return milliseconds;
}

/**
 Milliseconds the work of the play that outlasts a run lives, as the starting test named them.

 @returns the milliseconds that work lives

 @throws Error when the variable names no positive number of milliseconds
 */
function millisecondsBeyondTheRun(): number {
  return millisecondsTheWorkLives({ unlessNamed: WORK_BEYOND_THE_RUN_MILLISECONDS, },);
}

/**
 Milliseconds in a second, which `sleep` takes its argument in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many looks the driver takes while the woken agent is still reading its message, so its reply lands well after the look that
 sent the message.
 */
const LOOKS_A_WAKE_ANSWER_SPANS = 3;

/**
 Milliseconds the agent takes to read the message that wakes it, several looks above the one that sent it: a driver that ends the
 run as soon as its work is over cuts that reply off, and a real Pi takes far longer than this.
 */
const WAKE_ANSWER_MILLISECONDS = LOOKS_A_WAKE_ANSWER_SPANS * POLL_MILLISECONDS;

/**
 The `process` tool's own name for the work, which the driver's line carries and the agent's reply is matched against.
 */
const WORK_ID = 'proc_work1';

/**
 The name the agent gave the work, which is the one a reader of a build remembers.
 */
const WORK_NAME = 'native-build';

/**
 The command the tool reported, as the agent wrote it.
 */
const WORK_COMMAND = 'cargo build';

/**
 Starts a real process that the machine's process table holds, and says its number in the log a test reads.

 A process the stand-in starts is in the driver's own control group, which is why the play reports it through the `process` tool
 instead: that is how the driver finds work the table alone cannot tell from the run's own Pi.

 @param milliseconds - how long the process lives

 @returns the process number
 */
async function startWork({ milliseconds, }: { readonly milliseconds: number },): Promise<number> {
  /**
   The work itself, detached so it outlives a stand-in its driver stops, and quiet so it writes nothing to a channel.
   */
  const work = spawn(
    'sleep',
    [String(milliseconds / MILLISECONDS_PER_SECOND,),],
    {
      stdio: [
        'ignore',
        'ignore',
        'ignore',
      ],
      detached: true,
    },
  );
  work.unref();
  /**
   Its number, which is none when the system refused to start it.
   */
  const { pid } = work;
  if (pid === undefined) {
    throw new Error('the stand-in could not start the work its scenario needs',);
  }
  await writeLogLine(`marker work ${String(pid,)}`,);
  return pid;
}

/**
 Starts the work a play leaves running and reports it the way the `process` tool reports one, so the driver has something real to
 find in the tool's own records.

 @param milliseconds - how long the work lives

 @returns the process number the tool reported

 @example
 ```ts
 await startWorkTheToolReports({ milliseconds: WORK_MILLISECONDS },);
 ```
 */
export async function startWorkTheToolReports({ milliseconds, }: { readonly milliseconds: number },): Promise<number> {
  /**
   The process the run leaves behind.
   */
  const pid = await startWork({ milliseconds, },);
  emit({
    type: 'tool_execution_start',
    toolName: 'process',
    args: {
      action: 'start',
      command: WORK_COMMAND,
    },
  },);
  // The record a process tool's `start` answers with, in the shape `work-the-run-left-running.ts` reads: the number it holds, the
  // folder it works in and the status it reports.
  emit({
    type: 'tool_execution_end',
    toolName: 'process',
    isError: false,
    result: {
      details: {
        process: {
          id: WORK_ID,
          name: WORK_NAME,
          pid,
          command: WORK_COMMAND,
          cwd: '/',
          status: 'running',
        },
      },
    },
  },);
  return pid;
}

/**
 Plays one prompt as a turn that leaves work running, and the message that follows it as the agent reading that work.

 @param id - command's identifier

 @param milliseconds - how long the work lives
 */
async function leaveWorkRunning({
  id,
  milliseconds,
  pauseMilliseconds = 0,
}: {
  readonly id: unknown;
  readonly milliseconds: number;
  readonly pauseMilliseconds?: number
},): Promise<void> {
  // The message the driver sends once the work ended is the agent going on: it reads what the build said and finishes its task.
  if (seen.prompts > 1) {
    answer({ id, },);
    await wait(WAKE_ANSWER_MILLISECONDS,);
    finishRun('the build finished and the task goes on',);
    return;
  }
  answer({ id, },);
  await startWorkTheToolReports({ milliseconds, },);
  // A play that plants a pause holds its turn after the work started, so the driver's ask comes later than it would have, and the
  // work may have ended by then: that is the state a loaded host gives, without any load.
  if (pauseMilliseconds > 0) {
    await wait(pauseMilliseconds,);
  }
  finishRun('started the build and ended my turn',);
}

/**
 What each of these scenarios does with a prompt.

 @param id - command's identifier
 */
export const workPlays: ReadonlyMap<string, (id: unknown,) => void> = new Map<string, (id: unknown,) => void>([
  [
    'leaves-work-running',
    function leaveWorkThatEnds(id,): void {
      void leaveWorkRunning({
        id,
        milliseconds: WORK_MILLISECONDS,
      },);
    },
  ],
  [
    'leaves-work-running-past-its-wall-clock',
    function leaveWorkThatOutlasts(id,): void {
      void leaveWorkRunning({
        id,
        milliseconds: millisecondsBeyondTheRun(),
      },);
    },
  ],
  [
    PLANTED_PAUSE_SCENARIO,
    function leaveWorkThatEndsBehindAPlantedPause(id,): void {
      void leaveWorkRunning({
        id,
        milliseconds: millisecondsTheWorkLives({ unlessNamed: WORK_MILLISECONDS, },),
        pauseMilliseconds: PLANTED_PAUSE_MILLISECONDS,
      },);
    },
  ],
],);
