/**
 Reads the command line of `start-each-waiting-brief-the-moment-a-place-frees`: the state folder, the launcher, the deadline, and
 the optional period between looks and file cache file.

 @module
 */

import {
  ARCSTATS_FILE,
  FILLING_PERIOD_SECONDS,
} from './filling-each-place-of-a-waiting-queue.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
export const WAITING_BRIEF_FILLER_COMMAND = 'start-each-waiting-brief-the-moment-a-place-frees';

/**
 The command's command line, for the error message.
 */
export const WAITING_BRIEF_FILLER_USAGE: string =
  `${WAITING_BRIEF_FILLER_COMMAND} --folder=<folder> --launcher=<file> --deadline-seconds=<n> [--period-seconds=<n>] [--arcstats-file=<file>]`;

/**
 The program that runs a Python launcher, which the waiting-brief starter is.
 */
const PYTHON_PROGRAM = 'python3';

/**
 The suffix of a launcher file that runs under Python rather than this Node.
 */
const PYTHON_LAUNCHER_SUFFIX = '.py';

/**
 The words Python is given before the launcher's path: isolated mode, as the scratch script ran it.
 */
const PYTHON_WORDS_BEFORE_LAUNCHER: readonly string[] = ['-I',];

/**
 A command line this command cannot use.
 */
export class WaitingBriefFillerOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WaitingBriefFillerOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw waitingBriefFillerOptionsErrorOf('--folder is required.',);
 ```
 */
function waitingBriefFillerOptionsErrorOf(message: string,): Error {
  return new WaitingBriefFillerOptionsError(message,);
}

/**
 What one run of the waiting-brief filler was asked for.
 */
export type WaitingBriefFillingOptions = {
  /**
   The folder holding `queue.txt`, `started.txt` and the starts' logs.
   */
  readonly folder: string;

  /**
   The file that starts one waiting brief.
   */
  readonly launcher: string;

  /**
   How long the run may last, in seconds.
   */
  readonly deadlineSeconds: number;

  /**
   How long the run waits between two looks, in seconds.
   */
  readonly periodSeconds: number;

  /**
   The file whose `c` line says how large ZFS wants its file cache to be.
   */
  readonly arcstatsFile: string;

  /**
   The program that runs the launcher.
   */
  readonly launcherCommand: string;

  /**
   The words the launcher program takes before the launcher's path.
   */
  readonly wordsBeforeLauncher: readonly string[];
};

/**
 Reads the command line of the waiting-brief filler.

 @param commandLine - the words the command was given

 @returns what the run was asked for

 @throws WaitingBriefFillerOptionsError when a required option is missing or a number is not above zero

 @example
 ```ts
 const options = parseWaitingBriefFillingOptions(['--folder=/state', '--launcher=/bin/start.ts', '--deadline-seconds=60',],);
 ```
 */
export function parseWaitingBriefFillingOptions(commandLine: readonly string[],): WaitingBriefFillingOptions {
  parseCommandLine({
    commandLine,
    options: {
      folder: { type: 'string', },
      launcher: { type: 'string', },
      'deadline-seconds': { type: 'string', },
      'period-seconds': { type: 'string', },
      'arcstats-file': { type: 'string', },
    },
    usage: WAITING_BRIEF_FILLER_USAGE,
    errorOf: waitingBriefFillerOptionsErrorOf,
  },);
  /**
   The folder holding the queue and started files.
   */
  const folder = requiredText({
    value: optionIn({
      commandLine,
      option: '--folder=',
    },),
    name: 'folder',
    usage: WAITING_BRIEF_FILLER_USAGE,
    errorOf: waitingBriefFillerOptionsErrorOf,
  },);
  /**
   The launcher that starts one waiting brief.
   */
  const launcher = requiredText({
    value: optionIn({
      commandLine,
      option: '--launcher=',
    },),
    name: 'launcher',
    usage: WAITING_BRIEF_FILLER_USAGE,
    errorOf: waitingBriefFillerOptionsErrorOf,
  },);
  /**
   How long the run may last, in seconds.
   */
  const deadlineSeconds = requiredSeconds({
    value: optionIn({
      commandLine,
      option: '--deadline-seconds=',
    },),
    name: 'deadline-seconds',
    usage: WAITING_BRIEF_FILLER_USAGE,
    errorOf: waitingBriefFillerOptionsErrorOf,
  },);
  /**
   How long the run waits between two looks, as the caller wrote it.
   */
  const periodGiven = optionIn({
    commandLine,
    option: '--period-seconds=',
  },);
  /**
   How long the run waits between two looks, in seconds.
   */
  const periodSeconds = (periodGiven === '')
    ? FILLING_PERIOD_SECONDS
    : requiredSeconds({
      value: periodGiven,
      name: 'period-seconds',
      usage: WAITING_BRIEF_FILLER_USAGE,
      errorOf: waitingBriefFillerOptionsErrorOf,
    },);
  /**
   The file whose `c` line says how large ZFS wants its file cache to be.
   */
  const arcstatsFile = optionIn({
    commandLine,
    option: '--arcstats-file=',
  },) || ARCSTATS_FILE;
  /**
   Whether the launcher is a Python file.
   */
  const launcherIsPython = launcher.endsWith(PYTHON_LAUNCHER_SUFFIX,);
  return {
    folder,
    launcher,
    deadlineSeconds,
    periodSeconds,
    arcstatsFile,
    launcherCommand: launcherIsPython ? PYTHON_PROGRAM : process.execPath,
    wordsBeforeLauncher: launcherIsPython ? PYTHON_WORDS_BEFORE_LAUNCHER : [],
  };
}
