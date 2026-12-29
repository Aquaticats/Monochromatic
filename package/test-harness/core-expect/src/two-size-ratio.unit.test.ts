/** Two-size timing measurement and the linear-growth assertion. @module */
import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  assertGrowthOverSeries,
  expectLinearTimeGrowth,
  measureTwoSizeRatio,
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
 Hands one scripted ratio per series to the growth assertion and counts the series it asks for.

 @param ratios - Ratios each measured series shows, in order

 @returns The measure-one-series callback and how many series it was asked for
 */
function scriptedSeries(ratios: readonly number[],): {
  readonly measureOneSeries: () => TwoSizeMeasurement;
  readonly started: () => number;
} {
  const state = { next: 0, };
  return {
    measureOneSeries: function measureOneSeries(): TwoSizeMeasurement {
      const ratio = ratios[state.next];
      state.next += 1;
      if (ratio === undefined) {
        throw new Error(`scripted series ran past its ${String(ratios.length,)} ratios`,);
      }
      return scriptedMeasurement(ratio,);
    },
    started: function started(): number {
      return state.next;
    },
  };
}

await describe({
  name: 'two-size ratio',
  concurrency: 1,
  children: [
    it({
      name: 'measures best and worst rounds at both sizes',
      fn: async () => {
        const measurement = measureTwoSizeRatio({
          grow: (inputSize,) => 'a'.repeat(inputSize,),
          run: (text,) => {
            let seen = 0;
            for (const char of text) seen += char.length;
            return seen;
          },
          size: LINEAR_SIZE,
        },);
        verify(measurement.clock,).toEqual('threadCpu',);
        verify(measurement.base.size,).toEqual(LINEAR_SIZE,);
        verify(measurement.doubled.size,).toEqual(LINEAR_SIZE * 2,);
        verify(measurement.base.worstMs >= measurement.base.bestMs,).toBe(true,);
        verify(measurement.doubled.worstMs >= measurement.doubled.bestMs,).toBe(true,);
        verify(measurement.ratio > 0,).toBe(true,);
      },
    },),
    it({
      name: 'passes one-pass work whose time doubles with the input',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: (size,) => 'a'.repeat(size,),
          run: (text,) => {
            let seen = 0;
            for (const char of text) seen += char.length;
            return seen;
          },
          size: LINEAR_SIZE,
        },);
        verify(measurement.clock,).toEqual('threadCpu',);
        verify(measurement.ratio < 3,).toBe(true,);
      },
    },),
    it({
      name: 'does not let a stretched wall clock fool the default thread CPU measurement',
      fn: async () => {
        const originalNow = performance.now.bind(performance,);
        using restoreWallClock = {
          [Symbol.dispose]: function restoreWallClock(): void {
            performance.now = originalNow;
          },
        };
        let wallReads = 0;
        performance.now = function stretchedWallClock(): number {
          const call = wallReads;
          wallReads += 1;
          const pair = Math.floor(call / 2,);
          const isDoubled = (pair < 2) || (((pair - 2) % 2) === 1);
          const duration = isDoubled ? 10 : 1_000;
          return (pair * 10_000) + ((call % 2) === 0 ? 0 : duration);
        };
        let thrown: unknown;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => 'a'.repeat(size,),
            run: (text,) => {
              let ops = 0;
              for (const outer of text) {
                for (const inner of text) {
                  ops += outer.length + inner.length;
                }
              }
              return ops;
            },
            size: QUADRATIC_SIZE,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(wallReads,).toBe(0,);
        verify(thrown instanceof TwoSizeRatioError,).toBe(true,);
      },
    },),
    it({
      name: 'throws on quadratic work and carries the measurement',
      fn: async () => {
        let thrown: unknown;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => 'a'.repeat(size,),
            run: (text,) => {
              let ops = 0;
              for (const outer of text) {
                for (const inner of text) {
                  ops += outer.length + inner.length;
                }
              }
              return ops;
            },
            size: QUADRATIC_SIZE,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioError,).toBe(true,);
        const ratioError = thrown as TwoSizeRatioError;
        verify(ratioError.name,).toEqual('TwoSizeRatioError',);
        verify(ratioError.measurement.ratio > ratioError.maxRatio,).toBe(true,);
        verify(ratioError.message.includes('positive control',),).toBe(true,);
      },
    },),
    it({
      name: 'warms up at the doubled size and discards those rounds',
      fn: async () => {
        const calls: number[] = [];
        measureTwoSizeRatio({
          grow: (size,) => 'a'.repeat(size,),
          run: (text,) => {
            calls.push(text.length,);
            let seen = 0;
            for (const char of text) seen += char.length;
            return seen;
          },
          size: LINEAR_SIZE,
          repeats: 2,
        },);
        verify(calls,).toEqual([
          LINEAR_SIZE * 2,
          LINEAR_SIZE * 2,
          LINEAR_SIZE,
          LINEAR_SIZE * 2,
          LINEAR_SIZE,
          LINEAR_SIZE * 2,
        ],);
      },
    },),
    it({
      name: 'respects a caller-supplied max ratio',
      fn: async () => {
        let thrown: unknown;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => 'a'.repeat(size,),
            run: (text,) => {
              let ops = 0;
              for (const outer of text) {
                for (const inner of text) {
                  ops += outer.length + inner.length;
                }
              }
              return ops;
            },
            size: QUADRATIC_SIZE,
            maxRatio: 1.01,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioError,).toBe(true,);
        verify((thrown as TwoSizeRatioError).maxRatio,).toEqual(1.01,);
      },
    },),
    it({
      name: 'uses the wall clock only when the caller asks and reports it',
      fn: async () => {
        const measurement = measureTwoSizeRatio({
          grow: (size,) => 'a'.repeat(size,),
          run: (text,) => {
            let seen = 0;
            for (const char of text) seen += char.length;
            return seen;
          },
          size: LINEAR_SIZE,
          clock: 'wall',
        },);
        verify(measurement.clock,).toEqual('wall',);
        verify(measurement.ratio > 0,).toBe(true,);
      },
    },),
    it({
      name: 'refuses a runtime without a thread CPU clock and names the explicit wall option',
      fn: async () => {
        const original = process.threadCpuUsage.bind(process,);
        using restoreThreadCpuClock = {
          [Symbol.dispose]: function restoreThreadCpuClock(): void {
            Object.defineProperty(process, 'threadCpuUsage', {
              value: original,
              configurable: true,
              enumerable: true,
              writable: true,
            },);
          },
        };
        Object.defineProperty(process, 'threadCpuUsage', {
          value: undefined,
          configurable: true,
          enumerable: true,
          writable: true,
        },);
        let growCalls = 0;
        let thrown: unknown;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => {
              growCalls += 1;
              return 'a'.repeat(size,);
            },
            run: (text,) => text.length,
            size: LINEAR_SIZE,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(growCalls,).toBe(0,);
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
        const { message, } = thrown as Error;
        verify(message.includes('threadCpuUsage',),).toBe(true,);
        verify(message.includes("clock: 'wall'"),).toBe(true,);
        const measurement = measureTwoSizeRatio({
          grow: (size,) => 'a'.repeat(size,),
          run: (text,) => {
            let seen = 0;
            for (const char of text) seen += char.length;
            return seen;
          },
          size: LINEAR_SIZE,
          clock: 'wall',
        },);
        verify(measurement.clock,).toEqual('wall',);
      },
    },),
    it({
      name: 'rejects a base timing below the readable floor instead of flooring it',
      fn: async () => {
        let thrown: unknown;
        try {
          measureTwoSizeRatio({
            grow: (size,) => size,
            run: () => undefined,
            size: 1,
            repeats: 1,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
      },
    },),
    it({
      name: 'raises a size whose base timing is too short to read until it is not',
      fn: async () => {
        /**
         Milliseconds each unit of size takes: a fifth of what the wall clock reads reliably.
         */
        const msPerUnit = 0.002;
        const measurement = measureTwoSizeRatio({
          grow: (size,) => size,
          run: (size,) => {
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
      name: 'rejects zero rounds, which would pass vacuously on a NaN ratio',
      fn: async () => {
        let thrown: unknown;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => 'a'.repeat(size,),
            run: (text,) => text.length,
            repeats: 0,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
      },
    },),
    it({
      name: 'rejects a thenable run, whose work outlives the timing call',
      fn: async () => {
        let thrown: unknown;
        try {
          measureTwoSizeRatio({
            grow: (size,) => 'a'.repeat(size,),
            run: async (text,) => text.length,
            size: 64,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
      },
    },),
    it({
      name: 'rejects a NaN bound before any timing round runs',
      fn: async () => {
        let thrown: unknown;
        let growCalls = 0;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => {
              growCalls += 1;
              return 'a'.repeat(size,);
            },
            run: (text,) => text.length,
            size: 64,
            maxRatio: Number.NaN,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
        verify(growCalls,).toBe(0,);
      },
    },),
    it({
      name: 'rejects a non-positive bound before any timing round runs',
      fn: async () => {
        let thrown: unknown;
        let growCalls = 0;
        try {
          expectLinearTimeGrowth({
            grow: (size,) => {
              growCalls += 1;
              return 'a'.repeat(size,);
            },
            run: (text,) => text.length,
            size: 64,
            maxRatio: 0,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown instanceof TwoSizeRatioInputError,).toBe(true,);
        verify(growCalls,).toBe(0,);
      },
    },),
    it({
      name: 'measures one series when the first is within the bound',
      fn: async () => {
        const script = scriptedSeries([WITHIN_BOUND_RATIO,],);
        const measurement = assertGrowthOverSeries({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: script.measureOneSeries,
        },);
        verify(script.started(),).toBe(1,);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'measures a second series when the first is above the bound and passes when it is within',
      fn: async () => {
        const script = scriptedSeries([FIRST_OVER_BOUND_RATIO, WITHIN_BOUND_RATIO,],);
        const measurement = assertGrowthOverSeries({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: script.measureOneSeries,
        },);
        verify(script.started(),).toBe(MOST_SERIES,);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'passes one-pass work whose time per item takes one step between the first two sizes',
      fn: async () => {
        /**
         Base sizes the series were asked for, in order.
         */
        const asked: number[] = [];
        const measurement = assertGrowthOverSeries({
          maxRatio: SCRIPTED_MAX_RATIO,
          size: SCRIPTED_BASE_SIZE,
          measureOneSeries: function measureOneSeries(size: number,): TwoSizeMeasurement {
            asked.push(size,);
            return scriptedMeasurement(timeWithOneStep(size * 2,) / timeWithOneStep(size,), size,);
          },
        },);
        verify(asked,).toEqual([SCRIPTED_BASE_SIZE, SCRIPTED_BASE_SIZE * 2,],);
        verify(measurement.ratio,).toBe(WITHIN_BOUND_RATIO,);
      },
    },),
    it({
      name: 'fails when every series is above the bound and names every series ratio',
      fn: async () => {
        const script = scriptedSeries([FIRST_OVER_BOUND_RATIO, SECOND_OVER_BOUND_RATIO,],);
        let thrown: unknown;
        try {
          assertGrowthOverSeries({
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
        verify(ratioError.measurement.ratio > ratioError.maxRatio,).toBe(true,);
        verify(ratioError.measurements.map(function ratioOf(series,) {
          return series.ratio;
        },),).toEqual([FIRST_OVER_BOUND_RATIO, SECOND_OVER_BOUND_RATIO,],);
      },
    },),
    it({
      name: 'refuses an unusable bound before asking for a scripted series',
      fn: async () => {
        const script = scriptedSeries([WITHIN_BOUND_RATIO,],);
        let thrown: unknown;
        try {
          assertGrowthOverSeries({
            maxRatio: Number.NaN,
            size: SCRIPTED_BASE_SIZE,
            measureOneSeries: script.measureOneSeries,
          },);
        } catch (error) {
          thrown = error;
        }
        verify(thrown,).toBeInstanceOf(TwoSizeRatioInputError,);
        verify(script.started(),).toBe(0,);
      },
    },),
    it({
      name: 'prints the ratio the verdict compared',
      fn: async () => {
        const BASE_SIZE = 10;
        const DOUBLED_SIZE = 20;
        const BASE_BEST_MS = 1;
        const BASE_WORST_MS = 4;
        const DOUBLED_BEST_MS = 3;
        const DOUBLED_WORST_MS = 5;
        const MAX_RATIO = 0.5;
        const VERDICT_RATIO = 0.75;
        const RATIO_DECIMALS = 2;
        const expectedRatioText = VERDICT_RATIO.toFixed(
          RATIO_DECIMALS,
        );
        const error = new TwoSizeRatioError({
          measurement: {
            clock: 'threadCpu',
            base: {
              size: BASE_SIZE,
              bestMs: BASE_BEST_MS,
              worstMs: BASE_WORST_MS,
            },
            doubled: {
              size: DOUBLED_SIZE,
              bestMs: DOUBLED_BEST_MS,
              worstMs: DOUBLED_WORST_MS,
            },
            ratio: VERDICT_RATIO,
          },
          maxRatio: MAX_RATIO,
        },);
        verify(error.message,).toContain(`${expectedRatioText}x per doubling`,);
        verify(error.message,).toContain('trimmed paired ratio',);
        verify(error.message,).toContain('thread CPU time',);
      },
    },),
  ],
},);
