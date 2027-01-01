/**
 What the kernel says about waiting on storage and about the load, read once a round and written into the reading beside the four
 numbers.

 The pressure record's lines are kept verbatim, so a reader of a reading sees what the kernel wrote and not a cut of it: its `some`
 line says some work waited on storage, and its `full` line says every task waited, which is the stall a level is judged by.
 `doc/handover/agents-at-once-on-this-machine.md` names the same figures for the page's own readings.

 @module
 */

/**
 The kernel's I/O pressure record, which says how long work waited on storage.
 */
export const PRESSURE_IO_RECORD: string = '/proc/pressure/io';

/**
 The kernel's load average record.
 */
export const LOAD_AVERAGE_RECORD: string = '/proc/loadavg';

/**
 The prefix of the pressure record's line for all work, which is the line that says a stall was possible at all.
 */
const PRESSURE_SOME_PREFIX: string = 'some ';

/**
 The prefix of the pressure record's line for work where every task waited, which is the line that says one stalled.
 */
const PRESSURE_FULL_PREFIX: string = 'full ';

/**
 How many of the load average's numbers are printed: the one, five and fifteen minute averages.
 */
const LOAD_AVERAGE_NUMBERS: number = 3;

/**
 What the kernel says about waiting on storage and about the load, read at one moment of one round.
 */
export type KernelReadings = {
  /**
   The pressure record's two lines, verbatim.
   */
  readonly ioPressure: {
    readonly some: string;
    readonly full: string;
  };

  /**
   The one, five and fifteen minute load averages.
   */
  readonly loadAverage: {
    readonly one: number;
    readonly five: number;
    readonly fifteen: number;
  };
};

/**
 Reads the kernel's pressure record's two lines.

 @param shown - what the record holds

 @returns the `some` and `full` lines, in the kernel's own words

 @throws Error when the record holds no one of the two lines, which is a machine this probe cannot read

 @example
 ```ts
 const pressure = pressureOf({ shown: 'some avg10=0.00 ...\nfull avg10=0.00 ...', },);
 ```
 */
export function pressureOf({ shown, }: { readonly shown: string },): KernelReadings['ioPressure'] {
  /**
   The record's lines.
   */
  const lines = shown.split(
    '\n',
  );
  /**
   The line for all work.
   */
  const some = lines.find(function isSome(line,) {
    return line.startsWith(PRESSURE_SOME_PREFIX,);
  },);
  /**
   The line for work where every task waited.
   */
  const full = lines.find(function isFull(line,) {
    return line.startsWith(PRESSURE_FULL_PREFIX,);
  },);
  if ((some === undefined) || (full === undefined)) {
    throw new Error(
      `${PRESSURE_IO_RECORD} holds no ${PRESSURE_SOME_PREFIX.trim()} and no ${PRESSURE_FULL_PREFIX.trim()} line`,
    );
  }
  return {
    some: some.trim(),
    full: full.trim(),
  };
}

/**
 Reads whether a word of the load average record holds text.

 @param word - one word of the record

 @returns whether the word is not empty

 @example
 ```ts
 const kept = isNotAnEmptyWord('9.90');
 ```
 */
function isNotAnEmptyWord(word: string,): boolean {
  return word !== '';
}

/**
 Reads whether one of the load average's numbers is no number.

 @param number - one of the numbers

 @returns whether the number is `NaN`

 @example
 ```ts
 const broken = isNotANumber(Number.NaN);
 ```
 */
function isNotANumber(number: number,): boolean {
  return Number.isNaN(number,);
}

/**
 Reads the load average out of what the kernel's record holds.

 @param shown - what `/proc/loadavg` holds

 @returns the one, five and fifteen minute load averages

 @throws Error when the record holds no three numbers

 @example
 ```ts
 const load = loadAverageOf({ shown: '9.90 11.41 11.56 11/5232 854312', },);
 ```
 */
export function loadAverageOf({ shown, }: { readonly shown: string },): KernelReadings['loadAverage'] {
  /**
   The record's first three numbers, which are the averages: its words are separated by single spaces.
   */
  const numbers = shown
    .trim()
    .split(' ',)
    .filter(isNotAnEmptyWord,)
    .slice(
    0,
    LOAD_AVERAGE_NUMBERS,
    )
    .map(Number,);
  /**
   The one minute average.
   */
  const [one, five, fifteen,] = numbers;
  if (
    (one === undefined)
      || (five === undefined)
      || (fifteen === undefined)
      || numbers.some(isNotANumber,)
  ) {
    throw new Error(`${LOAD_AVERAGE_RECORD} holds no three load averages`,);
  }
  return {
    one,
    five,
    fifteen,
  };
}
