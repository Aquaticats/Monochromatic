/**
 The two-size measurement and the linear-growth assertion for async work.

 @module
 */
import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  measureTwoSizeRatioAsync,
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
