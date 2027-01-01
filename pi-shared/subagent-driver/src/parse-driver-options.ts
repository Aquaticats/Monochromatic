/**
 Reads the driver's command line. The wall clock and turn cap are required, so a run is always bounded.

 @module
 */

import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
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
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
} from './last-stretch-constants.ts';
import {
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
} from './run-settings-of-one-run.ts';

/**
 The driver's command line, for the error message.
 */
export const DRIVER_USAGE =
  'drive-pi-subagent --run-folder=<folder> --working-folder=<folder> --prompt-file=<file> --provider=<name> --model=<name> --wall-seconds=<n> --turn-cap=<n> [--no-enforce-task-time-limit] [--scratch-folder=<folder>] [--idle-seconds=<n>] [--last-stretch-seconds=<n>] [--report-reserve-seconds=<n>] [--session=<file>] [--retry-cap=<n>] [--retry-base-seconds=<n>] [--start-pause-seconds=<n>] [--pi-argument=<word>]...';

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
        'last-stretch-seconds': { type: 'string', },
        'report-reserve-seconds': { type: 'string', },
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
    /**
     Every value this run is started with, checked in one place.
     */
    const checked = checkRunSettings({
      values: {
        runFolder: values['run-folder'],
        workingFolder: values['working-folder'],
        promptFile: values['prompt-file'],
        ...((values['scratch-folder'] === undefined) ? {} : { scratchFolder: values['scratch-folder'], }),
        provider: values.provider,
        model: values.model,
        ...((session === '') ? {} : { session, }),
        wallSeconds: values['wall-seconds'],
        noEnforceTaskTimeLimit: values[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION],
        idleSeconds: (values['idle-seconds'] === undefined)
          ? IDLE_SECONDS_OF_A_RUN
          : values['idle-seconds'],
        ...((values['last-stretch-seconds'] === undefined) ? {} : { lastStretchSeconds: values['last-stretch-seconds'], }),
        ...((values['report-reserve-seconds'] === undefined) ? {} : { reportReserveSeconds: values['report-reserve-seconds'], }),
        turnCap: values['turn-cap'],
        retryCap: (values['retry-cap'] === undefined)
          ? MODEL_ERROR_RETRY_CAP
          : values['retry-cap'],
        retryBaseSeconds: (values['retry-base-seconds'] === undefined)
          ? MODEL_ERROR_RETRY_BASE_SECONDS
          : values['retry-base-seconds'],
        startPauseSeconds: (values['start-pause-seconds'] === undefined)
          ? START_PAUSE_MILLISECONDS / MILLISECONDS_PER_SECOND
          : values['start-pause-seconds'],
      },
      required: [
        'runFolder',
        'workingFolder',
        'promptFile',
        'provider',
        'model',
        'wallSeconds',
        'idleSeconds',
        'turnCap',
        'retryCap',
        'retryBaseSeconds',
        'startPauseSeconds',
      ],
      optionNames: {
        promptFile: 'prompt-file',
        wallSeconds: 'wall-seconds',
      },
      errorOf: driverOptionsErrorOf,
      usage: DRIVER_USAGE,
    },);
    /**
     Seconds before the wall clock the last-stretch message goes: the option's own value, or the share of this run's wall clock
     with its ceiling.
     */
    const lastStretchSeconds = checked.lastStretchSeconds ?? lastStretchSecondsForWallClock({ wallSeconds: checked.wallSeconds, },);
    /**
     Seconds before the wall clock the report reserve keeps: the option's own value, or the share of this run's wall clock with
     its ceiling.
     */
    const reportReserveSeconds = checked.reportReserveSeconds ?? reportReserveSecondsForWallClock({ wallSeconds: checked.wallSeconds, },);
    if (lastStretchSeconds <= reportReserveSeconds) {
      throw driverOptionsErrorOf(
        `--last-stretch-seconds must be above --report-reserve-seconds, so the run is steered before its report reserve cuts a call; they were ${String(lastStretchSeconds,)} and ${String(reportReserveSeconds,)}.\nUsage: ${DRIVER_USAGE}`,
      );
    }
    return {
      runFolder: checked.runFolder,
      workingFolder: checked.workingFolder,
      promptFile: checked.promptFile,
      ...((checked.scratchFolder === undefined) ? {} : { scratchFolder: checked.scratchFolder, }),
      provider: checked.provider,
      model: checked.model,
      ...((checked.session === undefined) ? {} : { session: checked.session, }),
      piArguments: textsOfOption({
        values,
        name: 'pi-argument',
      },),
      wallSeconds: checked.wallSeconds,
      idleSeconds: checked.idleSeconds,
      lastStretchSeconds,
      reportReserveSeconds,
      turnCap: checked.turnCap,
      retryCap: checked.retryCap,
      retryBaseSeconds: checked.retryBaseSeconds,
      startPauseSeconds: checked.startPauseSeconds,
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
