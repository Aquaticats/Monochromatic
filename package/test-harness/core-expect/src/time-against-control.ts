/**
 Timing a subject against a control, the two taking turns, and the bound on what one takes of the other.

 A bound in milliseconds follows the computer and its load, so it passes on a fast idle one and fails on a busy one.
 A control timed between the subject's own turns follows them too, and the bound is on the ratio.

 The fastest turn of each side is compared: what a busy computer adds to a turn is only ever time,
 so the fastest turn is the one nearest to what the work itself costs.
 Which side goes first alternates, so neither always runs in the wake of the other.

 @module
 */

import {
  largest,
  smallest,
} from './smallest-and-largest-timing.ts';

//region Types

/**
 Takes one turn of a side and answers the milliseconds that turn took.

 The side takes its own time, so what is timed is the caller's choice:
 a whole process from its start to its end, a server from its start to one answer, or one call in this process.

 A call that only computes in this thread answers processor time (`process.threadCpuUsage()`), never clock time:
 the clock also counts the pauses in which a busy or capped computer lets the thread do nothing.
 With a cap of a tenth of a processor, four times the text took 57 times as long by the clock and 5 times by the processor.
 Linux counts a running thread in steps of one millisecond, so a turn repeats its call until the control takes about 20.
 */
export type TurnOfASide = () => Promise<number>;

/**
 What the turns of a subject and its control came to.
 */
export type TimeAgainstControl = {
  /**
   Fastest turn of the subject, in milliseconds.
   */
  readonly subjectMs: number;

  /**
   Fastest turn of the control, in milliseconds.
   */
  readonly controlMs: number;

  /**
   Fastest turn of the subject divided by the fastest turn of the control.
   */
  readonly ratio: number;

  /**
   Counted turns each side took.
   */
  readonly turns: number;

  /**
   Lowest ratio of one subject turn to the control turn of the same round.
   */
  readonly lowestRoundRatio: number;

  /**
   Highest ratio of one subject turn to the control turn of the same round.
   */
  readonly highestRoundRatio: number;
};

/**
 What a comparison is told.
 */
export type TimeAgainstControlRequest = {
  /**
   What is timed, in words that finish the sentence "<what> took 3 times the control".
   */
  readonly what: string;

  /**
   Takes one turn of the thing under test.
   */
  readonly subject: TurnOfASide;

  /**
   Takes one turn of what it is compared with.
   */
  readonly control: TurnOfASide;

  /**
   Most the fastest subject turn may take, as a multiple of the fastest control turn.
   A caller cites beside the value the ratios it measured on unchanged code, and when.
   */
  readonly mostTimes: number;

  /**
   Counted turns each side takes before the first verdict.
   */
  readonly rounds?: number;

  /**
   Counted turns each side takes at most: a comparison still over its bound after `rounds` goes on to here,
   so that one busy moment costs turns and not a false failure.
   */
  readonly roundsAtMost?: number;

  /**
   Told the line that says what was measured, whether the bound held or not.
   */
  readonly report?: (line: string,) => void;
};

//endregion Types

//region Constants

/**
 Counted turns each side takes unless the caller names a number.
 */
const DEFAULT_ROUNDS = 5;

/**
 How many times the first turns a comparison over its bound goes on to, unless the caller names a number.
 */
const DEFAULT_ROUNDS_AT_MOST_PER_ROUND = 3;

/**
 Decimal places the printed ratios keep.
 */
const RATIO_DECIMALS = 2;

/**
 Decimal places the printed milliseconds keep.
 */
const MS_DECIMALS = 1;

//endregion Constants

//region Errors

/**
 Thrown when a comparison is asked for something it cannot honestly time or compute.
 */
export class TimeAgainstControlInputError extends Error {
  /**
   Rejects the comparison.

   @param message - why the comparison cannot be honest
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'TimeAgainstControlInputError';
  }
}

/**
 Thrown when the subject took more of its control than the bound allows.
 */
export class TimeAgainstControlError extends Error {
  /**
   What was measured, kept so a caller can report the numbers themselves.
   */
  readonly measurement: TimeAgainstControl;

