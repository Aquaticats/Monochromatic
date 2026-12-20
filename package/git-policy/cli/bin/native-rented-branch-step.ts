/**
 One step of a wrapper branch check: run one rented action, wait while the account is full, keep its masked log, and
 print the one line the round reads.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import type { BranchSettings, } from './native-rented-branch-settings.ts';
import {
  type RedStep,
  errorExcerptOf,
  stepLineOf,
  timeTextOf,
} from './native-rented-branch-lines.ts';
import {
  failedTestNamesOf,
  maskMachineText,
  newFailedTestNamesOf,
  stepIsBad,
  summaryLinesOf,
} from './native-rented-branch-mask.ts';
import {
  type RentedTaskRequest,
  type RentedTaskRunner,
  accountIsFullOf,
  stepLogNameOf,
} from './native-rented-branch-task.ts';

/**
 How long the account-full wait may last, in milliseconds.

 The scratch script gave the wait three hours, sleeping a minute between tries.
 */
export const ROOM_WAIT_DEADLINE_MS: number = 10_800_000;

/**
 How long the wait sleeps between two tries at a full account, in milliseconds.
 */
export const ROOM_WAIT_INTERVAL_MS: number = 60_000;

/**
 The symbol one green step answers with.
 */
export const STEP_IS_GREEN: unique symbol = Symbol('Green result: the rented action ended without a red failure',);

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Run one rented action with the account-full wait and print its one line.

 @param request - the action, machine slot and filters to run

 @param settings - the check's settings, whose letters mask the output

 @param createLogPath - the worktree's create log, read when the output names it

 @param logDirectory - the folder this step's masked log is written in

 @param runTask - how the rented task is run

 @param print - where the step's lines go

 @param now - the clock the wait and the printed line use

 @param sleep - how the account-full wait sleeps

 @returns the red step when this step made the run red, `STEP_IS_GREEN` when it is green

 @example
 ```ts
 const result = await runRentedStep({ request, settings, createLogPath: '/work/create.log', logDirectory: '/logs', runTask, print: console.log, now: Date.now, sleep: async () => {}, });
 ```
 */
export async function runRentedStep({
  request,
  settings,
  createLogPath,
  logDirectory,
  runTask,
  print,
  now,
  sleep,
}: {
  readonly request: RentedTaskRequest;
  readonly settings: BranchSettings;
  readonly createLogPath: string;
  readonly logDirectory: string;
  readonly runTask: RentedTaskRunner;
  readonly print: (line: string,) => void;
  readonly now: () => number;
  readonly sleep: (milliseconds: number,) => Promise<void>;
},): Promise<RedStep | typeof STEP_IS_GREEN> {
  /**
   The moment this step started.
   */
  const startedAt = now();
  /**
   The state the wait reads and updates: the latest task answer and whether the wait line was printed.
   */
  const state = {
    answer: await runTask(request,),
    told: false,
  };
  /* oxlint-disable eslint/no-await-in-loop -- the account-full wait reads the create log, sleeps and runs the task again one look after another */
  while (state.answer
    .status
    !== 0) {
    /**
     Whether the account refused the machine for want of room.
     */
    const full = await accountIsFullOf({
      text: `${state.answer
        .stdout}\n${state.answer
          .stderr}`,
      createLogPath,
    },);
    if ((!full) || ((now() - startedAt) >= ROOM_WAIT_DEADLINE_MS))
      break;
    if (!state.told) {
      print([
        timeTextOf({ date: new Date(now(),), },),
        request.slot,
        request.action,
        ...request.filterWords,
        '| waits for a machine: the account is full',
      ].join(' ',),);
      state.told = true;
    }
    await sleep(ROOM_WAIT_INTERVAL_MS,);
    state.answer = await runTask(request,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The step's combined output, masked of machine names, addresses and identifiers.
   */
  const masked = maskMachineText({
    text: `${state.answer
      .stdout}\n${state.answer
        .stderr}`,
    letters: settings.letters,
    testLetters: settings.lettersForTests,
  },);
  /**
   The backend the branch check resolved for this step.
   */
  const { backend, } = request;
  /**
   The log file this step writes inside the log folder.
   */
  const logPath = join(
    logDirectory,
    stepLogNameOf({
      backendKind: backend.kind,
      letters: settings.letters,
      slot: request.slot,
      action: request.action,
      filterWords: request.filterWords,
    },),
  );
  await mkdir(
    logDirectory,
    { recursive: true, },
  );
  await writeFile(
    logPath,
    masked,
    { mode: LOG_FILE_MODE, },
  );
  /**
   Every failed test name the output named.
   */
  const failed = failedTestNamesOf({ text: masked, },);
  /**
   The failed names no known-failure pattern excused.
   */
  const newFailed = newFailedTestNamesOf({
    failed,
    known: settings.known,
  },);
  /**
   Every summary sentence the output carried.
   */
  const summaryLines = summaryLinesOf({ text: masked, },);
  /**
   Whether this step is red.
   */
  const bad = stepIsBad({
    what: request.action,
    status: state.answer
      .status,
    failed,
    newFailed,
    text: masked,
  },);
  /**
   The moment the step's one line is printed.
   */
  const endedAt = now();
  print(stepLineOf({
    time: timeTextOf({ date: new Date(endedAt,), },),
    machine: request.slot,
    what: request.action,
    filterWords: request.filterWords,
    status: state.answer
      .status,
    seconds: Math.round((endedAt - startedAt) / MILLISECONDS_PER_SECOND,),
    summaryLines,
    failed,
    newFailed,
  },),);
  if (!bad)
    return STEP_IS_GREEN;
  print(errorExcerptOf({ text: masked, },),);
  return {
    what: request.action,
    words: request.filterWords,
  };
}
