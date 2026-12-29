/**
 The two-size measurement and the linear-growth assertion for async work.

 @module
 */
import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  assertGrowthOverSeriesAsync,
  expectLinearTimeGrowthAsync,
  measureTwoSizeRatioAsync,
  MOST_SERIES,
  type TwoSizeMeasurement,
  TwoSizeRatioError,
  TwoSizeRatioInputError,
} from '@monochromatic-dev/test-harness-core-expect';

/**
 Base input size whose one-pass work clears the thread CPU clock's readable floor with room for host variation.
 */
const LINEAR_SIZE = 2_000_000;

/**
 Quadratic input size whose base round clears the thread CPU clock's readable floor with room for host variation.
 */
const QUADRATIC_SIZE = 3_000;

/**
 Bound the scripted series are judged against.
 */
const SCRIPTED_MAX_RATIO = 2.5;

/**
 Ratio of a scripted series within the bound, near what one pass lands at.
 */
const WITHIN_BOUND_RATIO = 2;

/**
 Ratio of a scripted series above the bound, near work for every pair of items.
 */
const FIRST_OVER_BOUND_RATIO = 4;

/**
 A different scripted ratio above the bound, so a failure must name every series' ratio.
 */
const SECOND_OVER_BOUND_RATIO = FIRST_OVER_BOUND_RATIO * 2;

/**
 Base input size of a scripted measurement.
 */
const SCRIPTED_BASE_SIZE = 1;

/**
 Base time of a scripted measurement, in milliseconds.
 */
const SCRIPTED_BASE_MS = 10;

/**
 Builds a measurement with a chosen growth ratio, without timing anything.

 @param ratio - Growth ratio the scripted series shows

 @param size - Base size the scripted series was measured at

 @returns Measurement carrying that ratio at the scripted sizes and times
 */
function scriptedMeasurement(ratio: number, size: number = SCRIPTED_BASE_SIZE,): TwoSizeMeasurement {
  return {
    clock: 'wall',
    base: {
      size,
      bestMs: SCRIPTED_BASE_MS,
      worstMs: SCRIPTED_BASE_MS,
    },
    doubled: {
      size: size * 2,
      bestMs: SCRIPTED_BASE_MS * ratio,
      worstMs: SCRIPTED_BASE_MS * ratio,
    },
    ratio,
  };
}

/**
 Ratio of the time per item beyond the step of {@link timeWithOneStep} to the time per item before it.
 */
const STEP_IN_TIME_PER_ITEM = 2;

/**
 Time of one pass that needs more for each item above the first scripted size, as once the items outgrow a cache.

 @param size - Items the pass visits

 @returns Milliseconds the pass takes
 */
function timeWithOneStep(size: number,): number {
  return size > SCRIPTED_BASE_SIZE
    ? size * STEP_IN_TIME_PER_ITEM
    : size;
}

/**
 Hands one scripted ratio per series to the async growth assertion and counts the series it asks for.

 @param ratios - Ratios each measured series shows, in order

 @returns The measure-one-series callback and how many series it was asked for
 */
function scriptedSeries(ratios: readonly number[],): {
  readonly measureOneSeries: () => Promise<TwoSizeMeasurement>;
  readonly started: () => number;
} {
  const state = { next: 0, };
  return {
    measureOneSeries: function measureOneSeries(): Promise<TwoSizeMeasurement> {
      const ratio = ratios[state.next];
      state.next += 1;
      if (ratio === undefined) {
        throw new Error(`scripted series ran past its ${String(ratios.length,)} ratios`,);
      }
      return Promise.resolve(scriptedMeasurement(ratio,),);
    },
    started: function started(): number {
      return state.next;
    },
  };
}

/**
 One pass over a string, done after a turn of the event loop so the work starts only once the call has returned.

 @param text - Text to walk
 */
async function walkOnceLater(text: string,): Promise<number> {
  await Promise.resolve();
  let seen = 0;
  for (const char of text) seen += char.length;
  return seen;
}

/**
 One walk of the whole string for each of its characters, done after a turn of the event loop.

 @param text - Text to walk
 */
async function walkForEveryCharacterLater(text: string,): Promise<number> {
  await Promise.resolve();
  let operations = 0;
  for (const outer of text) {
    for (const inner of text) operations += outer.length + inner.length;
  }
  return operations;
}

