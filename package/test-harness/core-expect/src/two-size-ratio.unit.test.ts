/** Two-size timing measurement and the linear-growth assertion. @module */
import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  measureTwoSizeRatio,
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
