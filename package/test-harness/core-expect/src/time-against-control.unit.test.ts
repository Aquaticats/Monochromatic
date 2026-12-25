/**
 The turn-taking comparison: which side goes first, which turns count, and when it fails.

 Every turn here is a number the case chooses, so no verdict depends on how fast this computer is.

 @module
 */

import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  expectWithinTimesOfControl,
  TimeAgainstControlError,
  TimeAgainstControlInputError,
  type TurnOfASide,
} from '@monochromatic-dev/test-harness-core-expect';

/**
 Counted turns the cases ask for.
 */
const ROUNDS = 3;

/**
 Counted turns a comparison over its bound may go on to.
 */
const ROUNDS_AT_MOST = 6;

/**
 Time one control turn says it took.
 */
const CONTROL_MS = 10;

/**
 Time a discarded first turn says it took, which no verdict may read.
 */
const WARM_UP_MS = 1;

/**
 Bound the cases hold their subject to.
 */
const MOST_TIMES = 3;

/**
 A side whose turns take the given times in order, the last repeating, and which writes down when it took a turn.

 @param name - what it writes into the record

 @param record - names of the sides in the order their turns were taken

 @param times - milliseconds of each turn, the discarded first one included

 @returns the side

 @example
 ```ts
 const subject = scripted({ name: 'subject', record, times: [1, 30, 20,], });
 ```
 */
function scripted(
  {
    name,
    record,
    times,
  }: {
    readonly name: string;
    readonly record: string[];
    readonly times: readonly number[];
  },
): TurnOfASide {
  /**
   Turns taken so far.
   */
  const taken = { count: 0, };
  return async function turn(): Promise<number> {
    record.push(name,);
    /**
     Time of this turn.
     */
    const ms = times[Math.min(taken.count, times.length - 1,)] ?? Number.NaN;
    taken.count += 1;
    return ms;
  };
}

/**
 The error a comparison rejects with.

 @param comparison - comparison that must reject

 @returns what it rejected with

 @example
 ```ts
 const caught = await rejectionOf(expectWithinTimesOfControl(request,),);
 ```
 */