  /**
   Builds the error naming the numbers and the bound.

   @param message - numbers and bound in words

   @param measurement - what was measured
   */
  constructor(
    {
      message,
      measurement,
    }: {
      readonly message: string;
      readonly measurement: TimeAgainstControl;
    },
  ) {
    super(message,);
    this.name = 'TimeAgainstControlError';
    this.measurement = measurement;
  }
}

//endregion Errors

//region Turns

/**
 Takes one turn and checks that it answered a time a ratio can be read from.

 @param side - turn to take

 @param name - which side, for the message

 @returns milliseconds of the turn

 @throws TimeAgainstControlInputError when the turn answers no positive finite number

 @example
 ```ts
 const ms = await oneTurn({ side: subject, name: 'subject', });
 ```
 */
async function oneTurn(
  {
    side,
    name,
  }: {
    readonly side: TurnOfASide;
    readonly name: string;
  },
): Promise<number> {
  /**
   What the turn says it took.
   */
  const ms = await side();
  if ((!Number.isFinite(ms,)) || (ms <= 0)) {
    throw new TimeAgainstControlInputError(
      `a turn of the ${name} answered ${String(ms,)} milliseconds; a turn must answer a positive finite time`,
    );
  }
  return ms;
}

/**
 The turns of both sides so far, the same round at the same index.
 */
type Turns = {
  readonly subjectMs: readonly number[];
  readonly controlMs: readonly number[];
};

/**
 Takes rounds of one turn each, the side that goes first alternating, and adds them to the turns so far.

 @param turns - turns so far

 @param subject - turn of the thing under test

 @param control - turn of the control

 @param upTo - counted rounds there are after this

 @returns turns so far followed by the new ones

 @example
 ```ts
 const turns = await takeRounds({ turns, subject, control, upTo: 5, });
 ```
 */
async function takeRounds(
  {
    turns,
    subject,
    control,
    upTo,
  }: {
    readonly turns: Turns;
    readonly subject: TurnOfASide;
    readonly control: TurnOfASide;
    readonly upTo: number;
  },
): Promise<Turns> {
  /**
   Turns of the subject, with the ones taken here added.
   */
  const subjectMs = [...turns.subjectMs,];
  /**
   Turns of the control, with the ones taken here added.
   */
  const controlMs = [...turns.controlMs,];
  for (let round = subjectMs.length; round < upTo; round += 1) {
    /**
     Whether the control takes the first turn of this round.
     */
    const controlFirst = (round % 2) === 0;
    /* oxlint-disable no-await-in-loop -- the two sides take turns, one at a time, so that their times compare */
    /**
     Time of the side that goes first.
     */
    const first = await oneTurn({
      side: controlFirst ? control : subject,
      name: controlFirst ? 'control' : 'subject',
    },);
    /**
     Time of the side that goes second.
     */
    const second = await oneTurn({
      side: controlFirst ? subject : control,
      name: controlFirst ? 'subject' : 'control',
    },);
    /* oxlint-enable no-await-in-loop */
    controlMs.push(controlFirst ? first : second,);
    subjectMs.push(controlFirst ? second : first,);
  }
  return {
    subjectMs,
    controlMs,
  };
}

/**
 Folds the turns of both sides into the numbers a verdict reads.

 @param turns - counted turns of both sides, at least one each

 @returns fastest turn of each side, their ratio and the range of the round ratios

 @example
 ```ts
 summaryOf(turns,).ratio;
 ```
 */
function summaryOf(turns: Turns,): TimeAgainstControl {
  /**
   What the subject took of the control in each round.
   */
  const roundRatios = turns.subjectMs
    .map(function ofItsRound(
      subjectTurn: number,
      round: number,
    ): number {
      return subjectTurn / (turns.controlMs[round] ?? Number.NaN);
    },);
  /**
   Fastest turn of the subject.
   */
  const subjectMs = smallest(turns.subjectMs,);
  /**
   Fastest turn of the control.
   */
  const controlMs = smallest(turns.controlMs,);
  return {
    subjectMs,
    controlMs,
    ratio: subjectMs / controlMs,
    turns: turns.subjectMs
      .length,
    lowestRoundRatio: smallest(roundRatios,),
    highestRoundRatio: largest(roundRatios,),
  };
}

/**
 Says what a comparison measured, in one line.

 @param what - what was timed

 @param measurement - numbers of the comparison

 @param mostTimes - bound it is held to

 @returns the line

 @example
 ```ts
 lineOf({ what: 'the hook', measurement, mostTimes: 3, });
 ```
 */
function lineOf(
  {
    what,
    measurement,
    mostTimes,
  }: {
    readonly what: string;
    readonly measurement: TimeAgainstControl;
    readonly mostTimes: number;
  },
): string {
  /**
   Numbers of the comparison, each printed below.
   */
  const {
    ratio,
    turns,
    subjectMs,
    controlMs,
    lowestRoundRatio,
    highestRoundRatio,
  } = measurement;
  /**
   Ratio of the fastest turns, printed.
   */
  const ratioText = ratio.toFixed(RATIO_DECIMALS,);
  /**
   Fastest turns of both sides, printed.
   */
  const fastest = `${subjectMs.toFixed(MS_DECIMALS,)} ms against ${controlMs.toFixed(MS_DECIMALS,)} ms`;
  /**
   Range of the round ratios, printed.
   */
  const range = `${lowestRoundRatio.toFixed(RATIO_DECIMALS,)} to ${highestRoundRatio.toFixed(RATIO_DECIMALS,)}`;
  return `${what} took ${ratioText} times the control, at most ${String(mostTimes,)} allowed: `
    + `fastest of ${String(turns,)} turns each, ${fastest}, rounds from ${range} times`;
}

//endregion Turns

//region Assertion

/**
 Times a subject in turns with a control and fails when the subject takes more of the control than the bound allows.

 One discarded turn of each side comes first, so that a cold disk cache is not what is timed.
 Then each side takes `rounds` turns; a comparison over its bound then takes turns up to `roundsAtMost`
 and is judged once more, over every counted turn.

 @param what - what is timed, in words

 @param subject - takes one turn of the thing under test and answers its milliseconds

 @param control - takes one turn of the control and answers its milliseconds

 @param mostTimes - most the fastest subject turn may take, as a multiple of the fastest control turn

 @param rounds - counted turns of each side before the first verdict

 @param roundsAtMost - counted turns of each side before a failing verdict

 @param report - told the line that says what was measured

 @returns what was measured, when the bound holds

 @throws {@link TimeAgainstControlError} when the subject stays over the bound

 @throws {@link TimeAgainstControlInputError} when the request or a turn cannot be judged

 @example
 ```ts
 await expectWithinTimesOfControl({
   what: 'the hook answering',
   subject: async () => (await runTheHook()).elapsedMs,
   control: async () => (await runNothing()).elapsedMs,
   mostTimes: 3,
 });
 ```
 */
export async function expectWithinTimesOfControl(
  {
    what,
    subject,
    control,
    mostTimes,
    rounds = DEFAULT_ROUNDS,
    roundsAtMost = rounds * DEFAULT_ROUNDS_AT_MOST_PER_ROUND,
    report,
  }: TimeAgainstControlRequest,
): Promise<TimeAgainstControl> {
  if ((!Number.isFinite(mostTimes,)) || (mostTimes <= 0)) {
    throw new TimeAgainstControlInputError(
      `mostTimes must be a positive finite number, since a bound of ${String(mostTimes,)} judges nothing`,
    );
  }
  if ((!Number.isSafeInteger(rounds,)) || (rounds < 1)) {
    throw new TimeAgainstControlInputError(
      `rounds must be a whole number of at least one, since no turns leave nothing to compare; got ${String(rounds,)}`,
    );
  }
  if ((!Number.isSafeInteger(roundsAtMost,)) || (roundsAtMost < rounds)) {
    throw new TimeAgainstControlInputError(
      `roundsAtMost must be a whole number not under rounds (${String(rounds,)}); got ${String(roundsAtMost,)}`,
    );
  }
  await oneTurn({
    side: control,
    name: 'control',
  },);
  await oneTurn({
    side: subject,
    name: 'subject',
  },);
  /**
   Counted turns of both sides before the first verdict.
   */
  const firstTurns = await takeRounds({
    turns: {
      subjectMs: [],
      controlMs: [],
    },
    subject,
    control,
    upTo: rounds,
  },);
  /**
   Numbers after the first turns.
   */
  const firstMeasurement = summaryOf(firstTurns,);
  /**
   Numbers the verdict reads: the first ones unless the subject is over its bound, which earns it more turns.
   */
  const measurement = (firstMeasurement.ratio <= mostTimes)
    ? firstMeasurement
    : summaryOf(await takeRounds({
      turns: firstTurns,
      subject,
      control,
      upTo: roundsAtMost,
    },),);
  /**
   What the comparison found, in words.
   */
  const line = lineOf({
    what,
    measurement,
    mostTimes,
  },);
  report?.(line,);
  if (measurement.ratio > mostTimes) {
    throw new TimeAgainstControlError({
      message: line,
      measurement,
    },);
  }
  return measurement;
}

//endregion Assertion