await describe({
  name: 'two-size ratio of async work',
  concurrency: 1,
  children: [
    it({
      name: 'passes one-pass async work whose time doubles with the input',
      fn: async () => {
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (size,) => 'a'.repeat(size,),
          run: walkOnceLater,
          size: LINEAR_SIZE,
          maxRatio: 3,
        },);
        verify(measurement.clock,).toEqual('threadCpu',);
        verify(measurement.base.size,).toEqual(LINEAR_SIZE,);
        verify(measurement.doubled.size,).toEqual(LINEAR_SIZE * 2,);
      },
    },),
    it({
      name: 'throws on quadratic work that happens after the call returns',
      fn: async () => {
        let thrown: unknown;
        try {
          await expectLinearTimeGrowthAsync({
            grow: (size,) => 'a'.repeat(size,),
            run: walkForEveryCharacterLater,
            size: QUADRATIC_SIZE,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown,).toBeInstanceOf(TwoSizeRatioError,);
        verify((thrown as TwoSizeRatioError).measurement.ratio > 2.5,).toBe(true,);
      },
    },),
    it({
      name: 'waits for an input that is made asynchronously and times only the work on it',
      fn: async () => {
        const lengths: number[] = [];
        await measureTwoSizeRatioAsync({
          grow: async (size,) => {
            await Promise.resolve();
            return 'a'.repeat(size,);
          },
          run: async (text,) => {
            lengths.push(text.length,);
            return await walkOnceLater(text,);
          },
          size: LINEAR_SIZE,
          repeats: 1,
        },);
        verify(lengths,).toEqual([
          LINEAR_SIZE * 2,
          LINEAR_SIZE * 2,
          LINEAR_SIZE,
          LINEAR_SIZE * 2,
        ],);
      },
    },),
    it({
      name: 'refuses a base round too short for the clock to read',
      fn: async () => {
        let thrown: unknown;
        try {
          await measureTwoSizeRatioAsync({
            grow: (size,) => 'a'.repeat(size,),
            run: walkOnceLater,
            size: 1,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown,).toBeInstanceOf(TwoSizeRatioInputError,);
      },
    },),
    it({
      name: 'raises a size whose base round is too short to read until it is not',
      fn: async () => {
        /**
         Milliseconds each unit of size takes: a fifth of what the wall clock reads reliably.
         */
        const msPerUnit = 0.002;
        const measurement = await measureTwoSizeRatioAsync({
          grow: (size,) => size,
          run: async (size,) => {
            /**
             Moment this call may end, so its time follows the size on every computer.
             */
            const until = performance.now() + (size * msPerUnit);
            while (performance.now() < until);
          },
          size: 1,
          clock: 'wall',
        },);
        verify(measurement.base.size > 1,).toBe(true,);
        verify(measurement.doubled.size,).toBe(measurement.base.size * 2,);
      },
    },),
    it({
      name: 'measures one async series when the first is within the bound',
      fn: async () => {
        const script = scriptedSeries([WITHIN_BOUND_RATIO,],);
        const measurement = await assertGrowthOverSeriesAsync({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: script.measureOneSeries,
        },);
        verify(script.started(),).toBe(1,);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'measures a second async series when the first is above the bound and passes when it is within',
      fn: async () => {
        const script = scriptedSeries([FIRST_OVER_BOUND_RATIO, WITHIN_BOUND_RATIO,],);
        const measurement = await assertGrowthOverSeriesAsync({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: script.measureOneSeries,
        },);
        verify(script.started(),).toBe(MOST_SERIES,);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'passes one-pass async work whose time per item takes one step between the first two sizes',
      fn: async () => {
        /**
         Base sizes the series were asked for, in order.
         */
        const asked: number[] = [];
        const measurement = await assertGrowthOverSeriesAsync({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: function measureOneSeries(size: number,): Promise<TwoSizeMeasurement> {
            asked.push(size,);
            return Promise.resolve(scriptedMeasurement(timeWithOneStep(size * 2,) / timeWithOneStep(size,), size,),);
          },
        },);
        verify(asked,).toEqual([SCRIPTED_BASE_SIZE, SCRIPTED_BASE_SIZE * 2,],);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'fails async work when every series is above the bound and names every series ratio',
      fn: async () => {
        const script = scriptedSeries([FIRST_OVER_BOUND_RATIO, SECOND_OVER_BOUND_RATIO,],);
        let thrown: unknown;
        try {
          await assertGrowthOverSeriesAsync({
            maxRatio: SCRIPTED_MAX_RATIO,
            size: SCRIPTED_BASE_SIZE,
            measureOneSeries: script.measureOneSeries,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(script.started(),).toBe(MOST_SERIES,);
        verify(thrown,).toBeInstanceOf(TwoSizeRatioError,);
        const ratioError = thrown as TwoSizeRatioError;
        verify(ratioError.message.includes(`${FIRST_OVER_BOUND_RATIO.toFixed(2)}x per doubling`,),).toBe(true,);
        verify(ratioError.message.includes(`${SECOND_OVER_BOUND_RATIO.toFixed(2)}x per doubling`,),).toBe(true,);
        verify(ratioError.message.includes('Every series\' ratio',),).toBe(true,);
        verify(ratioError.measurement.ratio,).toBe(SECOND_OVER_BOUND_RATIO,);
        verify(ratioError.measurements.map(function ratioOf(series,) {
          return series.ratio;
        },),).toEqual([FIRST_OVER_BOUND_RATIO, SECOND_OVER_BOUND_RATIO,],);
      },
    },),
    it({
      name: 'refuses no rounds and a bound that judges nothing',
      fn: async () => {
        const refused: unknown[] = [];
        for (const request of [
          { repeats: 0, },
          { maxRatio: 0, },
          { maxRatio: Number.NaN, },
        ]) {
          try {
            // oxlint-disable-next-line eslint/no-await-in-loop -- each refusal is checked alone.
            await expectLinearTimeGrowthAsync({
              grow: (size,) => 'a'.repeat(size,),
              run: walkOnceLater,
              ...request,
            },);
          } catch (error) {
            refused.push(error,);
          }
        }
        verify(refused.length,).toBe(3,);
        verify(refused.every(function isInputError(error,) {
          return error instanceof TwoSizeRatioInputError;
        },),).toBe(true,);
      },
    },),
  ],
},);
