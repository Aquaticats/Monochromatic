/**
 The two-size timing measurement and the linear-growth assertion for work that
 answers with a promise, such as reading a file and parsing what it holds.

 The arithmetic, the bound and the errors are those of `two-size-ratio.ts`;
 only the timing differs, since the clock is read again when the promise has
 settled.

 @module
 */

import {
  type MeasurementClock,
  resolveClock,
} from './measurement-clock.ts';
import {
  assertGrowthOverSeriesAsync,
} from './linear-growth-bound.ts';
import {
  assertMeasurableRequest,
  baseTimingIsReadable,
  MAX_SIZE_DOUBLINGS,
  measurementFromRounds,
  type TimedPair,
  type TwoSizeMeasurement,
  WARMUP_ROUNDS,
} from './two-size-ratio.ts';

//region Measurement

/**
 What an async measurement is told.
 */
type AsyncMeasurementRequest<Input,> = {
  /**
   Produces the input at a given size, and owns the exposing shape.
   */
  readonly grow: (size: number,) => Input | Promise<Input>;
  /**
   Work under test; what it settles with is ignored.
   */
  readonly run: (input: Input,) => Promise<unknown>;
  /**
   Base input size to begin with; it is doubled while its base timing is too short for the clock.
   */
  readonly size?: number;
  /**
   Measured rounds per size, independent of the size.
   */
  readonly repeats?: number;
  /**
   Clock to time on; this thread's processor time unless named.
   */
  readonly clock?: MeasurementClock;
};

/**
 Times one call of the work under test, to where its promise settles.

 @param run - Work under test whose single call is timed

 @param input - Input that call consumes

 @param nowMs - Clock reader the call is timed on

 @returns Elapsed milliseconds of that one call
 */
async function timeOneSettled<Input,>({
  run,
  input,
  nowMs,
}: {
  readonly run: (input: Input,) => Promise<unknown>;
  readonly input: Input;
  readonly nowMs: () => number;
},): Promise<number> {
  /**
   Timestamp before the call on the chosen clock.
   */
  const started = nowMs();
  await run(input,);
  /**
   Timestamp after the promise settled on the chosen clock.
   */
  const finished = nowMs();
  return finished - started;
}

/**
 Times async `run` on generated inputs at `size` and at its double.

 Read what {@link measureTwoSizeRatio} says about the rounds and the ratio,
 which hold here too.
 The thread CPU clock counts what this thread does between the start of the
 call and where its promise settles.
 Work of other tasks of the same process in that window counts as well, so
 run one measurement at a time.
 Work done on other threads, such as the reading of a file, does not count,
 so a cost that grows only there is not seen by this clock.

 @param grow - Produces the input at a given size, and owns the exposing shape

 @param run - Work under test; what it settles with is ignored

 @param size - Base input size to begin with; it is doubled while its base timing is too short for the clock

 @param repeats - Measured rounds per size, independent of size

 @param clock - Clock to time on; defaults to this thread's processor time

 @returns Timing of both sizes, their ratio and the clock used

 @throws {@link TwoSizeRatioInputError} when the request or the base timing cannot give an honest ratio

 @example
 ```ts
 const measurement = await measureTwoSizeRatioAsync({
   grow: (n,) => writeLines(n,),
   run: (path,) => countLines(path,),
   size: 5_000,
 },);
 ```
 */
export async function measureTwoSizeRatioAsync<Input,>({
  grow,
  run,
  size = 2_000,
  repeats = 9,
  clock = 'threadCpu',
}: AsyncMeasurementRequest<Input>,): Promise<TwoSizeMeasurement> {
  assertMeasurableRequest({
    repeats,
    size,
  },);
  /**
   Resolved clock and its millisecond reader.
   */
  const resolvedClock = resolveClock(clock,);
  /**
   Times every round of one base size and of its double, after the warmup.

   @param baseSize - base size of these rounds

   @returns each base round with the doubled round after it
   */
  async function roundsAt(baseSize: number,): Promise<readonly TimedPair[]> {
    // Rounds run one after another on purpose: two timed at once would count each other's work.
    /* oxlint-disable eslint/no-await-in-loop -- each round is timed alone, so the next starts only after it settles. */
    for (let round = 0; round < WARMUP_ROUNDS; round += 1) {
      /**
       Input of one discarded warmup round.
       */
      const warmupInput = await grow(baseSize * 2,);
      await timeOneSettled({
        run,
        input: warmupInput,
        nowMs: resolvedClock.nowMs,
      },);
    }
    /**
     Measured rounds, each base round with the doubled round after it.
     */
    const pairs: TimedPair[] = [];
    for (let round = 0; round < repeats; round += 1) {
      /**
       Input of one base-size round.
       */
      const baseInput = await grow(baseSize,);
      /**
       Elapsed time of one base-size round.
       */
      const baseMs = await timeOneSettled({
        run,
        input: baseInput,
        nowMs: resolvedClock.nowMs,
      },);
      /**
       Input of one doubled-size round.
       */
      const doubledInput = await grow(baseSize * 2,);
      /**
       Elapsed time of one doubled-size round.
       */
      const doubledMs = await timeOneSettled({
        run,
        input: doubledInput,
        nowMs: resolvedClock.nowMs,
      },);
      pairs.push({
        baseMs,
        doubledMs,
      },);
    }
    /* oxlint-enable eslint/no-await-in-loop */
    return pairs;
  }
  /**
   Base size measured so far, and its rounds.
   */
  const measured = {
    size,
    pairs: await roundsAt(size,),
  };
  for (let doublings = 0; doublings < MAX_SIZE_DOUBLINGS; doublings += 1) {
    if (baseTimingIsReadable({
      clock: resolvedClock.name,
      pairs: measured.pairs,
    },))
      break;
    measured.size *= 2;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the next size is only tried when this one was too quick to read
    measured.pairs = await roundsAt(measured.size,);
  }
  return measurementFromRounds({
    clock: resolvedClock.name,
    size: measured.size,
    pairs: measured.pairs,
  },);
}

//endregion Measurement

//region Assertion

/**
 Asserts that doubling the input size of async work stays within `maxRatio` of
 the base time.

 Read what {@link expectLinearTimeGrowth} says about what passing means,
 about the series retry and about the shape the caller owns,
 which hold here too.

 @param maxRatio - Largest acceptable time ratio per doubling

 @returns The measurement of the series that passed

 @throws {@link TwoSizeRatioError} when every measured series exceeds `maxRatio`

 @example
 ```ts
 await expectLinearTimeGrowthAsync({
   grow: (n,) => writeSessionFile(n,),
   run: (path,) => readSessionFile(path,),
 },);
 ```
 */
export async function expectLinearTimeGrowthAsync<Input,>({
  maxRatio = 2.5,
  size = 2_000,
  ...request
}: AsyncMeasurementRequest<Input> & {
  readonly maxRatio?: number;
},): Promise<TwoSizeMeasurement> {
  return await assertGrowthOverSeriesAsync({
    maxRatio,
    size,
    measureOneSeries: function measureOneSeries(seriesSize: number,): Promise<TwoSizeMeasurement> {
      return measureTwoSizeRatioAsync({
        ...request,
        size: seriesSize,
      },);
    },
  },);
}

//endregion Assertion
