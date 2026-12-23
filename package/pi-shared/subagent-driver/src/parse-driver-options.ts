/**
 Reads the driver's command line. The wall clock and turn cap are required, so a run is always bounded.

 @module
 */

import { isAbsolute, } from 'node:path';
import {
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
  secondsWithinTheTaskTimeLimit,
} from './the-time-limit-of-one-task.ts';
import {
  parseCommandLine,
  textsOfOption,
  textOfOption,
} from './parse-command-line-options.ts';
import {
  IDLE_SECONDS_OF_A_RUN,
  MILLISECONDS_PER_SECOND,
  MODEL_ERROR_RETRY_BASE_SECONDS,
  MODEL_ERROR_RETRY_CAP,
  START_PAUSE_MILLISECONDS,
} from './driver-constants.ts';
import type { DriverOptions, } from './driver-types.ts';
import {
  type RequiredOption,
  requiredNonNegativeSeconds,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';

/**
 The driver's command line, for the error message.
 */
export const DRIVER_USAGE =
  'drive-pi-subagent --run-folder=<folder> --working-folder=<folder> --prompt-file=<file> --provider=<name> --model=<name> --wall-seconds=<n> --turn-cap=<n> [--no-enforce-task-time-limit] [--scratch-folder=<folder>] [--idle-seconds=<n>] [--session=<file>] [--retry-cap=<n>] [--retry-base-seconds=<n>] [--start-pause-seconds=<n>] [--pi-argument=<word>]...';

/**
 A command line the driver cannot use.
 */
export class DriverOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'DriverOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw driverOptionsErrorOf('--runs-folder is required.',);
 ```
 */
function driverOptionsErrorOf(message: string,): Error {
  return new DriverOptionsError(message,);
}

/**
 Describes one option for the readers that refuse it.

 @param value - the option's value as the command line parser read it

 @param name - the option's name, without the leading dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({
          value: values['run-folder'],
          name: 'run-folder',
        },);
 ```
 */
function optionOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): RequiredOption {
  return {
    value,
    name,
    usage: DRIVER_USAGE,
    errorOf: driverOptionsErrorOf,
  };
}

/**
 Reads how many attempts may follow a model error: a whole number of them, of which zero is allowed because a coordinator may
 want a run that never retries.

 @param value - the option's value as the command line parser read it

 @param name - the option's name, without the leading dashes

 @param usage - the command's usage, for the message

 @param errorOf - builds the error this command answers a refused option with

 @returns the number of attempts

 @throws the error this command answers a refused option with, when the value is no whole number of attempts

 @example
 ```ts
 const retryCap = retryCapOf({ value: '0', name: 'retry-cap', usage, errorOf, },);
 ```
 */
function retryCapOf({
  value,
  name,
  usage,
  errorOf,
}: RequiredOption,): number {
  /**
   The option's text.
   */
  const text = requiredText({
    value,
    name,
    usage,
    errorOf,
  },);
  /**
   The option's number of attempts.
   */
  const parsed = Number(text,);
  if ((!Number.isSafeInteger(parsed,)) || (parsed < 0)) {
    throw errorOf(`--${name} must be a whole number of attempts, zero or more; it was "${text}".\nUsage: ${usage}`,);
  }
  return parsed;
}

/**
 Reads the scratch folder a launcher made for a run.

 A launcher names the folder it made, absolute: the path is read by the run as the place everything it writes outside its worktree
 goes, and a name that is no place would send that work to whichever folder Pi happened to start in. A driver started by hand is
 handed none, which is the empty answer here rather than an absent member.

 @param value - the option's value as the command line parser read it

 @param name - the option's name, without the leading dashes

 @param usage - the command's usage, for the message

 @param errorOf - builds the error this command answers a refused option with

 @returns the option's value under the member it fills, which is nothing at all when this run was not handed one

 @throws the error this command answers a refused option with, when the value is not an absolute path

 @example
 ```ts
 const option = scratchFolderOfAnOption({ value: '~/temp/agent/a-scratch', name: 'scratch-folder', usage, errorOf, },);
 ```
 */
