/**
 The options one hold of the write-and-sync probe is given, read from the page's own usage line
 (`doc/handover/agents-at-once-on-this-machine.md:433-434`): the level's name, the hold in seconds, the bound in milliseconds, the
 period in seconds and the readings file.

 The bound and the period are options with defaults, because a hold names the bound it fails on only when it wants another one, and
 the page's own cadence is a minute.

 @module
 */

import { dirname, } from 'node:path';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';

/**
 The bound a level fails on, in milliseconds: a 4 KiB write-and-sync that takes over five seconds, twice in a row
 (`doc/handover/agents-at-once-on-this-machine.md:307`, where the page records that "the 5 s was offered in the question and not
 objected to").
 */
export const DEFAULT_BOUND_MILLISECONDS: number = 5_000;

/**
 The period a reading is taken at, in seconds: the page's "one line a minute" (`doc/handover/agents-at-once-on-this-machine.md`,
 "Readings on the new drive").
 */
export const DEFAULT_PERIOD_SECONDS: number = 60;

/**
 The command's command line, for the error message.
 */
export const USAGE: string = 'hold-the-write-and-sync-probe '
  + '--level=<name> --hold-seconds=<seconds> --readings-file=<path> --program=<path> '
  + '[--bound-milliseconds=<milliseconds>] [--period-seconds=<seconds>] [--home-folder=<folder>] '
  + '[--print-the-start-line]';

/**
 The options this command takes, which a word naming any other is refused for.
 */
const OPTION_NAMES: ReadonlySet<string> = new Set([
  'level',
  'hold-seconds',
  'bound-milliseconds',
  'period-seconds',
  'readings-file',
  'program',
  'home-folder',
],);

/**
 The word that asks for the start line instead of a hold.
 */
const PRINT_THE_START_LINE_WORD: string = '--print-the-start-line';

/**
 What one run of the command was asked for.
 */
export type TheReadingOptions = {
  /**
   The search level's name, which the readings and the hold unit's name carry.
   */
  readonly level: string;

  /**
   How long the hold lasts, in seconds.
   */
  readonly holdSeconds: number;

  /**
   The bound a level fails on, in milliseconds.
   */
  readonly boundMilliseconds: number;

  /**
   How often a reading is taken, in seconds.
   */
  readonly periodSeconds: number;

  /**
   The file one reading a minute is written to, which the caller names and owns: it is never a path this package keeps.
   */
  readonly readingsFile: string;

  /**
   The compiled probe the arms are timed with, which a task of this package builds.
   */
  readonly programPath: string;

  /**
   The folder on the home dataset the probe writes its file in, which is the readings file's own folder unless a caller names
   another.
   */
  readonly homeFolder: string;

  /**
   Whether this run prints the command a session holds the probe with, instead of taking readings.
   */
  readonly printTheStartLine: boolean;
};

/**
 A command line this command cannot use.
 */
