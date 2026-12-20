/**
 The command line of `land-a-finished-branch-onto-main-one-at-a-time`: which mode it runs in, the folders and lock it uses, and
 the bound on one check.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { parseArgs, } from 'node:util';
import {
  CHECK_TIMEOUT_SECONDS,
  DEFAULT_ISSUE_REPOSITORY,
} from './landing-constants.ts';
import { DEFAULT_LOCK_WAIT_SECONDS, } from './lock-of-a-landing.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';

/**
 The command's command line, for the error message.
 */
export const LANDING_USAGE: string =
  'land-a-finished-branch-onto-main-one-at-a-time [--line <spec.json>...] [--commit-on-main <subject> <path>...] [--checkout-folder=<folder>] [--runs-folder=<folder>] [--state-folder=<folder>] [--lock-file=<file>] [--repository=<owner/name>] [--lock-wait-seconds=<n>] [--check-timeout-seconds=<n>]';

/**
 How one invocation asked the command to work.
 */
export type LandingMode = 'land' | 'line' | 'commit';

/**
 A command line this command cannot use.
 */
export class LandingOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'LandingOptionsError';
}

/**
 Builds the error this command answers a refused option with, in the form the shared option readers expect.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw landingOptionsErrorOf('--name is required.',);
 ```
 */
function landingOptionsErrorOf(message: string,): Error {
  return new LandingOptionsError(message,);
}

/**
 Reads an optional positive number from an option's text.

 @param value - the option's value, its name and the value used when it is absent
 
 @param name - one of the fields the request names.
 
 @param fallback - one of the fields the request names.

 @returns the number

 @throws LandingOptionsError when the value is not a positive number

 @example
 ```ts
 const seconds = positiveOptionOf({ value: '60', name: 'lock-wait-seconds', fallback: 10, });
 ```
 */
function positiveOptionOf({
  value,
  name,
  fallback,
}: {
  readonly value: unknown;
  readonly name: string;
  readonly fallback: number;
},): number {
  if (value === undefined) {
    return fallback;
  }
  return requiredPositiveNumber({
    value,
    name,
    usage: LANDING_USAGE,
    errorOf: landingOptionsErrorOf,
  },);
}

/**
 Reads an optional text option as its text, or empty text when it is absent.

 @param value - the option's value, when the caller named it

 @returns the text, or empty text

 @example
 ```ts
 const folder = textOrEmpty('/repo',);
 ```
 */