function scratchFolderOfAnOption({
  value,
  name,
  usage,
  errorOf,
}: RequiredOption,): { readonly scratchFolder?: string } {
  if (value === undefined) {
    return {};
  }
  /**
   The option's text.
   */
  const text = requiredText({
    value,
    name,
    usage,
    errorOf,
  },);
  if (!isAbsolute(text,)) {
    throw errorOf(`--${name} must be an absolute path, because the run writes there whatever folder it starts in; it was "${text}".\nUsage: ${usage}`,);
  }
  return { scratchFolder: text, };
}

/**
 Reads the command line.

 @param commandLine - arguments after the program name

 @returns options of this run

 @throws DriverOptionsError when an option is unknown, missing or unusable

 @example
 ```ts
 const options = parseDriverOptions(process.argv.slice(2,),);
 ```
 */
export function parseDriverOptions(commandLine: readonly string[],): DriverOptions {
  try {
    /**
     The options as written.
     */
    const { values, } = parseCommandLine({
      commandLine,
      options: {
        'run-folder': { type: 'string', },
        'working-folder': { type: 'string', },
        'prompt-file': { type: 'string', },
        'scratch-folder': { type: 'string', },
        provider: { type: 'string', },
        model: { type: 'string', },
        session: { type: 'string', },
        'pi-argument': {
          type: 'string',
          multiple: true,
        },
        'wall-seconds': { type: 'string', },
        [TASK_TIME_LIMIT_NOT_ENFORCED_OPTION]: { type: 'boolean', },
        'idle-seconds': { type: 'string', },
        'turn-cap': { type: 'string', },
        'retry-cap': { type: 'string', },
        'retry-base-seconds': { type: 'string', },
        'start-pause-seconds': { type: 'string', },
      },
      usage: DRIVER_USAGE,
      errorOf: driverOptionsErrorOf,
    },);
    /**
     The session file the caller named, or empty text when it named none.
     */
    const session = textOfOption({
      values,
      name: 'session',
    },);
    return {
      runFolder: requiredText(optionOf({
        value: values['run-folder'],
        name: 'run-folder',
      },),),
      workingFolder: requiredText(optionOf({
        value: values['working-folder'],
        name: 'working-folder',
      },),),
      promptFile: requiredText(optionOf({
        value: values['prompt-file'],
        name: 'prompt-file',
      },),),
      ...scratchFolderOfAnOption(optionOf({
        value: values['scratch-folder'],
        name: 'scratch-folder',
      },),),
      provider: requiredText(optionOf({
        value: values.provider,
        name: 'provider',
      },),),
      model: requiredText(optionOf({
        value: values.model,
        name: 'model',
      },),),
      ...((session === '') ? {} : { session, }),
      piArguments: textsOfOption({
        values,
        name: 'pi-argument',
      },),
      wallSeconds: secondsWithinTheTaskTimeLimit({
        option: optionOf({
          value: values['wall-seconds'],
          name: 'wall-seconds',
        },),
        notEnforced: values[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION] === true,
      },),
      idleSeconds: (values['idle-seconds'] === undefined)
        ? IDLE_SECONDS_OF_A_RUN
        : requiredNonNegativeSeconds(optionOf({
          value: values['idle-seconds'],
          name: 'idle-seconds',
        },),),
      turnCap: requiredPositiveNumber(optionOf({
        value: values['turn-cap'],
        name: 'turn-cap',
      },),),
      retryCap: (values['retry-cap'] === undefined)
        ? MODEL_ERROR_RETRY_CAP
        : retryCapOf(optionOf({
          value: values['retry-cap'],
          name: 'retry-cap',
        },),),
      retryBaseSeconds: (values['retry-base-seconds'] === undefined) ? MODEL_ERROR_RETRY_BASE_SECONDS : requiredSeconds(
        optionOf({
          value: values['retry-base-seconds'],
          name: 'retry-base-seconds',
        },),
      ),
      startPauseSeconds: (values['start-pause-seconds'] === undefined)
        ? START_PAUSE_MILLISECONDS / MILLISECONDS_PER_SECOND
        : requiredSeconds(optionOf({
          value: values['start-pause-seconds'],
          name: 'start-pause-seconds',
        },),),
    };
  }
  catch (error) {
    if (error instanceof DriverOptionsError) {
      throw error;
    }
    throw new DriverOptionsError(
      `${String(error,)}\nUsage: ${DRIVER_USAGE}`,
      { cause: error, },
    );
  }
}