export class ReadingOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ReadingOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw readingOptionsErrorOf('--level is required.',);
 ```
 */
function readingOptionsErrorOf(message: string,): Error {
  return new ReadingOptionsError(message,);
}

/**
 Reads an option that must be a number of zero or more milliseconds.

 @param value - the option's value as the words gave it

 @param name - the option's name, without its dashes

 @returns the option's number

 @throws ReadingOptionsError when the option is missing, not a number, or below zero

 @example
 ```ts
 const bound = nonNegativeMillisecondsOf({ value: '0', name: 'bound-milliseconds', },);
 ```
 */
function nonNegativeMillisecondsOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): number {
  /**
   The option's text.
   */
  const text = requiredText({
    value,
    name,
    usage: USAGE,
    errorOf: readingOptionsErrorOf,
  },);
  /**
   The option's number.
   */
  const parsed = Number(text,);
  if ((!Number.isFinite(parsed,)) || (parsed < 0)) {
    throw readingOptionsErrorOf(`--${name} must be zero or a number above it; it was "${text}".\nUsage: ${USAGE}`,);
  }
  return parsed;
}

/**
 Reads the options' values out of the words, each value kept whole.

 @param argv - the words after the command's own name, without the start-line word

 @returns each option's value, as the words named them

 @throws ReadingOptionsError when a word is not an option this command takes

 @example
 ```ts
 const values = optionValuesOf({ argv: ['--level=20',], },);
 ```
 */
function optionValuesOf({ argv, }: { readonly argv: readonly string[] },): ReadonlyMap<string, string> {
  /**
   The options as the words name them.
   */
  const values = new Map<string, string>();
  for (const word of argv) {
    /**
     Where the option's name ends.
     */
    const split = word.indexOf('=',);
    if ((!word.startsWith('--',)) || (split === (-1))) {
      throw readingOptionsErrorOf(`"${word}" is not an option this command takes.\nUsage: ${USAGE}`,);
    }
    /**
     The option's name, without its dashes.
     */
    const name = word.slice(
      2,
      split,
    );
    if (!OPTION_NAMES.has(name,)) {
      throw readingOptionsErrorOf(`--${name} is not an option this command takes.\nUsage: ${USAGE}`,);
    }
    values.set(
      name,
      word.slice(split + 1,),
    );
  }
  return values;
}

/**
 Reads what one run of the command was asked for.

 @param argv - the words after the command's own name

 @returns what the run was asked for

 @throws ReadingOptionsError when a required option is missing, a word is not an option, or a number is unusable

 @example
 ```ts
 const options = parseTheReadingOptions({ argv, },);
 ```
 */
export function parseTheReadingOptions({ argv, }: { readonly argv: readonly string[] },): TheReadingOptions {
  parseCommandLine({
    commandLine: argv,
    options: {
      level: { type: 'string', },
      'hold-seconds': { type: 'string', },
      'bound-milliseconds': { type: 'string', },
      'period-seconds': { type: 'string', },
      'readings-file': { type: 'string', },
      program: { type: 'string', },
      'home-folder': { type: 'string', },
      'print-the-start-line': { type: 'boolean', },
    },
    usage: USAGE,
    errorOf: readingOptionsErrorOf,
  },);
  /**
   Each option's value, as the words named them.
   */
  const values = optionValuesOf({
    argv: argv.filter(function isNotTheStartLineWord(word,) {
      return word !== PRINT_THE_START_LINE_WORD;
    },),
  },);
  /**
   The readings file the caller named.
   */
  const readingsFile = requiredText({
    value: values.get('readings-file',),
    name: 'readings-file',
    usage: USAGE,
    errorOf: readingOptionsErrorOf,
  },);
  /**
   The bound the hold fails on, which is absent when the criterion's own bound is wanted.
   */
  const bound = values.get('bound-milliseconds',);
  /**
   The period a reading is taken at, which is absent when a minute is wanted.
   */
  const period = values.get('period-seconds',);
  return {
    level: requiredText({
      value: values.get('level',),
      name: 'level',
      usage: USAGE,
      errorOf: readingOptionsErrorOf,
    },),
    holdSeconds: requiredPositiveNumber({
      value: values.get('hold-seconds',),
      name: 'hold-seconds',
      usage: USAGE,
      errorOf: readingOptionsErrorOf,
    },),
    boundMilliseconds: (bound === undefined)
      ? DEFAULT_BOUND_MILLISECONDS
      : nonNegativeMillisecondsOf({
        value: bound,
        name: 'bound-milliseconds',
      },),
    periodSeconds: (period === undefined)
      ? DEFAULT_PERIOD_SECONDS
      : requiredPositiveNumber({
        value: period,
        name: 'period-seconds',
        usage: USAGE,
        errorOf: readingOptionsErrorOf,
      },),
    readingsFile,
    programPath: requiredText({
      value: values.get('program',),
      name: 'program',
      usage: USAGE,
      errorOf: readingOptionsErrorOf,
    },),
    homeFolder: values.get('home-folder',) ?? dirname(readingsFile,),
    printTheStartLine: argv.includes(PRINT_THE_START_LINE_WORD,),
  };
}