function textOrEmpty(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 What `parseArgs` read from one command line.
 */
type ParsedLandingArguments = {
  /**
   The values of the named options.
   */
  readonly values: Readonly<Record<string, unknown>>;

  /**
   The words not tied to an option.
   */
  readonly positionals: readonly string[];
};

/**
 Parses the command line, turning a parser refusal into this command's error.

 @param commandLine - the arguments after the program name

 @returns the option values and positional words

 @throws LandingOptionsError when the option parser refuses the line

 @example
 ```ts
 const parsed = parsedArgumentsOf(['--line', 'one.json',],);
 ```
 */
function parsedArgumentsOf(commandLine: readonly string[],): ParsedLandingArguments {
  try {
    /**
     What Node's own parser read.
     */
    const parsed = parseArgs({
      args: [...commandLine,],
      strict: true,
      allowPositionals: true,
      options: {
        line: { type: 'boolean', },
        'commit-on-main': { type: 'boolean', },
        'checkout-folder': { type: 'string', },
        'runs-folder': { type: 'string', },
        'state-folder': { type: 'string', },
        'lock-file': { type: 'string', },
        repository: { type: 'string', },
        'lock-wait-seconds': { type: 'string', },
        'check-timeout-seconds': { type: 'string', },
      },
    },);
    /**
     The option values copied to a plain record.
     */
    const values: Record<string, unknown> = {};
    for (const [name, value,] of Object.entries(parsed.values,)) {
      values[name] = value;
    }
    return {
      values,
      positionals: parsed.positionals,
    };
  }
  catch (error) {
    throw new LandingOptionsError(`${String(error,)}\nUsage: ${LANDING_USAGE}`,);
  }
}

/**
 What one run of the command was asked for.
 */
export type LandingCommandOptions = {
  /**
   Which of the command's three modes it runs in.
   */
  readonly mode: LandingMode;

  /**
   The specification names of a line, or the subject and paths of a commit.
   */
  readonly positionals: readonly string[];

  /**
   The main checkout, when the caller named one.
   */
  readonly checkoutFolder?: string;

  /**
   The folder of Pi runs, when the caller named one.
   */
  readonly runsFolder?: string;

  /**
   The state folder, when the caller named one.
   */
  readonly stateFolder?: string;

  /**
   The lock directory, when the caller named one.
   */
  readonly lockFile?: string;

  /**
   The GitHub repository the issue settlement names.
   */
  readonly repository: string;

  /**
   How long a landing or commit waits for the lock.
   */
  readonly lockWaitSeconds: number;

  /**
   How long one check may take, in seconds.
   */
  readonly checkTimeoutSeconds: number;
};

/**
 Reads the command line.

 @param commandLine - the arguments after the program name

 @returns what the command was asked for

 @throws LandingOptionsError when an option is unknown, missing or unusable, or a mode's words disagree with it

 @example
 ```ts
 const options = parseLandingCommandOptions(['--checkout-folder=/repo',],);
 ```
 */
export function parseLandingCommandOptions(commandLine: readonly string[],): LandingCommandOptions {
  /**
   What the option parser read.
   */
  const parsed = parsedArgumentsOf(commandLine,);
  if ((parsed.values
    .line
    === true) && (parsed.values['commit-on-main'] === true)) {
    throw new LandingOptionsError(`--line and --commit-on-main name two modes, and this command runs one.\nUsage: ${LANDING_USAGE}`,);
  }
  /**
   The mode the words name: a line of landings, a commit on main, or one landing from standard input.
   */
  const mode: LandingMode = (parsed.values
    .line
    === true)
    ? 'line'
    : ((parsed.values['commit-on-main'] === true) ? 'commit' : 'land');
  /**
   The words not tied to an option.
   */
  const { positionals, } = parsed;
  if ((mode === 'land') && (positionals.length > 0)) {
    throw new LandingOptionsError(`a landing reads its settings from standard input and takes no positional words; it was given ${positionals.join(' ',)}.\nUsage: ${LANDING_USAGE}`,);
  }
  if ((mode === 'line') && (positionals.length === 0)) {
    throw new LandingOptionsError(`--line needs at least one specification file: --line <spec.json> [<spec.json>]...\nUsage: ${LANDING_USAGE}`,);
  }
  if ((mode === 'commit') && (positionals.length < 2)) {
    throw new LandingOptionsError(`--commit-on-main needs a subject and at least one path.\nUsage: ${LANDING_USAGE}`,);
  }
  /**
   The main checkout option, empty when absent.
   */
  const checkoutFolder = textOrEmpty(parsed.values['checkout-folder'],);
  /**
   The runs folder option, empty when absent.
   */
  const runsFolder = textOrEmpty(parsed.values['runs-folder'],);
  /**
   The state folder option, empty when absent.
   */
  const stateFolder = textOrEmpty(parsed.values['state-folder'],);
  /**
   The lock directory option, empty when absent.
   */
  const lockFile = textOrEmpty(parsed.values['lock-file'],);
  /**
   The repository option, or the project's own when absent.
   */
  const repository = textOrEmpty(parsed.values
    .repository,) || DEFAULT_ISSUE_REPOSITORY;
  return {
    mode,
    positionals,
    ...((checkoutFolder === '') ? {} : { checkoutFolder, }),
    ...((runsFolder === '') ? {} : { runsFolder, }),
    ...((stateFolder === '') ? {} : { stateFolder, }),
    ...((lockFile === '') ? {} : { lockFile, }),
    repository,
    lockWaitSeconds: positiveOptionOf({
      value: parsed.values['lock-wait-seconds'],
      name: 'lock-wait-seconds',
      fallback: DEFAULT_LOCK_WAIT_SECONDS,
    },),
    checkTimeoutSeconds: positiveOptionOf({
      value: parsed.values['check-timeout-seconds'],
      name: 'check-timeout-seconds',
      fallback: CHECK_TIMEOUT_SECONDS,
    },),
  };
}