async function rejectionOf(comparison: Promise<unknown>,): Promise<unknown> {
  try {
    await comparison;
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('the comparison did not reject',);
}

await describe({
  name: expectWithinTimesOfControl.name,
  concurrency: 1,
  children: [
    it({
      name: 'compares the fastest counted turn of each side and leaves the first turn of each out',
      fn: async () => {
        const record: string[] = [];
        const measurement = await expectWithinTimesOfControl({
          what: 'the subject',
          subject: scripted({ name: 'subject', record, times: [WARM_UP_MS, 40, 20, 30,], },),
          control: scripted({ name: 'control', record, times: [WARM_UP_MS, CONTROL_MS, 2 * CONTROL_MS, CONTROL_MS,], },),
          mostTimes: MOST_TIMES,
          rounds: ROUNDS,
        },);
        verify(measurement.subjectMs,).toBe(20,);
        verify(measurement.controlMs,).toBe(CONTROL_MS,);
        verify(measurement.ratio,).toBe(2,);
        verify(measurement.turns,).toBe(ROUNDS,);
        verify(measurement.lowestRoundRatio,).toBe(1,);
        verify(measurement.highestRoundRatio,).toBe(4,);
      },
    },),
    it({
      name: 'lets the control and the subject take the first turn of a round by turns',
      fn: async () => {
        const record: string[] = [];
        await expectWithinTimesOfControl({
          what: 'the subject',
          subject: scripted({ name: 'subject', record, times: [CONTROL_MS,], },),
          control: scripted({ name: 'control', record, times: [CONTROL_MS,], },),
          mostTimes: MOST_TIMES,
          rounds: ROUNDS,
        },);
        verify(record,).toEqual([
          'control',
          'subject',
          'control',
          'subject',
          'subject',
          'control',
          'control',
          'subject',
        ],);
      },
    },),
    it({
      name: 'takes more turns when over its bound, and passes when a faster one turns up',
      fn: async () => {
        const measurement = await expectWithinTimesOfControl({
          what: 'the subject',
          subject: scripted({ name: 'subject', record: [], times: [WARM_UP_MS, 90, 90, 90, CONTROL_MS,], },),
          control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
          mostTimes: MOST_TIMES,
          rounds: ROUNDS,
          roundsAtMost: ROUNDS_AT_MOST,
        },);
        verify(measurement.turns,).toBe(ROUNDS_AT_MOST,);
        verify(measurement.ratio,).toBe(1,);
      },
    },),
    it({
      name: 'fails after the most turns, naming what was timed, both times and the bound',
      fn: async () => {
        const reported: string[] = [];
        const caught = await rejectionOf(expectWithinTimesOfControl({
          what: 'the subject',
          subject: scripted({ name: 'subject', record: [], times: [90,], },),
          control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
          mostTimes: MOST_TIMES,
          rounds: ROUNDS,
          roundsAtMost: ROUNDS_AT_MOST,
          report: (line,) => {
            reported.push(line,);
          },
        },),);
        verify(caught,).toBeInstanceOf(TimeAgainstControlError,);
        const failure = caught as TimeAgainstControlError;
        verify(failure.measurement.turns,).toBe(ROUNDS_AT_MOST,);
        verify(failure.message,).toContain('the subject took 9.00 times the control, at most 3 allowed',);
        verify(failure.message,).toContain('90.0 ms against 10.0 ms',);
        verify(reported,).toEqual([failure.message,],);
      },
    },),
    it({
      name: 'holds a subject exactly at its bound to have kept it',
      fn: async () => {
        const measurement = await expectWithinTimesOfControl({
          what: 'the subject',
          subject: scripted({ name: 'subject', record: [], times: [MOST_TIMES * CONTROL_MS,], },),
          control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
          mostTimes: MOST_TIMES,
          rounds: ROUNDS,
        },);
        verify(measurement.turns,).toBe(ROUNDS,);
      },
    },),
    ...[0, -1, Number.NaN, Number.POSITIVE_INFINITY,].map(function judgesNothing(mostTimes,) {
      return it({
        name: `refuses a bound of ${String(mostTimes,)}, which would judge nothing`,
        fn: async () => {
          const caught = await rejectionOf(expectWithinTimesOfControl({
            what: 'the subject',
            subject: scripted({ name: 'subject', record: [], times: [CONTROL_MS,], },),
            control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
            mostTimes,
          },),);
          verify(caught,).toBeInstanceOf(TimeAgainstControlInputError,);
        },
      },);
    },),
    ...[
      { rounds: 0, roundsAtMost: 1, },
      { rounds: 1.5, roundsAtMost: 3, },
      { rounds: 3, roundsAtMost: 2, },
    ].map(function cannotBeTaken(counts,) {
      return it({
        name: `refuses rounds ${String(counts.rounds,)} with at most ${String(counts.roundsAtMost,)}`,
        fn: async () => {
          const caught = await rejectionOf(expectWithinTimesOfControl({
            what: 'the subject',
            subject: scripted({ name: 'subject', record: [], times: [CONTROL_MS,], },),
            control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
            mostTimes: MOST_TIMES,
            ...counts,
          },),);
          verify(caught,).toBeInstanceOf(TimeAgainstControlInputError,);
        },
      },);
    },),
    ...[0, Number.NaN, -CONTROL_MS,].map(function unreadable(ms,) {
      return it({
        name: `refuses a turn that answers ${String(ms,)} milliseconds, which no ratio can be read from`,
        fn: async () => {
          const caught = await rejectionOf(expectWithinTimesOfControl({
            what: 'the subject',
            subject: scripted({ name: 'subject', record: [], times: [ms,], },),
            control: scripted({ name: 'control', record: [], times: [CONTROL_MS,], },),
            mostTimes: MOST_TIMES,
          },),);
          verify(caught,).toBeInstanceOf(TimeAgainstControlInputError,);
        },
      },);
    },),
  ],
},);
