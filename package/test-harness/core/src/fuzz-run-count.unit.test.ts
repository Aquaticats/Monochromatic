/**
 Tests for `fuzzRunCount`, which lets every fuzz sidecar read its run budget
 from one environment variable: missing or empty takes the documented default,
 while zero and malformed values fail loudly naming the variable.

 @module
 */

import {
  caught,
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  FuzzRunCountError,
  fuzzRunCount,
} from '../dist/final/node/fuzz-run-count.mjs';

//region Fixtures

/**
 Variable name the reading tests set; the suite runs sequentially because
 every case writes this one process-wide variable.
 */
const READING_VARIABLE = 'MONOCHROMATIC_TEST_FUZZ_RUN_COUNT';

/**
 Documented default handed to the reader when no value is set.
 */
const DEFAULT_RUNS = 14;

/**
 Positive override the reader must return verbatim.
 */
const REQUESTED_RUNS = 42;

/**
 Values that must be refused, each covering one validation branch.
 */
const REFUSED_VALUES: readonly string[] = [
  '0',
  `-${String(REQUESTED_RUNS,)}`,
  'abc',
  '1.5',
  '1e3',
  '0x10',
  'NaN',
  'Infinity',
];

/**
 Sets one variable for the scope of a block and restores it on dispose.

 @param value - Whether to set the variable and its text when set.

 @returns Disposable restoring the previous value.

 @example
 ```ts
 using _env = environmentValue({ present: true, text: '2', });
 ```
 */
function environmentValue(
  value: {
    readonly present: boolean;
    readonly text: string;
  },
): Disposable {
  /**
   Whether the variable was set before the test, and its prior value when it
   was; read from the process environment without a nullish union.
   */
  const previous = Object.hasOwn(process.env, READING_VARIABLE,)
    ? {
      present: true,
      text: process.env[READING_VARIABLE] ?? '',
    }
    : { present: false, text: '', };
  if (!value.present)
    Reflect.deleteProperty(process.env, READING_VARIABLE,);
  else
    process.env[READING_VARIABLE] = value.text;
  return {
    [Symbol.dispose]: function restoreValue() {
      if (!previous.present)
        Reflect.deleteProperty(process.env, READING_VARIABLE,);
      else
        process.env[READING_VARIABLE] = previous.text;
    },
  };
}

/**
 Reads the variable under its fixture name with the documented default.

 @returns Resolved run count.

 @example
 ```ts
 const runs = readRuns();
 ```
 */
function readRuns(): number {
  return fuzzRunCount({
    variable: READING_VARIABLE,
    defaultRuns: DEFAULT_RUNS,
  },);
}

//endregion Fixtures

await describe({
  name: fuzzRunCount.name,
  concurrency: 1,
  children: [
    it({
      name: 'returns the documented default when the variable is missing, empty, or whitespace-only',
      fn: async () => {
        {
          using _unset = environmentValue({ present: false, text: '', },);
          expect(readRuns(),).toBe(DEFAULT_RUNS,);
        }
        {
          using _empty = environmentValue({ present: true, text: '', },);
          expect(readRuns(),).toBe(DEFAULT_RUNS,);
        }
        {
          using _spaces = environmentValue({ present: true, text: '   ', },);
          expect(readRuns(),).toBe(DEFAULT_RUNS,);
        }
      },
    },),
    it({
      name: 'returns a plain positive integer override verbatim',
      fn: async () => {
        using _set = environmentValue({ present: true, text: String(REQUESTED_RUNS,), },);
        expect(readRuns(),).toBe(REQUESTED_RUNS,);
      },
    },),
    it({
      name: 'refuses every value that is not a plain positive integer, naming the variable',
      fn: async () => {
        for (const value of REFUSED_VALUES) {
          using _set = environmentValue({ present: true, text: value, },);
          const refused = caught(readRuns,);
          expect(refused,).toBeInstanceOf(FuzzRunCountError,);
          expect((refused as Error).message,).toContain(READING_VARIABLE,);
        }
      },
    },),
    it({
      name: 'says an explicit zero asks for no runs instead of passing silently',
      fn: async () => {
        using _zero = environmentValue({ present: true, text: '0', },);
        const refused = caught(readRuns,);
        expect(refused,).toBeInstanceOf(FuzzRunCountError,);
        expect((refused as Error).message,).toContain(READING_VARIABLE,);
        expect((refused as Error).message,).toContain('zero runs',);
      },
    },),
  ],
},);
