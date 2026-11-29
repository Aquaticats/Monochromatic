/**
 The three programs the daily update's state comes from, asked through the runner a control scripts.

 One command per program, each answer read by `daily-update-state-answers.ts`: the service manager for the timer's state
 and its scheduling, systemd itself for the unit's random delay, and the repository's history for the lock's last daily
 move. Nothing here throws: a program that refuses, or prints what the reader cannot parse, becomes an unread reason in
 the state.

 @module
 */

import {
  firstLine,
  lastUpdateFrom,
  microsecondsOfTimespan,
  periodMicrosecondsFrom,
  timerAnswerFrom,
} from './daily-update-state-answers.ts';
import {
  type DailyUpdateState,
  type DelayRead,
  type ProgramRunner,
  TIMER_PROPERTIES,
  TIMER_UNIT,
  TOOLCHAIN_LOCK_FILE,
  TOOLCHAIN_UPDATE_SUBJECT,
} from './daily-update-state.ts';

//region Constants

/**
 Arguments that ask the account's service manager about the timer, with no verb that changes anything.
 */
const TIMER_SHOW_ARGS = [
  '--user',
  'show',
  TIMER_UNIT,
  ...TIMER_PROPERTIES.map(function propertyArgument(name,) {
    return `--property=${name}`;
  },),
  '--no-ask-password',
] as const;

/**
 Arguments that ask systemd to convert one time span to microseconds.
 */
const TIMESPAN_ARGS = [
  'timespan',
] as const;

//endregion

//region The delay, one program further

/**
 Converts the unit's randomized delay with systemd, so the number is the program's own reading of its property.

 @param delayText - `RandomizedDelayUSec` as the manager printed it

 @param run - the runner that reaches the programs

 @returns the delay in microseconds, or why it could not be read
 */
async function readDelay({
  delayText,
  run,
}: {
  /**
   `RandomizedDelayUSec` as the manager printed it, or the empty string.
   */
  readonly delayText: string;
  /**
   The runner that reaches the programs.
   */
  readonly run: ProgramRunner;
},): Promise<DelayRead> {
  if (delayText === '') {
    return {
      kind: 'unread',
      reason: 'the service manager printed no randomized delay for the timer',
    };
  }
  /**
   `systemd-analyze timespan`'s answer for the unit's own delay text.
   */
  const timespan = await run({
    program: 'systemd-analyze',
    args: [
      ...TIMESPAN_ARGS,
      delayText,
    ],
  },);
  if (!timespan.succeeded) {
    return {
      kind: 'unread',
      reason: firstLine(timespan.stderr,)
        || 'systemd gave no time span for the timer delay',
    };
  }
  return microsecondsOfTimespan(timespan.stdout,);
}

//endregion

/**
 Reads the daily update's state from the programs that own each answer.

 @param run - the runner that reaches the programs

 @param repository - the main checkout whose history is read

 @param now - the clock the age is measured against

 @returns every piece of the state, each with its own unread variant instead of a guess

 @example
 ```ts
 const state = await readDailyUpdateState({ run: realRunner, repository: '/r', now: new Date() });
 ```
 */
export async function readDailyUpdateState({
  run,
  repository,
  now,
}: {
  /**
   The runner that reaches the programs.
   */
  readonly run: ProgramRunner;
  /**
   The main checkout whose history is read.
   */
  readonly repository: string;
  /**
   The clock the age is measured against.
   */
  readonly now: Date;
},): Promise<DailyUpdateState> {
  /**
   What the service manager said about the timer.
   */
  const show = timerAnswerFrom(await run({
    program: 'systemctl',
    args: TIMER_SHOW_ARGS,
  },),);
  /**
   The unit's random delay, converted by systemd from the manager's own property text.
   */
  const delay = await readDelay({
    delayText: show.delayText,
    run,
  },);
  /**
   The last commit whose subject is a daily update of the toolchain lock, in the checkout the timer updates.
   */
  const lastUpdate = lastUpdateFrom(await run({
    program: 'git',
    args: [
      '-C',
      repository,
      'log',
      '--max-count=1',
      '--fixed-strings',
      `--grep=${TOOLCHAIN_UPDATE_SUBJECT}`,
      '--format=%H %cI',
      '--',
      TOOLCHAIN_LOCK_FILE,
    ],
  },),);
  return {
    timer: show.read,
    schedule: periodMicrosecondsFrom({
      calendar: show.calendar,
      delay,
    },),
    lastUpdate,
    now,
  };
}
